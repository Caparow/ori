use super::*;

fn modal_rect(buffer: &ratatui::buffer::Buffer, title: &str) -> Rect {
    for y in 0..buffer.area.height {
        let row = (0..buffer.area.width)
            .map(|x| buffer[(x, y)].symbol())
            .collect::<String>();
        if let Some(x) = row
            .find(&format!("┌ {title} "))
            .map(|offset| row[..offset].chars().count() as u16)
        {
            let right = (x..buffer.area.width)
                .find(|&right| buffer[(right, y)].symbol() == "┐")
                .expect("modal right border");
            let bottom = (y + 1..buffer.area.height)
                .find(|&bottom| {
                    buffer[(x, bottom)].symbol() == "└" && buffer[(right, bottom)].symbol() == "┘"
                })
                .expect("modal bottom border");
            return Rect::new(x, y, right - x + 1, bottom - y + 1);
        }
    }
    panic!("Missing modal {title}");
}

fn offline_start() -> App {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(service::Unreachable.into()));
    app
}

#[test]
fn a_draw_reports_whether_a_moving_glyph_is_on_screen() {
    for (state, moving) in [
        ("absent", false),
        ("closed", false),
        ("running", true),
        ("waiting", true),
    ] {
        let mut app = flow_app(state, "in-progress");
        app.animation = Animation::at_frame(0);
        render(&mut app, 100, 30);
        assert_eq!(app.animated_on_screen.get(), moving, "{state}");
    }
}

#[test]
fn the_rail_totals_use_the_still_glyph_forms() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
    let screen = render(&mut app, 160, 40).0;
    for label in [
        "? Open decisions",
        "■ Blocked tasks",
        "◐ Flows waiting",
        "● Active flows",
    ] {
        assert!(screen.contains(label), "{label}\n{screen}");
    }
}

#[test]
fn project_scope_keeps_numbered_navigation_and_segments() {
    let mut app = ready();
    press(&mut app, KeyCode::Tab);
    assert_eq!(app.loc.project.as_deref(), Some("/work/Beta"));
    assert!(matches!(app.loc.view, View::Tree(_)));
    press(&mut app, KeyCode::Char('5'));
    assert_eq!(app.loc.project.as_deref(), Some("/work/Beta"));
    assert!(matches!(app.loc.view, View::AllFlows(_)));
    press(&mut app, KeyCode::Char('v'));
    assert!(matches!(
        app.loc.view,
        View::AllFlows(app::FlowSegment::Waiting)
    ));
    press(&mut app, KeyCode::Char('6'));
    assert!(matches!(app.loc.view, View::ProjectFiles));
    press(&mut app, KeyCode::Tab);
    assert!(app.loc.project.is_none());
    assert!(matches!(
        app.loc.view,
        View::Projects(ProjectSegment::Registered)
    ));
    press(&mut app, KeyCode::BackTab);
    assert_eq!(app.loc.project.as_deref(), Some("/work/Beta"));
    assert!(matches!(app.loc.view, View::Tree(_)));
    press(&mut app, KeyCode::Char('p'));
    assert!(matches!(
        app.loc.view,
        View::Projects(ProjectSegment::Registered)
    ));
    assert!(app.loc.project.is_none());
}

#[test]
fn draw_frame_synchronizes_terminal_output() {
    let mut output = Vec::new();
    let mut terminal = Terminal::with_options(
        CrosstermBackend::new(&mut output),
        ratatui::TerminalOptions {
            viewport: ratatui::Viewport::Fixed(Rect::new(0, 0, 8, 1)),
        },
    )
    .unwrap();
    draw_frame(&mut terminal, |frame| {
        frame.render_widget("contents", frame.area());
    })
    .unwrap();
    drop(terminal);
    let bytes = String::from_utf8(output).unwrap();
    assert!(bytes.starts_with("\x1b[?2026h"), "{bytes:?}");
    let (frame, _) = bytes
        .split_once("\x1b[?2026l")
        .expect("end synchronized update");
    assert!(frame.contains("contents"));
}

#[test]
fn opening_workspace_and_project_share_the_first_overview() {
    let mut home = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    assert!(matches!(
        home.requests.as_slice(),
        [(_, Query::Overview { .. })]
    ));
    overview_reply(
        &mut home,
        json!({"projects": [], "counts": {"attention":0,"open_decisions": 0, "blocked": 0}}),
        vec![],
    );
    assert!(home.requests.is_empty());
    assert!(render(&mut home, 80, 24).0.contains("No projects yet"));

    let mut project = App::new(Start::Project(PROJECT.into()), jiff::tz::TimeZone::UTC);
    assert!(matches!(
        project.requests.as_slice(),
        [(_, Query::Overview { .. })]
    ));
    overview_reply(
        &mut project,
        json!({"projects": [{"project": PROJECT,"attention":0}], "counts": {"attention":0,"open_decisions": 0, "blocked": 0}}),
        vec![],
    );
    let (_, args) = take_tool(&mut project, "task_list");
    assert_eq!(args["project"], PROJECT);
}

#[test]
fn help_lists_available_keyboard_actions_and_returns_to_the_selection() {
    let mut app = ready();
    let selected = app.selected();
    press(&mut app, KeyCode::Char('?'));
    let (help, _) = render(&mut app, 80, 24);
    assert!(help.contains("Keys"), "{help}");
    assert!(help.contains("Views") && help.contains("enter"));
    assert!(
        panel_text(&help, "Keys")
            .lines()
            .any(|line| line.trim_start().starts_with("1 2 3")
                && line.trim_end().ends_with("needs you, decisions, timeline")),
        "{help}"
    );
    assert!(help.contains("Lists") && help.contains("↑↓"), "{help}");
    press(&mut app, KeyCode::End);
    let (scrolled, _) = render(&mut app, 80, 24);
    assert!(scrolled.contains("Keys"), "{scrolled}");
    assert!(
        panel_text(&scrolled, "Keys")
            .lines()
            .any(|line| line.split_whitespace().eq(["ctrl-c", "exit"]))
            && !scrolled.contains("↓ Tasks"),
        "{scrolled}"
    );
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.selected(), selected);
}

#[test]
fn browse_routes_search_files_and_timeline_through_keys() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('/'));
    assert_eq!(app.top_layer(), app::Layer::Search);
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Char('A'));
    assert_eq!(app.project_tab(), Some(3));
    press(&mut app, KeyCode::Char('4'));
    assert_eq!(app.project_tab(), Some(0));
    press(&mut app, KeyCode::Char('3'));
    assert!(matches!(app.loc.view, View::Timeline));
}
#[test]
fn keyboard_and_actual_rendered_mouse_targets_navigate_and_protect_drafts() {
    let mut app = ready();
    let (wide, hits) = render(&mut app, 160, 40);
    assert!(wide.contains("6 Files") && wide.contains("⇥ project"));
    assert!(!wide.contains(" / Actions"));
    let project = hits
        .iter()
        .find(|(_, h)| matches!(h, Hit::Scope(2)))
        .unwrap()
        .0;
    mouse(
        &mut app,
        &hits,
        project,
        MouseEventKind::Down(MouseButton::Left),
    );

    assert_eq!(app.loc.project.as_deref(), Some("/work/Beta"));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('N'));
    app.submit().unwrap();
    assert!(render(&mut app, 80, 24).0.contains("Title is required"));
    assert!(matches!(app.mode, Mode::Form(_)));
    paste(&mut app, "T2");
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Reviewed ♥");
    press(&mut app, KeyCode::Esc);
    let (narrow, hits) = render(&mut app, 48, 16);
    assert!(narrow.contains("Discard changes?"));
    let keep = hits
        .iter()
        .find(|(_, h)| matches!(h, Hit::Binding(binding) if binding.key == KeyCode::Esc))
        .unwrap()
        .0;
    mouse(
        &mut app,
        &hits,
        keep,
        MouseEventKind::Down(MouseButton::Left),
    );
    assert!(render(&mut app, 48, 16).0.contains("Reviewed ♥"));
    assert!(matches!(app.mode, Mode::Form(_)));
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Enter);
    assert!(matches!(app.mode, Mode::Browse));
    let (small, _) = render(&mut app, 25, 6);
    assert!(small.contains("Enlarge the terminal") && small.contains("Ctrl-C exits"));
    control(&mut app, 'c');
    assert!(app.quit);
}

#[test]
fn footer_fits_every_supported_width_and_reserves_the_keys_hint() {
    let mut app = ready();
    app.project(PROJECT.into());
    respond(
        &mut app,
        json!({"items":[{"id":"T1","title":"Inspect cue","parent":null}]}),
    );
    for width in 40..=200 {
        let (screen, _) = render(&mut app, width, 24);
        let footer = footer_row(&screen);
        assert!(ratatui::text::Span::raw(footer).width() <= usize::from(width));
        assert!(footer.contains("? keys"), "{width}: {footer}");
    }
    assert!(bindings::hints(&app).iter().any(|hint| hint.chord == "N"));
    press(&mut app, KeyCode::Char('1'));
    assert!(!bindings::hints(&app).iter().any(|hint| hint.chord == "N"));
}

#[test]
fn section_positions_name_the_entries_they_relabel() {
    let project = bindings::sections(&ready());
    let mut workspace = ready();
    press(&mut workspace, KeyCode::Char('p'));
    let all = bindings::sections(&workspace);
    for (index, all_label, project_label) in [
        (bindings::SECTION_TASKS, "All tasks", "Tasks"),
        (bindings::SECTION_FLOWS, "All flows", "Flows"),
        (bindings::SECTION_FILES, "All projects", "Files"),
    ] {
        assert_eq!(all[index].0, all_label);
        assert_eq!(project[index].0, project_label);
    }
}

#[test]
fn the_key_list_gives_remove_link_to_u_only() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('?'));
    let screen = render(&mut app, 200, 50).0;
    assert!(!screen.contains("remove link, archive"), "{screen}");
    assert!(screen.contains("clear filter, archive"), "{screen}");
}

#[test]
fn preview_rail_appears_at_110_columns_and_tab_cycles_projects() {
    let mut app = ready();
    app.overview.as_mut().unwrap().status["recent"] =
        json!([{"type":"created","title":"Task","task_id":"T1"}]);
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('1'));
    for width in [109, 110] {
        let (before, _) = render(&mut app, width, 24);
        assert_eq!(before.contains("RECENT EVENTS"), width == 110, "{before}");
        press(&mut app, KeyCode::Tab);
        assert_eq!(app.top_layer(), app::Layer::Browse);
        assert_eq!(app.loc.project.as_deref(), Some(PROJECT));
        press(&mut app, KeyCode::BackTab);
        assert_eq!(app.loc.project, None);
    }
}

#[test]
fn list_actions_open_the_root_log_and_decision_writes_without_an_inspector() {
    for (key, kind, resolution) in [
        ('L', "task", ""),
        ('w', "decision", ""),
        ('R', "decision", "answered"),
    ] {
        let mut app = ready();
        press(&mut app, KeyCode::Char('t'));
        respond(
            &mut app,
            json!({"items":[{"project":PROJECT,"id":"T1","title":"Inspect source","type":kind,
                "status":"planned","resolution":resolution,"revision":4}],"next_cursor":null}),
        );
        press(&mut app, KeyCode::Char('a'));
        press(&mut app, KeyCode::Char(key));
        assert!(app.inspector.is_none());
        if key == 'w' {
            assert!(app.loc.view == View::Decision);
            assert_eq!(app.loc.owner["id"], "T1");
        } else {
            let expected = if key == 'L' {
                FormKind::AppendLog
            } else {
                FormKind::Reopen
            };
            assert!(
                matches!(&app.mode, Mode::Form(form) if form.kind == expected),
                "{key}"
            );
        }
    }
}

#[test]
fn u_removes_selected_links_while_x_archives_or_clears_filters() {
    let mut app = ready();
    app.project(PROJECT.into());
    let root = json!({"project":PROJECT,"id":"T1","title":"Inspect source","parent":null});
    respond(&mut app, json!({"items":[root]}));
    app.filter_tree(json!({"text":"inspect"}));
    respond(&mut app, json!({"items":[root]}));
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":root,"page":{"items":[{"id":"Q1","title":"Choose a lamp"}]},"work":{"links":{"items":[{"source":"T1","target":"T2","relation":"block"}]}}}),
    );
    let task = app.inspector.as_mut().unwrap();
    let index = task
        .actions()
        .position(|action| matches!(action, app::InspectorAction::Link(_)))
        .unwrap();
    task.index = index;
    task.work_selected = true;
    assert_eq!(
        bindings::resolve(&app, KeyEvent::new(KeyCode::Char('u'), KeyModifiers::NONE)),
        Some(bindings::Action::RemoveLink)
    );
    press(&mut app, KeyCode::Char('a'));
    assert_eq!(
        bindings::resolve(&app, KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
        Some(bindings::Action::Menu(
            crate::tui::bindings::TaskAction::Archive
        ))
    );
    press(&mut app, KeyCode::Char('x'));
    let (_, query) = app.requests.pop().expect("archive preflight");
    assert!(
        matches!(query, Query::TaskWriteDetails { write: TaskWriteRequest::Form(form::TaskWrite::Archive), scope, .. }
        if scope["project"] == PROJECT && scope["task"] == "T1")
    );
    assert!(!app.has_layer(Layer::RemoveLink));
    app.cancel_prepare();
    press(&mut app, KeyCode::Char('u'));
    assert!(app.has_layer(Layer::RemoveLink));
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.tree.filters.text(), "inspect");

    app.inspector.as_mut().unwrap().record["parent"] = json!("T0");
    press(&mut app, KeyCode::Char('a'));
    press(&mut app, KeyCode::Char('x'));
    assert!(app.has_layer(Layer::Actions));
    assert!(!app.has_layer(Layer::RemoveLink));
    assert!(app.requests.is_empty());
    assert!(
        render(&mut app, 80, 24)
            .0
            .contains("Only top-level tasks can be archived")
    );
    press(&mut app, KeyCode::Esc);
    app.inspector.as_mut().unwrap().index = 0;
    assert_eq!(
        bindings::resolve(&app, KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
        None
    );
    assert_eq!(app.tree.filters.text(), "inspect");
    press(&mut app, KeyCode::Esc);
    assert_eq!(
        bindings::resolve(&app, KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
        Some(bindings::Action::ClearFilter)
    );
}

#[test]
fn rail_keeps_the_clock_and_task_in_separate_rows_and_marks_truncation() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({
            "projects":[{"project":PROJECT,"attention":0}],
            "counts":{"attention":0,"open_decisions":0,"blocked":0},
            "recent":[{"event_id":"E","task_id":"BCN-T-1","title":"Inspect the harbour generator before the scheduled maintenance",
            "type":"updated","recorded_at":"2026-12-17T12:34:00Z","author":{"kind":"owner"}}]
        }),
        vec![
            json!({"project":PROJECT,"task_id":"BCN-T-1","title":"Inspect the harbour generator before the scheduled maintenance","state":"paused"}),
        ],
    );
    let (screen, _) = render(&mut app, 160, 24);
    let rail = screen
        .lines()
        .filter_map(|line| line.split('│').nth(1))
        .collect::<Vec<_>>();
    assert!(
        rail.windows(2).any(|rows| rows[0].contains("12:34 BCN-T-1")
            && rows[0].trim_end().ends_with('…')
            && rows[1].trim_start().starts_with("You")),
        "{screen}"
    );
    assert!(screen.contains("WORKSPACE STATUS") && screen.contains("RECENT EVENTS"));
}

mod review_t2 {
    use super::*;

    fn record(title: &str) -> Value {
        json!({"project":PROJECT,"id":"T1","title":title,"revision":4,"status":"in-progress","parent":null})
    }

    fn change(app: &mut App, generation: u64) {
        app.changed(changes::Update::Changed {
            project: PROJECT.into(),
            generation: Some(generation),
        });
        app.refresh_if_changed();
    }

    fn describe(app: &App) -> Vec<String> {
        app.requests
            .iter()
            .map(|(id, q)| match q {
                Query::Overview { .. } => format!("{id}:overview"),
                Query::Task { id: task_id, .. } => format!("{id}:inspector {task_id}"),
                Query::Operation { name, .. } => format!("{id}:tool {name}"),
                _ => format!("{id}:other"),
            })
            .collect()
    }

    #[test]
    fn discarded_draft_runs_the_deferred_task_refresh() {
        let mut app = ready();
        app.open().unwrap();
        eprintln!("after open: {:?}", describe(&app));
        respond(
            &mut app,
            json!({"record":record("Before"),"page":{"items":[]}}),
        );
        assert!(app.inspector.is_some());
        press(&mut app, KeyCode::Char('c'));
        eprintln!("after c: {:?}", describe(&app));
        respond_to_task_write(
            &mut app,
            form::TaskWrite::Note,
            TaskWriteDetails {
                record: record("Before"),
                ..TaskWriteDetails::default()
            },
        );
        assert!(matches!(app.mode, Mode::Form(_)), "form open");
        paste(&mut app, "draft note");
        change(&mut app, 7);
        eprintln!("after change: {:?}", describe(&app));
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
            vec![],
        );
        eprintln!("after overview: {:?}", describe(&app));
        if matches!(app.requests.last(), Some((_, Query::Operation { name, .. })) if name == "task_list")
        {
            respond(
                &mut app,
                json!({"items":[record("Before")],"next_cursor":null}),
            );
        }
        app.refresh_if_changed();
        eprintln!("after list: {:?}", describe(&app));
        let (history, _) = take_tool(&mut app, "task_history");
        app.accept(
            history,
            Ok(Reply::Data(
                json!({"events":[{"author":{"kind":"agent","agent":"reviewer"}}]}),
            )),
        );
        assert!(app.deferred.is_some());
        press(&mut app, KeyCode::Esc);
        assert!(app.has_layer(app::Layer::Discard));
        press(&mut app, KeyCode::Enter);
        assert!(matches!(app.mode, Mode::Browse));
        app.refresh_if_changed();
        eprintln!("after discard: {:?}", describe(&app));
        assert!(
            app.requests
                .iter()
                .any(|(_, q)| matches!(q, Query::Task { .. })),
            "deferred task refresh did not run after the draft was discarded: {:?}",
            describe(&app)
        );
    }

    #[test]
    fn foreground_tab_change_preserves_the_previous_task_refresh() {
        let mut app = ready();
        app.open().unwrap();
        respond(
            &mut app,
            json!({"record":record("Before"),"page":{"items":[]}}),
        );
        app.inspector_action(app::InspectorAction::OpenPeer(json!({"id":"T2"})))
            .unwrap();
        eprintln!("after peer: {:?}", describe(&app));
        let peer = json!({"project":PROJECT,"id":"T2","title":"Peer","revision":1,"status":"open","parent":null});
        respond(&mut app, json!({"record":peer,"page":{"items":[]}}));
        change(&mut app, 7);
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
            vec![],
        );
        eprintln!("after overview: {:?}", describe(&app));
        if matches!(app.requests.last(), Some((_, Query::Operation { name, .. })) if name == "task_list")
        {
            respond(
                &mut app,
                json!({"items":[record("After")],"next_cursor":null}),
            );
        }
        app.refresh_if_changed();
        eprintln!("live refresh queued: {:?}", describe(&app));
        let (stale_id, query) = app.requests.pop().unwrap();
        assert!(matches!(&query, Query::Task { id: task_id, .. } if task_id == "T1"));
        // The owner switches the tab of the open task while the refresh of the task below is in flight.
        press(&mut app, KeyCode::Tab);
        eprintln!("after tab: {:?}", describe(&app));
        app.accept(
            stale_id,
            Ok(Reply::Data(
                json!({"record":record("After"),"page":{"items":[]}}),
            )),
        );
        app.refresh_if_changed();
        eprintln!("after tab reply: {:?}", describe(&app));
        while let Some((id, query)) = app.requests.pop() {
            if let Query::Task { id: task_id, .. } = &query {
                let data = if task_id == "T1" {
                    record("After")
                } else {
                    peer.clone()
                };
                app.accept(
                    id,
                    Ok(Reply::Data(json!({"record":data,"page":{"items":[]}}))),
                );
                app.refresh_if_changed();
            }
        }
        press(&mut app, KeyCode::Esc);
        app.refresh_if_changed();
        eprintln!("after esc: {:?}", describe(&app));
        assert_eq!(
            app.inspector.as_ref().unwrap().record["title"],
            "After",
            "task below kept the pre-change record and nothing re-queued it: {:?}",
            describe(&app)
        );
    }

    #[test]
    fn badge_never_draws_without_its_tab() {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT,"attention":16}],"counts":{"attention":16,"open_decisions":15,"blocked":0}}),
            vec![
                json!({"state":"waiting","project":PROJECT,"task_id":"T9","title":"Wait","wait":{"key":"k"}}),
            ],
        );
        let mut failures = Vec::new();
        for width in 28..=200 {
            let (screen, _) = render(&mut app, width, 24);
            let top = screen.lines().nth(1).unwrap().to_owned();
            if top.contains("16") && !top.contains("Needs you 16") {
                failures.push(format!("{width}: {top:?}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn form_footer_prioritizes_cancel_before_the_code_hint() {
        let mut app = refused_register_form();
        press(&mut app, KeyCode::Tab);
        press(&mut app, KeyCode::Tab);
        let hints: Vec<_> = bindings::hints(&app).iter().map(|b| b.chord).collect();
        eprintln!("hints: {hints:?}");
        for width in [40u16, 50, 60] {
            let (screen, _) = render(&mut app, width, 24);
            let footer = footer_row(&screen);
            eprintln!("{width}: {footer}");
            assert_eq!(footer.contains("tab next field"), width >= 60, "{footer}");
            assert!(footer.contains("esc cancel"), "{footer}");
        }
        assert_eq!(
            hints,
            ["ctrl-s", "tab", "esc", "i", "?"],
            "6.5 order: ctrl-s, tab, ←→, esc, i details, ? keys"
        );
    }
    #[test]
    fn confirmation_is_the_topmost_layer_for_task_keys() {
        let mut app = ready();
        app.project(PROJECT.into());
        let root = json!({"project":PROJECT,"id":"T1","title":"Inspect source","parent":null,"revision":4});
        respond(&mut app, json!({"items":[root]}));
        app.open().unwrap();
        respond(
            &mut app,
            json!({"record":root,"page":{"items":[{"id":"Q1","title":"Choose a lamp"}]},"work":{"links":{"items":[{"source":"T1","target":"T2","relation":"block"}]}}}),
        );
        let task = app.inspector.as_mut().unwrap();
        let index = task
            .actions()
            .position(|action| matches!(action, app::InspectorAction::Link(_)))
            .unwrap();
        task.index = index;
        task.work_selected = true;
        press(&mut app, KeyCode::Char('u'));
        assert!(app.top_layer() == app::Layer::RemoveLink);
        press(&mut app, KeyCode::Char('a'));
        assert_eq!(app.top_layer(), app::Layer::RemoveLink);
        assert!(!app.has_layer(app::Layer::Actions) && app.requests.is_empty());
        assert!(render(&mut app, 120, 24).0.contains("Remove this link?"));
        press(&mut app, KeyCode::Enter);
        let (_, args) = take_tool(&mut app, "task_unlink");
        assert_eq!(args["targets"], json!(["T2"]));
        assert_eq!(args["if_revision"], 4);
        assert!(args["request_key"].is_string());
    }

    #[test]
    fn closing_the_task_layer_preserves_the_list_refresh() {
        let mut app = ready();
        app.open().unwrap();
        respond(
            &mut app,
            json!({"record":record("Before"),"page":{"items":[]}}),
        );
        change(&mut app, 7);
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
            vec![],
        );
        let (list, _) = take_tool(&mut app, "task_list");
        press(&mut app, KeyCode::Esc);
        assert!(app.inspector.is_none());
        app.accept(
            list,
            Ok(Reply::Data(
                json!({"items":[record("After")],"next_cursor":null}),
            )),
        );
        app.refresh_if_changed();
        eprintln!(
            "after esc: {:?} rows={:?}",
            describe(&app),
            app.rows
                .iter()
                .map(|r| r["title"].clone())
                .collect::<Vec<_>>()
        );
        assert!(
            app.rows.iter().any(|row| row["title"] == "After")
                || app.requests.iter().any(
                    |(_, q)| matches!(q, Query::Operation { name, .. } if name == "task_list")
                ),
            "list refresh was cancelled by esc and never re-queued"
        );
    }
}

#[test]
fn only_the_top_layer_dispatches_keys() {
    use app::Layer;
    let mut app = ready();
    let navigation = KeyCode::Char('1');
    let initial_view = app.loc.view.clone();
    for (view, layer) in [
        (View::Decision, Layer::Decision),
        (View::HistoryEvent, Layer::Detail),
    ] {
        app.set_view(view.clone());
        assert_eq!(app.top_layer(), layer);
        press(&mut app, KeyCode::Char('P'));
        assert!(app.loc.view == view);
        assert_eq!(app.top_layer(), layer);
    }
    app.set_view(initial_view);
    app.open().unwrap();
    let task = json!({"id":"T1","project":PROJECT,"title":"Inspect source","status":"in-progress"});
    respond(&mut app, json!({"record":task,"page":{"items":[]}}));
    assert_eq!(app.top_layer(), Layer::Task);
    press(&mut app, KeyCode::Char('P'));
    assert_eq!(app.top_layer(), Layer::Task);
    press(&mut app, KeyCode::Char('a'));
    assert_eq!(app.top_layer(), Layer::Actions);
    press(&mut app, navigation);
    press(&mut app, KeyCode::Tab);
    assert!(app.requests.is_empty());
    app.confirm_remove_link(json!({"source":"T1","target":"T2","relation":"relate"}));
    assert_eq!(app.top_layer(), Layer::RemoveLink);
    press(&mut app, KeyCode::Char('e'));
    assert!(app.requests.is_empty());
    press(&mut app, KeyCode::Char('?'));
    assert_eq!(app.top_layer(), Layer::Keys);
    press(&mut app, KeyCode::Enter);
    assert!(app.requests.is_empty());
    for layer in [
        Layer::RemoveLink,
        Layer::Actions,
        Layer::Task,
        Layer::Browse,
    ] {
        press(&mut app, KeyCode::Esc);
        assert_eq!(app.top_layer(), layer);
    }

    press(&mut app, KeyCode::Char('P'));
    assert_eq!(app.top_layer(), Layer::Projects);
    press(&mut app, navigation);
    assert_eq!(app.top_layer(), Layer::Projects);
    press(&mut app, KeyCode::Char('R'));
    assert_eq!(app.top_layer(), Layer::Form);
    press(&mut app, navigation);
    assert!(matches!(&app.mode, Mode::Form(form) if form.fields[0].input.value.ends_with('1')));
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Discard);
    paste(&mut app, "unhandled");
    assert!(
        matches!(&app.mode, Mode::Form(form) if !form.fields[0].input.value.contains("unhandled"))
    );
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.top_layer(), Layer::Browse);
    press(&mut app, KeyCode::Char('/'));
    assert_eq!(app.top_layer(), Layer::Search);
    press(&mut app, navigation);
    assert_eq!(app.search.as_ref().unwrap().editor.value, "1");
    press(&mut app, KeyCode::Esc);

    review_first_option(&mut app);
    assert_eq!(app.top_layer(), Layer::Review);
    press(&mut app, KeyCode::Char('?'));
    assert_eq!(app.review().form.fields[0].input.value, "?");
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Discard);
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.top_layer(), Layer::Decision);
}

#[test]
fn narrow_top_bar_keeps_the_active_view() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(&mut app, json!({"events":[]}));
    let (timeline, _) = render(&mut app, 28, 24);
    assert!(timeline.lines().nth(1).unwrap().contains("Timeline"));
}

#[test]
fn scope_bar_truncates_long_project_names_before_badges() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let project = format!("/work/Harbour{}", "川🚢".repeat(16));
    overview_reply(
        &mut app,
        json!({"projects": [
        {"project":PROJECT,"key":"ALP","open_decisions":3,"attention":3},
        {"project":project,"key":"鍵".repeat(20),"open_decisions":54,"attention":54}
    ],"counts":{"attention":57,"open_decisions":57,"blocked":0,"open_tasks":12}}),
        vec![],
    );
    let (screen, _) = render(&mut app, 120, 24);
    let scope = screen.lines().next().unwrap();
    assert!(
        scope.contains("[All Projects]")
            && scope.contains("(3)")
            && scope.contains("…(54)")
            && scope.contains("⇥ project"),
        "{scope}"
    );
}

mod shell_review {
    use super::*;

    fn open_task(app: &mut App) {
        press(app, KeyCode::Enter);
        respond(
            app,
            json!({"record":{"id":"T1","project":PROJECT,"title":"Commission the lantern","status":"planned"},"page":{"items":[]}}),
        );
    }

    fn task_tabs() -> Vec<(&'static str, App)> {
        use app::TaskTab::*;
        [Work, Decisions, Files, Log, Timeline].into_iter().map(|tab| {
            let mut app = ready();
            open_task(&mut app);
            let task = app.inspector.as_mut().unwrap();
            task.tab = tab;task.work_selected=true;
            task.questions = match tab {
                Work | Decisions => vec![json!({"id":"Q2","title":"Choose a lens","resolution":"open"})],
                Timeline => vec![json!({"type":"created","task_id":"T1","task_title":"Inspect lamp","recorded_at":"2026-12-17T00:00:00Z"})],
                Log => vec![json!({"event_id":"E1","type":"log","text":"Inspect lamp","recorded_at":"2026-12-17T00:00:00Z"})],
                Files => vec![json!({"id":"A1","name":"lamp.txt","path":"lamp.txt"})],
                Flow => unreachable!(),
            };
            assert!(task.selected_action().is_some(), "{}", tab.label());
            (tab.label(), app)
        }).collect()
    }

    #[test]
    fn overlays_keep_selection_within_their_rect_in_every_view() {
        let now = jiff::Timestamp::UNIX_EPOCH;
        for (width, height) in [(80, 24), (120, 40)] {
            let views = selection_views().into_iter().chain(task_tabs());
            for (view, mut app) in views {
                let task_layer = app
                    .inspector
                    .as_ref()
                    .is_some_and(|task| task.tab == app::TaskTab::Work);
                let (before, _) = render_buffer(&mut app, width, height, now);
                assert!(
                    before
                        .content()
                        .iter()
                        .any(|cell| cell.symbol() == theme::SELECTION_BAR),
                    "{view} at {width}x{height} needs a selected row"
                );
                // Keep the popup open across a resize and exercise it over every content layer.
                app.toggle_projects();
                assert_eq!(app.top_layer(), Layer::Projects);
                let (popup, _) = render_buffer(&mut app, width, height, now);
                assert_selection_is_inside_overlay(&popup, Rect::new(0, 1, 32, height - 2));
                press(&mut app, KeyCode::Esc);

                if task_layer {
                    press(&mut app, KeyCode::Char('a'));
                    assert_eq!(app.top_layer(), Layer::Actions);
                    let (actions, _) = render_buffer(&mut app, width, height, now);
                    let panel = modal_rect(&actions, "Actions");
                    assert_selection_is_inside_overlay(&actions, panel);
                }
            }
        }
    }

    #[test]
    fn task_work_without_selectable_rows_has_no_selection_fill() {
        use ratatui::style::Modifier;

        let mut app = ready();
        press(&mut app, KeyCode::Enter);
        respond(
            &mut app,
            json!({"record":{"id":"T1","project":PROJECT,"title":"Commission the lantern",
                "status":"closed","archived":true},"page":{"items":[]}}),
        );
        let inspector = app.inspector.as_ref().unwrap();
        assert!(inspector.tab == app::TaskTab::Work && inspector.selected_action().is_none());

        for (width, height) in [(80, 24), (120, 40)] {
            let (buffer, _) = render_buffer(&mut app, width, height, jiff::Timestamp::UNIX_EPOCH);
            assert!(
                buffer
                    .content
                    .iter()
                    .skip(usize::from(buffer.area.width) * 3)
                    .all(|cell| !cell.modifier.contains(Modifier::REVERSED))
            );
        }
    }

    #[test]
    fn actions_menu_keeps_selection_out_of_task() {
        let now = jiff::Timestamp::UNIX_EPOCH;
        for (width, height) in [(80, 24), (120, 40), (160, 40)] {
            let mut app = ready();
            open_task(&mut app);
            app.inspector.as_mut().unwrap().questions = vec![
                json!({"id":"Q1","title":"Choose a lamp","resolution":"open"}),
                json!({"id":"Q2","title":"Choose a lens","resolution":"open"}),
            ];
            for selection in [KeyCode::Home, KeyCode::End] {
                press(&mut app, selection);
                let (before, _) = render_buffer(&mut app, width, height, now);
                assert!(
                    before
                        .content
                        .iter()
                        .any(|cell| cell.symbol() == theme::SELECTION_BAR)
                );

                press(&mut app, KeyCode::Char('a'));
                assert_eq!(app.top_layer(), Layer::Actions);
                let (with_menu, _) = render_buffer(&mut app, width, height, now);
                let panel = modal_rect(&with_menu, "Actions");
                assert_selection_is_inside_overlay(&with_menu, panel);
                press(&mut app, KeyCode::Esc);
            }
        }
    }

    #[test]
    fn actions_menu_preserves_task_cells_outside_the_panel() {
        let mut app = ready();
        open_task(&mut app);
        app.inspector.as_mut().unwrap().record["title"] =
            json!("Release the harbour beacon safely");
        press(&mut app, KeyCode::End);
        let now = jiff::Timestamp::UNIX_EPOCH;
        let height = 24;
        for width in [80, 40, 49, 120, 160] {
            let (before, _) = render_buffer(&mut app, width, height, now);
            press(&mut app, KeyCode::Char('a'));
            let (with_menu, hits) = render_buffer(&mut app, width, height, now);
            let panel = modal_rect(&with_menu, "Actions");
            assert_eq!((panel.x + panel.width / 2).abs_diff(width / 2), 0);
            for (rect, hit) in hits {
                if matches!(hit, Hit::Menu(_)) {
                    assert!(
                        panel.contains((rect.x, rect.y).into())
                            && rect.right() < panel.right()
                            && rect.bottom() < panel.bottom()
                    );
                }
            }
            let mut undimmed = with_menu.clone();
            for y in 0..height - 1 {
                for x in 0..width {
                    if !panel.contains((x, y).into()) {
                        let cell = &mut undimmed[(x, y)];
                        assert!(cell.modifier.contains(ratatui::style::Modifier::DIM));
                        if !before[(x, y)]
                            .modifier
                            .contains(ratatui::style::Modifier::DIM)
                        {
                            cell.modifier.remove(ratatui::style::Modifier::DIM);
                        }
                        assert_overlay_preserves_cell(&before, &undimmed, x, y);
                    }
                }
            }
            press(&mut app, KeyCode::Esc);
            assert_eq!(render_buffer(&mut app, width, height, now).0, before);
        }
    }

    #[test]
    fn retry_while_offline_with_the_task_layer_open() {
        let mut app = ready();
        open_task(&mut app);
        app.changed(changes::Update::Offline("disconnected".into()));
        let (screen, _) = render(&mut app, 120, 24);
        press(&mut app, KeyCode::Char('r'));
        app.refresh_if_changed();
        assert!(
            footer_row(&screen).contains("r retry")
                && matches!(app.requests.as_slice(), [(_, Query::Overview { .. })]),
            "{screen}"
        );
    }

    #[test]
    fn narrow_offline_task_footer_prioritizes_retry() {
        let mut app = ready();
        open_task(&mut app);
        app.changed(changes::Update::Offline("disconnected".into()));
        let (screen, _) = render(&mut app, 40, 12);
        let footer = footer_row(&screen);
        assert_eq!(footer.trim(), "←/esc close · r retry · ? keys", "{screen}");
        press(&mut app, KeyCode::Char('r'));
        app.refresh_if_changed();
        assert!(matches!(
            app.requests.as_slice(),
            [(_, Query::Overview { .. })]
        ));
    }

    #[test]
    fn offline_footer_draws_only_complete_status() {
        let mut app = ready();
        open_task(&mut app);
        app.changed(changes::Update::Offline("disconnected".into()));
        let status = "At the first screen. Press ? for keys.";
        app.status = status.into();

        for width in [40, 41, 60] {
            let (screen, _) = render(&mut app, width, 24);
            let footer = footer_row(&screen).trim_end();
            assert!(footer.ends_with("r retry · ? keys"), "{width}: {footer}");
        }

        press(&mut app, KeyCode::Esc);
        app.status = status.into();
        for width in [40, 41, 60] {
            let (screen, _) = render(&mut app, width, 24);
            let footer = footer_row(&screen);
            let (hints, status_text) = footer.split_once("? keys").unwrap();
            assert!(hints.ends_with("r retry · "), "{width}: {footer}");
            let expected = "";
            assert_eq!(status_text.trim(), expected, "{width}: {footer}");
            assert!(
                expected.is_empty() || status_text.starts_with(' '),
                "{width}: {footer}"
            );
        }
    }

    #[test]
    fn offline_footer_is_not_overwritten_by_task_body_on_short_terminals() {
        let mut app = ready();
        press(&mut app, KeyCode::Enter);
        respond(
            &mut app,
            json!({"record":{"id":"T1","project":PROJECT,"title":"Release the harbour beacon",
                "status":"in-progress","next":"Verify the light sequence.",
                "assignee":"Harbour engineer","updated_at":"2026-12-17T00:00:00Z",
                "pending_decision":{"id":"Q-9","title":"Which lamp supplier for berth 1?",
                    "asker":{"kind":"owner"},"created_at":"2026-12-17T00:00:00Z"}},
                "decisions":{"items":[]}}),
        );
        app.changed(changes::Update::Offline("disconnected".into()));

        for height in [12, 14] {
            let (screen, _) = render(&mut app, 40, height);
            assert_eq!(screen.lines().count(), height as usize);
            assert!(screen.lines().all(|row| row.chars().count() <= 40));
            assert!(screen.contains("Ori daemon is not reachable."));
            assert_eq!(
                footer_row(&screen).trim_end(),
                " ←/esc close · r retry · ? keys",
                "{height}: {screen}"
            );
        }
    }

    fn assert_short_offline_render(name: &str, app: &mut App, height: u16) {
        app.changed(changes::Update::Offline("disconnected".into()));
        let (short, _) = render(app, 40, height);
        let (tall, _) = render(app, 40, 40);
        assert_eq!(
            short.lines().last(),
            tall.lines().last(),
            "{name} at 40x{height}"
        );
        assert_eq!(short.lines().count(), height as usize);
        assert!(short.lines().all(|line| line.chars().count() <= 40));
        let (_, hits) = render(app, 40, height);
        assert!(
            hits.iter()
                .all(|(rect, _)| !rect.is_empty() && rect.right() <= 40 && rect.bottom() <= height),
            "{name} {short}"
        );
    }

    #[test]
    fn offline_views_and_layers_fit_on_a_40_by_12_terminal() {
        let mut popup = ready();
        popup.toggle_projects();
        let mut actions = ready();
        open_task(&mut actions);
        press(&mut actions, KeyCode::Char('a'));
        let mut search = ready();
        search.open_search();
        let mut keys = ready();
        keys.set_keys(Some(usize::MAX));
        let mut review = ready();
        review_first_option(&mut review);
        let mut form = ready();
        press(&mut form, KeyCode::Char('R'));
        let mut discard = ready();
        press(&mut discard, KeyCode::Char('R'));
        paste(&mut discard, "/work/Other");
        press(&mut discard, KeyCode::Esc);
        assert_eq!(discard.top_layer(), Layer::Discard);
        let mut remove_link = ready();
        open_task(&mut remove_link);
        remove_link.confirm_remove_link(json!({"source":"T1","target":"T2","relation":"relate"}));
        let layers = [
            ("Projects popup", popup),
            ("Actions menu", actions),
            ("Search input", search),
            ("Keys", keys),
            ("Decision review", review),
            ("Register form", form),
            ("Discard confirmation", discard),
            ("Remove link confirmation", remove_link),
        ];
        for (name, mut app) in selection_views()
            .into_iter()
            .chain(task_tabs())
            .chain(layers)
        {
            assert_short_offline_render(name, &mut app, 12);
        }
    }

    #[test]
    fn offline_search_settings_stay_above_the_footer_at_minimum_height() {
        let mut app = ready();
        app.open_search();
        assert_short_offline_render("Search input", &mut app, 9);
    }

    #[test]
    fn offline_project_popup_stays_above_the_footer_at_ten_rows() {
        let mut app = ready();
        app.toggle_projects();
        app.changed(changes::Update::Offline("disconnected".into()));
        let now = jiff::Timestamp::UNIX_EPOCH;
        let (short, _) = render_buffer(&mut app, 40, 10, now);
        let (tall, _) = render_buffer(&mut app, 40, 40, now);
        assert_eq!(&short.content()[9 * 40..], &tall.content()[39 * 40..]);
    }

    #[test]
    fn sidebar_shortened_by_a_read_error_does_not_put_project_hits_in_the_footer() {
        let mut app = ready();
        app.overview_error =
            Some("Cannot read the overview\nTry again\nThird line\nFourth line\nFifth line".into());
        let (_, hits) = render(&mut app, 120, 9);
        assert!(
            hits.iter()
                .filter(|(_, hit)| matches!(
                    hit,
                    Hit::Cmd(Command::Navigate(Navigation::Projects(
                        ProjectSegment::Registered
                    )))
                ))
                .all(|(rect, _)| rect.bottom() <= 8)
        );
    }

    #[test]
    fn needs_you_toast_temporarily_replaces_retry_hint() {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({"projects":[
                {"project":PROJECT,"error":{"code":"project_unavailable",
                    "message":"Cannot read Alpha.","fix":"Restore access."}},
                {"project":"/work/Beta","attention":0}
            ],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
            vec![],
        );

        let (before, _) = render(&mut app, 80, 24);
        assert!(before.contains("Cannot read Alpha."));
        assert!(footer_row(&before).contains("r retry"));

        app.toast("Registered Beta");
        let (during, _) = render(&mut app, 80, 24);
        assert_eq!(footer_row(&during).trim(), "✓ Registered Beta");

        app.toast.as_mut().unwrap().expires = std::time::Instant::now();
        let (after, _) = render(&mut app, 80, 24);
        assert_eq!(after.lines().last(), before.lines().last());
    }

    #[test]
    fn narrow_inspector_draws_the_task_title_once() {
        let mut app = ready();
        app.rows[0] =
            json!({"id":"BCN-T-3","project":PROJECT,"title":"Release the harbour beacon"});
        press(&mut app, KeyCode::Enter);
        respond(
            &mut app,
            json!({"record":{"id":"BCN-T-3","project":PROJECT,
            "title":"Release the harbour beacon","status":"in-progress"},"page":{"items":[]}}),
        );
        for (width, height) in [(40, 16), (80, 24)] {
            let (screen, _) = render(&mut app, width, height);
            assert_eq!(
                screen
                    .replace("In progress", "")
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .matches("Release the harbour beacon")
                    .count(),
                1,
                "{screen}"
            );
            assert_eq!(screen.matches("BCN-T-3").count(), 1, "{screen}");
        }
    }

    #[test]
    fn offline_retry_respects_form_text_focus_and_keeps_the_draft() {
        let mut app = refused_register_form();
        app.changed(changes::Update::Offline("disconnected".into()));
        press(&mut app, KeyCode::Char('r'));
        assert!(app.requests.is_empty());
        press(&mut app, KeyCode::Tab);
        press(&mut app, KeyCode::Tab);
        assert!(
            render(&mut app, 120, 24)
                .0
                .lines()
                .last()
                .unwrap()
                .contains("r retry")
        );
        press(&mut app, KeyCode::Char('r'));
        app.refresh_if_changed();
        assert!(matches!(
            app.requests.as_slice(),
            [(_, Query::Overview { .. })]
        ));
        assert!(
            matches!(&app.mode, Mode::Form(form) if form.fields[0].input.value == "absent-projectr")
        );
    }

    #[test]
    fn discarding_refused_register_clears_the_error_and_shows_a_toast() {
        let mut app = refused_register_form();
        press(&mut app, KeyCode::Esc);
        press(&mut app, KeyCode::Enter);
        let (screen, _) = render(&mut app, 80, 24);
        assert!(
            !app.error && footer_row(&screen).contains("✓ Draft discarded"),
            "{screen}"
        );
        press(&mut app, KeyCode::Char('p'));
        press(&mut app, KeyCode::Esc);
        assert!(
            !render(&mut app, 80, 24)
                .0
                .lines()
                .nth(1)
                .unwrap()
                .contains("Draft discarded")
        );
    }

    #[test]
    fn narrow_top_bar_preserves_the_needs_you_badge() {
        let zone = jiff::tz::TimeZone::posix("EET-2EEST,M3.5.0/3,M10.5.0/4").unwrap();
        let mut app = App::new(Start::Workspace, zone);
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT,"attention":16}],"counts":{"attention":16,"open_decisions":16,"blocked":0}}),
            vec![],
        );
        let missing = [40, 60]
            .into_iter()
            .filter_map(|width| {
                let (screen, _) = render(&mut app, width, 24);
                let top = screen.lines().nth(1).unwrap();
                (!top.contains("Needs you 16")).then(|| top.to_owned())
            })
            .collect::<Vec<_>>();
        assert!(missing.is_empty(), "{missing:?}");
    }

    #[test]
    fn search_result_task_has_its_own_footer() {
        let mut app = ready();
        find(&mut app, "Commission the lantern");
        respond(
            &mut app,
            json!({"items":[{"project":PROJECT,"task_id":"T1",
            "task_title":"Commission the lantern","field":"title","snippet":"Commission the lantern"}]}),
        );
        assert!(
            render(&mut app, 80, 24)
                .0
                .lines()
                .last()
                .unwrap()
                .contains("1 match")
        );
        open_task(&mut app);
        let (screen, _) = render(&mut app, 80, 24);
        let footer = footer_row(&screen);
        assert!(
            footer.contains("esc close") && !footer.contains("0 files"),
            "{footer}"
        );
    }

    #[test]
    fn all_tasks_keeps_the_status_chip_whole_with_a_long_project_key() {
        let mut app = ready();
        press(&mut app, KeyCode::Char('4'));
        let id = format!("{}-T-4", "A".repeat(60));
        respond(
            &mut app,
            json!({"items":[{"project":PROJECT,"id":id,"title":"Harbour beacon","status":"planned"}]}),
        );
        for width in [80, 50] {
            let (screen, _) = render(&mut app, width, 24);
            let row = screen
                .lines()
                .find(|line| line.contains("AAAA"))
                .expect("task row");
            assert!(
                row.contains("AAAA…") && row.trim_end().ends_with("Planned"),
                "{width}: {row}"
            );
        }
    }

    #[test]
    fn form_footer_drops_whole_hints_in_priority_order() {
        let mut app = refused_register_form();
        press(&mut app, KeyCode::Tab);
        press(&mut app, KeyCode::Tab);
        let (screen, hits) = render(&mut app, 40, 24);
        let labels = hits
            .iter()
            .filter_map(|(_, hit)| match hit {
                Hit::Binding(binding) => Some(binding.label),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(labels, ["register", "cancel", "keys"], "{screen}");
    }

    #[test]
    fn keys_layer_layout_at_120x40_and_40x12() {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT,"attention":16}],"counts":{"attention":16,"open_decisions":16,"blocked":0}}),
            vec![],
        );
        press(&mut app, KeyCode::Char('?'));
        let (wide, _) = render(&mut app, 120, 40);
        press(&mut app, KeyCode::Home);
        let (narrow, _) = render(&mut app, 40, 12);
        for (size, screen) in [("120x40", &wide), ("40x12", &narrow)] {
            println!(
                "{size}\n{}\n",
                screen
                    .lines()
                    .map(str::trim_end)
                    .collect::<Vec<_>>()
                    .join("\n")
            );
        }
        for (width, columns) in [(120, 2), (160, 3)] {
            let screen = render(&mut app, width, 40).0;
            assert!(!screen.contains("more rows"), "{screen}");
            assert!(
                screen.lines().any(|line| line.contains("Views")
                    && line.contains(if columns == 2 {
                        "More"
                    } else {
                        "Forms and confirm"
                    })),
                "{screen}"
            );
            for (title, keys) in bindings::KEYS_HELP {
                assert!(screen.contains(title));
                for (chord, label) in *keys {
                    assert!(
                        screen.contains(chord) && screen.contains(label),
                        "{chord} {label} {screen}"
                    );
                }
            }
        }
        assert!(narrow.contains("more rows") && wide.contains("ctrl-s"));
        for (w, h) in [(28, 9), (80, 24)] {
            assert!(render(&mut app, w, h).0.contains("more rows"));
            press(&mut app, KeyCode::End);
            assert!(render(&mut app, w, h).0.contains("ctrl-c"));
            press(&mut app, KeyCode::Home);
        }
    }

    #[test]
    fn keys_layer_includes_more_project_tasks_and_project_files() {
        let mut app = ready();
        press(&mut app, KeyCode::Char('?'));
        let (screen, _) = render(&mut app, 90, 120);
        for label in ["load more", "project tasks, files"] {
            assert!(screen.contains(label), "{label} omitted");
        }
    }

    #[test]
    fn keys_layer_includes_more_navigation_and_file_actions() {
        let mut app = ready();
        press(&mut app, KeyCode::Char('?'));
        let (screen, _) = render(&mut app, 90, 120);
        let screen = panel_text(&screen, "Keys");
        for label in ["load more", "project tasks, files"] {
            assert!(screen.contains(label), "{label} omitted");
        }
        for (chord, label) in [("s", "save a copy (file)"), ("o", "open owner")] {
            assert!(
                screen.lines().any(|line| line
                    .trim()
                    .split_once(' ')
                    .is_some_and(|(key, text)| key == chord && text.trim_start() == label)),
                "{chord} {label} omitted"
            );
        }
    }

    #[test]
    fn keys_layer_shows_every_bound_chord_at_most_once_per_group() {
        let expected = bindings::BINDING_TABLES
            .iter()
            .flat_map(|table| table.iter())
            // Combined arrow hints are also used by individual directional bindings.
            .map(|binding| match binding.key {
                KeyCode::Up => "↑",
                KeyCode::Down => "↓",
                KeyCode::Left => "←",
                KeyCode::Right => "→",
                _ => binding.chord,
            })
            .collect::<std::collections::BTreeSet<_>>();
        let mut actual = std::collections::BTreeSet::new();

        let mut app = ready();
        press(&mut app, KeyCode::Char('?'));
        let (screen, _) = render(&mut app, 90, 120);
        let screen = panel_text(&screen, "Keys");
        let rows = screen
            .lines()
            .filter_map(|line| {
                line.strip_prefix("    ")?
                    .trim_end()
                    .split_once("  ")
                    .map(|(chord, label)| (chord, label.trim_start()))
            })
            .collect::<Vec<_>>();
        let mut group = std::collections::BTreeSet::new();
        for line in screen.lines() {
            let heading = line.strip_prefix("  ").is_some_and(|rest| {
                !rest.starts_with(' ')
                    && !rest.is_empty()
                    && rest != "Keys"
                    && !rest.starts_with(['↓', '↑'])
            });
            if heading {
                group.clear();
            }
            let Some((chord, _)) = line
                .strip_prefix("    ")
                .and_then(|row| row.trim_end().split_once("  "))
            else {
                continue;
            };
            for token in chord.split_whitespace() {
                let chords = match token {
                    "↑↓" => &["↑", "↓"][..],
                    "←→" => &["←", "→"][..],
                    _ => std::slice::from_ref(&token),
                };
                for &key in chords {
                    assert!(group.insert(key), "duplicate key {key} within a group");
                    actual.insert(key);
                }
            }
        }
        assert_eq!(actual, expected);
        assert_eq!(
            rows,
            bindings::KEYS_HELP
                .iter()
                .flat_map(|(_, entries)| entries.iter().copied())
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn history_detail_age_advances_on_redraw() {
        let mut app = ready();
        open_task(&mut app);
        let event = json!({"event_id":"E1","type":"status","new_status":"planned",
            "project":PROJECT,"task_id":"T1","recorded_at":"1970-01-01T00:00:00Z"});
        app.inspector.as_mut().unwrap().work = json!({"history":{"events":[event]}});
        press(&mut app, KeyCode::Home);
        press(&mut app, KeyCode::Char('i'));
        respond(&mut app, event);
        let (initial, _) = render(&mut app, 120, 24);
        let (later, _) = render_at(&mut app, 120, 24, "1970-01-01T00:06:00Z".parse().unwrap());
        assert!(
            initial.contains("just now") && later.contains("6 min ago"),
            "{later}"
        );
    }

    #[test]
    fn response_detail_age_advances_on_redraw() {
        let mut app = ready();
        app.set_view(View::HistoryEvent);
        app.loc.owner = json!({"event_id":"E1","type":"status","new_status":"planned",
            "project":PROJECT,"task_id":"T1","recorded_at":"1970-01-01T00:00:00Z"});
        app.load(false);
        let (initial, _) = render(&mut app, 120, 24);
        let (later, _) = render_at(&mut app, 120, 24, "1970-01-01T00:06:00Z".parse().unwrap());
        assert!(
            initial.contains("just now") && later.contains("6 min ago"),
            "{later}"
        );
    }
}

#[test]
fn offline_all_flows_waits_for_overview() {
    let mut app = offline_start();
    press(&mut app, KeyCode::Char('5'));
    assert!(render(&mut app, 80, 24).0.contains("No data loaded yet."));
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::Overview { .. })]
    ));
}

#[test]
fn offline_browse_does_not_claim_empty_results() {
    let mut app = offline_start();
    for digit in '1'..='6' {
        press(&mut app, KeyCode::Char(digit));
        let screen = render(&mut app, 120, 40).0;
        let title = [
            "Needs you",
            "Open decisions",
            "Timeline",
            "All tasks",
            "All flows",
            "All projects",
        ][digit.to_digit(10).unwrap() as usize - 1];
        assert!(
            screen.lines().any(|l| l.trim() == title),
            "{digit} {screen}"
        );
        assert!(screen.contains("No data loaded yet."), "{screen}");
        for empty in [
            "No projects",
            "No open tasks",
            "No decisions",
            "Nothing needs",
            "No events",
            "No flows",
            "No changes",
        ] {
            assert!(!screen.contains(empty), "{digit} {screen}");
        }
    }
}

#[test]
fn keys_render_while_first_requests_are_pending() {
    for start in [Start::Workspace, Start::Project(PROJECT.into())] {
        let mut app = App::new(start, jiff::tz::TimeZone::UTC);
        for key in ['R', '/', '?'] {
            press(&mut app, KeyCode::Char(key));
            render(&mut app, 80, 24);
            press(&mut app, KeyCode::Esc);
        }
        for key in '1'..='6' {
            press(&mut app, KeyCode::Char(key));
            for code in [
                KeyCode::Tab,
                KeyCode::BackTab,
                KeyCode::Down,
                KeyCode::Right,
                KeyCode::Enter,
            ] {
                press(&mut app, code);
                render(&mut app, 80, 24);
            }
        }
    }
    let mut app = ready();
    press(&mut app, KeyCode::Enter);
    for code in [
        KeyCode::Tab,
        KeyCode::BackTab,
        KeyCode::Down,
        KeyCode::Right,
    ] {
        press(&mut app, code);
        render(&mut app, 120, 40);
    }
}
#[test]
fn review_owner() {
    assert_eq!(app::author_label(&json!({"kind":"owner"})), "You");
}
#[test]
fn recheck_multiline_hits() {
    for (view, rows, index) in [
        (
            app::View::Projects(ProjectSegment::Registered),
            vec![project_row(PROJECT)],
            0,
        ),
        (
            app::View::AllFlows(app::FlowSegment::Active),
            vec![
                json!({"task_id":"A","project":PROJECT,"state":"running"}),
                json!({"task_id":"B","project":PROJECT,"state":"running","budget":{"used":1,"open":0,"cap":2}}),
            ],
            1,
        ),
        (
            app::View::ProjectFiles,
            vec![json!({"id":"F","name":"test","project":PROJECT})],
            0,
        ),
    ] {
        let mut app = ready();
        if view != app::View::ProjectFiles {
            app.loc.project = None;
        }
        app.set_view(view);
        app.rows = rows;
        let (_, hits) = render(&mut app, 120, 40);
        let lines = hits
            .iter()
            .filter(|(_, hit)| matches!(hit,Hit::Open(i) if *i==index))
            .map(|(r, _)| r.height)
            .sum::<u16>();
        let expected = if app.loc.view == app::View::ProjectFiles {
            2
        } else {
            1
        };
        assert_eq!(lines, expected, "{}", app.loc.view.title());
    }
}

#[test]
fn terminal_guard_ends_synchronized_update_on_unwind() {
    let mut output = Vec::new();
    let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut guard = TerminalGuard(&mut output);
        let mut terminal = Terminal::with_options(
            CrosstermBackend::new(&mut guard.0),
            ratatui::TerminalOptions {
                viewport: ratatui::Viewport::Fixed(Rect::new(0, 0, 8, 1)),
            },
        )
        .unwrap();
        draw_frame(&mut terminal, |_| panic!("render")).unwrap();
    }));
    assert!(panic.is_err());
    let bytes = String::from_utf8(output).unwrap();
    let (frame, _) = bytes.split_once("\x1b[?1049l").unwrap();
    assert!(
        frame.starts_with("\x1b[?2026h") && frame.contains("\x1b[?2026l"),
        "{frame:?}"
    );
}

#[test]
fn overview_rail_preserves_activity_target_width() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({
            "projects":[{"project":PROJECT,"attention":0}],
            "counts":{"attention":0,"open_decisions":0,"blocked":0},
            "recent":[{"event_id":"E","recorded_at":"2026-12-17T12:34:00Z","author":{"kind":"owner"},"task_id":"T1","title":"Long title ".repeat(8),"type":"updated"}]
        }),
        vec![
            json!({"project":PROJECT,"task_id":"T1","title":"Long title ".repeat(8),"state":"paused"}),
        ],
    );
    let screen = render(&mut app, 160, 40).0;
    let target = screen.lines().find(|l| l.contains("T1 Long")).unwrap();
    assert!(
        target.trim_end().ends_with('…') && target.split_once('│').unwrap().1.chars().count() == 40,
        "{target}"
    );
}

#[test]
fn rail_link_tail() {
    let mut app = ready();
    app.overview.as_mut().unwrap().status["recent"] = json!([duplicate_link()]);
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('1'));
    let screen = render(&mut app, 160, 40).0;
    let row = screen.lines().find(|l| l.contains("BCN-T-33")).unwrap();
    assert!(row.contains("BCN-T-33 duplicated by BCN-T-8"), "{row}");
}

#[test]
fn regression_rail_width() {
    let column = |s: String| {
        s.lines()
            .find_map(|l| l.find("History").map(|i| l[..i].chars().count()))
            .unwrap()
    };
    let short = history_screen(json!([{"type":"created"}]));
    let long = history_screen(
        json!([{"type":"task_link","link":{"source":"T1","target":"T2222222222222222222222222222222222222","relation":"block"}}]),
    );
    assert_eq!(column(short), column(long));
}

#[test]
fn project_shift_tab_reverses_tab() {
    let mut app = ready();
    for (key, scope) in [
        (KeyCode::Tab, Some("/work/Beta")),
        (KeyCode::Tab, None),
        (KeyCode::BackTab, Some("/work/Beta")),
        (KeyCode::BackTab, Some(PROJECT)),
    ] {
        press(&mut app, key);
        assert_eq!(app.loc.project.as_deref(), scope);
        respond(&mut app, json!({"items":[],"next_cursor":null}));
    }
}

#[test]
fn project_segments_and_workspace_segments() {
    for project in [true, false] {
        let mut app = ready();
        if !project {
            press(&mut app, KeyCode::Char('p'));
            press(&mut app, KeyCode::Char('4'));
            respond(&mut app, json!({"items":[]}));
        }
        let next = KeyCode::Char('v');
        let prev = KeyCode::Char('V');

        for (key, index) in [
            (next, 1),
            (next, 2),
            (next, 0),
            (prev, 2),
            (prev, 1),
            (prev, 0),
        ] {
            press(&mut app, key);
            let f = app::TASK_SEGMENTS[index].1;
            assert!(
                app.loc.view
                    == if project {
                        View::Tree(f)
                    } else {
                        View::AllTasks(f)
                    }
            );
            respond(&mut app, json!({"items":[]}));
        }
        press(&mut app, KeyCode::Char('2'));

        for (key, index) in [
            (next, 1),
            (next, 2),
            (next, 0),
            (prev, 2),
            (prev, 1),
            (prev, 0),
        ] {
            respond(&mut app, json!({"items":[]}));
            let text = render(&mut app, 140, 40).0;
            assert!(text.contains("v next segment"), "{text}");

            press(&mut app, key);
            assert!(app.loc.view == View::Inbox(app::DECISION_SEGMENTS[index].1));
        }
    }
}

#[test]
fn overlay_edges() {
    for theme in [
        theme::Theme::Terminal,
        theme::Theme::Light,
        theme::Theme::Dark,
    ] {
        for (w, h) in [(28, 9), (80, 24), (120, 40), (160, 40)] {
            let mut app = ready();
            key(&mut app, KeyEvent::from(KeyCode::Char('P'))).unwrap();
            let (b, _) =
                render_buffer_with_theme(&mut app, w, h, jiff::Timestamp::UNIX_EPOCH, theme);
            assert_eq!(b[(w.min(32) - 1, 3)].symbol(), "│");
            assert_eq!(
                b[(0, 3)].bg,
                theme
                    .palette()
                    .style(theme::Role::Surface)
                    .bg
                    .unwrap_or_default()
            );
            assert!(
                !b[(0, 3)]
                    .modifier
                    .contains(ratatui::style::Modifier::UNDERLINED)
            );
        }
    }
}

#[test]
fn project_navigation_chrome() {
    let mut app = ready();
    app.project_keys.insert(PROJECT.into(), "Alpha".into());
    let text = render(&mut app, 120, 40).0;
    assert!(text.contains("1 Needs you") && text.contains("6 Files"));
    assert!(!text.contains("Alpha  Alpha") && !text.contains("Alpha Alpha"));
    let footer = render(&mut app, 140, 40).0;
    assert!(footer.contains("tab next project") && footer.contains("v next segment"));
    let footer = render(&mut app, 80, 24).0;
    assert!(footer_row(&footer).contains("/ search") && footer_row(&footer).contains(": commands"));
}

#[test]
fn terminal_badge() {
    let mut app = ready();
    app.port = Some(56565);
    app.loc.project = None;
    app.overview.as_mut().unwrap().status["counts"]["open_decisions"] = json!(16);
    app.overview.as_mut().unwrap().status["counts"]["attention"] = json!(16);
    let (b, _) = render_buffer(&mut app, 120, 40, jiff::Timestamp::UNIX_EPOCH);
    let badge = b
        .content
        .iter()
        .find(|c| c.fg == ratatui::style::Color::Magenta)
        .unwrap();
    assert!(badge.modifier.contains(ratatui::style::Modifier::BOLD));
    assert!(!badge.modifier.contains(ratatui::style::Modifier::DIM));
    assert_eq!(b[(1, 1)].symbol(), "1");
}

#[test]
fn resized_views_keep_hits_inside_the_terminal() {
    let mut views = selection_views();
    let mut filters = ready();
    press(&mut filters, KeyCode::Char('3'));
    respond(&mut filters, json!({"items":[]}));
    press(&mut filters, KeyCode::Char('f'));
    views.push(("timeline filters", filters));
    let mut app = ready();
    review_first_option(&mut app);
    views.push(("confirmation", app));
    let mut app = ready();
    press(&mut app, KeyCode::Char('?'));
    views.push(("keys", app));
    let mut app = ready();
    app.set_view(View::History);
    app.loc.owner = json!({"id":"Q1","title":"Which light?"});
    app.rows = vec![json!({"type":"created","event_id":"E1"})];
    press(&mut app, KeyCode::Char('i'));
    views.push(("history details", app));
    let mut app = ready();
    key(&mut app, KeyEvent::from(KeyCode::Char('p'))).unwrap();
    views.push(("picker", app));
    let mut app = ready();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":{"id":"T1","project":PROJECT,"title":"Task"}}),
    );
    press(&mut app, KeyCode::Char('a'));
    views.push(("actions", app));
    let mut app = ready();
    let record = app.selected();
    edit_selected(&mut app);
    respond_to_edit(&mut app, record);
    views.push(("edit", app));
    for (name, mut app) in views {
        for w in [
            28, 29, 32, 40, 79, 80, 99, 100, 109, 110, 120, 139, 140, 150, 160,
        ] {
            for h in [9, 10, 12, 16, 24, 40] {
                let (_, hits) = render(&mut app, w, h);
                for (area, _) in hits {
                    assert!(
                        !area.is_empty() && area.right() <= w && area.bottom() <= h,
                        "{name} {w}x{h} {area:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn shell_roles_and_badge() {
    use ratatui::style::Modifier;
    for theme in THEMES {
        let mut app = ready();
        app.overview.as_mut().unwrap().status["counts"]["open_decisions"] = json!(16);
        app.overview.as_mut().unwrap().status["counts"]["attention"] = json!(16);
        for (view, label) in [
            (View::Tree(app::TaskFilter::Current), "Tasks"),
            (View::AllTasks(app::TaskFilter::Current), "All tasks"),
            (View::AllFlows(app::FlowSegment::Active), "All flows"),
            (View::Projects(ProjectSegment::Registered), "All projects"),
        ] {
            app.loc.project = matches!(view, View::Tree(_)).then(|| PROJECT.into());
            app.set_view(view);
            app.rows.clear();
            let (buf, _) =
                render_buffer_with_theme(&mut app, 160, 40, jiff::Timestamp::UNIX_EPOCH, theme);
            let first = buf
                .content
                .chunks(160)
                .skip(1)
                .find_map(|line| {
                    let text = line.iter().map(|c| c.symbol()).collect::<String>();
                    text.find(label).map(|x| &line[x])
                })
                .unwrap();
            assert!(first.modifier.contains(Modifier::BOLD));
            if theme.palette().terminal_theme() {
                assert!(first.modifier.contains(Modifier::REVERSED));
            } else {
                assert_eq!(
                    Some(first.fg),
                    theme.palette().style(theme::Role::SelectionText).fg
                );
                assert_eq!(
                    Some(first.bg),
                    theme.palette().style(theme::Role::Selection).bg
                );
            }
        }
    }
}

#[test]
fn compact_overlay_keeps_selected_item() {
    let mut app = ready();
    key(&mut app, KeyEvent::from(KeyCode::Char('P'))).unwrap();
    assert!(render(&mut app, 28, 9).0.contains("▌Alpha"));
}

#[test]
fn project_rail_names_destinations() {
    let mut app = ready();
    app.rows[0]["flow_state"] = json!("running");
    app.overview.as_mut().unwrap().status["decisions_open"] = json!([{"project":PROJECT,"id":"Q1","title":"Which lamp?","parent_title":"The harbour beacon","created_at":"1970-01-01T00:00:00Z"}]);
    app.overview.as_mut().unwrap().flows =
        vec![json!({"task_id":"T1","project":PROJECT,"state":"running","title":"Inspect"})];
    let frame = render(&mut app, 160, 40).0;
    assert!(
        frame.contains("ALPHA STATUS") && frame.contains("5 Flows") && frame.contains("● Running"),
        "{frame}"
    );
}
#[test]
fn single_view_segments_are_reversible() {
    for digit in ['5', '6'] {
        let mut app = ready();
        press(&mut app, KeyCode::Char('p'));
        press(&mut app, KeyCode::Char(digit));
        let initial = app.loc.view.clone();
        press(&mut app, KeyCode::Char('v'));
        assert!(initial != app.loc.view);
        press(&mut app, KeyCode::Char('V'));
        assert!(initial == app.loc.view);
    }
}

#[test]
fn narrow_footer_keeps_primary_action_and_modal_escape() {
    let mut app = ready();
    press(&mut app, KeyCode::Tab);
    let question = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Which supplier?",
        "resolution":"open","revision":7,"options":["First","Second"]});
    respond(&mut app, json!({"items":[question]}));
    press(&mut app, KeyCode::Enter);
    respond(&mut app, question);
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.top_layer(), Layer::Review);
    let screen = render(&mut app, 40, 12).0;
    let footer = footer_row(&screen);
    assert!(
        footer.contains("enter record answer") && footer.contains("esc"),
        "{footer}"
    );
    paste(&mut app, "Fastest delivery");
    press(&mut app, KeyCode::Esc);
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("Discard changes?")
            && screen.contains("Fastest delivery")
            && !screen.contains('▏'),
        "{screen}"
    );
}

#[test]
fn browse_menu_pins_project_and_keeps_preflight_through_layer_change() {
    for (shortcut, write) in [
        ('s', form::TaskWrite::Status),
        ('c', form::TaskWrite::Note),
        ('e', form::TaskWrite::Edit),
    ] {
        for menu in [false, true] {
            let mut app = ready();
            let record = json!({"project":PROJECT,"type":"task","id":"T1","title":"Alpha","revision":4,"status":"planned"});
            app.rows = vec![record.clone()];
            if menu {
                press(&mut app, KeyCode::Char('a'));
                app.rows[0]["project"] = json!("/work/Beta");
            }
            press(&mut app, KeyCode::Char(shortcut));
            let (id, scope) = take_task_write(&mut app, write);
            assert_eq!(scope, json!({"project":PROJECT,"task":"T1"}));
            app.accept(
                id,
                Ok(Reply::TaskWriteDetails(TaskWriteDetails {
                    record,
                    ..TaskWriteDetails::default()
                })),
            );
            assert!(matches!(&app.mode,Mode::Form(f) if f.is_write(write)));
            assert!(app.inspector.is_none() && app.requests.is_empty());
            if write == form::TaskWrite::Status {
                let (screen, hits) = render(&mut app, 80, 24);
                assert!(
                    screen.contains("Reason") && !screen.contains("Closed as"),
                    "{screen}"
                );
                assert!(hits.iter().any(|(_, hit)| matches!(hit, Hit::Field(2))));
                press(&mut app, KeyCode::Right);
                press(&mut app, KeyCode::Esc);
                assert!(render(&mut app, 80, 24).0.contains("Discard changes?"));
                press(&mut app, KeyCode::Enter);
                continue;
            }
            press(&mut app, KeyCode::Esc);
            assert!(app.top_layer() == Layer::Browse);
        }
    }
}

#[test]
fn global_navigation_from_inspectors_uses_the_current_scope_and_keeps_history() {
    let mut app = ready();
    let record = app.selected();
    app.open().unwrap();
    respond(&mut app, json!({"record":record}));
    let (_, hits) = render(&mut app, 120, 36);
    assert!(
        hits.iter()
            .any(|(_, h)| matches!(h, Hit::Cmd(Command::Navigate(Navigation::FilesOrProjects))))
    );
    press(&mut app, KeyCode::Char('6'));
    assert!(app.loc.view == View::ProjectFiles && app.inspector.is_none());
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.inspector.as_ref().unwrap().record["id"], "T1");
    press(&mut app, KeyCode::Char('p'));
    assert!(
        app.loc.view == View::Projects(ProjectSegment::Registered) && app.loc.project.is_none()
    );
}

#[test]
fn command_palette_filters_projects_active_tasks_and_decisions() {
    for (label, kind) in [
        ("Beta", "project"),
        ("T125", "task"),
        ("Q126", "decision"),
        ("Timeline", "command"),
    ] {
        let mut app = ready();
        control(&mut app, 'k');
        let (old, _) = app.requests.pop().unwrap();
        press(&mut app, KeyCode::Esc);
        assert_eq!(app.selected()["id"], "T1");
        press(&mut app, KeyCode::Char(':'));
        let (id, query) = app.requests.pop().unwrap();
        assert!(
            matches!(query,Query::WorkspaceTasks(args) if args["view"]=="current" && args["all"]==true)
        );
        for c in label.chars() {
            press(&mut app, KeyCode::Char(c));
        }
        assert_eq!(app.loc.project.as_deref(), Some(PROJECT));
        let mut items=(0..126).map(|i|json!({"type":"task","id":format!("T{i}"),"project":"/work/Beta","title":"Test"})).collect::<Vec<_>>();
        items
            .push(json!({"type":"decision","id":"Q126","project":"/work/Beta","title":"Question"}));
        app.accept(id, Ok(Reply::Data(json!({"items":items}))));
        app.accept(old, Ok(Reply::Data(json!({"items":[]}))));
        if matches!(kind, "task" | "decision") {
            let text = render(&mut app, 140, 36).0;
            assert!(
                text.lines().any(|row| row.contains(label)
                    && row.contains("· Beta")
                    && !row.contains("/work/Beta")),
                "{text}"
            );
        }
        press(&mut app, KeyCode::Enter);
        assert!(app.commands.is_none());
        match kind {
            "project" => assert_eq!(app.loc.project.as_deref(), Some("/work/Beta")),
            "command" => assert!(
                app.loc.view == View::Timeline && app.loc.project.as_deref() == Some(PROJECT)
            ),
            "task" => assert!(
                matches!(app.requests.last().map(|r|&r.1),Some(Query::Task{id,project,..}) if project=="/work/Beta"&&id==label)
            ),
            _ => assert_eq!(
                take_tool(&mut app, "task_show").1,
                json!({"project":"/work/Beta","task":label})
            ),
        }
    }
}

#[test]
fn initial_overview_pending_shows_loading_with_scope() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    for (width, height) in [(80, 24), (120, 36), (160, 48)] {
        let screen = render(&mut app, width, height).0;
        assert!(screen.contains("Loading…"), "{screen}");
        assert!(screen.lines().next().unwrap().contains("[All Projects]"));
        assert!(!screen.contains("No projects yet"));
    }
}

mod layers {
    use super::*;
    use ratatui::style::Modifier;

    fn inspector_app() -> App {
        let mut app = ready();
        app.project(PROJECT.into());
        let rec = json!({"project":PROJECT,"parent":null,"id":"BCN-T-1","title":"Layered page","status":"planned","has_children":false,"revision":7});
        respond(&mut app, json!({"items":[rec.clone()],"next_cursor":null}));
        app.open().unwrap();
        respond(
            &mut app,
            json!({"record":rec,"page":{"items":[],"next_cursor":null}}),
        );
        app
    }

    #[test]
    fn cut_task_header_has_no_separator_before_the_ellipsis() {
        for width in 50..=100 {
            let mut app = inspector_app();
            let (screen, _) = render(&mut app, width, 24);
            let header = screen
                .lines()
                .find(|line| line.contains("TASK BCN-T-1"))
                .expect("task header");
            assert!(!header.contains("·…"), "{width}: {header}");
            assert!(!header.contains("· …"), "{width}: {header}");
        }
    }

    #[test]
    fn inspector_page_is_canvas_and_its_boxes_are_surface() {
        for theme in [theme::Theme::Dark, theme::Theme::Light] {
            let palette = theme.palette();
            let mut app = inspector_app();
            let (buffer, _) =
                render_buffer_with_theme(&mut app, 160, 48, jiff::Timestamp::UNIX_EPOCH, theme);
            assert_eq!(
                Some(buffer[(159, 20)].bg),
                palette.style(theme::Role::Canvas).bg,
                "{theme:?} page"
            );
            let corner = buffer
                .content()
                .iter()
                .enumerate()
                .position(|(index, cell)| index >= 4 * 160 && cell.symbol() == "┌")
                .expect("summary box");
            let (x, y) = (corner % 160 + 1, corner / 160 + 1);
            assert_eq!(
                Some(buffer[(x as u16, y as u16)].bg),
                palette.style(theme::Role::Surface).bg,
                "{theme:?} summary box"
            );
        }
    }

    #[test]
    fn terminal_boxes_are_not_underlined() {
        let mut app = inspector_app();
        let (buffer, _) = render_buffer_with_theme(
            &mut app,
            160,
            48,
            jiff::Timestamp::UNIX_EPOCH,
            theme::Theme::Terminal,
        );
        let corner = buffer
            .content()
            .iter()
            .enumerate()
            .position(|(index, cell)| index >= 4 * 160 && cell.symbol() == "┌")
            .expect("summary box");
        let (x, y) = (corner % 160 + 1, corner / 160 + 1);
        let cell = &buffer[(x as u16, y as u16)];
        assert!(!cell.modifier.contains(Modifier::UNDERLINED));
    }
}

mod below_list_preview {
    use super::*;

    #[test]
    fn pointer_target_equals_the_drawn_preview() {
        let mut app = App::new(Start::Project(PROJECT.into()), jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT,"attention":11}],"counts":{"attention":11,"open_decisions":11,"blocked":0}}),
            vec![],
        );
        respond(
            &mut app,
            json!({"items":[{"id":"BCN-T-3","title":"Release the harbour beacon","status":"in-progress"}]}),
        );
        let (screen, hits) = render(&mut app, 80, 24);
        let rect = hits
            .iter()
            .find_map(|(rect, hit)| matches!(hit, Hit::Preview(_)).then_some(*rect))
            .unwrap_or_else(|| panic!("no preview target\n{screen}"));
        let lines = screen.lines().collect::<Vec<_>>();
        assert!(
            lines[usize::from(rect.y)].starts_with(" ── PREVIEW"),
            "{rect:?}\n{screen}"
        );
        assert!(
            !lines[usize::from(rect.y - 1)].contains("PREVIEW"),
            "{rect:?}\n{screen}"
        );
        assert_eq!((rect.x, rect.width, rect.bottom()), (0, 80, 23), "{screen}");
    }
}

mod arrow_navigation {
    use super::*;

    fn tree_app() -> App {
        let mut app = ready();
        app.project(PROJECT.into());
        respond(
            &mut app,
            json!({"items":[{"parent":null,"id":"T1","title":"Leaf","revision":4,"status":"planned","has_children":false}],"next_cursor":null}),
        );
        app.requests.clear();
        app
    }

    fn inspector_app() -> App {
        let mut app = ready();
        let record = app.selected();
        app.open().unwrap();
        respond(
            &mut app,
            json!({"record":record,"work":{"children":{"items":[{"id":"T2","title":"Child","status":"planned"}]}}}),
        );
        app.requests.clear();
        app
    }

    fn outcome(app: &mut App) -> (Layer, Option<String>, String, bool, String, usize) {
        (
            app.top_layer(),
            app.loc.project.clone(),
            app.status.clone(),
            app.inspector.is_some(),
            render(app, 120, 36).0,
            app.requests.len(),
        )
    }

    fn same_as(build: fn() -> App, arrow: KeyCode, plain: KeyCode, context: &str) {
        let (mut by_arrow, mut by_key) = (build(), build());
        press(&mut by_arrow, arrow);
        press(&mut by_key, plain);
        assert_eq!(outcome(&mut by_arrow), outcome(&mut by_key), "{context}");
    }

    #[test]
    fn inspector_left_matches_escape_with_open_details() {
        let mut app = inspector_app();
        app.inspector.as_mut().unwrap().timeline_details = true;
        press(&mut app, KeyCode::Left);
        assert!(
            app.inspector.is_some(),
            "Left closed the inspector with details open"
        );
        assert!(!app.inspector.as_ref().unwrap().timeline_details);
        press(&mut app, KeyCode::Left);
        assert!(app.inspector.is_none());
    }

    #[test]
    fn arrows_fall_back_to_escape_and_enter_where_unbound() {
        for (context, build) in [
            ("tree", tree_app as fn() -> App),
            ("inspector", inspector_app),
            ("keys", || {
                let mut app = tree_app();
                press(&mut app, KeyCode::Char('?'));
                app
            }),
            ("actions", || {
                let mut app = tree_app();
                press(&mut app, KeyCode::Char('a'));
                app
            }),
            ("projects popup", || {
                let mut app = tree_app();
                press(&mut app, KeyCode::Char('P'));
                app
            }),
            ("inspector details", || {
                let mut app = inspector_app();
                app.inspector.as_mut().unwrap().timeline_details = true;
                app
            }),
        ] {
            same_as(
                build,
                KeyCode::Left,
                KeyCode::Esc,
                &format!("Left {context}"),
            );
            same_as(
                build,
                KeyCode::Right,
                KeyCode::Enter,
                &format!("Right {context}"),
            );
        }
    }

    #[test]
    fn right_in_the_inspector_opens_the_selected_row_and_never_changes_the_tab() {
        let mut by_arrow = inspector_app();
        let mut by_enter = inspector_app();
        press(&mut by_arrow, KeyCode::Down);
        press(&mut by_enter, KeyCode::Down);
        by_arrow.requests.clear();
        by_enter.requests.clear();
        press(&mut by_arrow, KeyCode::Right);
        press(&mut by_enter, KeyCode::Enter);
        assert_eq!(by_arrow.requests.len(), by_enter.requests.len());
        assert!(!by_arrow.requests.is_empty(), "Right opened nothing");
        let tab = |app: &App| app.inspector.as_ref().map(|task| task.tab);
        assert_eq!(tab(&by_arrow), tab(&by_enter));

        let mut empty = inspector_app();
        press(&mut empty, KeyCode::Tab);
        let before = tab(&empty);
        empty.requests.clear();
        press(&mut empty, KeyCode::Right);
        assert_eq!(tab(&empty), before);
        assert!(empty.requests.is_empty());
    }

    #[test]
    fn right_never_confirms_a_write() {
        let mut discard = tree_app();
        press(&mut discard, KeyCode::Char('R'));
        paste(&mut discard, "draft");
        press(&mut discard, KeyCode::Esc);
        assert_eq!(discard.top_layer(), Layer::Discard);
        for code in [KeyCode::Right, KeyCode::Left] {
            press(&mut discard, code);
            assert_eq!(discard.top_layer(), Layer::Discard);
            assert!(discard.requests.is_empty());
        }
    }

    #[test]
    fn arrows_stay_with_search_choices_that_cannot_change() {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
            vec![],
        );
        press(&mut app, KeyCode::Char('/'));
        settings(&mut app, true, None);
        paste(&mut app, "lamp");
        app.request_search();
        let (id, _) = take_tool(&mut app, "search_query");
        app.accept(
            id,
            Ok(Reply::Data(search_page(
                json!({"items":[{"project":PROJECT,"task_id":"T1","task_title":"Lamp","task_status":"planned","field":"title","snippet":"Lamp"}]}),
            ))),
        );
        press(&mut app, KeyCode::Tab);
        app.requests.clear();
        press(&mut app, KeyCode::Right);
        assert_eq!(app.top_layer(), Layer::Search);
        assert!(app.requests.is_empty() && app.inspector.is_none());
    }

    #[test]
    fn tree_arrows_keep_their_own_meaning_on_branches_and_open_or_leave_on_leaves() {
        let mut app = tree_app();
        press(&mut app, KeyCode::Right);
        assert!(app.inspector.is_some(), "Right on a leaf opens it");
        let mut branch = tree_app();
        branch.rows[0]["has_children"] = json!(true);
        assert!(branch.arrow_bound(true));
        press(&mut branch, KeyCode::Right);
        assert!(branch.inspector.is_none());
    }
}

#[test]
fn backspace_goes_back_where_escape_does_in_layers_above_a_list() {
    let decision = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Choose a lamp",
        "parent":"T1","resolution":"open","options":["First","Second"]});
    type Build = Box<dyn Fn() -> App>;
    let builds: [(&str, Build); 2] = [
        (
            "inspector",
            Box::new(|| {
                let mut app = ready();
                let record = app.selected();
                app.open().unwrap();
                respond(&mut app, json!({"record":record}));
                app
            }),
        ),
        (
            "decision card",
            Box::new(move || {
                let mut card = ready();
                press(&mut card, KeyCode::Char('2'));
                respond(&mut card, json!({"items":[decision.clone()]}));
                press(&mut card, KeyCode::Enter);
                respond(&mut card, decision.clone());
                card
            }),
        ),
    ];
    for (context, build) in builds {
        let (mut backspace, mut escape) = (build(), build());
        let layer = escape.top_layer();
        press(&mut backspace, KeyCode::Backspace);
        press(&mut escape, KeyCode::Esc);
        assert_ne!(escape.top_layer(), layer, "{context}");
        assert_eq!(backspace.top_layer(), escape.top_layer(), "{context}");
        assert!(backspace.loc.view == escape.loc.view, "{context}");
    }
}

mod id_column {
    use super::*;

    const SHORT: &str = "BCN-T-3";
    const LONG: &str = "BCN-T-1000";

    fn title_columns(screen: &str, titles: &[&str]) -> Vec<usize> {
        titles
            .iter()
            .map(|title| {
                screen
                    .lines()
                    .find_map(|line| line.find(title).map(|i| line[..i].chars().count()))
                    .unwrap_or_else(|| panic!("{title} missing\n{screen}"))
            })
            .collect()
    }

    fn assert_aligned(screen: &str, ids: [&str; 2], titles: [&str; 2], expected: usize) {
        let columns = title_columns(screen, &titles);
        assert_eq!(columns[0], columns[1], "{screen}");
        let gap = |id: &str, title: &str| {
            let line = screen
                .lines()
                .find(|line| line.contains(id) && line.contains(title))
                .unwrap_or_else(|| panic!("{id} {title}\n{screen}"));
            let id_at = line.find(id).unwrap();
            let to_title = line[id_at..].find(title).unwrap();
            line[id_at..id_at + to_title].chars().count() - id.len()
        };
        assert_eq!(gap(ids[1], titles[1]), expected, "{screen}");
        assert_eq!(
            gap(ids[0], titles[0]),
            expected + ids[1].len() - ids[0].len(),
            "{screen}"
        );
    }

    #[test]
    fn needs_you_titles_start_in_one_column() {
        for short_first in [true, false] {
            let mut app = ready();
            app.loc.project = None;
            app.set_view(app::View::Workspace);
            let mut rows = vec![
                json!({"queue":"blocked","id":SHORT,"title":"Short id title","project":PROJECT,"section":"Blocked"}),
                json!({"queue":"blocked","id":LONG,"title":"Long id title","project":PROJECT}),
            ];
            if !short_first {
                rows.reverse();
            }
            app.rows = rows;
            let screen = render(&mut app, 120, 36).0;
            assert_aligned(
                &screen,
                [SHORT, LONG],
                ["Short id title", "Long id title"],
                3,
            );
        }
    }

    #[test]
    fn narrow_ids_do_not_pad_the_column() {
        let mut app = ready();
        app.loc.project = None;
        app.set_view(app::View::Workspace);
        app.rows = vec![
            json!({"queue":"blocked","id":"B-1","title":"First title","project":PROJECT,"section":"Blocked"}),
            json!({"queue":"blocked","id":"B-22","title":"Second title","project":PROJECT}),
        ];
        let screen = render(&mut app, 120, 36).0;
        assert_aligned(&screen, ["B-1", "B-22"], ["First title", "Second title"], 3);
    }

    #[test]
    fn all_flows_titles_start_in_one_column() {
        let mut app = ready();
        app.loc.project = None;
        app.set_view(app::View::AllFlows(app::FlowSegment::Active));
        app.rows = vec![
            json!({"task_id":SHORT,"title":"Short id title","project":PROJECT,"state":"running"}),
            json!({"task_id":LONG,"title":"Long id title","project":PROJECT,"state":"running"}),
        ];
        let screen = render(&mut app, 120, 36).0;
        assert_aligned(
            &screen,
            [SHORT, LONG],
            ["Short id title", "Long id title"],
            1,
        );
    }

    #[test]
    fn search_results_titles_start_in_one_column() {
        let mut app = ready();
        find(&mut app, "title");
        let (id, _) = take_tool(&mut app, "search_query");
        let hit = |task: &str, title: &str| json!({"project":PROJECT,"task_id":task,"task_title":title,"task_status":"in-progress","field":"title","snippet":title});
        app.accept(
            id,
            Ok(Reply::Data(search_page(
                json!({"items":[hit(SHORT, "Short id title"), hit(LONG, "Long id title")]}),
            ))),
        );
        let screen = render(&mut app, 120, 36).0;
        assert_aligned(
            &screen,
            [SHORT, LONG],
            ["Short id title", "Long id title"],
            3,
        );
    }
}

mod offline_writes {
    use super::*;

    const WRITE_KEYS: [char; 8] = ['N', 's', 'c', 'e', 'n', 'l', 'm', 'x'];

    fn assert_no_write(app: &mut App, key: char) {
        press(app, KeyCode::Char(key));
        assert!(
            !matches!(app.mode, Mode::Form(_)),
            "{key} opened a form while offline"
        );
        assert!(
            app.requests
                .iter()
                .all(|(_, query)| !matches!(query, Query::TaskWriteDetails { .. })),
            "{key} requested a write while offline"
        );
    }

    #[test]
    fn browse_keys_open_no_form_and_the_footer_drops_write_hints() {
        let mut app = ready();
        app.project(PROJECT.into());
        respond(
            &mut app,
            json!({"items":[{"parent":null,"id":"T1","title":"Inspect source","revision":4,"status":"in-progress","project":PROJECT}]}),
        );
        app.changed(changes::Update::Offline("socket closed".into()));
        for key in WRITE_KEYS {
            assert_no_write(&mut app, key);
        }
        let toast = render(&mut app, 120, 36).0;
        assert!(
            toast
                .lines()
                .last()
                .unwrap()
                .contains("Writes are disabled")
                && footer_row(&toast).contains("socket closed"),
            "{toast}"
        );
        app.toast = None;
        let screen = render(&mut app, 120, 36).0;
        let footer = footer_row(&screen);
        assert!(screen.contains("Ori daemon is not reachable."), "{screen}");
        for hint in [
            "N new task",
            "s status",
            "x archive",
            "e edit",
            "c add note",
        ] {
            assert!(!footer.contains(hint), "{hint}: {screen}");
        }
        assert!(footer.contains("r retry"), "{screen}");
    }

    #[test]
    fn task_layer_keys_open_no_form_while_offline() {
        let mut app = ready();
        app.open().unwrap();
        let task = json!({"id":"T1","title":"Inspect source","project":PROJECT,"revision":4,"status":"in-progress"});
        respond(&mut app, json!({"record":task,"page":{"items":[]}}));
        app.changed(changes::Update::Offline("socket closed".into()));
        for key in WRITE_KEYS {
            assert_no_write(&mut app, key);
        }
        let screen = render(&mut app, 120, 36).0;
        let footer = footer_row(&screen);
        for hint in ["e edit", "c add note", "s status", "a actions"] {
            assert!(!footer.contains(hint), "{hint}: {screen}");
        }
    }
}

mod offline_confirmations {
    use super::*;

    const OUTAGE: &str = "socket closed";

    fn go_offline(app: &mut App) {
        app.changed(changes::Update::Offline(OUTAGE.into()));
    }

    fn assert_refused(app: &mut App) {
        let screen = render(app, 120, 36).0;
        let footer = footer_row(&screen);
        assert!(
            footer.contains("Writes are disabled") && footer.contains(OUTAGE),
            "{screen}"
        );
        assert!(
            app.requests
                .iter()
                .all(|(_, query)| !matches!(query, Query::Operation { .. })),
            "a write was queued while offline"
        );
    }

    #[test]
    fn submitting_a_form_opened_before_the_outage_keeps_the_text() {
        let mut app = ready();
        press(&mut app, KeyCode::Char('N'));
        press(&mut app, KeyCode::Tab);
        paste(&mut app, "Typed before outage");
        go_offline(&mut app);
        control(&mut app, 's');
        assert!(matches!(app.mode, Mode::Form(_)));
        assert_refused(&mut app);
        let Mode::Form(form) = &app.mode else {
            panic!("form closed")
        };
        assert!(
            form.fields
                .iter()
                .any(|field| field.input.value == "Typed before outage"),
            "{:?}",
            form.fields
                .iter()
                .map(|f| f.input.value.clone())
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn confirming_an_answer_while_offline_is_refused() {
        let mut app = ready();
        review_first_option(&mut app);
        assert_eq!(app.top_layer(), Layer::Review);
        go_offline(&mut app);
        press(&mut app, KeyCode::Enter);
        assert_eq!(app.top_layer(), Layer::Review);
        assert_refused(&mut app);
    }

    #[test]
    fn confirming_a_link_removal_while_offline_is_refused() {
        let mut app = ready();
        let owner = app.selected();
        app.open().unwrap();
        respond(&mut app, json!({"record":owner,"page":{"items":[]}}));
        app.confirm_remove_link(json!({"source":"T2","target":"T1","relation":"block"}));
        go_offline(&mut app);
        press(&mut app, KeyCode::Enter);
        assert_eq!(app.top_layer(), Layer::RemoveLink);
        assert!(
            app.requests
                .iter()
                .all(|(_, query)| !matches!(query, Query::Operation { .. })),
            "a read or write was queued while offline"
        );
        let toast = app.toast.as_ref().expect("refusal toast");
        assert!(toast.text.contains("Writes are disabled") && toast.text.contains(OUTAGE));
    }

    #[test]
    fn the_decision_preview_offers_no_write_hint_while_offline() {
        let mut app = ready();
        press(&mut app, KeyCode::Tab);
        let question = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Which supplier?",
            "resolution":"open","revision":7,"options":["First supplier","Second supplier"]});
        respond(&mut app, json!({"items":[question]}));
        let online = render(&mut app, 120, 36).0;
        assert!(online.contains("w write"), "{online}");
        go_offline(&mut app);
        let offline = render(&mut app, 120, 36).0;
        assert!(
            !offline.contains("w write") && !offline.contains("enter choose"),
            "{offline}"
        );
    }

    #[test]
    fn a_clicked_task_action_while_offline_is_refused() {
        let mut app = ready();
        let owner = app.selected();
        app.open().unwrap();
        respond(&mut app, json!({"record":owner,"page":{"items":[]}}));
        app.set_actions(Some(0));
        let (_, hits) = render(&mut app, 120, 36);
        let menu = hits
            .iter()
            .find_map(|(_, hit)| matches!(hit, Hit::Menu(_)).then(|| hit.clone()))
            .expect("menu item");
        go_offline(&mut app);
        handle_hit(&mut app, menu).unwrap();
        assert!(!matches!(app.mode, Mode::Form(_)));
        assert_refused(&mut app);
    }
}

mod list_r_key {
    use super::*;

    fn decisions(items: Value) -> App {
        let mut app = ready();
        press(&mut app, KeyCode::Char('2'));
        respond(&mut app, json!({"items":items}));
        app
    }

    fn footer(app: &mut App) -> String {
        app.toast = None;
        footer_row(&render(app, 220, 40).0).to_owned()
    }

    #[test]
    fn r_reopens_a_selected_answered_decision() {
        let mut app = decisions(json!([{"project":PROJECT,"id":"ALP-Q-1","type":"decision",
            "title":"Which supplier?","resolution":"answered","status":"closed","revision":7,
            "options":["First","Second"],"chosen_option":1}]));
        let footer = footer(&mut app);
        assert!(
            footer.contains("R reopen") && !footer.contains("R register"),
            "{footer}"
        );
        press(&mut app, KeyCode::Char('R'));
        assert!(matches!(app.mode, Mode::Form(_)) || app.has_layer(Layer::Actions));
    }

    #[test]
    fn r_registers_a_project_when_nothing_is_selected() {
        let mut app = decisions(json!([]));
        let footer = footer(&mut app);
        assert!(
            footer.contains("R register") && !footer.contains("R reopen"),
            "{footer}"
        );
        press(&mut app, KeyCode::Char('R'));
        assert!(matches!(app.mode, Mode::Form(_)));
    }

    fn preview_option_rows(item: Value) -> Vec<String> {
        let mut app = decisions(json!([item]));
        render(&mut app, 120, 36)
            .0
            .lines()
            .filter_map(|line| line.split('│').nth(2))
            .filter(|cell| cell.contains("[1]") || cell.contains("[2]"))
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn the_preview_marks_the_first_option_recommended_until_answered() {
        let open = preview_option_rows(json!({"project":PROJECT,"id":"ALP-Q-1","type":"decision",
            "title":"Which supplier?","resolution":"open","status":"planned","revision":7,
            "options":["First","Second"]}));
        assert!(
            open[0].contains("Recommended") && !open[1].contains("Recommended"),
            "{open:?}"
        );
        let answered =
            preview_option_rows(json!({"project":PROJECT,"id":"ALP-Q-1","type":"decision",
            "title":"Which supplier?","resolution":"answered","status":"closed","revision":7,
            "options":["First","Second"],"chosen_option":2}));
        assert!(
            answered.iter().all(|row| !row.contains("Recommended")),
            "{answered:?}"
        );
    }
}

#[test]
fn workspace_total_is_kept_and_marked_when_a_project_is_unreadable() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('t'));
    let (id, _) = take_tool(&mut app, "task_list");
    app.accept(
        id,
        Ok(Reply::Data(json!({
            "items":[{"id":"T2","title":"Beta task"}],"next_cursor":null,
            "unavailable":[{"project":"/work/Beta"}]
        }))),
    );
    assert_eq!(app.rows[0]["title"], "Beta task");
    assert!(
        app.status.contains("Unavailable projects: 1")
            && !app.status.contains("Check project access"),
        "{}",
        app.status
    );
}

#[test]
fn scope_bar_counts_tabs_it_cannot_show() {
    let paths: Vec<String> = (1..=8).map(|n| format!("/w/Pier{n}")).collect();
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({
            "projects": paths.iter().map(|path| json!({"project":path,"attention":0})).collect::<Vec<_>>(),
            "counts": {"attention":0,"open_decisions": 0, "blocked": 0},
        }),
        vec![],
    );
    let screen = render(&mut app, 80, 24).0;
    let bar = screen.lines().next().unwrap().trim_end();
    let shown = bar.matches("Pier").count() + 1;
    assert!(bar.contains("[All Projects]") && shown < 9, "{bar}");
    let marker = "+R ";
    assert!(
        bar.find(marker).unwrap() > bar.find(&format!("Pier{}", shown - 1)).unwrap(),
        "{bar}"
    );
}

#[test]
fn browse_shell_uses_two_header_rows_and_omits_subbar_clutter() {
    let mut app = ready();
    let text = render(&mut app, 140, 30).0;
    let lines: Vec<_> = text.lines().collect();
    assert!(lines[1].contains("Open  All  Archived"), "{text}");
    assert!(lines[3].contains("Inspect source"), "{text}");
    for clutter in [
        " / TASKS",
        " rows",
        "Times in",
        PROJECT,
        "ori tui · :",
        "f filter",
    ] {
        assert!(!lines[..3].join("\n").contains(clutter), "{text}");
    }
}

#[test]
fn keys_modal_displays_daemon_port_on_top_border_with_surface_bg() {
    let mut app = ready();
    app.port = Some(56565);
    press(&mut app, KeyCode::Char('?'));
    for theme in [theme::Theme::Terminal, theme::Theme::Dark] {
        let (buffer, _) =
            render_buffer_with_theme(&mut app, 120, 40, jiff::Timestamp::UNIX_EPOCH, theme);
        let rect = modal_rect(&buffer, "Keys");
        let border: String = (rect.x..rect.right())
            .map(|x| buffer[(x, rect.y)].symbol())
            .collect();
        let (before, _) = border
            .split_once("ori tui · :56565")
            .expect("port on border");
        let port = &buffer[(rect.x + before.chars().count() as u16, rect.y)];
        if theme.palette().terminal_theme() {
            assert!(port.modifier.contains(ratatui::style::Modifier::DIM));
        } else {
            assert_eq!(
                Some(port.bg),
                theme.palette().style(theme::Role::Surface).bg
            );
        }
    }
}

#[test]
fn band1_pins_all_and_starting_project_with_bilateral_clickable_overflow() {
    let paths = [
        "Alpha",
        "Basin-with-a-long-name",
        "Canal-with-a-long-name",
        "Docks",
        "Estuary-with-a-long-name",
        "Fjord-with-a-long-name",
    ];
    let mut app = App::new(Start::Directory(PROJECT.into()), jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({
            "projects": paths.map(|name| project_row(&format!("/work/{name}"))),
            "counts":{"attention":0,"open_decisions":0,"blocked":0}
        }),
        vec![],
    );
    app.project("/work/Docks".into());
    let (text, hits) = render(&mut app, 80, 30);
    let bar = text.lines().next().unwrap();
    assert!(
        bar.contains("All Projects   Alpha")
            && bar.contains("+L")
            && bar.contains("[Docks]")
            && bar.contains("+R"),
        "{bar}"
    );
    let overflows = hits
        .iter()
        .filter(|(_, hit)| matches!(hit, Hit::Projects))
        .collect::<Vec<_>>();
    assert_eq!(overflows.len(), 2, "{bar}");
    for (rect, _) in overflows {
        assert!(rect.width >= 3 && rect.height == 1);
        mouse(
            &mut app,
            &hits,
            *rect,
            MouseEventKind::Down(MouseButton::Left),
        );
        assert_eq!(app.top_layer(), Layer::Projects);
        press(&mut app, KeyCode::Esc);
    }
}

#[test]
fn band1_left_overflow_precedes_the_starting_project_when_all_is_folded() {
    const START: &str = "/work/Starting-root";
    let mut app = App::new(Start::Directory(START.into()), jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({
            "projects": [project_row(START), project_row("/work/Other-project")],
            "counts": {"attention":0,"open_decisions":0,"blocked":0}
        }),
        vec![],
    );
    let (text, hits) = render(&mut app, 28, 24);
    let bar = text.lines().next().unwrap();
    let overflow = bar.find("+L").expect(bar);
    let starting = bar.find("[Starting").expect(bar);
    assert!(overflow < starting, "{bar}");
    assert!(
        hits.iter()
            .any(|(r, hit)| r.y == 0 && r.x < starting as u16 && matches!(hit, Hit::Projects))
    );
}

#[test]
fn band2_digit_collapses_before_dropping_flow_counts_and_60col_segment_clicks() {
    let mut app = ready();
    app.loc.project = None;
    app.set_view(View::AllFlows(app::FlowSegment::Active));
    for width in [140, 120, 100, 80, 60] {
        let (text, hits) = render(&mut app, width, 30);
        let bar = text.lines().nth(1).unwrap();
        if width >= 100 {
            assert!(
                bar.contains("Active 0  Waiting 0  Running 0  Paused 0  Closed 0  All 0"),
                "{bar}"
            );
            assert_eq!(bar.contains("1 Needs you"), width == 140, "{bar}");
        } else if width == 80 {
            assert!(
                bar.contains("Active 0  Waiting  Running  Paused  Closed  All"),
                "{bar}"
            );
        } else {
            assert!(
                bar.contains("Active 0") && !bar.contains("Waiting"),
                "{bar}"
            );
            let rect = hits
                .iter()
                .find(|(_, h)| matches!(h, Hit::CycleSegment))
                .unwrap()
                .0;
            mouse(
                &mut app,
                &hits,
                rect,
                MouseEventKind::Down(MouseButton::Left),
            );
            assert!(app.loc.view == View::AllFlows(app::FlowSegment::Waiting));
        }
    }
}

#[test]
fn timeline_band2_shows_tz_and_clickable_active_only_controls() {
    let mut app = ready();
    app.set_view(View::Timeline);
    let (text, hits) = render(&mut app, 120, 30);
    let bar = text.lines().nth(1).unwrap();
    assert!(
        bar.contains("Times in UTC") && !bar.contains("logs off") && !bar.contains("F filter"),
        "{bar}"
    );
    assert!(
        !hits
            .iter()
            .any(|(r, h)| r.y == 1 && matches!(h, Hit::Cmd(Command::ToggleLogs)))
    );
    press(&mut app, KeyCode::Char('f'));
    respond(&mut app, json!({"items":[]}));
    app.loc.owner["task"] = json!("T1");
    let (text, hits) = render(&mut app, 120, 30);
    let bar = text.lines().nth(1).unwrap();
    assert!(bar.contains("· logs on") && bar.contains("· T1"), "{bar}");
    assert!(
        hits.iter()
            .any(|(r, h)| r.y == 1 && matches!(h, Hit::Cmd(Command::ToggleLogs)))
    );
    let rect = hits
        .iter()
        .find(|(r, h)| {
            r.y == 1 && matches!(h, Hit::Cmd(Command::Navigate(Navigation::FilterTimeline)))
        })
        .unwrap()
        .0;
    mouse(
        &mut app,
        &hits,
        rect,
        MouseEventKind::Down(MouseButton::Left),
    );
    assert_eq!(app.top_layer(), Layer::Form);
}

#[test]
fn unregistered_folder_path_appears_inside_t3_box() {
    let mut app = App::new(Start::Project("/elsewhere".into()), jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[project_row(PROJECT)],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
    let text = render(&mut app, 120, 30).0;
    let mut rows = text.lines();
    assert!(!rows.next().unwrap().contains('['), "{text}");
    rows.find(|r| r.contains("This folder is not registered. Press R to register it."))
        .expect("registration prompt");
    assert!(rows.next().unwrap().contains("/elsewhere"), "{text}");
}

#[test]
fn detail_views_show_s11_timezone() {
    let mut app = ready();
    app.set_view(View::History);
    app.loc.owner = json!({"id":"Q1","title":"Which?"});
    app.rows = vec![json!({"event_id":"E1","type":"created","recorded_at":"2025-12-04T12:00:00Z"})];
    let text = render(&mut app, 120, 36).0;
    assert!(text.contains("History · Q1  ·  Times in UTC"), "{text}");
    press(&mut app, KeyCode::Enter);
    let text = render(&mut app, 120, 36).0;
    assert!(text.contains("Technical details (UTC)"), "{text}");

    let mut app = ready();
    let record = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":record,"flow":{"state":"waiting","wait":{"key":"pilot"}}}),
    );
    for tab in [
        app::TaskTab::Flow,
        app::TaskTab::Timeline,
        app::TaskTab::Log,
    ] {
        let ins = app.inspector.as_mut().unwrap();
        ins.tab = tab;
        ins.questions =
            vec![json!({"type":"log","text":"Checked","recorded_at":"2025-12-04T12:00:00Z"})];
        let text = render(&mut app, 120, 36).0;
        assert_eq!(text.matches("Times in UTC").count(), 1, "{tab:?}: {text}");
    }
}

#[test]
fn d_toggles_rail_and_below_list_preview_and_respects_browse_guards() {
    let mut app = ready();
    for (width, heading) in [(140, "── PREVIEW"), (80, "Inspect source")] {
        let shown = render(&mut app, width, 30).0;
        assert!(footer_row(&shown).contains("d hide details"), "{shown}");
        press(&mut app, KeyCode::Char('d'));
        let hidden = render(&mut app, width, 30).0;
        assert!(footer_row(&hidden).contains("d show details"), "{hidden}");
        assert_eq!(
            shown.matches(heading).count(),
            hidden.matches(heading).count() + 1,
            "{hidden}"
        );
        press(&mut app, KeyCode::Char('d'));
    }
    for (w, h, available) in [
        (71, 30, false),
        (80, 21, false),
        (80, 22, true),
        (140, 17, false),
        (140, 18, true),
    ] {
        let (text, hits) = render(&mut app, w, h);
        assert_eq!(
            hits.iter().any(|(_, hit)| matches!(hit, Hit::Preview(_))),
            available,
            "{w}x{h}: {text}"
        );
        assert_eq!(
            footer_row(&text).contains("d hide details"),
            available,
            "{w}x{h}: {text}"
        );
    }
    press(&mut app, KeyCode::Char(':'));
    paste(&mut app, "details pane");
    assert!(render(&mut app, 120, 36).0.contains("Hide details pane"));
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Char('d'));
    press(&mut app, KeyCode::Char(':'));
    paste(&mut app, "details pane");
    assert!(render(&mut app, 120, 36).0.contains("Show details pane"));
    press(&mut app, KeyCode::Enter);
    assert!(app.details_visible);
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":{"id":"T1","project":PROJECT,"title":"Inspect source"}}),
    );
    assert_eq!(
        bindings::resolve(&app, KeyEvent::from(KeyCode::Char('d'))),
        None
    );
}

#[test]
fn view_bar_discovery_falls_back_to_footer_without_duplication() {
    let mut app = ready();
    for (width, top) in [(140, true), (80, false)] {
        let text = render(&mut app, width, 30).0;
        let bar = text.lines().nth(1).unwrap();
        for hint in ["/ search", ": commands"] {
            assert_eq!(bar.contains(hint), top, "{text}");
            assert_eq!(footer_row(&text).contains(hint), !top, "{text}");
        }
    }
}

#[test]
fn task_preview_shows_left_trimmed_ancestor_path_and_leads_below_list() {
    let mut app = ready();
    app.rows[0]["ancestors"] = json!([
        {"title":"Very long outer ancestor that does not fit in either container"}, {"title":"Workbench"}, {"title":"Lamp"}
    ]);
    let text = render(&mut app, 140, 40).0;
    let path = text
        .lines()
        .find(|row| row.contains("path"))
        .expect("preview path");
    assert!(
        path.contains("… / Workbench / Lamp") && !path.contains("Very long"),
        "{text}"
    );
    let leading = |app: &mut App| {
        let (text, hits) = render(app, 80, 24);
        let rect = hits
            .iter()
            .find(|(_, h)| matches!(h, Hit::Preview(_)))
            .unwrap()
            .0;
        text.lines()
            .nth(usize::from(rect.y + 2))
            .unwrap()
            .trim()
            .to_owned()
    };
    assert!(leading(&mut app).starts_with("path"));
    app.rows[0]["next"] = json!("Test lamp");
    assert!(leading(&mut app).starts_with("next"));
}

#[test]
fn empty_recent_events_omits_rail_heading() {
    let mut app = ready();
    app.loc.project = None;
    app.set_view(View::Workspace);
    app.overview.as_mut().unwrap().status["recent"] = json!([]);
    let text = render(&mut app, 140, 40).0;
    assert!(!text.contains("RECENT EVENTS"), "{text}");
}

#[test]
fn preview_hints_match_footer_verbs() {
    let mut app = ready();
    let text = render(&mut app, 140, 40).0;
    assert!(text.contains("enter open · a actions"), "{text}");
    app.set_view(View::ProjectFiles);
    app.rows = vec![json!({"name":"pilot.txt","source":"stored"})];
    let text = render(&mut app, 140, 40).0;
    assert!(text.contains("enter details"), "{text}");
    app.set_view(View::Inbox(app::DecisionFilter::Open));
    app.rows = vec![
        json!({"id":"Q1","project":PROJECT,"type":"decision","title":"Which lamp?","options":["A","B","C","D","E"]}),
    ];
    let text = render(&mut app, 140, 30).0;
    assert!(text.contains("2 more options · enter open"), "{text}");
}

#[test]
fn row_click_selects_then_opens_while_preview_and_decision_options_activate_once() {
    let mut app = flow_app("absent", "planned");
    handle_hit(&mut app, Hit::Open(1)).unwrap();
    assert_eq!(app.loc.index, 1);
    assert_eq!(app.top_layer(), Layer::Browse);
    handle_hit(&mut app, Hit::Open(1)).unwrap();
    assert_eq!(app.top_layer(), Layer::Task);
    let mut app = flow_app("absent", "planned");
    handle_hit(&mut app, Hit::Preview(1)).unwrap();
    assert_eq!(app.top_layer(), Layer::Task);
    let mut app = ready();
    review_first_option(&mut app);
    press(&mut app, KeyCode::Esc);
    handle_hit(&mut app, Hit::Open(1)).unwrap();
    assert_eq!(app.top_layer(), Layer::Review);
}

#[test]
fn clicking_preview_hint_runs_its_binding_without_opening_inspector() {
    let mut app = ready();
    let (_, hits) = render(&mut app, 140, 30);
    let hint = hits
        .iter()
        .find(|(rect, hit)| {
            rect.x >= 100
                && rect.y < 29
                && matches!(hit, Hit::Binding(b) if b.action == bindings::Action::Actions)
        })
        .expect("preview action")
        .0;
    mouse(
        &mut app,
        &hits,
        hint,
        MouseEventKind::Down(MouseButton::Left),
    );
    assert_eq!(app.top_layer(), Layer::Actions);
    assert!(app.inspector.is_none());
    press(&mut app, KeyCode::Esc);
    app.rows[0]["desc"] = json!("Long description ".repeat(40));
    let (_, clipped) = render(&mut app, 140, 20);
    assert!(
        !clipped
            .iter()
            .any(|(r, h)| r.x >= 100 && r.y < 19 && matches!(h, Hit::Binding(_)))
    );
    assert!(
        clipped
            .iter()
            .any(|(r, h)| r.x >= 100 && r.y < 19 && matches!(h, Hit::Preview(0)))
    );
    app.rows.clear();
    let (_, hits) = render(&mut app, 140, 30);
    assert!(!hits.iter().any(|(rect, hit)| rect.x >= 100
        && rect.y < 29
        && matches!(hit, Hit::Preview(_) | Hit::Binding(_))));
}

#[test]
fn tab_buttons_and_scope_overflow_have_gapless_hit_targets() {
    let mut app = ready();
    app.loc.project = None;
    app.set_view(View::AllFlows(app::FlowSegment::Active));
    let (_, hits) = render(&mut app, 60, 30);
    let mut tabs = hits
        .iter()
        .filter(|(r, h)| r.y == 1 && matches!(h, Hit::Cmd(_)));
    let one = tabs.next().unwrap().0;
    let two = tabs.next().unwrap().0;
    assert_eq!(one, Rect::new(0, 1, 3, 1));
    assert_eq!(one.right(), two.x);
    let mut app = ready();
    let (_, hits) = render(&mut app, 140, 30);
    let nav_hit = |command| {
        hits.iter()
            .find(|(r, h)| r.y == 1 && matches!(h, Hit::Cmd(c) if *c == command))
            .unwrap()
            .0
    };
    let search = nav_hit(Command::Search);
    let commands = nav_hit(Command::Commands);
    assert_eq!((search.width, commands.width), (10, 12));
    assert_eq!(search.right(), commands.x);
}

#[test]
fn tags_are_preview_only_and_take_at_most_two_rail_lines() {
    let mut app = ready();
    app.rows[0]["assignee"] = json!("Owner");
    app.rows[0]["tags"] = json!(["api", "auth", "v2"]);
    let screen = render(&mut app, 140, 40).0;
    assert_eq!(screen.matches("#api #auth #v2").count(), 1, "{screen}");
    assert!(screen.find("assignee").unwrap() < screen.find("#api").unwrap());
    app.rows[0]["tags"] = json!(["a".repeat(48), "b".repeat(48), "hidden-tail"]);
    let screen = render(&mut app, 140, 40).0;
    assert!(
        screen.contains('…') && !screen.contains("hidden-tail"),
        "{screen}"
    );
    press(&mut app, KeyCode::Char('d'));
    assert!(!render(&mut app, 140, 40).0.contains("#aaa"));
}
