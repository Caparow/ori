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
            "links":{"items":[{"source":"T2","target":"T1","relation":"block"}]}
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
        Ok(Reply::TaskWriteDetails(TaskWriteDetails {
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
            record,
            archive: Some(json!({"type":"archive","disposition":"completed",
                "previous_status":"in-progress","author":author})),
            ..TaskWriteDetails::default()
        },
    );
    let Mode::Form(form) = app.mode else {
        panic!("expected restore form")
    };
    form.subtitle.unwrap()
}

#[test]
fn errors_preserve_the_guarded_payload_and_identical_request_identity() {
    let mut app = ready();
    edit_selected(&mut app);
    let full = app.selected();
    respond_to_edit(&mut app, full);
    control(&mut app, 'u');
    paste(&mut app, "Revised title");
    app.submit().unwrap();
    let (id, before) = take_tool(&mut app, "task_update");
    assert_eq!(before["title"], "Revised title");
    assert_eq!(before["if_revision"], 4);
    assert!(!before["request_key"].is_null());
    assert!(before.get("state").is_none());
    app.accept(id, Err(anyhow::anyhow!("connection lost")));
    assert!(app.error);
    assert!(render(&mut app, 80, 24).0.contains("Revised title"));
    app.submit().unwrap();
    let (id, again) = take_tool(&mut app, "task_update");
    assert_eq!(again, before);
    app.accept(id, Err(anyhow::anyhow!("revision conflict")));
    paste(&mut app, " again");
    app.submit().unwrap();
    let (_, after) = take_tool(&mut app, "task_update");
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
    edit_selected(&mut app);
    let full = app.selected();
    respond_to_edit(&mut app, full);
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
        Ok(Reply::TaskWriteDetails(TaskWriteDetails {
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
        Ok(Reply::TaskWriteDetails(TaskWriteDetails {
            record: json!({"id":"T2","type":"task","title":"Now","revision":2}),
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
    let kinds = operations::KINDS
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
            crate::vocabulary::kind_label(&form.fields[0].input.value)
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
    press(&mut app, KeyCode::Char('t'));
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
                record: latest,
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
                "ctrl-o save mine · ctrl-r use saved · esc cancel · ? keys"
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
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
            vec![],
        );
        respond(&mut app, json!({"items":[latest]}));
        app.refresh_if_changed();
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
                record: latest.clone(),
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
    let original = app.selected();
    edit_selected(&mut app);
    respond_to_edit(&mut app, original);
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
        let (_, query) = app.requests.pop().unwrap();
        assert!(
            matches!(query, Query::TaskWriteDetails { write: TaskWriteRequest::Form(actual), scope, .. }
            if actual == write && scope["task"] == "T1" && scope["project"] == PROJECT)
        );
    }
}

#[test]
fn remove_link_list_uses_the_actions_footer() {
    let mut app = ready();
    let owner = app.selected();
    app.open().unwrap();
    respond(&mut app, json!({"record":owner,"page":{"items":[]}}));
    app.open_link_choices().unwrap();
    respond_to_link_choices(
        &mut app,
        owner,
        vec![
            json!({"source":"T1","target":"T2","relation":"block"}),
            json!({"source":"T3","target":"T1","relation":"duplicate"}),
        ],
    );
    assert_eq!(app.top_layer(), Layer::Actions);
    use ratatui::style::Modifier;
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let (screen, _) = render(&mut app, width, height);
        assert!(screen.contains("Blocks T2"));
        assert_eq!(
            footer_row(&screen).trim(),
            "→/enter choose · ↑↓ move · ←/esc close · ? keys"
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
    assert_eq!(app.link_confirmation().link["source"], "T3");
}

#[test]
fn unlink_refusal_stays_in_the_confirmation() {
    let mut app = ready();
    let owner = app.selected();
    app.open().unwrap();
    respond(&mut app, json!({"record":owner,"page":{"items":[]}}));
    app.confirm_remove_link(json!({"source":"T2","target":"T1","relation":"block"}));
    press(&mut app, KeyCode::Enter);
    let (read, scope) = take_tool(&mut app, "task_show");
    assert_eq!(scope, json!({"project":PROJECT,"task":"T2"}));
    app.accept(read, Ok(Reply::Data(json!({"id":"T2","revision":9}))));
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
        let removed = json!({"source":"T1","target":"T2","relation":"block"});
        let remaining = json!({"source":"T1","target":"T3","relation":"block"});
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
            overview_reply(
                app,
                json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
                vec![],
            );
            let (list, _) = take_tool(app, "task_list");
            app.accept(
                list,
                Ok(Reply::Data(json!({"items":[owner],"next_cursor":null}))),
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
        "project":PROJECT,"id":"T1","parent":"T0","title":"Inspect source","revision":4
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
        assert_eq!(footer_row(&screen).trim(), "enter retry · esc cancel");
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
            assert!(footer.starts_with("enter retry"), "{footer}");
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
                            .contains("i details")
                    );
                }
                for y in [first, first + 1] {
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
                    record: owner,
                    branch: if matches!(
                        write,
                        TaskWrite::Move | TaskWrite::Archive | TaskWrite::Restore
                    ) {
                        vec![
                            record.clone(),
                            json!({"id":"T2","title":"Inspect the lens"}),
                        ]
                    } else {
                        Vec::new()
                    },
                    passes: vec![json!({"key":"lens-check","task_id":"T2"})],
                    unlisted_passes: 0,
                    flows: vec![json!({"task_id":"T1","state":"running"})],
                    archive: Some(
                        json!({"type":"archive","disposition":"cancelled","previous_status":"in-progress","author":{"kind":"owner"}}),
                    ),
                    links: Vec::new(),
                    candidates: vec![
                        json!({"project":PROJECT,"id":"T3","title":"Inspect the fixture"}),
                    ],
                },
            );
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
    assert!(!focused.contains("i details"));
    assert!(focused.contains("  Ori did not register"));
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);

    let (screen, hits) = render(&mut app, 80, 24);
    assert!(screen.contains(" ▌Ori did not register"), "{screen}");
    let footer = footer_row(&screen);
    assert!(
        footer.contains("i details") && footer.contains("? keys"),
        "{screen}"
    );
    let (narrow, _) = render(&mut app, 40, 24);
    assert!(
        narrow
            .lines()
            .next_back()
            .unwrap()
            .contains("ctrl-s register · esc cancel · ? keys")
    );
    let code_hint = hits
        .iter()
        .find_map(|(rect, hit)| {
            matches!(hit, Hit::Binding(binding) if binding.chord == "i").then_some(*rect)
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
    assert!(!render(&mut app, 80, 24).0.contains("i details"));
}

#[test]
fn long_text_field_keeps_the_caret_and_recent_input_visible() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('R'));
    control(&mut app, 'u');
    paste(&mut app, &format!("{}tail", "京".repeat(40)));
    let (screen, _) = render(&mut app, 40, 12);
    assert!(screen.contains("tail▏"), "{screen}");
    let mut app = ready();
    edit_selected(&mut app);
    let original = app.selected();
    respond_to_edit(&mut app, original);
    control(&mut app, 'u');
    paste(&mut app, &format!("{}edit", "🔦".repeat(32)));
    let (screen, _) = render(&mut app, 40, 12);
    assert!(screen.contains("edit▏"), "{screen}");
}

#[test]
fn discard_prompt_keeps_its_footer_during_a_toast() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('R'));
    paste(&mut app, "draft");
    app.toast("Project is readable again.");
    press(&mut app, KeyCode::Esc);
    let (screen, _) = render(&mut app, 80, 24);
    assert!(screen.contains("Discard changes?") && footer_row(&screen).contains("enter discard"));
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
    app.confirm_remove_link(json!({"source":"T1","target":"T2","relation":"relate"}));
    let (before, _) = render(&mut app, 80, 24);
    assert!(
        before
            .lines()
            .any(|s| s.trim().trim_matches('│').trim() == "Remove this link?")
    );
    assert_eq!(
        footer_row(&before).trim(),
        "enter remove link · esc keep · ? keys"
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
            json!({"project":PROJECT,"counts":{"all_tasks":0,"archived_tasks":0}}),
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
    let row = app.selected();
    edit_selected(&mut app);
    respond_to_edit(&mut app, row);
    assert!(render(&mut app, 80, 24).0.contains("↓ more fields"));
    for w in [120, 160] {
        let frame = render(&mut app, w, 40).0;
        assert!(
            frame.contains("▸ More fields") && frame.contains("+1"),
            "{frame}"
        );
    }
}
#[test]
fn review_clean_edit() {
    let mut app = ready();
    let mut row = app.selected();
    edit_selected(&mut app);
    respond_to_edit(&mut app, row.clone());
    app.changed(changes::Update::Changed {
        project: PROJECT.into(),
        generation: Some(2),
    });
    app.refresh_if_changed();
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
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
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(&mut app, json!({"record":row}));
    press(&mut app, KeyCode::Char('m'));
    respond_to_task_write(
        &mut app,
        form::TaskWrite::Move,
        TaskWriteDetails {
            record: row,
            candidates: vec![
                json!({"id":"T2","project":PROJECT,"title":"North"}),
                json!({"id":"T3","project":PROJECT,"title":"North east"}),
                json!({"id":"T4","project":PROJECT,"title":"North west"}),
                json!({"id":"T5","project":PROJECT,"title":"North gate"}),
                json!({"id":"T6","project":PROJECT,"title":"North pier"}),
            ],
            ..Default::default()
        },
    );
    press(&mut app, KeyCode::Tab);
    assert!(!render(&mut app, 120, 40).0.contains("North east"));
    paste(&mut app, "North");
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
        json!({"record":row,"work":{"links":{"items":[{"source":"T1","target":"T2","relation":"relate","title":"North light"},{"source":"T1","target":"T3","relation":"block"}]}}}),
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
        assert!(
            (left + right + 1).div_ceil(2).abs_diff(usize::from(w / 2)) <= 1,
            "{screen}"
        );
        assert!(lines[prompt + 2].contains("T1  Relates to T2"), "{screen}");
        assert_eq!(
            lines.last().unwrap().trim(),
            "enter remove link · esc keep · ? keys"
        );
    }
}
#[test]
fn review_edit_typed_during_read_keeps_draft() {
    let mut app = ready();
    let mut row = app.selected();
    edit_selected(&mut app);
    respond_to_edit(&mut app, row.clone());
    app.changed(changes::Update::Changed {
        project: PROJECT.into(),
        generation: Some(2),
    });
    app.refresh_if_changed();
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
    row["title"] = json!("Remote");
    row["revision"] = json!(5);
    respond(&mut app, json!({"items":[row]}));
    app.refresh_if_changed();
    control(&mut app, 'u');
    paste(&mut app, "Draft");
    respond(&mut app, json!({"record":row,"page":{"items":[]}}));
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
        assert!(render(&mut app, 80, 24).0.contains("▏first"));
    }
}

#[test]
fn live_form_toast() {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::Timeline))
        .unwrap();
    respond(&mut app, json!({"items":[]}));
    app.toast("Draft discarded");
    press(&mut app, KeyCode::Char('F'));
    let s = render(&mut app, 120, 40).0;
    assert!(footer_row(&s).contains("ctrl-s"), "{s}");
}

#[test]
fn live_status_advice() {
    use crate::error::{ErrorCode::*, OriError};
    assert!(
        OriError::revision(2, None)
            .fix
            .starts_with("Reload the current data")
    );
    for (code, message, advice) in [
        (
            Conflict,
            "an open decision in the active subtree requires an answer",
            "Answer or close",
        ),
        (Conflict, "task archived", "Restore"),
        (Conflict, "unfinished descendants", "Close the unfinished"),
        (
            InvalidArgument,
            "use task_answer or task_reopen to change question resolution",
            "Answer or reopen",
        ),
        (OpenPasses, "unfinished pass", "Finish"),
        (InvalidTransition, "nonterminal flow", "Close"),
        (
            InvalidArgument,
            "archive and restore require a top-level task",
            "Select",
        ),
        (
            InvalidArgument,
            "choose a disposition of completed, cancelled, or superseded",
            "Choose an archive",
        ),
        (
            InvalidArgument,
            "unknown close disposition",
            "Choose a listed close disposition",
        ),
        (
            InvalidArgument,
            "status must be planned, in-progress, blocked, paused or closed",
            "Choose a listed task status",
        ),
    ] {
        let error = OriError::new(code, message);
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
    let (_, args) = take_tool(&mut app, "task_add");
    assert_eq!(args["project"], second);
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
    edit_selected(&mut app);
    let full = app.selected();
    respond_to_edit(&mut app, full);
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
        let mut record = app.selected();
        edit_selected(&mut app);
        respond_to_edit(&mut app, record.clone());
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
        app.accept(request, Ok(Reply::Data(record)));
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
    }
}
