use super::*;

fn refused_status() -> App {
    let mut app = ready();
    let record = json!({"id":"T1","project":PROJECT,"parent":null,"type":"task",
        "title":"Release the harbour beacon","next":"Check focus","status":"in-progress","revision":4});
    app.rows[0] = record.clone();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":record,"page":{"items":[]},"work":{
            "links":{"items":[listed_link("T2", "T1", "block", "")]}
        }}),
    );
    press(&mut app, KeyCode::Home);
    assert!(matches!(
        app.inspector.as_ref().unwrap().selected_action(),
        Some(app::InspectorAction::Link(_))
    ));
    press(&mut app, KeyCode::Char('s'));
    let (read, scope) = take_task_write(&mut app, form::TaskWrite::Status);
    assert_eq!(scope, json!({"project":PROJECT,"task":"T1"}));
    app.accept(
        read,
        Ok(write_reply(TaskWriteDetails {
            record,
            ..TaskWriteDetails::default()
        })),
    );
    for _ in 0..3 {
        press(&mut app, KeyCode::Right);
    }
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Lens checks are complete.");
    press(&mut app, KeyCode::Enter);
    let (write, args) = take_tool(&mut app, "task_update");
    assert_eq!(args["task"], scope["task"]);
    assert_eq!(args["status"], "closed");
    assert_eq!(args["disposition"], "completed");
    assert_eq!(args["reason"], "Lens checks are complete.");
    app.accept(
        write,
        Err(serde_json::from_value::<service::ServiceError>(json!(
            crate::error::OriError::classify(anyhow::anyhow!(
                "conflict: an open decision in the active subtree requires an answer"
            ))
        ))
        .unwrap()
        .into()),
    );
    app
}

fn restore_subtitle(author: Value) -> String {
    let mut app = ready();
    app.rows[0]["archived"] = true.into();
    let record = app.rows[0].clone();
    app.write_on_task(form::TaskWrite::Restore).unwrap();
    respond_to_task_write(
        &mut app,
        form::TaskWrite::Restore,
        TaskWriteDetails {
            record: {
                let mut record = record;
                record["archive"] = json!({"disposition":"completed","previous_status":"in-progress","author":author});
                record
            },
            ..TaskWriteDetails::default()
        },
    );
    let Mode::Form(form) = app.mode else {
        panic!("expected restore form")
    };
    let mut form = form;
    assert_eq!(form.arguments().unwrap()["if_revision"], 4);
    form.subtitle.unwrap()
}

#[test]
fn errors_preserve_the_guarded_payload_and_identical_request_identity() {
    let mut app = ready();
    edit_form(&mut app);
    control(&mut app, 'u');
    paste(&mut app, "Revised title");
    app.submit().unwrap();
    let (id, before) = take_tool(&mut app, "task_update");
    assert_eq!(before["title"], "Revised title");
    assert_eq!(before["if_revision"], 4);
    assert!(!before["request_key"].is_null());
    assert!(before.get("state").is_none());
    app.accept(id, Err(anyhow::anyhow!("connection lost")));
    assert!(app.view_error().is_some());
    assert!(render(&mut app, 80, 24).0.contains("Revised title"));
    app.submit().unwrap();
    let (id, again) = take_tool(&mut app, "task_update");
    assert_eq!(again, before);
    app.accept(id, Err(anyhow::anyhow!("revision conflict")));
    paste(&mut app, " again");
    app.submit().unwrap();
    let (_, after) = take_tool(&mut app, "task_update");
    for write in [&before, &again, &after] {
        assert!(
            write["request_key"]
                .as_str()
                .is_some_and(|key| !key.trim().is_empty())
        );
    }
    assert_eq!(after["title"], "Revised title again");
    assert_ne!(after["request_key"], before["request_key"]);
}

#[test]
fn schema_forms_and_unicode_input_do_not_lose_values() {
    let mut app = ready();
    edit_selected(&mut app);
    respond_to_edit(
        &mut app,
        json!({"project":PROJECT,"id":"T1","type":"defect","title":"Before",
            "revision":2,"finding":{"blocking":true}}),
    );
    control(&mut app, 'u');
    paste(&mut app, "a♥界");
    press(&mut app, KeyCode::Left);
    press(&mut app, KeyCode::Backspace);
    press(&mut app, KeyCode::Home);
    press(&mut app, KeyCode::Delete);
    press(&mut app, KeyCode::Right);
    paste(&mut app, ".md");
    let Mode::Form(form) = &mut app.mode else {
        panic!("expected typed Edit form");
    };
    assert_eq!(form.text_input().unwrap().value, "界.md");
    form.toggle_more();
    let blocking = form
        .fields
        .iter()
        .position(|f| f.key == "blocking")
        .unwrap();
    form.fields[blocking].input = form::Editor::from("?");
    assert!(form.arguments().is_err());
    form.focus = form::Focus::Field(blocking);
    form.fields[blocking].input = form::Editor::from("true");
    press(&mut app, KeyCode::Char('z'));
    let Mode::Form(form) = &mut app.mode else {
        unreachable!()
    };
    assert_eq!(form.fields[blocking].input.value, "true");
    form.cycle_choice(1);
    let args = form.arguments().unwrap();
    assert_eq!(args["blocking"], false);
    assert_eq!(args["title"], "界.md");
    assert_eq!(args["project"], PROJECT);
    assert!(matches!(
        app.loc.view,
        View::Tree(crate::tui::app::TaskFilter::Current)
    ));
}

#[test]
fn create_refusal_names_the_task() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('N'));
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Task");
    control(&mut app, 's');
    let (id, _) = take_tool(&mut app, "task_add");
    app.accept(id, Err(anyhow::anyhow!("Daemon unavailable")));
    let screen = render(&mut app, 120, 40).0;
    assert!(screen.contains("Ori did not create the task."), "{screen}");
}

#[test]
fn typed_create_form_retains_unicode_and_validates_required_fields() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('N'));
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "a♥界");
    press(&mut app, KeyCode::Left);
    press(&mut app, KeyCode::Backspace);
    press(&mut app, KeyCode::Home);
    press(&mut app, KeyCode::Delete);
    press(&mut app, KeyCode::Right);
    paste(&mut app, ".md");

    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Evidence");
    app.submit().unwrap();
    let (_, args) = take_tool(&mut app, "task_add");
    assert_eq!(args["title"], "界.md");
    assert_eq!(args["project"], PROJECT);
    assert_eq!(args["desc"], "Evidence");
    assert_eq!(args["status"], "planned");
    assert!(matches!(
        app.loc.view,
        View::Tree(crate::tui::app::TaskFilter::Current)
    ));
}
#[test]
fn clearing_an_optional_field_removes_the_current_assignment() {
    let mut app = ready();
    app.rows[0]["assignee"] = json!("Owner");
    edit_form(&mut app);
    let Mode::Form(f) = &mut app.mode else {
        panic!()
    };
    f.focus = form::Focus::Field(f.fields.iter().position(|v| v.key == "assignee").unwrap());
    control(&mut app, 'u');
    app.submit().unwrap();
    let (_, args) = take_tool(&mut app, "task_update");
    assert_eq!(args.get("assignee"), Some(&Value::Null));
}

#[test]
fn forms_load_the_exact_owner_and_discard_replies_when_focus_changes() {
    let mut app = ready();
    edit_selected(&mut app);
    let (id, args) = take_task_write(&mut app, form::TaskWrite::Edit);
    assert_eq!(args, json!({"project":PROJECT,"task":"T1"}));
    press(&mut app, KeyCode::Esc);
    app.project("/work/Beta".into());
    app.accept(
        id,
        Ok(write_reply(TaskWriteDetails {
            record: json!({"id":args["task"],"title":"Late","revision":7}),
            ..TaskWriteDetails::default()
        })),
    );
    assert!(matches!(app.mode, Mode::Browse));
    respond(
        &mut app,
        json!({"items":[{"id":"T2","type":"task","title":"Now","revision":2}]}),
    );
    edit_selected(&mut app);
    let (request, scope) = take_task_write(&mut app, form::TaskWrite::Edit);
    assert_eq!(scope, json!({"project":"/work/Beta","task":"T2"}));
    app.accept(
        request,
        Ok(write_reply(TaskWriteDetails {
            record: json!({"id":"T2","project":"/work/Beta","type":"task","title":"Now","revision":2}),
            ..TaskWriteDetails::default()
        })),
    );
    let Mode::Form(form) = &app.mode else {
        panic!("expected typed Edit form")
    };
    assert!(form.is_write(super::form::TaskWrite::Edit));
    assert_eq!(form.title, "Edit T2");
    assert_eq!(form.fields[0].input.value, "Now");
}

#[test]
fn create_child_sends_parent_type_and_creator_identity() {
    let mut app = ready();
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"record":{"project":PROJECT,"id":"T1","title":"Inspect source","type":"task"}}),
    );
    press(&mut app, KeyCode::Char('a'));
    press(&mut app, KeyCode::Char('n'));
    let kinds = crate::vocabulary::KINDS
        .into_iter()
        .filter(|key| *key != "decision")
        .collect::<Vec<_>>();
    let mut observed = Vec::new();
    for _ in &kinds {
        let Mode::Form(form) = &app.mode else {
            panic!("create form")
        };
        observed.push(form.fields[0].input.value.clone());
        assert_eq!(
            form.field_display(&form.fields[0]),
            crate::presentation::kind_label(&form.fields[0].input.value)
        );
        press(&mut app, KeyCode::Right);
    }
    assert!(
        kinds
            .iter()
            .all(|kind| observed.iter().any(|actual| actual == kind))
    );
    assert!(!observed.iter().any(|kind| kind == "decision"));
    for _ in 0..4 {
        press(&mut app, KeyCode::Right);
    }
    press(&mut app, KeyCode::Tab);
    for (index, text) in ["Milestone", "Body"].iter().enumerate() {
        if index > 0 {
            press(&mut app, KeyCode::Tab);
        }
        paste(&mut app, text);
    }
    app.submit().unwrap();
    let (_, args) = take_tool(&mut app, "task_add");
    assert_eq!(args["parent"], "T1");
    assert_eq!(args["type"], "milestone");
    assert_eq!(args["author"], json!({"kind":"owner"}));
    assert!(args.get("id").is_none());
}

#[test]
fn the_subtask_key_opens_the_create_form_under_the_selected_list_row() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('4'));
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"T1","title":"Inspect source","parent":null,"status":"planned","revision":4}],"next_cursor":null}),
    );
    press(&mut app, KeyCode::Char('n'));
    assert!(matches!(&app.mode, Mode::Form(form) if form.kind == FormKind::Task));
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Child");
    control(&mut app, 's');
    let (_, args) = take_tool(&mut app, "task_add");
    assert_eq!(args["parent"], "T1");
}

#[test]
fn typed_edit_retries_disjoint_changes_and_resolves_overlapping_changes() {
    for resolution in [None, Some('o'), Some('r')] {
        let mut app = ready();
        let mut original = app.selected();
        original["type"] = json!("task");
        edit_selected(&mut app);
        respond_to_edit(&mut app, original.clone());
        control(&mut app, 'u');
        paste(&mut app, "Owner draft");
        control(&mut app, 's');
        let (request, first) = take_tool(&mut app, "task_update");
        assert!(
            first["request_key"]
                .as_str()
                .is_some_and(|key| !key.trim().is_empty())
        );
        assert_eq!(first["title"], "Owner draft");
        let changed = if resolution.is_some() {
            "title"
        } else {
            "next"
        };
        let refusal: service::ServiceError = serde_json::from_value(json!({
            "code":"conflict","message":"The revision changed.","fix":"Reload.",
            "detail":{"current_revision":5,"changed_fields":[changed]}
        }))
        .unwrap();
        app.accept(request, Err(refusal.into()));
        let (read, query) = app.requests.pop().expect("edit re-read");
        assert!(
            matches!(query, Query::EditLatest(scope) if scope["project"] == PROJECT && scope["task"] == "T1")
        );
        let mut latest = original.clone();
        latest["revision"] = json!(5);
        latest[changed] = json!("Agent edit");
        app.accept(
            read,
            Ok(Reply::EditLatest(EditLatest {
                record: task_detail(latest, PROJECT),
                author: json!({"kind":"agent","agent":"tide-planner"}),
            })),
        );
        if let Some(chord) = resolution {
            let screen = render(&mut app, 80, 24).0;
            assert!(screen.contains("tide-planner changed this task while you were editing."));
            let (buffer, _) =
                render_buffer_with_theme(&mut app, 80, 24, jiff::Timestamp::UNIX_EPOCH, THEMES[1]);
            let (y, l) = screen
                .lines()
                .enumerate()
                .find(|(_, l)| l.contains("tide-planner changed this task"))
                .unwrap();
            let offset = l.find("tide-planner").unwrap();
            let start = l[..offset].chars().count();
            for x in start..start + "tide-planner changed this task while you were editing.".len() {
                let cell = &buffer[(x as u16, y as u16)];
                assert!(
                    cell.modifier.contains(ratatui::style::Modifier::BOLD)
                        && Some(cell.fg) == THEMES[1].palette().style(theme::Role::Failure).fg,
                    "{x} {cell:?}"
                );
            }
            assert!(
                screen.contains("Field")
                    && screen.contains("Yours")
                    && screen.contains("Now saved")
            );
            assert!(screen.lines().any(|line| line.contains("Title")
                && line.contains("Owner draft")
                && line.contains("Agent edit")));
            assert_eq!(
                footer_row(&screen).trim(),
                "Ctrl+O save mine · Ctrl+R use saved · Esc cancel · ? keys"
            );
            control(&mut app, chord);
        }
        if resolution == Some('r') {
            assert!(app.requests.is_empty());
            assert!(
                matches!(&app.mode, Mode::Form(form) if form.fields[0].input.value == "Agent edit" && !form.dirty())
            );
            assert_eq!(
                app.toast.unwrap().text,
                "Loaded the saved version. Your draft was discarded."
            );
        } else {
            let (write, args) = take_tool(&mut app, "task_update");
            assert_eq!(args["title"], "Owner draft");
            assert_eq!(args["if_revision"], 5);
            assert!(args.get("next").is_none());
            assert!(
                args["request_key"]
                    .as_str()
                    .is_some_and(|key| !key.trim().is_empty())
            );
            assert_ne!(args["request_key"], first["request_key"]);
            app.accept(
                write,
                Ok(Reply::Data(
                    json!({"id":"T1","title":"Owner draft","revision":6}),
                )),
            );
            let expected = if resolution == Some('o') {
                "Saved over the newer version. Both versions are in history."
            } else {
                "Changes saved."
            };
            assert_eq!(app.toast.unwrap().text, expected);
        }
    }
}

#[test]
fn consecutive_overlapping_edits_each_show_the_deferred_change() {
    let mut app = ready();
    let mut record = app.selected();
    record["project"] = json!(PROJECT);
    record["type"] = json!("task");
    app.rows[0] = record.clone();
    app.open().unwrap();
    respond(&mut app, json!({"record":record,"page":{"items":[]}}));
    let actor = json!({"kind":"agent","agent":"reviewer"});
    for round in 0..2 {
        press(&mut app, KeyCode::Char('e'));
        respond_to_edit(&mut app, record.clone());
        assert!(app.deferred.is_none());
        let draft = format!("Owner draft {round}");
        control(&mut app, 'u');
        paste(&mut app, record["title"].as_str().unwrap());
        assert!(matches!(&app.mode, Mode::Form(form) if !form.dirty()));
        control(&mut app, 'u');
        paste(&mut app, &draft);
        let revision = record["revision"].as_u64().unwrap();
        let mut latest = record.clone();
        latest["revision"] = json!(revision + 1);
        latest["title"] = json!(format!("Agent edit {round}"));
        app.changed(changes::Update::Changed {
            project: PROJECT.into(),
            generation: Some(revision + 1),
        });
        app.refresh_if_changed();
        empty_project_overview(&mut app);
        respond(&mut app, json!({"items":[latest]}));
        app.refresh_if_changed();
        respond(&mut app, latest.clone());
        let (history, scope) = take_tool(&mut app, "task_history");
        assert_eq!(scope["task"], "T1");
        app.accept(
            history,
            Ok(Reply::Data(json!({"events":[{"author":actor}]}))),
        );
        let screen = render(&mut app, 120, 40).0;
        assert!(
            screen.contains("reviewer changed this task. Your draft is kept."),
            "round {round}, initial {:?}, draft {draft:?}:\n{screen}",
            record["title"]
        );
        control(&mut app, 's');
        let (write, _) = take_tool(&mut app, "task_update");
        let refusal: service::ServiceError = serde_json::from_value(json!({
            "code":"conflict","message":"The revision changed.","fix":"Reload.",
            "detail":{"current_revision":revision + 1,"changed_fields":["title"]}
        }))
        .unwrap();
        app.accept(write, Err(refusal.into()));
        let (read, query) = app.requests.pop().expect("edit re-read");
        assert!(matches!(query, Query::EditLatest(_)));
        app.accept(
            read,
            Ok(Reply::EditLatest(EditLatest {
                record: task_detail(latest.clone(), PROJECT),
                author: actor.clone(),
            })),
        );
        let screen = render(&mut app, 120, 40).0;
        assert!(screen.lines().any(|line| line.contains("Title")
            && line.contains(&draft)
            && line.contains(latest["title"].as_str().unwrap())));
        if round == 0 {
            control(&mut app, 'o');
            let (overwrite, args) = take_tool(&mut app, "task_update");
            assert_eq!(args["title"], draft);
            record["title"] = json!(draft);
            record["revision"] = json!(revision + 2);
            app.accept(overwrite, Ok(Reply::Data(record.clone())));
            respond(&mut app, json!({"record":record,"page":{"items":[]}}));
        } else {
            control(&mut app, 'r');
            assert!(matches!(&app.mode, Mode::Form(form) if !form.dirty()
                && form.fields[0].input.value == latest["title"]));
        }
    }
}

#[test]
fn untouched_edit_closes_without_a_write() {
    let mut app = ready();
    edit_form(&mut app);
    control(&mut app, 's');
    assert!(
        app.requests.is_empty(),
        "unchanged edit submitted task_update"
    );
    assert!(matches!(&app.mode, Mode::Browse));
    assert!(app.toast.is_none());
}

#[test]
fn task_write_preflight_uses_one_query_for_edit_status_and_note() {
    for write in [
        form::TaskWrite::Edit,
        form::TaskWrite::Status,
        form::TaskWrite::Note,
    ] {
        let mut app = ready();
        app.open().unwrap();
        let owner = app.selected();
        respond(&mut app, json!({"record":owner,"page":{"items":[]}}));
        app.write_on_task(write).unwrap();
        assert!(matches!(
            app.requests.as_slice(),
            [(_, Query::TaskWriteDetails { .. })]
        ));
        let (_, query) = app.requests.pop().unwrap();
        assert!(
            matches!(query, Query::TaskWriteDetails { write: TaskWriteRequest::Form(actual), scope, .. }
            if actual == write && scope["task"] == "T1" && scope["project"] == PROJECT)
        );
    }
}

pub(super) fn task_picker(moving: bool) -> App {
    let (mut app, record) = selected_inspector(Some(json!({"items":[]})));
    if moving {
        press(&mut app, KeyCode::Char('m'));
        respond_to_task_write(
            &mut app,
            form::TaskWrite::Move,
            TaskWriteDetails {
                record,
                ..Default::default()
            },
        );
        press(&mut app, KeyCode::Tab);
        paste(&mut app, "North");
        app.request_choices(app.picker_deadline().unwrap());
    } else {
        app.open_link_choices().unwrap();
        let (id, _) = app.requests.pop().unwrap();
        app.accept(
            id,
            Ok(write_reply(TaskWriteDetails {
                record,
                links: vec![choice(false, "A")],
                next_cursor: json!("next"),
                ..Default::default()
            })),
        );
    }
    app
}

fn choice(moving: bool, id: &str) -> Value {
    if moving {
        json!({"project":PROJECT,"id":id,"title":"North"})
    } else {
        listed_link("T1", id, "block", "")
    }
}

#[test]
fn move_requires_a_complete_list_before_inferring_a_unique_parent() {
    for next in [json!("more"), Value::Null] {
        let mut app = task_picker(true);
        respond(
            &mut app,
            json!({"items":[choice(true,"A")],"next_cursor":next}),
        );
        let Mode::Form(form) = &mut app.mode else {
            panic!()
        };
        if next.is_null() {
            assert_eq!(form.arguments().unwrap()["parent"], "A");
        } else {
            assert!(form.arguments().is_err());
            form.select_parent("A");
            assert_eq!(form.arguments().unwrap()["parent"], "A");
        }
    }
}

#[test]
fn move_whitespace_is_root_only() {
    let mut app = task_picker(true);
    control(&mut app, 'u');
    paste(&mut app, "  ");
    let Mode::Form(form) = &mut app.mode else {
        panic!()
    };
    let args = form.arguments().unwrap();
    assert_eq!(args["root"], true);
    assert!(args.get("parent").is_none(), "{args:?}");
}

#[test]
fn suspended_picker_resumes_after_return_from_search() {
    let mut app = task_picker(true);
    let (id, _) = app.requests.pop().unwrap();
    press(&mut app, KeyCode::BackTab);
    find(&mut app, "South");
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"task_id":"S","title":"South"}]}),
    );
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"record":{"id":"S","title":"South"},"page":{"items":[]}}),
    );
    app.accept(id, Err(anyhow::anyhow!("delayed lookup")));
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Form);
    app.request_choices(app.picker_deadline().expect("resume suspended picker"));
    assert_eq!(
        app.requests
            .iter()
            .filter(|(_, query)| matches!(
                query,
                Query::Continue {
                    name: "task_list",
                    ..
                }
            ))
            .count(),
        1
    );
    assert!(
        matches!(app.requests.first(),Some((_,Query::Operation{name,..})) if name=="task_list")
    );
    respond(&mut app, json!({"items":[choice(true,"A")]}));
    let Mode::Form(form) = &mut app.mode else {
        panic!()
    };
    assert_eq!(form.arguments().unwrap()["parent"], "A");
}

#[test]
fn discarded_reload_cannot_rebase_a_new_log_on_the_same_task() {
    let mut app = ready();
    edit_form(&mut app);
    paste(&mut app, "changed");
    app.deferred = Some("Changed".into());
    control(&mut app, 'r');
    let (id, _) = take_tool(&mut app, "task_show");
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Char('L'));
    paste(&mut app, "fresh log");
    app.accept(
        id,
        Ok(Reply::Data(task_detail(
            json!({"id":"T1","revision":17}),
            PROJECT,
        ))),
    );
    let Mode::Form(form) = &app.mode else {
        panic!()
    };
    assert_eq!(form.kind, form::FormKind::AppendLog);
    assert_eq!(form.fields[0].input.value, "fresh log");
    assert_eq!(form.reload_scope()["if_revision"], 4);
}

#[test]
fn task_filters_apply_while_offline() {
    let mut app = ready();
    app.changed(changes::Update::Offline("closed".into()));
    press(&mut app, KeyCode::Char('f'));
    assert_eq!(app.top_layer(), Layer::Form);
    control(&mut app, 's');
    assert_eq!(app.top_layer(), Layer::Browse);
}

#[test]
fn closed_tasks_keep_actions_when_unarchived() {
    for child in [false, true] {
        let mut app = ready();
        app.rows[0]["status"] = "closed".into();
        app.rows[0]["historical"] = true.into();
        if child {
            app.rows[0]["ancestor_historical"] = true.into();
            app.rows[0]["parent"] = "P".into();
        }
        let record = app.selected();
        press(&mut app, KeyCode::Char('e'));
        respond_to_task_write(
            &mut app,
            form::TaskWrite::Edit,
            TaskWriteDetails {
                record,
                ..Default::default()
            },
        );
        assert_eq!(app.top_layer(), Layer::Form);
    }
}

#[test]
fn move_selection_fills_both_choices_and_continuation() {
    for theme in THEMES {
        let mut app = task_picker(true);
        respond(
            &mut app,
            json!({"items":[choice(true,"A")],"next_cursor":"next"}),
        );
        for selected in [true, false, true] {
            let (buffer, hits) =
                render_buffer_with_theme(&mut app, 120, 40, jiff::Timestamp::UNIX_EPOCH, theme);
            let (parent, _) = hits
                .iter()
                .find(|(_, hit)| matches!(hit,Hit::MoveParent(id) if id=="A"))
                .unwrap();
            let (more, _) = hits
                .iter()
                .find(|(_, hit)| matches!(hit, Hit::MoreParents))
                .unwrap();
            for (cell, current) in [(parent, selected), (more, !selected)] {
                let edge = &buffer[(cell.x, cell.y)];
                assert_eq!(edge.symbol() == theme::SELECTION_BAR, current);
                let style = theme
                    .palette()
                    .style(theme::Role::Selection)
                    .patch(theme.palette().style(theme::Role::SelectionText));
                for x in [cell.x + 1, cell.x + 2, cell.right() - 1] {
                    let c = &buffer[(x, cell.y)];
                    if current {
                        assert_eq!(Some(c.bg), style.bg, "{theme:?} {x}");
                        assert!(c.modifier.contains(style.add_modifier), "{theme:?} {x}");
                        if let Some(fg) = style.fg {
                            assert_eq!(c.fg, fg);
                        }
                    } else if theme != theme::Theme::Terminal {
                        assert_ne!(Some(c.bg), style.bg);
                    }
                }
            }
            press(&mut app, if selected { KeyCode::Down } else { KeyCode::Up });
        }
    }
}

#[test]
fn move_parent_retries_the_first_read() {
    let mut app = task_picker(true);
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(anyhow::anyhow!("read failed")));
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("read failed") && screen.contains("Load more"),
        "{screen}"
    );
    press(&mut app, KeyCode::Enter);
    assert!(
        matches!(app.requests.last(),Some((_,Query::Continue{args,pages:0,..})) if args["words"]=="North" && !args.contains_key("cursor"))
    );
    let (buffer, hits) = render_buffer(&mut app, 120, 40, jiff::Timestamp::UNIX_EPOCH);
    let (row, _) = hits
        .iter()
        .find(|(_, hit)| matches!(hit, Hit::MoreParents))
        .unwrap();
    assert_eq!(buffer[(row.x, row.y)].symbol(), theme::SELECTION_BAR);
    respond(&mut app, json!({"items":[choice(true,"A")]}));
    press(&mut app, KeyCode::Enter);
    assert!(matches!(&app.mode,Mode::Form(f) if f.fields[1].input.value=="A"));
}

fn replay_choices(moving: bool, key: KeyCode) -> App {
    let mut app = task_picker(moving);
    if moving {
        respond(
            &mut app,
            json!({"items":[choice(true,"A")],"next_cursor":"next"}),
        );
    }
    if key == KeyCode::Enter {
        press(&mut app, KeyCode::Down);
    }
    press(&mut app, key);
    let mut old = choice(moving, "A");
    old["title"] = "North updated".into();
    respond(
        &mut app,
        json!({"items":[choice(moving,"X"),old,choice(moving,"B")],"restarted":true,"pages":2}),
    );
    app
}

#[test]
fn stale_move_parent_selects_first_added() {
    let mut app = replay_choices(true, KeyCode::Enter);
    press(&mut app, KeyCode::Enter);
    assert!(matches!(&app.mode,Mode::Form(f) if f.fields[1].input.value=="X"));
}

#[test]
fn stale_remove_link_selects_by_identity() {
    for (key, expected) in [(KeyCode::Enter, "X"), (KeyCode::Char(']'), "A")] {
        let app = replay_choices(false, key);
        let menu = app.link_choices().unwrap();
        assert_eq!(menu.links[menu.selected]["edge"]["target"], expected);
    }
}

fn malformed_choices(moving: bool) {
    let mut app = task_picker(moving);
    if moving {
        respond(
            &mut app,
            json!({"items":[choice(true,"A")],"next_cursor":"next"}),
        );
    }
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"items":[choice(moving,"X"),{}],"next_cursor":"wrong","restarted":true,"pages":2}),
    );
    assert_eq!(app.list_page().unwrap().loaded, 1);
    if moving {
        assert!(matches!(&app.mode,Mode::Form(f) if f.parent_matches().next().unwrap()["id"]=="A"));
    } else {
        assert_eq!(app.link_choices().unwrap().links[0]["edge"]["target"], "A");
    }
    press(&mut app, KeyCode::Enter);
    assert!(
        matches!(app.requests.last(),Some((_,Query::Continue{args,pages:1,..})) if args["cursor"]=="next")
    );
}

#[test]
fn invalid_parent_page_keeps_choices_and_cursor() {
    malformed_choices(true);
}

#[test]
fn invalid_link_page_keeps_choices_and_cursor() {
    malformed_choices(false);
}

#[test]
fn move_and_remove_link_pick_one_page() {
    for moving in [true, false] {
        let (mut app, record) = selected_inspector(Some(json!({"items":[]})));
        if moving {
            press(&mut app, KeyCode::Char('m'));
        } else {
            app.open_link_choices().unwrap();
        }
        let (id, _) = app.requests.pop().unwrap();
        let row = |n| {
            if moving {
                json!({"project":PROJECT,"id":format!("T{n}"),"title":"North Straße"})
            } else {
                listed_link("T1", format!("T{n}"), "block", "")
            }
        };
        app.accept(
            id,
            Ok(write_reply(TaskWriteDetails {
                record,
                links: if moving { vec![] } else { vec![row(2)] },
                next_cursor: json!("next"),
                ..Default::default()
            })),
        );
        if moving {
            press(&mut app, KeyCode::Tab);
            paste(&mut app, "strasse North");
            let due = app.picker_deadline().unwrap();
            app.request_choices(due);
            assert!(
                matches!(app.requests.last(), Some((_, Query::Continue { name: "task_list", args, .. }))
                    if *args == operations::into_arguments(json!({"project":PROJECT,"words":"strasse North",
                        "view":"current","exclude_decisions":true,"limit":50})))
            );
            respond(
                &mut app,
                json!({"items":[row(2),row(4),row(5),row(6)],"next_cursor":"next"}),
            );
            assert_eq!(
                bindings::resolve(&app, KeyEvent::new(KeyCode::Char(']'), KeyModifiers::NONE)),
                Some(bindings::Action::Input)
            );
            for _ in 0..3 {
                press(&mut app, KeyCode::Down);
            }
            let frame = render(&mut app, 120, 40).0;
            assert!(
                frame.contains("T6 North") && frame.contains("Load more"),
                "{frame}"
            );
        }
        press(&mut app, KeyCode::PageDown);
        assert!(app.requests.is_empty());
        let screen = render(&mut app, 120, 40).0;
        assert!(screen.contains("Load more"), "{screen}");
        assert_eq!(
            footer_row(&screen).contains("] load more"),
            !moving,
            "{screen}"
        );
        press(&mut app, KeyCode::Enter);
        assert!(
            matches!(app.requests.last(),Some((_,Query::Continue{args,..})) if args["cursor"]=="next")
        );
        let (id, _) = app.requests.pop().unwrap();
        app.accept(id, Err(anyhow::anyhow!("read failed")));
        let screen = render(&mut app, 120, 40).0;
        assert!(
            screen.contains("read failed") && screen.contains("Load more"),
            "{screen}"
        );
        press(&mut app, KeyCode::Enter);
        respond(&mut app, json!({"items":[row(3)]}));
        assert!(!render(&mut app, 120, 40).0.contains("Load more"));
        if moving {
            press(&mut app, KeyCode::Enter);
            assert!(matches!(&app.mode,Mode::Form(f) if f.fields[1].input.value=="T3"));
        } else {
            assert_eq!(app.link_choices().unwrap().selected, 1);
        }
    }
}

#[test]
fn remove_link_list_uses_the_actions_footer() {
    let (mut app, owner) = selected_inspector(Some(json!({"items":[]})));
    app.open_link_choices().unwrap();
    respond_to_link_choices(
        &mut app,
        owner,
        vec![
            listed_link("T1", "T2", "block", ""),
            listed_link("T3", "T1", "duplicate", ""),
        ],
    );
    assert_eq!(app.top_layer(), Layer::Actions);
    use ratatui::style::Modifier;
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let (screen, _) = render(&mut app, width, height);
        assert!(screen.contains("Blocks T2"));
        assert_eq!(
            footer_row(&screen)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" "),
            "→/Enter choose · ↑↓ move · ←/Esc close · ? keys 1/2"
        );
        let (buffer, hits) = render_buffer(&mut app, width, height, jiff::Timestamp::UNIX_EPOCH);
        assert!(
            hits.iter().all(|(cell, _)| !cell.is_empty()
                && cell.right() <= width
                && cell.bottom() <= height)
        );
        let mut selected = buffer
            .content()
            .chunks_exact(usize::from(width))
            .skip(3)
            .filter(|row| {
                row.iter()
                    .any(|cell| cell.modifier.contains(Modifier::REVERSED))
            });
        assert!(selected.next().is_some() && selected.next().is_none());
        assert_eq!(
            buffer
                .content()
                .iter()
                .filter(|cell| cell.symbol() == theme::SELECTION_BAR)
                .count(),
            1
        );
    }
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.link_confirmation().link["edge"]["source"], "T3");
}

#[test]
fn unlink_refusal_stays_in_the_confirmation() {
    let (mut app, _) = selected_inspector(Some(json!({"items":[]})));
    app.confirm_remove_link(listed_link("T2", "T1", "block", ""));
    press(&mut app, KeyCode::Enter);
    let (read, scope) = take_tool(&mut app, "task_show");
    assert_eq!(scope, json!({"project":PROJECT,"task":"T2"}));
    app.accept(
        read,
        Ok(Reply::Data(task_detail(
            json!({"id":"T2","revision":9}),
            PROJECT,
        ))),
    );
    let (write, args) = take_tool(&mut app, "task_unlink");
    assert_eq!(args["task"], "T2");
    assert_eq!(args["if_revision"], 9);
    assert_eq!(args["targets"], json!(["T1"]));
    app.accept(
        write,
        Err(service_failure("conflict", "The link source changed.")),
    );
    assert!(app.inspector.as_ref().unwrap().error.is_empty());
    assert_eq!(app.top_layer(), Layer::RemoveLink);
    let (screen, _) = render(&mut app, 80, 24);
    assert!(screen.contains("Ori did not remove the link."), "{screen}");
    assert!(screen.contains("The link source changed."), "{screen}");
    assert!(screen.contains("Check the request."), "{screen}");
    assert!(!footer_row(&screen).contains("r retry"), "{screen}");
    press(&mut app, KeyCode::Char('i'));
    assert!(
        render(&mut app, 80, 24)
            .0
            .lines()
            .any(|row| row.trim().trim_matches('│').trim() == "conflict")
    );
    press(&mut app, KeyCode::Enter);
    let (retry, retried_args) = take_tool(&mut app, "task_unlink");
    assert_eq!(retried_args, args);
    app.accept(retry, Ok(Reply::Data(json!({"items":[]}))));
    assert_eq!(app.top_layer(), Layer::Task);
    assert_eq!(
        app.toast.unwrap().text,
        "Removed the link blocked by T2 from T1."
    );
}

#[test]
fn unlink_refusal_closes_when_the_link_disappears_after_refresh() {
    for from_picker in [false, true] {
        let mut app = ready();
        let owner = app.selected();
        let removed = listed_link("T1", "T2", "block", "");
        let remaining = listed_link("T1", "T3", "block", "");
        app.open().unwrap();
        let read =
            |links| json!({"record":owner,"page":{"items":[]},"work":{"links":{"items":links}}});
        respond(&mut app, read(vec![removed.clone(), remaining.clone()]));
        if from_picker {
            app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Decisions))
                .unwrap();
            respond(&mut app, json!({"record":owner,"page":{"items":[]}}));
            app.open_link_choices().unwrap();
            respond_to_link_choices(
                &mut app,
                owner.clone(),
                vec![removed.clone(), remaining.clone()],
            );
            press(&mut app, KeyCode::Enter);
        } else {
            press(&mut app, KeyCode::Home);
            press(&mut app, KeyCode::Char('u'));
        }
        assert_eq!(app.link_confirmation().link, removed);
        press(&mut app, KeyCode::Enter);
        let (write, _) = take_tool(&mut app, "task_unlink");
        app.accept(
            write,
            Err(service_failure("conflict", "The link source changed.")),
        );
        assert_eq!(app.top_layer(), Layer::RemoveLink);

        let refresh = |app: &mut App, generation, links| {
            app.changed(changes::Update::Changed {
                project: PROJECT.into(),
                generation: Some(generation),
            });
            app.refresh_if_changed();
            empty_project_overview(app);
            let (list, _) = take_tool(app, "task_list");
            app.accept(
                list,
                Ok(tasks_reply(
                    json!({"unavailable":[],"items":[owner],"next_cursor":null}),
                )),
            );
            app.refresh_if_changed();
            assert!(matches!(
                app.requests.as_slice(),
                [(_, Query::Task { loaded, .. })] if loaded.all_links == from_picker
            ));
            respond(app, read(links));
        };
        refresh(&mut app, 1, vec![removed, remaining.clone()]);
        assert!(
            render(&mut app, 120, 40)
                .0
                .contains("The link source changed.")
        );
        refresh(&mut app, 2, vec![remaining.clone()]);
        if !from_picker {
            assert!(matches!(
                app.inspector.as_ref().unwrap().selected_action(),
                Some(app::InspectorAction::Link(edge)) if edge == remaining
            ));
        }
        assert_eq!(app.top_layer(), Layer::Task);
        let screen = render(&mut app, 120, 40).0;
        assert!(!screen.contains("Remove this link?"));
        assert!(!screen.contains("The link source changed."));
    }
}

#[test]
fn untouched_move_prefills_the_parent_and_does_not_write() {
    let mut app = ready();
    let record = json!({
        "project":PROJECT,"id":"T1","parent":"T0","title":"Inspect source","revision":4,"branch_counts":{"tasks":1}
    });
    app.rows[0] = record.clone();
    app.open().unwrap();
    respond(&mut app, json!({"record":record,"page":{"items":[]}}));
    let details = || TaskWriteDetails {
        record: record.clone(),
        branch: vec![record.clone()],
        ..TaskWriteDetails::default()
    };
    press(&mut app, KeyCode::Char('m'));
    respond_to_task_write(&mut app, form::TaskWrite::Move, details());
    let Mode::Form(form) = &app.mode else {
        panic!("move form");
    };
    let parent = form.fields[1].input.value.clone();
    control(&mut app, 's');
    assert_eq!(
        (parent.as_str(), app.requests.is_empty(), app.top_layer()),
        ("T0", true, Layer::Task),
    );

    press(&mut app, KeyCode::Char('m'));
    respond_to_task_write(&mut app, form::TaskWrite::Move, details());
    press(&mut app, KeyCode::Right);
    assert!(matches!(&app.mode, Mode::Form(form) if form.fields[1].input.value.is_empty()));
    press(&mut app, KeyCode::Left);
    assert!(matches!(&app.mode, Mode::Form(form) if form.fields[1].input.value == "T0"));
    press(&mut app, KeyCode::Tab);
    control(&mut app, 'u');
    control(&mut app, 's');
    let (_, args) = take_tool(&mut app, "task_move");
    assert_eq!(args["root"], true);
    assert!(args.get("parent").is_none() && args.get("to_project").is_none());
}

#[test]
fn refused_status_cycles_both_directions_without_losing_reason() {
    let mut app = refused_status();
    for (key, cycle) in [(KeyCode::Tab, [0, 1, 2]), (KeyCode::BackTab, [1, 0, 2])] {
        for index in cycle {
            press(&mut app, key);
            let Mode::Form(form) = &app.mode else {
                panic!()
            };
            assert!(form.focus == form::Focus::Field(index));
            assert_eq!(form.fields[2].input.value, "Lens checks are complete.");
            assert!(form.error.contains("requires an answer"));
        }
    }
}

#[test]
fn short_status_panels_show_discard_before_losing_draft() {
    for (width, height) in [(80, 12), (40, 12), (28, 9)] {
        let mut app = refused_status();
        press(&mut app, KeyCode::Esc);
        let screen = render(&mut app, width, height).0;
        assert!(
            screen.contains("Discard changes?") && !screen.contains('▏'),
            "{screen}"
        );
        press(&mut app, KeyCode::Esc);
        assert!(
            matches!(&app.mode,Mode::Form(form) if form.fields[2].input.value=="Lens checks are complete.")
        );
        press(&mut app, KeyCode::Esc);
        press(&mut app, KeyCode::Enter);
        assert_eq!(app.top_layer(), Layer::Task);
        assert!(app.requests.is_empty());
    }
}

#[test]
fn edit_field_window_keeps_multiline_caret_above_continuation() {
    let mut app = ready();
    let mut record = app.selected();
    record["desc"] = json!("First line\nSecond line");
    press(&mut app, KeyCode::Char('e'));
    respond_to_edit(&mut app, record);
    for _ in 0..5 {
        press(&mut app, KeyCode::Tab);
    }
    paste(&mut app, "one\ntwo");
    for height in 18..=40 {
        let (screen, hits) = render(&mut app, 80, height);
        let field = hits
            .iter()
            .find(|(_, hit)| matches!(hit, Hit::Field(5)))
            .unwrap()
            .0;
        assert!(
            screen
                .lines()
                .enumerate()
                .any(|(y, line)| y > field.y.into()
                    && y < field.bottom().into()
                    && line.contains("two▏")),
            "{height} {screen}"
        );
    }
}

#[test]
fn refused_status_discard_prompt_precedes_panel() {
    let mut app = refused_status();
    press(&mut app, KeyCode::Esc);
    let screen = render(&mut app, 120, 40).0;
    let mut lines = screen
        .lines()
        .skip_while(|l| !l.contains("Discard changes?"));
    assert!(lines.next().is_some());
    assert!(
        lines.any(|line| line
            .trim()
            .trim_start_matches('│')
            .trim_start()
            .starts_with("Status")),
        "{screen}"
    );
    assert!(!screen.contains('▏'));
}

#[test]
fn status_modal_retains_reason_and_refusal_at_all_design_sizes() {
    use ratatui::style::Modifier;
    let mut app = refused_status();
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let (screen, _) = render(&mut app, width, height);
        assert!(
            screen.contains("Closed as")
                && screen.contains("Lens checks are complete.")
                && screen.contains("Ori did not close T1.")
                && screen.contains("Change status of T1"),
            "{screen}"
        );
        let rows: Vec<_> = screen
            .lines()
            .map(|line| line.trim().trim_matches('│').trim())
            .collect();
        assert!(
            rows.windows(3)
                .any(|lines| lines[0].contains("Ori did not close T1.")
                    && lines[1]
                        .contains("an open decision in the active subtree requires an answer")
                    && lines[2].contains("Fix: Answer or close the open decision first.")),
            "{screen}"
        );
        assert_eq!(footer_row(&screen).trim(), "Enter retry · Esc cancel");
        let (buffer, hits) = render_buffer(&mut app, width, height, jiff::Timestamp::UNIX_EPOCH);
        assert!(
            hits.iter()
                .all(|(cell, _)| cell.right() <= width && cell.bottom() <= height)
        );
        assert!(
            buffer
                .content()
                .iter()
                .skip(usize::from(buffer.area.width) * 3)
                .all(|cell| !cell.modifier.contains(Modifier::REVERSED))
        );
        assert_eq!(
            buffer
                .content()
                .iter()
                .filter(|cell| cell.symbol() == theme::SELECTION_BAR)
                .count(),
            1
        );
    }
}

#[test]
fn status_panel_matches_approved_rows_before_and_after_refusal() {
    let mut app = written_card(Some("Lamp"));
    let record = json!({"id":"BCN-T-3","project":PROJECT,"parent":null,"type":"task",
        "title":"Release the harbour beacon","status":"in-progress","revision":4});
    app.loc.owner["parent"] = record["id"].clone();
    press(&mut app, KeyCode::Char('o'));
    respond(
        &mut app,
        json!({"record":record,"page":{"items":[]},"work":{}}),
    );
    press(&mut app, KeyCode::Char('s'));
    respond_to_task_write(
        &mut app,
        form::TaskWrite::Status,
        TaskWriteDetails {
            record,
            ..TaskWriteDetails::default()
        },
    );
    for _ in 0..3 {
        press(&mut app, KeyCode::Right);
    }
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Firmware released to all berths.");
    press(&mut app, KeyCode::BackTab);
    press(&mut app, KeyCode::BackTab);

    let expected_fields = [
        "",
        " ▌Status     ‹ ✓ Closed ›    was ◐ In progress",
        "  Closed as  ‹ Completed ›",
        "  Reason     Firmware released to all berths.",
        "",
    ];
    for refused in [false, true] {
        let mut expected = expected_fields.to_vec();
        if refused {
            press(&mut app, KeyCode::Enter);
            let (write, _) = take_tool(&mut app, "task_update");
            let refusal: service::ServiceError = serde_json::from_value(json!({
                "code":"conflict",
                "message":"9 open decisions are under this task. Answer or close them first.",
                "fix":""
            }))
            .unwrap();
            app.accept(write, Err(refusal.into()));
            let screen = render(&mut app, 120, 40).0;
            let footer = footer_row(&screen).trim();
            assert!(footer.starts_with("Enter retry"), "{footer}");
            assert!(!footer.contains("· r retry"), "{footer}");
            expected.extend([
                "  Ori did not close BCN-T-3.",
                "  9 open decisions are under this task. Answer or close them first.",
            ]);
        } else {
            expected.push("");
        }
        for (width, height) in [(80, 24), (120, 40), (160, 40)] {
            for theme in [
                theme::Theme::Dark,
                theme::Theme::Light,
                theme::Theme::Terminal,
            ] {
                let (buffer, _) = render_buffer_with_theme(
                    &mut app,
                    width,
                    height,
                    jiff::Timestamp::UNIX_EPOCH,
                    theme,
                );
                let rows = buffer
                    .content()
                    .chunks_exact(usize::from(width))
                    .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                    .collect::<Vec<_>>();
                let first = rows
                    .iter()
                    .position(|row| row.contains("▌Status"))
                    .expect("status input");
                assert!(rows[first - 1].contains("Change status of BCN-T-3"));
                for (offset, label) in expected.iter().skip(1).enumerate() {
                    let row = &rows[first + offset];
                    assert_eq!(
                        row.trim().trim_matches('│').trim(),
                        label.trim(),
                        "{rows:?}"
                    );
                }
                for (offset, label) in expected
                    .iter()
                    .filter(|label| !label.is_empty())
                    .enumerate()
                {
                    assert!(
                        rows.iter().skip(first + offset).any(|row| row
                            .trim()
                            .trim_matches('│')
                            .trim()
                            == label.trim()),
                        "{rows:?}"
                    );
                }
                if refused {
                    assert!(
                        render(&mut app, width, height)
                            .0
                            .lines()
                            .last()
                            .unwrap()
                            .contains("i info")
                    );
                }
                for y in [first, first + 1] {
                    assert_eq!(rows[y].matches('‹').count(), 1);
                    assert_eq!(rows[y].matches('›').count(), 1);
                    for x in 0..width {
                        let cell = &buffer[(x, y as u16)];
                        if matches!(cell.symbol(), "‹" | "›") {
                            let style = theme.palette().style(theme::Role::Accent);
                            assert_eq!(Some(cell.fg), style.fg);
                            assert!(!cell.modifier.contains(ratatui::style::Modifier::UNDERLINED));
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn restore_subtitle_owner() {
    assert_eq!(
        restore_subtitle(json!({"kind":"owner"})),
        "Archived as Completed by You. It returns as In progress."
    );
}

#[test]
fn restore_subtitle_agent() {
    assert_eq!(
        restore_subtitle(json!({"kind":"agent","agent":"reviewer"})),
        "Archived as Completed by reviewer. It returns as In progress."
    );
}

#[test]
fn task_write_forms_fit_the_design_sizes_with_design_focus_styles() {
    use form::TaskWrite;
    use ratatui::style::Modifier;
    let record = json!({"id":"T1","project":PROJECT,"parent":null,"type":"defect",
        "title":"Inspect the reflector","status":"planned","revision":4});
    let mut failures = Vec::new();
    for (write, heading) in [
        (TaskWrite::Add, "New task in Alpha"),
        (TaskWrite::Edit, "Type"),
        (TaskWrite::Move, "Parent"),
        (TaskWrite::Archive, "Archive is not available yet"),
        (TaskWrite::Restore, "It returns as In progress."),
        (TaskWrite::Link, "IDs, comma-separated"),
        (TaskWrite::Note, "Add note to T1"),
    ] {
        let mut app = ready();
        let mut owner = record.clone();
        owner["archived"] = (write == TaskWrite::Restore).into();
        app.rows[0] = owner.clone();
        app.open().unwrap();
        respond(
            &mut app,
            json!({"record":owner,"page":{"items":[]},"work":{}}),
        );
        app.write_on_task(write).unwrap();
        if write != TaskWrite::Add {
            respond_to_task_write(
                &mut app,
                write,
                TaskWriteDetails {
                    next_cursor: Value::Null,
                    record: {
                        owner["branch_counts"]["tasks"] = json!(2);
                        if write == TaskWrite::Restore {
                            owner["archive"] = json!({"disposition":"cancelled","previous_status":"in-progress","author":{"kind":"owner"}});
                        }
                        owner
                    },
                    branch: if matches!(write, TaskWrite::Move | TaskWrite::Archive) {
                        vec![
                            json!({"id":"T1","flow_state":"running"}),
                            json!({"id":"T2","title":"Inspect the lens"}),
                        ]
                    } else {
                        Vec::new()
                    },
                    passes: vec![json!({"key":"lens-check","task_id":"T2"})],
                    unlisted_passes: 0,
                    links: Vec::new(),
                },
            );
            if matches!(write, TaskWrite::Link | TaskWrite::Move) {
                let Mode::Form(form) = &mut app.mode else {
                    panic!()
                };
                form.task
                    .as_mut()
                    .unwrap()
                    .candidates
                    .push(json!({"project":PROJECT,"id":"T3","title":"Inspect the fixture"}));
            }
        }
        for (width, height) in [(80, 24), (120, 40), (160, 40)] {
            let (screen, _) = render(&mut app, width, height);
            assert!(screen.contains(heading), "{screen}");
            if write == TaskWrite::Archive {
                for code in [
                    KeyCode::Tab,
                    KeyCode::BackTab,
                    KeyCode::Right,
                    KeyCode::Down,
                ] {
                    assert!(
                        bindings::resolve(&app, KeyEvent::from(code)).is_none(),
                        "blocked archive still accepts {code:?}"
                    );
                }
                let rows: Vec<_> = screen
                    .lines()
                    .map(|row| row.trim_matches(['│', ' ']))
                    .collect();
                if ![
                    "Archive is not available yet:",
                    "A pass is still in progress. Finish lens-check on T2 first.",
                    "Open flows in this branch: T1.",
                    "Agents close flows over MCP or the CLI.",
                ]
                .iter()
                .all(|label| rows.iter().any(|row| row.contains(label)))
                {
                    failures.push(format!(
                        "Archive blocker lines at {width}x{height}:\n{screen}"
                    ));
                }
            }
            if write == TaskWrite::Note
                && !screen
                    .lines()
                    .any(|row| row.contains("  Note ") && row.contains("required"))
            {
                failures.push(format!("Note required hint at {width}x{height}:\n{screen}"));
            }
            if screen.contains('▌') == (write == TaskWrite::Archive) {
                failures.push(format!(
                    "{heading} selection bar at {width}x{height}:\n{screen}"
                ));
            }
            let (buffer, hits) =
                render_buffer(&mut app, width, height, jiff::Timestamp::UNIX_EPOCH);
            assert!(hits.iter().all(|(cell, _)| !cell.is_empty()
                && cell.right() <= width
                && cell.bottom() <= height));
            let mut selected_rows = 0;
            let mut markers = 0;
            for y in 3..height {
                selected_rows += usize::from(
                    (0..width).any(|x| buffer[(x, y)].modifier.contains(Modifier::REVERSED)),
                );
                markers += (0..width)
                    .filter(|&x| buffer[(x, y)].symbol() == theme::SELECTION_BAR)
                    .count();
            }
            assert_eq!(
                (selected_rows, markers),
                (0, usize::from(write != TaskWrite::Archive)),
                "{heading} at {width}x{height}"
            );
        }
        if write == TaskWrite::Edit {
            for _ in 0..6 {
                press(&mut app, KeyCode::Tab);
            }
            let screen = render(&mut app, 80, 24).0;
            if !screen.lines().any(|row| row.contains("▌▸ More fields")) {
                failures.push(format!("More fields selection bar:\n{screen}"));
            }
            press(&mut app, KeyCode::Enter);
            press(&mut app, KeyCode::Tab);
            for label in [
                "Severity",
                "Evidence",
                "Blocking",
                "PR URL",
                "Position",
                "Working revision",
            ] {
                let screen = render(&mut app, 80, 24).0;
                let mut lines = screen.lines().skip_while(|row| !row.contains(label));
                lines.next().unwrap();
                assert!(lines.next().unwrap().contains('▌'), "{label}\n{screen}");
                assert!(screen.contains(label), "{screen}");
                press(&mut app, KeyCode::Tab);
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn refused_form_keeps_letters_typed_in_the_path() {
    let mut app = refused_register_form();
    control(&mut app, 'u');
    for letter in "registered".chars() {
        event(
            &mut app,
            Event::Key(KeyEvent::new(KeyCode::Char(letter), KeyModifiers::NONE)),
            &vec![],
        )
        .unwrap();
    }

    let Mode::Form(form) = &app.mode else {
        panic!("expected Register")
    };
    assert_eq!(form.fields[0].input.value, "registered");
    assert!(!form.show_code);
}

#[test]
fn refused_form_code_is_available_off_field_through_keys_and_mouse() {
    let mut app = refused_register_form();
    let (focused, _) = render(&mut app, 80, 24);
    assert!(!focused.contains("i info"));
    assert!(focused.contains("  Ori did not register"));
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);

    let (screen, hits) = render(&mut app, 80, 24);
    assert!(screen.contains(" ▌Ori did not register"), "{screen}");
    let footer = footer_row(&screen);
    assert!(
        footer.contains("i info") && footer.contains("? keys"),
        "{screen}"
    );
    let (narrow, _) = render(&mut app, 40, 24);
    assert!(
        narrow
            .lines()
            .next_back()
            .unwrap()
            .contains("Ctrl+S register · Esc cancel · ? keys")
    );
    let code_hint = hits
        .iter()
        .find_map(|(rect, hit)| {
            matches!(hit, Hit::Binding(binding) if binding.chord() == "i").then_some(*rect)
        })
        .expect("error code footer hit");
    paste(&mut app, "ignored");
    assert!(render(&mut app, 80, 24).0.contains("absent-project"));
    assert!(!render(&mut app, 80, 24).0.contains("ignored"));

    event(
        &mut app,
        Event::Key(KeyEvent::new_with_kind_and_state(
            KeyCode::Char('i'),
            KeyModifiers::NONE,
            KeyEventKind::Release,
            KeyEventState::NONE,
        )),
        &hits,
    )
    .unwrap();
    assert!(!render(&mut app, 80, 24).0.contains("invalid_argument"));

    mouse(
        &mut app,
        &hits,
        code_hint,
        MouseEventKind::Down(MouseButton::Left),
    );
    assert!(render(&mut app, 80, 24).0.contains("invalid_argument"));
    press(&mut app, KeyCode::Char('i'));
    assert!(!render(&mut app, 80, 24).0.contains("invalid_argument"));
    press(&mut app, KeyCode::BackTab);
    assert!(!render(&mut app, 80, 24).0.contains("i info"));
}

#[test]
fn long_text_field_keeps_the_caret_and_recent_input_visible() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('R'));
    control(&mut app, 'u');
    paste(&mut app, &format!("{}tail", "京".repeat(40)));
    let (screen, _) = render(&mut app, 40, 12);
    assert!(screen.contains("tail▏"), "{screen}");
    let mut app = ready();
    edit_form(&mut app);
    control(&mut app, 'u');
    paste(&mut app, &format!("{}edit", "🔦".repeat(32)));
    let (screen, _) = render(&mut app, 40, 12);
    assert!(screen.contains("edit▏"), "{screen}");
}

#[test]
fn discard_prompt_keeps_its_footer_during_a_toast() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('R'));
    paste(&mut app, "draft");
    app.toast("Project is readable again.");
    press(&mut app, KeyCode::Esc);
    let (screen, _) = render(&mut app, 80, 24);
    assert!(screen.contains("Discard changes?") && footer_row(&screen).contains("Enter discard"));
    assert!(!screen.contains("Project is readable again."));
}

#[test]
fn remove_link_prompt_keeps_its_footer_during_a_toast() {
    let mut app = ready();
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"record":{"id":"T1","project":PROJECT,"title":"Inspect source"},"page":{"items":[]}}),
    );
    app.confirm_remove_link(listed_link("T1", "T2", "relate", ""));
    let (before, _) = render(&mut app, 80, 24);
    assert!(
        before
            .lines()
            .any(|s| s.trim().trim_matches('│').trim() == "Remove this link?")
    );
    assert_eq!(
        footer_row(&before).trim(),
        "Enter remove link · Esc keep · ? keys"
    );

    app.toast("Project is readable again.");
    let (during, _) = render(&mut app, 80, 24);
    assert_eq!(during.lines().last(), before.lines().last());

    press(&mut app, KeyCode::Esc);
    let (after, _) = render(&mut app, 80, 24);
    assert_eq!(footer_row(&after).trim(), "✓ Project is readable again.");
}

#[test]
fn empty_project_opens_a_typed_top_level_form() {
    let mut app = ready();
    app.project(PROJECT.to_owned());
    respond(&mut app, json!({"items":[]}));
    app.request_page_details();
    let (read, _) = app
        .requests
        .iter()
        .find(|(_, query)| matches!(query, Query::ProjectPage(_)))
        .unwrap();
    app.accept(
        *read,
        Ok(Reply::Data(
            json!({"project":PROJECT,"counts":{"all_tasks":0,"archived_tasks":0,"artifacts":0}}),
        )),
    );
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let screen = render(&mut app, width, height).0;
        assert!(screen.contains("No tasks yet") && screen.contains("ori project import SNAPSHOT"));
        assert!(
            screen
                .lines()
                .last()
                .unwrap()
                .contains("N new task · p projects · ? keys")
        );
    }
    press(&mut app, KeyCode::Char('N'));
    let screen = render(&mut app, 80, 24).0;
    for label in ["New task in Alpha", "Type", "Title", "Description"] {
        assert!(screen.contains(label), "{screen}");
    }
    press(&mut app, KeyCode::Right);
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Check the landing lights");
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Check each berth.");
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Right);
    control(&mut app, 's');
    let (_, args) = take_tool(&mut app, "task_add");
    assert_eq!(args["project"], PROJECT);
    assert_eq!(args["type"], "milestone");
    assert_eq!(args["status"], "in-progress");
    assert_eq!(args["desc"], "Check each berth.");
    assert!(args.get("parent").is_none() && args["request_key"].is_string());
}
#[test]
fn edit_disclosure() {
    let mut app = ready();
    edit_form(&mut app);
    assert!(render(&mut app, 80, 24).0.contains("↓ more fields"));
    for w in [120, 160] {
        let frame = render(&mut app, w, 40).0;
        assert!(
            frame.contains("▸ More fields") && frame.contains("+1"),
            "{frame}"
        );
    }
    let Mode::Form(form) = &mut app.mode else {
        panic!()
    };
    form.toggle_more();
    form.focus = form::Focus::Field(7);
    form.toggle_more();
    assert!(form.disclosure_focus());
    paste(&mut app, "hidden edit");
    let Mode::Form(form) = &app.mode else {
        panic!()
    };
    assert!(!form.dirty());
}
#[test]
fn review_clean_edit() {
    let mut app = ready();
    let mut row = edit_form(&mut app);
    app.changed(changes::Update::Changed {
        project: PROJECT.into(),
        generation: Some(2),
    });
    app.refresh_if_changed();
    empty_project_overview(&mut app);
    row["title"] = json!("New title");
    row["revision"] = json!(5);
    respond(&mut app, json!({"items":[row]}));
    app.refresh_if_changed();
    respond(&mut app, json!({"record":row,"page":{"items":[]}}));
    let Mode::Form(form) = &app.mode else {
        panic!()
    };
    assert_eq!(form.fields[0].input.value, "New title");
    assert!(!form.dirty() && app.deferred.is_none());
}
#[test]
fn review_description_optional() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('N'));
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Title");
    app.submit().unwrap();
    assert!(
        !render(&mut app, 80, 24)
            .0
            .contains("Description is required")
    );
    let (_, args) = take_tool(&mut app, "task_add");
    assert_eq!(args["title"], "Title");
}

#[test]
fn review_move_parent_keyboard() {
    let (mut app, row) = selected_inspector(None);
    press(&mut app, KeyCode::Char('m'));
    respond_to_task_write(
        &mut app,
        form::TaskWrite::Move,
        TaskWriteDetails {
            record: row,
            branch: vec![json!({"id":"T1"}), json!({"id":"T7"})],
            ..Default::default()
        },
    );
    press(&mut app, KeyCode::Tab);
    paste(&mut app, " ");
    app.request_choices(app.picker_deadline().unwrap());
    assert!(
        matches!(app.requests.last(), Some((_, Query::Continue { args, .. }))
        if *args == operations::into_arguments(json!({"project":PROJECT,"view":"current","exclude_decisions":true,"limit":50})))
    );
    respond(
        &mut app,
        json!({"items":[{"id":"T8","project":PROJECT,"title":"North ridge"}]}),
    );
    control(&mut app, 'u');
    paste(&mut app, "North");
    assert!(matches!(&app.mode, Mode::Form(f) if f.parent_matches().next().is_none()));
    app.request_choices(app.picker_deadline().unwrap());
    respond(
        &mut app,
        json!({"items":[
            {"id":"T7","project":PROJECT,"title":"North branch"},
            {"id":"T8","project":"/work/Beta","title":"North ridge"},
            {"id":"Q1","project":PROJECT,"title":"North?","type":"decision"},
            {"id":"T2","project":PROJECT,"title":"North"},
            {"id":"T3","project":PROJECT,"title":"North east"},
            {"id":"T4","project":PROJECT,"title":"North west"},
            {"id":"T5","project":PROJECT,"title":"North gate"},
            {"id":"T6","project":PROJECT,"title":"North pier"}
        ]}),
    );
    press(&mut app, KeyCode::Left);
    assert!(matches!(&app.mode, Mode::Form(f) if f.parent_matches().count() == 5));
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("North east") && screen.contains("↓ 1 more") && screen.contains("▌T2"),
        "{screen}"
    );
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    assert!(matches!(&app.mode,Mode::Form(f) if f.fields[1].input.value=="T3"));
}

#[test]
fn review_link_modal_pins_target() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":row,"work":{"links":{"items":[listed_link("T1", "T2", "relate", "North light"),listed_link("T1", "T3", "block", "")]}}}),
    );
    press(&mut app, KeyCode::Home);
    press(&mut app, KeyCode::Char('u'));
    for (w, h) in [(80, 24), (120, 40), (160, 40)] {
        let screen = render(&mut app, w, h).0;
        let lines = screen.lines().collect::<Vec<_>>();
        let prompt = lines
            .iter()
            .position(|line| line.contains("Remove this link?"))
            .unwrap();
        let left = lines[prompt].find('│').unwrap();
        let right = lines[prompt].rfind('│').unwrap();
        let left = unicode_width::UnicodeWidthStr::width(&lines[prompt][..left]);
        let right = unicode_width::UnicodeWidthStr::width(&lines[prompt][..right]);
        assert!(
            (left + right + 1).div_ceil(2).abs_diff(usize::from(w / 2)) <= 1,
            "{screen}"
        );
        assert!(lines[prompt + 2].contains("T1  Relates to T2"), "{screen}");
        assert_eq!(
            lines.last().unwrap().trim(),
            "Enter remove link · Esc keep · ? keys"
        );
    }
}
#[test]
fn review_edit_typed_during_read_keeps_draft() {
    let mut app = ready();
    let mut row = edit_form(&mut app);
    app.changed(changes::Update::Changed {
        project: PROJECT.into(),
        generation: Some(2),
    });
    app.refresh_if_changed();
    empty_project_overview(&mut app);
    row["title"] = json!("Remote");
    row["revision"] = json!(5);
    respond(&mut app, json!({"items":[row]}));
    app.refresh_if_changed();
    control(&mut app, 'u');
    paste(&mut app, "Draft");
    respond(&mut app, json!({"record":row,"page":{"items":[]}}));
    respond(&mut app, row);
    let (id, _) = take_tool(&mut app, "task_history");
    app.accept(
        id,
        Ok(Reply::Data(
            json!({"events":[{"type":"note","note":{"author":{"kind":"owner"}}}]}),
        )),
    );
    assert_eq!(
        app.deferred.as_deref(),
        Some("You changed this task. Your draft is kept.")
    );
    assert!(matches!(&app.mode,Mode::Form(f) if f.fields[0].input.value=="Draft"));
}

#[test]
fn note_and_description_follow_the_cursor() {
    let mut description = ready();
    press(&mut description, KeyCode::Char('N'));
    press(&mut description, KeyCode::Tab);
    press(&mut description, KeyCode::Tab);
    let mut note = ready();
    let record = note.selected();
    note.open().unwrap();
    respond(&mut note, json!({"record":record,"page":{"items":[]}}));
    note.write_on_task(form::TaskWrite::Note).unwrap();
    respond_to_task_write(
        &mut note,
        form::TaskWrite::Note,
        TaskWriteDetails {
            record,
            ..Default::default()
        },
    );
    for mut app in [description, note] {
        paste(&mut app, "first\nsecond\nthird\nlast");
        let screen = render(&mut app, 80, 24).0;
        assert!(
            screen.contains("last▏") && !screen.contains("first"),
            "{screen}"
        );
        press(&mut app, KeyCode::Home);
        assert!(render(&mut app, 80, 24).0.contains("▏last"));
        for _ in 0..3 {
            press(&mut app, KeyCode::Up);
        }
        assert!(render(&mut app, 80, 24).0.contains("▏first"));
    }
}

#[test]
fn live_form_toast() {
    let mut app = empty_timeline();
    app.toast("Draft discarded");
    press(&mut app, KeyCode::Char('f'));
    let s = render(&mut app, 120, 40).0;
    assert!(footer_row(&s).contains("Ctrl+S"), "{s}");
}

#[test]
fn live_status_advice() {
    use crate::error::{ErrorCode::*, OriError, Refusal};
    assert!(
        OriError::revision(2, None)
            .fix
            .starts_with("Reload the current data")
    );
    for (refusal, code, message, advice) in [
        (
            Refusal::OPEN_DECISION,
            Conflict,
            "an open decision in the active subtree requires an answer",
            "Answer or close",
        ),
        (Refusal::TASK_ARCHIVED, Conflict, "task archived", "Restore"),
        (
            Refusal::UNFINISHED_DESCENDANTS,
            Conflict,
            "unfinished descendants",
            "Close the unfinished",
        ),
        (
            Refusal::DECISION_RESOLUTION,
            InvalidArgument,
            "use task_answer or task_reopen to change question resolution",
            "Answer or reopen",
        ),
        (
            Refusal::UNFINISHED_PASS,
            OpenPasses,
            "unfinished pass",
            "Finish",
        ),
        (
            Refusal::NONTERMINAL_FLOW,
            InvalidTransition,
            "nonterminal flow",
            "Close",
        ),
        (
            Refusal::TOP_LEVEL_REQUIRED,
            InvalidArgument,
            "archive and restore require a top-level task",
            "Select",
        ),
        (
            Refusal::ARCHIVE_DISPOSITION,
            InvalidArgument,
            "choose a disposition of completed, cancelled, or superseded",
            "Choose an archive",
        ),
        (
            Refusal::CLOSE_DISPOSITION,
            InvalidArgument,
            "unknown close disposition",
            "Choose a listed close disposition",
        ),
        (
            Refusal::TASK_STATUS,
            InvalidArgument,
            "status must be planned, in-progress, blocked, paused or closed",
            "Choose a listed task status",
        ),
    ] {
        let error = OriError::from(refusal);
        assert_eq!(error.code, code);
        assert_eq!(error.message, message);
        assert!(error.fix.starts_with(advice), "{error}");
    }
}

#[test]
fn live_minimum_status() {
    let mut app = refused_status();
    let s = render(&mut app, 28, 9).0;
    assert!(s.contains("Status") && s.contains("Closed"), "{s}");
}

#[test]
fn quick_new_task_form_height_is_bounded_by_its_fields() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('N'));
    let (buffer, hits) = render_buffer(&mut app, 160, 48, jiff::Timestamp::UNIX_EPOCH);
    let fields = hits
        .iter()
        .filter_map(|(rect, hit)| matches!(hit, Hit::Field(_)).then_some(*rect))
        .collect::<Vec<_>>();
    assert!(!fields.is_empty());
    let first = fields[0];
    let left = first.x - 2;
    let top = (3..first.y)
        .rev()
        .find(|y| buffer[(left, *y)].symbol() == "┌")
        .expect("form top border");
    let bottom = (first.y..47)
        .find(|y| buffer[(left, *y)].symbol() == "└")
        .expect("form bottom border");
    assert!(
        bottom - top < 28,
        "New task form occupies {} rows",
        bottom - top + 1
    );
    assert!(
        fields
            .iter()
            .all(|rect| rect.y > top && rect.bottom() <= bottom)
    );
}

#[test]
fn new_task_project_choice_keeps_the_distinguishing_path_suffix() {
    let mut app = ready();
    let base = format!("/work/{}", "long-parent/".repeat(10));
    let first = format!("{base}Alpha");
    let second = format!("{base}Beta");
    app.projects = vec![first.clone(), second.clone()];
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('N'));
    for width in [80, 120, 160] {
        let screen = render(&mut app, width, 36).0;
        assert!(
            screen
                .lines()
                .any(|row| row.contains("▌") && row.contains("/Alpha ›")),
            "{screen}"
        );
    }
    press(&mut app, KeyCode::Right);
    let screen = render(&mut app, 120, 36).0;
    assert!(
        screen
            .lines()
            .any(|row| row.contains("▌") && row.contains("/Beta ›")),
        "{screen}"
    );
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Inspect berth");
    control(&mut app, 's');
    let (id, args) = take_tool(&mut app, "task_add");
    assert_eq!(args["project"], second);
    app.accept(
        id,
        Ok(Reply::Data(
            json!({"project":second,"id":"T1","revision":1}),
        )),
    );
    assert!(
        matches!(app.requests.as_slice(), [(_,Query::Task{project,id,..})] if project==&second && id=="T1")
    );
    respond(
        &mut app,
        json!({"record":{"id":"T1","project":second,"title":"Inspect berth","revision":1},"page":{"items":[]}}),
    );
    press(&mut app, KeyCode::Char('e'));
    assert!(
        matches!(app.requests.as_slice(), [(_,Query::TaskWriteDetails{scope,..})] if scope["project"]==second && scope["task"]=="T1")
    );
}

#[test]
fn tags_in_create_edit_conflicts_and_task_filters() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('N'));
    let Mode::Form(create) = &mut app.mode else {
        panic!()
    };
    create.fields[1].input.value = "Tagged".into();
    assert_eq!(create.fields.last().unwrap().key, "tags");
    create.fields.last_mut().unwrap().input.value = "#AUTH, api, auth".into();
    assert_eq!(create.arguments().unwrap()["tags"], json!(["api", "auth"]));
    for bad in [
        "##api".to_owned(),
        (0..17).map(|i| i.to_string()).collect::<Vec<_>>().join(","),
    ] {
        create.fields.last_mut().unwrap().input.value = bad;
        assert!(create.arguments().is_err());
    }
    let mut app = ready();
    app.rows[0]["tags"] = json!(["api", "auth"]);
    edit_form(&mut app);
    let Mode::Form(edit) = &mut app.mode else {
        panic!()
    };
    let index = edit.fields.iter().position(|f| f.key == "tags").unwrap();
    assert_eq!(edit.fields[index].input.value, "api, auth");
    edit.fields[index].input.value = "#AUTH, Api".into();
    assert!(!edit.arguments().unwrap().contains_key("tags"));
    edit.fields[index].input.value.clear();
    assert_eq!(edit.arguments().unwrap()["tags"], json!([]));
    edit.fields[index].input.value = "#Web, QA".into();
    assert!(edit.open_conflict(
        json!({"tags":["old","saved"]}),
        "writer".into(),
        &[json!("tags")]
    ));
    assert_eq!(
        edit.conflict().unwrap().fields,
        [("Tags".into(), "qa, web".into(), "old, saved".into())]
    );
    let title = edit.fields[0].input.value.clone();
    paste(&mut app, "hidden edit");
    let Mode::Form(edit) = &app.mode else {
        panic!()
    };
    assert_eq!(edit.fields[0].input.value, title);

    let mut app = ready();
    press(&mut app, KeyCode::Char('f'));
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "#Auth, API, auth");
    control(&mut app, 's');
    let (_, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["tag"], json!(["api", "auth"]));
    assert_eq!(args["tree_context"], true);
    assert!(render(&mut app, 160, 36).0.contains("tags:api,auth"));
}

#[test]
fn tags_reload_keeps_only_real_edits_and_never_writes_back_old_spelling() {
    for draft in ["#AUTH, Api", "#docs", "##invalid"] {
        let mut app = ready();
        app.rows[0]["tags"] = json!(["api", "auth"]);
        let mut record = edit_form(&mut app);
        let Mode::Form(edit) = &mut app.mode else {
            panic!()
        };
        let index = edit.fields.iter().position(|f| f.key == "tags").unwrap();
        edit.fields[index].input = form::Editor::from(draft);
        let changed = draft != "#AUTH, Api";
        assert_eq!(edit.dirty(), changed);
        edit.fields[0].input = form::Editor::from("New title");
        app.deferred = Some("Tags changed elsewhere".into());
        control(&mut app, 'r');
        let (request, _) = take_tool(&mut app, "task_show");
        record["tags"] = json!(["web"]);
        record["revision"] = json!(5);
        app.accept(request, Ok(Reply::Data(task_detail(record, PROJECT))));
        let Mode::Form(edit) = &app.mode else {
            panic!()
        };
        assert_eq!(
            edit.fields[index].input.value,
            if changed { draft } else { "web" }
        );
        if !changed {
            control(&mut app, 's');
            let (_, args) = take_tool(&mut app, "task_update");
            assert_eq!(args["title"], "New title");
            assert_eq!(args["if_revision"], 5);
            assert!(args.get("tags").is_none());
        }
    }
}

#[test]
fn task_filters_accept_seventeen_tags() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('f'));
    press(&mut app, KeyCode::Tab);
    let tags = (0..17).map(|i| format!("tag{i:02}")).collect::<Vec<_>>();
    paste(&mut app, &tags.join(", "));
    control(&mut app, 's');
    let (_, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["tag"], json!(tags));
}

#[test]
fn local_tag_refusals_render_like_daemon_refusals() {
    let many = (0..17).map(|i| i.to_string()).collect::<Vec<_>>().join(",");
    for (tags, message) in [
        (many.as_str(), "a task can have at most 16 tags"),
        ("au#th", "Invalid task tag."),
    ] {
        let mut app = ready();
        press(&mut app, KeyCode::Char('N'));
        let Mode::Form(form) = &mut app.mode else {
            panic!()
        };
        form.fields[1].input.value = "Tagged".into();
        form.fields.last_mut().unwrap().input.value = tags.into();
        control(&mut app, 's');
        let Mode::Form(form) = &app.mode else {
            panic!()
        };
        let refusal = form.refusal.as_ref().expect("refused draft");
        assert_eq!(refusal.message, message);
        assert_eq!(refusal.code, Some(crate::error::ErrorCode::InvalidArgument));
        assert!(
            !refusal
                .text("create the task", false)
                .contains("invalid_argument")
        );
        assert!(
            refusal
                .text("create the task", true)
                .ends_with("\ninvalid_argument")
        );
        assert!(app.requests.is_empty());
        let mut daemon = ready();
        press(&mut daemon, KeyCode::Char('N'));
        let Mode::Form(form) = &mut daemon.mode else {
            panic!()
        };
        form.fields[1].input.value = "Tagged".into();
        control(&mut daemon, 's');
        let (id, _) = take_tool(&mut daemon, "task_add");
        daemon.accept(id, Err(service_failure("invalid_argument", message)));
        for form in [&mut app, &mut daemon] {
            for info in [false, true] {
                if info {
                    press(form, KeyCode::Char('i'));
                }
                let screen = render(form, 120, 40).0;
                assert!(
                    screen.contains("Ori did not create the task.") && screen.contains(message),
                    "{screen}"
                );
                assert_eq!(screen.contains("invalid_argument"), info, "{screen}");
            }
        }
    }
}

fn empty_append_log() -> App {
    let mut app = ready();
    app.set_mode(Mode::Form(Box::new(form::Form::append_log(
        Default::default(),
    ))));
    app
}

#[test]
fn closing_bracket_edits_multiline_text() {
    let mut app = empty_append_log();
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Char(']'));
    assert!(matches!(&app.mode, Mode::Form(f) if f.fields[0].input.value == "\n]"));
    assert!(app.requests.is_empty());
}

#[test]
fn multiline_paste_and_vertical_caret() {
    for width in [60, 100] {
        let mut app = empty_append_log();
        paste(&mut app, "abcd\r\nx\r\n\nabcdef");
        let cursor = |app: &mut App| {
            let screen = render(app, width, 48).0;
            let Mode::Form(f) = &app.mode else {
                panic!("left form")
            };
            let field = &f.fields[0];
            assert_eq!(field.input.value, "abcd\nx\n\nabcdef");
            assert!(f.multiline());
            (
                screen.lines().position(|row| row.contains('▏')).unwrap(),
                field.input.cursor,
            )
        };
        press(&mut app, KeyCode::Home);
        for _ in 0..4 {
            press(&mut app, KeyCode::Right);
        }
        for expected in [7, 6, 4, 0] {
            press(&mut app, KeyCode::Up);
            assert_eq!(cursor(&mut app).1, expected);
        }
        let first = cursor(&mut app).0;
        for expected in [6, 7, 12] {
            press(&mut app, KeyCode::Down);
            assert_eq!(cursor(&mut app), (first + 1, expected));
        }
        press(&mut app, KeyCode::Down);
        assert_eq!(cursor(&mut app).1, 14);
        press(&mut app, KeyCode::Tab);
        paste(&mut app, "a\r\nb\rc\nd");
        assert!(matches!(&app.mode,Mode::Form(f) if f.fields[1].input.value=="a b c d"));
    }
}
#[test]
fn multiline_grapheme_edits() {
    let mut editor = form::Editor::from("e\u{301}👩‍💻");
    editor.key(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE));
    assert_eq!(editor.cursor, 3);
    editor.key(KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE));
    assert_eq!(editor.value, "👩‍💻");
    editor.key(KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE));
    assert!(editor.value.is_empty());
    let mut editor = form::Editor::from("👩💻x");
    editor.cursor = "👩".len();
    editor.insert("\u{200d}");
    assert_eq!(editor.cursor, "👩‍💻".len());
    editor.key(KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE));
    assert_eq!(editor.value, "👩‍💻");
    let mut editor = form::Editor::from("👩‍\nx💻z");
    editor.cursor = "👩‍".len();
    editor.key(KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE));
    editor.key(KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE));
    assert_eq!(editor.cursor, "👩‍💻".len());
    assert_eq!(editor.value, "👩‍💻z");
}
#[test]
fn multiline_enter_never_submits() {
    use form::{Form, TaskWrite::*};
    let task = || {
        json!({"task":"T1","project":PROJECT})
            .as_object()
            .unwrap()
            .clone()
    };
    let mut forms = vec![
        Form::register("."),
        Form::create(PROJECT, "Alpha", None, &Value::Null),
        Form::append_log(task()),
        Form::decision_answer(task(), true),
        Form::reopen(task()),
        Form::local(
            FormKind::SaveCopy,
            task(),
            vec![form::Field::text("file", "Save", "path", true)],
        ),
    ];
    for write in [Edit, Move, Archive, Restore, Note, Link, Status] {
        forms.push(
            Form::for_task(
                write,
                task(),
                json!({"id":"T1","title":"title","revision":1,"status":"planned"}),
            )
            .unwrap(),
        );
    }
    for timeline in [false, true] {
        let mut app = ready();
        if timeline {
            press(&mut app, KeyCode::Char('3'));
        }
        press(&mut app, KeyCode::Char('f'));
        let Mode::Form(f) = app.mode else {
            panic!("filters")
        };
        forms.push(*f);
    }
    for f in forms {
        let mut app = ready();
        let count = f.fields.len();
        app.set_mode(Mode::Form(Box::new(f)));
        for index in 0..count.max(1) {
            let Mode::Form(f) = &mut app.mode else {
                panic!("form submitted")
            };
            if count > 0 {
                if !f.visible_field(index) {
                    continue;
                }
                f.focus = form::Focus::Field(index);
            }
            let status = f.is_write(Status);
            let advance = !status
                && !f.multiline()
                && !f.disclosure_focus()
                && !f.choosing_parent()
                && (index + 1..count).any(|i| f.visible_field(i));
            let action = bindings::resolve(&app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
            assert_eq!(action == Some(bindings::Action::Submit), status);
            if status {
                continue;
            }
            press(&mut app, KeyCode::Enter);
            assert!(app.requests.is_empty(), "Enter submitted field {index}");
            if advance {
                assert!(matches!(&app.mode,Mode::Form(f) if f.focus==form::Focus::Field(index+1)));
            }
        }
    }
}

#[test]
fn multiline_visual_lines_cover_bytes() {
    for (value, width, expected) in [
        ("", 3, vec![""]),
        ("ab\n", 3, vec!["ab", ""]),
        ("a 京x", 3, vec!["a ", "京x"]),
        ("a👩‍💻b", 3, vec!["a👩‍💻", "b"]),
        ("abcdef", 2, vec!["ab", "cd", "ef"]),
        ("a bcd", 4, vec!["a ", "bcd"]),
        ("abc", 0, vec!["abc"]),
        ("a\t京", 2, vec!["a\t", "京"]),
        ("a\r京", 2, vec!["a\r", "京"]),
        ("a\x1b京", 2, vec!["a\x1b", "京"]),
    ] {
        let ranges = form::visual_lines(value, width);
        assert_eq!(
            ranges.iter().map(|r| &value[r.clone()]).collect::<Vec<_>>(),
            expected
        );
        assert_eq!(
            ranges.iter().map(|r| r.len()).sum::<usize>() + value.matches('\n').count(),
            value.len()
        );
    }
}

#[test]
fn wrapped_field_uses_drawn_columns() {
    for width in [60, 100] {
        let mut app = empty_append_log();
        render(&mut app, width, 40);
        let Mode::Form(f) = &app.mode else {
            unreachable!()
        };
        let columns = usize::from(f.wrap_width);
        paste(&mut app, &"a".repeat(columns + 5));
        press(&mut app, KeyCode::Home);
        let row = |app: &mut App| {
            render(app, width, 40)
                .0
                .lines()
                .position(|s| s.contains('▏'))
                .unwrap()
        };
        let first = row(&mut app);
        press(&mut app, KeyCode::Down);
        assert_eq!(row(&mut app), first + 1);
        assert!(matches!(&app.mode,Mode::Form(f) if f.fields[0].input.cursor==columns));
    }
}

#[test]
fn link_title_requests_skip_duplicates_and_advance_after_absent_and_invalid_peers() {
    let mut app = ready();
    open_link_form(&mut app);
    paste(&mut app, "T2");
    app.request_choices(app.picker_deadline().expect("debounced lookup"));
    take_link_request_and_reply(&mut app, "T2", json!({"id":"T2","title":"North"}));
    assert!(app.picker_deadline().is_none());
    paste(&mut app, ", T0, T0, T3, T4, T2");
    assert!(render(&mut app, 120, 40).0.contains("T2 North"));
    app.request_choices(app.picker_deadline().unwrap());
    let missing = take_link_request(&mut app, "T0");
    app.accept(missing, Err(service_failure("not_found", "Absent")));
    assert!(!render(&mut app, 120, 40).0.contains("Absent"));
    take_link_request_and_reply(&mut app, "T3", json!({"id":"T30","title":"Wrong task"}));
    take_link_request_and_reply(&mut app, "T4", json!({"id":"T4","title":"South"}));
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("Different task") && !screen.contains("Wrong task"),
        "{screen}"
    );
    assert_eq!(screen.matches("T2 North").count(), 2);
    assert!(screen.contains("T4 South"));
    assert!(app.picker_deadline().is_none() && app.requests.is_empty());
    press(&mut app, KeyCode::Char(' '));
    app.request_choices(app.picker_deadline().unwrap());
    take_link_request_and_reply(&mut app, "T0", json!({"id":"T0","title":"Found"}));
    take_link_request_and_reply(&mut app, "T3", json!({"id":"T3","title":"East"}));
    assert!(app.picker_deadline().is_none() && app.requests.is_empty());
    let Mode::Form(f) = &mut app.mode else {
        panic!()
    };
    assert_eq!(
        f.arguments().unwrap()["targets"],
        json!(["T2", "T0", "T0", "T3", "T4", "T2"])
    );
}

fn open_link_form(app: &mut App) {
    app.write_on_task(form::TaskWrite::Link).unwrap();
    let record = app.selected();
    respond_to_task_write(
        app,
        form::TaskWrite::Link,
        TaskWriteDetails {
            record,
            ..Default::default()
        },
    );
    press(app, KeyCode::Tab);
}

fn take_link_request(app: &mut App, target: &str) -> u64 {
    assert_eq!(app.requests.len(), 1);
    let (
        id,
        Query::Operation {
            name,
            args,
            edit_fields,
        },
    ) = app.requests.pop().unwrap()
    else {
        panic!()
    };
    assert_eq!(name, "task_show");
    assert_eq!(
        Value::Object(args),
        json!({"project":PROJECT,"task":target})
    );
    assert_eq!(edit_fields.unwrap(), ["/title"]);
    id
}

fn take_link_request_and_reply(app: &mut App, target: &str, row: Value) {
    let id = take_link_request(app, target);
    app.accept(id, Ok(Reply::Data(task_detail(row, PROJECT))));
}

#[test]
fn inverse_link_waits_for_source_and_guards_its_revision() {
    let mut app = ready();
    open_link_form(&mut app);
    press(&mut app, KeyCode::BackTab);
    press(&mut app, KeyCode::Right);
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "B");
    app.request_choices(app.picker_deadline().unwrap());
    let id = take_link_request(&mut app, "B");
    control(&mut app, 's');
    assert!(app.requests.is_empty());
    app.accept(
        id,
        Ok(Reply::Data(task_detail(
            json!({"id":"B","title":"Blocker","revision":9}),
            PROJECT,
        ))),
    );
    let Mode::Form(form) = &app.mode else {
        panic!()
    };
    assert_eq!(form.reload_scope()["task"], "B");
    assert_eq!(form.reload_scope()["if_revision"], 9);
    control(&mut app, 's');
    let (id, args) = take_tool(&mut app, "task_link");
    assert_eq!(args["task"], "B");
    assert_eq!(args["targets"], json!(["T1"]));
    assert_eq!(args["if_revision"], 9);
    app.accept(id, Err(service_failure("conflict", "Changed")));
    app.request_reload();
    let (id, args) = take_tool(&mut app, "task_show");
    assert_eq!(args["task"], "B");
    app.accept(
        id,
        Ok(Reply::Data(task_detail(
            json!({"id":"B","title":"Revised","revision":11}),
            PROJECT,
        ))),
    );
    assert!(render(&mut app, 120, 40).0.contains("B Revised"));
    control(&mut app, 's');
    let (_, args) = take_tool(&mut app, "task_link");
    assert_eq!(args["if_revision"], 11);
}

#[test]
fn link_ignores_replies_after_edit_and_reopening() {
    let mut app = ready();
    open_link_form(&mut app);
    press(&mut app, KeyCode::Char('T'));
    app.request_choices(app.picker_deadline().expect("debounced lookup"));
    let partial = take_link_request(&mut app, "T");
    paste(&mut app, "2");
    app.request_choices(app.picker_deadline().unwrap());
    let old = take_link_request(&mut app, "T2");
    app.accept(partial, Err(service_failure("internal", "Stale error")));
    assert!(!render(&mut app, 120, 40).0.contains("Stale error"));
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Discard);
    press(&mut app, KeyCode::Enter);
    open_link_form(&mut app);
    paste(&mut app, "T2");
    app.request_choices(app.picker_deadline().unwrap());
    app.accept(
        old,
        Ok(Reply::Data(task_detail(
            json!({"id":"T2","title":"Obsolete"}),
            PROJECT,
        ))),
    );
    assert!(!render(&mut app, 120, 40).0.contains("Obsolete"));
    take_link_request_and_reply(&mut app, "T2", json!({"id":"T2","title":"Current"}));
    assert!(render(&mut app, 120, 40).0.contains("T2 Current"));
}

#[tokio::test]
async fn link_looks_up_an_unlisted_archived_task_by_id_and_completes_only_its_title() {
    #[derive(Clone)]
    struct Client;
    impl crate::client_transfer::OperationClient for Client {
        async fn operation(
            &self,
            name: &str,
            args: serde_json::Map<String, Value>,
        ) -> Result<Value> {
            assert_eq!(args["project"], PROJECT);
            assert_eq!(args["task"], "T257");
            match name {
                "task_show" => Ok(task_detail(
                    json!({
                        "id":"T257","archived":true,"title":"Long ",
                        "continuations":[{"field":"/desc","cursor":"skip"},{"field":"/title","cursor":"title"}]
                    }),
                    PROJECT,
                )),
                "task_read" => {
                    assert_eq!(args["cursor"], "title");
                    Ok(json!({"text":"title".repeat(1024)}))
                }
                _ => panic!("{name}"),
            }
        }
    }
    let mut app = ready();
    open_link_form(&mut app);
    assert!(
        matches!(&app.mode,Mode::Form(form) if form.task.as_ref().unwrap().candidates.is_empty())
    );
    paste(&mut app, "T257");
    app.request_choices(app.picker_deadline().expect("debounced lookup"));
    worker_reply(&mut app, Client).await;
    let Mode::Form(f) = &app.mode else { panic!() };
    let rows = &f.task.as_ref().unwrap().candidates;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["id"], "T257");
    assert_eq!(rows[0]["archived"], true);
    assert_eq!(rows[0]["title"], format!("Long {}", "title".repeat(1024)));
    assert!(app.picker_deadline().is_none() && app.requests.is_empty());
}

#[test]
fn move_parent_reads_loading_while_the_first_matches_are_in_flight() {
    let (mut app, row) = selected_inspector(None);
    press(&mut app, KeyCode::Char('m'));
    respond_to_task_write(
        &mut app,
        form::TaskWrite::Move,
        TaskWriteDetails {
            record: row,
            ..Default::default()
        },
    );
    let Mode::Form(form) = &mut app.mode else {
        panic!()
    };
    form.task
        .as_mut()
        .unwrap()
        .candidates
        .push(json!({"id":"T2","project":PROJECT,"title":"North"}));
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "South");
    assert!(render(&mut app, 120, 40).0.contains("Loading…"));
    press(&mut app, KeyCode::Enter);
    let screen = render(&mut app, 120, 40).0;
    assert!(screen.contains("Loading…"), "{screen}");
    respond(
        &mut app,
        json!({"items":[{"id":"T9","project":PROJECT,"title":"South"}]}),
    );
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("T9") && !screen.contains("Loading…"),
        "{screen}"
    );
}

#[test]
fn link_bracket_selects_first_added() {
    for stale in [false, true] {
        let mut app = task_picker(false);
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Char(']'));
        let items = if stale {
            vec![choice(false, "X"), choice(false, "A")]
        } else {
            vec![choice(false, "B")]
        };
        respond(
            &mut app,
            json!({"items":items,"next_cursor":"more","restarted":stale,"pages":2}),
        );
        assert_eq!(app.link_choices().unwrap().selected, usize::from(!stale));
    }
}

#[test]
fn failed_empty_link_continuation_keeps_selection_visible_on_retry() {
    let mut app = task_picker(false);
    press(&mut app, KeyCode::End);
    let before = render(&mut app, 80, 16).0;
    assert!(list_part(&before, app::LOAD_MORE).contains('▌'), "{before}");
    press(&mut app, KeyCode::Char(']'));
    respond(&mut app, json!({"items":[],"next_cursor":"more","pages":2}));
    let (id, _) = app.requests.pop().expect("empty page continuation");
    app.accept(id, Err(anyhow::anyhow!("read failed")));
    let failed = render(&mut app, 80, 16).0;
    assert!(list_part(&failed, app::LOAD_MORE).contains('▌'), "{failed}");
    press(&mut app, KeyCode::Char(']'));
    let items = (0..20)
        .map(|i| choice(false, &format!("B{i}")))
        .collect::<Vec<_>>();
    respond(
        &mut app,
        json!({"items":items,"next_cursor":"next","pages":3}),
    );
    let screen = render(&mut app, 80, 16).0;
    assert!(list_part(&screen, "B0").contains('▌'), "{screen}");
}

#[test]
fn repeated_bracket_keeps_link_window_during_empty_continuation() {
    let (mut app, first) = paged_link_choices();
    press(&mut app, KeyCode::Char(']'));
    respond(
        &mut app,
        json!({"items":[],"next_cursor":"again","pages":3}),
    );
    assert_eq!(first_visible(&mut app), first);
    respond(
        &mut app,
        json!({"items":[choice(false,"B")],"next_cursor":"next","pages":4}),
    );
    assert_eq!(first_visible(&mut app), first);
}

#[test]
fn link_bracket_preserves_rendered_scroll() {
    let (mut app, first) = paged_link_choices();
    assert_eq!(app.link_choices().unwrap().selected, 1);
    assert_eq!(first_visible(&mut app), first);
    check_last_bracket_page(
        &mut app,
        80,
        16,
        json!({"items":[choice(false,"B"),choice(false,"C")],"pages":3}),
    );
    assert_eq!(app.link_choices().unwrap().selected, 31);
}

fn paged_link_choices() -> (App, usize) {
    let mut app = task_picker(false);
    press(&mut app, KeyCode::Down);
    let first = first_visible(&mut app);
    press(&mut app, KeyCode::Char(']'));
    let items = (0..30)
        .map(|i| choice(false, &format!("T{i}")))
        .collect::<Vec<_>>();
    respond(
        &mut app,
        json!({"items":items,"next_cursor":"more","pages":2}),
    );
    (app, first)
}

#[test]
fn returning_to_link_more_cancels_activation() {
    for click in [false, true] {
        let mut app = task_picker(false);
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Enter);
        if click {
            handle_hit(&mut app, Hit::LinkChoice(0)).unwrap();
        } else {
            press(&mut app, KeyCode::Up);
        }
        assert_eq!(app.link_choices().unwrap().selected, 0);
        press(&mut app, KeyCode::Down);
        respond(
            &mut app,
            json!({"items":[choice(false,"B")],"next_cursor":"more","pages":2}),
        );
        assert_eq!(app.link_choices().unwrap().selected, 2);
    }
}

#[test]
fn link_bracket_replay_keeps_first_visible_link() {
    let (mut app, _) = paged_link_choices();
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Up);
    let first = first_visible(&mut app);
    let mut rows = app.link_choices().unwrap().links.clone();
    rows.insert(0, choice(false, "X"));
    press(&mut app, KeyCode::Char(']'));
    respond(
        &mut app,
        json!({"items":rows,"next_cursor":"more","restarted":true,"pages":3}),
    );
    assert_eq!(app.link_choices().unwrap().selected, 31);
    assert_eq!(first_visible(&mut app), first + 1);
}

#[test]
fn empty_link_restart_defers_window_remap_until_continuation() {
    let (mut app, _) = paged_link_choices();
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Up);
    let first = first_visible(&mut app);
    assert!(first > 0);
    app.select_link_choice(first + 2);
    let mut links = app.link_choices().unwrap().links.clone();
    press(&mut app, KeyCode::Char(']'));
    respond(
        &mut app,
        json!({"items":[],"restarted":true,"next_cursor":"again","pages":1}),
    );
    assert!(app.list_page().unwrap().loading());
    assert_eq!(app.link_choices().unwrap().picker.viewport.first, first);
    assert_eq!(first_visible(&mut app), first);
    links.insert(0, choice(false, "X"));
    respond(
        &mut app,
        json!({"items":links,"next_cursor":"next","pages":2}),
    );
    assert_eq!(first_visible(&mut app), first + 1);
    assert_eq!(app.link_choices().unwrap().selected, first + 3);
}

#[test]
fn move_caption_uses_branch_count() {
    let mut app = ready();
    let mut record = app.selected();
    record["branch_counts"]["tasks"] = json!(5);
    app.write_on_task(form::TaskWrite::Move).unwrap();
    respond_to_task_write(
        &mut app,
        form::TaskWrite::Move,
        TaskWriteDetails {
            record,
            ..Default::default()
        },
    );
    assert!(footer_row(&render(&mut app, 120, 40).0).contains("move 5 tasks"));
    press(&mut app, KeyCode::Right);
    let Mode::Form(form) = &mut app.mode else {
        panic!()
    };
    form.refuse(&anyhow::anyhow!("Changed"));
    app.request_reload();
    let mut record = app.selected();
    record["branch_counts"]["tasks"] = json!(7);
    record["revision"] = json!(6);
    respond_to_task_write(
        &mut app,
        form::TaskWrite::Move,
        TaskWriteDetails {
            record,
            ..Default::default()
        },
    );
    assert!(footer_row(&render(&mut app, 120, 40).0).contains("move 7 tasks"));
    let Mode::Form(form) = &mut app.mode else {
        panic!()
    };
    let args = form.arguments().unwrap();
    assert_eq!(args["to_project"], "/work/Beta");
    assert_eq!(args["if_revision"], 6);
}

#[test]
fn restore_refuses_an_already_restored_root() {
    let mut app = ready();
    app.rows[0]["archived"] = true.into();
    press(&mut app, KeyCode::Char('R'));
    let mut record = app.selected();
    record["archived"] = false.into();
    record["archive"] = Value::Null;
    respond_to_task_write(
        &mut app,
        form::TaskWrite::Restore,
        TaskWriteDetails {
            record,
            ..Default::default()
        },
    );
    assert_eq!(app.top_layer(), Layer::Browse);
    assert_eq!(
        app.view_error().as_deref(),
        Some("This task is not archived.")
    );
}

#[test]
fn parent_reply_survives_discard_prompt() {
    let mut app = task_picker(true);
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Discard);
    respond(&mut app, json!({"items":[choice(true, "A")]}));
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Enter);
    assert!(matches!(&app.mode, Mode::Form(f) if f.fields[1].input.value == "A"));
}

#[test]
fn link_reply_survives_remove_prompt() {
    let mut app = task_picker(false);
    press(&mut app, KeyCode::Char(']'));
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.top_layer(), Layer::RemoveLink);
    respond(&mut app, json!({"items":[choice(false,"B")]}));
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.link_choices().unwrap().links.len(), 2);
}
