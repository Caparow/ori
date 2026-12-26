use super::*;

fn refresh_burst(app: &mut App, reply: fn(&mut App, u64)) {
    for (start, end) in [(1, 7), (8, 10), (11, 11)] {
        page_change(app, start);
        if start < end {
            page_change(app, start + 1);
        }
        let overview_only = app.inspector.is_none()
            && matches!(
                app.loc.view,
                View::Workspace | View::AllFlows(_) | View::Projects(ProjectSegment::Registered)
            );
        if !overview_only {
            burst_overview(app, start);
        }
        for n in start + 2..=end {
            page_change(app, n);
        }
        if overview_only {
            burst_overview(app, start);
        }
        reply(app, start);
        app.refresh_if_changed();
        if end != start {
            burst_overview(app, end);
            reply(app, end);
            app.refresh_if_changed();
        }
        assert!(app.requests.is_empty() && !app.busy());
        assert_eq!(
            app.overview.as_ref().unwrap().status["recent"][0]["text"],
            format!("tl {end}")
        );
    }
}

fn timeline_burst(route: Navigation) {
    let mut app = ready();
    app.activate(Command::Navigate(route)).unwrap();
    burst_list(&mut app, 0);
    refresh_burst(&mut app, burst_list);
    assert_eq!(app.rows[0]["text"], "tl 11");
    let screen = render(&mut app, 80, 24).0;
    assert!(screen.contains("more events"), "{screen}");
    assert_eq!(app.loc.index, 0);
}

fn covered_list_timeline(route: Navigation) {
    let mut app = ready();
    app.activate(Command::Navigate(route)).unwrap();
    burst_list(&mut app, 0);
    press(&mut app, KeyCode::Home);
    let opened = app.selected();
    press(&mut app, KeyCode::Enter);
    burst_inspector(&mut app, 0);
    page_change(&mut app, 3);
    burst_overview(&mut app, 3);
    burst_list(&mut app, 3);
    burst_inspector(&mut app, 3);
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Browse);
    assert_eq!(app.rows[0]["text"], "tl 3");
    assert_eq!(app.selected(), opened);
}

fn covered_task_timeline(form: bool) {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    burst_overview(&mut app, 0);
    app.open().unwrap();
    burst_inspector(&mut app, 0);
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Timeline))
        .unwrap();
    burst_inspector(&mut app, 0);
    if form {
        app.write_on_task(form::TaskWrite::Note).unwrap();
        respond_to_task_write(
            &mut app,
            form::TaskWrite::Note,
            TaskWriteDetails {
                record: burst_task(0),
                ..TaskWriteDetails::default()
            },
        );
        assert_eq!(app.top_layer(), Layer::Form);
    } else {
        app.inspector_action(app::InspectorAction::OpenPeer(json!({"id":"T2"})))
            .unwrap();
        respond(&mut app, json!({"record":{"id":"T2"},"page":{"items":[]}}));
    }
    page_change(&mut app, 3);
    burst_overview(&mut app, 3);
    respond(
        &mut app,
        json!({"record":burst_task(3),"flow":{"state":"running"},"page":{"items":burst_events(3)}}),
    );
    if !form {
        app.refresh_if_changed();
        respond(&mut app, json!({"record":{"id":"T2"},"page":{"items":[]}}));
    }
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Task);
    let task = app.inspector.as_ref().unwrap();
    assert_eq!(task.questions[0]["text"], "tl 3");
    assert_eq!(task.questions[task.index]["text"], "tl 0");
}

fn refreshing_timeline() -> App {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let events = burst_events(0);
    respond(&mut app, json!({"items":&events[..3],"next_cursor":"more"}));
    press(&mut app, KeyCode::Char(']'));
    respond(&mut app, json!({"items":&events[3..6]}));
    app.select_row(5);
    page_change(&mut app, 30);
    burst_overview(&mut app, 30);
    app
}

fn fail_preview(app: &mut App) {
    app.request_page_details();
    let (id, q) = app.requests.pop().unwrap();
    assert!(matches!(q, Query::RowPreview { .. }));
    app.accept(id, Err(anyhow::anyhow!("preview unavailable")));
}

fn retry_task_detail(file: bool) {
    let mut app = ready();
    let task = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":task,"page":{"items":[]},"work":{"history":{"events":[{"id":1,"type":"created","revision":42}]}}}),
    );
    if file {
        app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Files))
            .unwrap();
        respond(
            &mut app,
            json!({"record":task,"page":{"items":[{"name":"lamp.pdf","task_id":"T1","source":"linked","revision":7}]}}),
        );
        press(&mut app, KeyCode::Enter);
    } else {
        press(&mut app, KeyCode::Home);
        press(&mut app, KeyCode::Char('i'));
    }
    let expected = |q: &Query| {
        if file {
            matches!(q, Query::FileDetails(_))
        } else {
            matches!(q, Query::History { .. })
        }
    };
    let (id, q) = app.requests.pop().unwrap();
    assert!(expected(&q));
    app.accept(id, Err(anyhow::anyhow!("detail unavailable")));
    assert!(bindings::can_retry(&app));
    press(&mut app, KeyCode::Char('r'));
    assert!(app.requests.iter().any(|(_, q)| expected(q)));
    respond(&mut app, json!({}));
    assert!(!bindings::can_retry(&app));
}

fn page_row(n: u64) -> Value {
    let mut row = burst_events(n).remove(0);
    row["name"] = json!(format!("file{n}"));
    row["id"] = json!(format!("Q{n}"));
    row
}

fn batch_list(view: View) -> App {
    let mut app = ready();
    app.loc.owner = app.selected();
    app.set_view(view);
    app.load(false);
    assert!(
        matches!(app.requests.last(), Some((_, Query::Operation { args, .. })) if !args.contains_key("cursor"))
    );
    respond(&mut app, json!({"items":[page_row(0)],"next_cursor":"old"}));
    app
}

fn refresh_roots(ids: &[&str], cursor: Option<&str>) -> Value {
    let items = ids
        .iter()
        .map(|id| {
            json!({
                "project":PROJECT,"id":id,"parent":null,"type":"task","has_children":false,
                "archived":false,"revision":1,"title":format!("Task {id}"),"status":"planned",
                "desc":"","needs_input":false,"finding_kind":null,"blocking":null,"affected":null,
                "severity":null,"assignee":null,"blocks":[],"blocks_count":0
            })
        })
        .collect::<Vec<_>>();
    json!({"generation":1,"items":items,"next_cursor":cursor})
}

fn refreshing_tree(filter: bool) -> App {
    let mut app = ready();
    if filter {
        app.filter_tree(json!({"text":"Task"}));
    } else {
        app.refresh_tree();
    }
    respond(&mut app, refresh_roots(&["A", "B"], Some("old")));
    app.move_by(1);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    app
}

fn refresh_retries(app: &mut App, stale: bool) {
    for tick in 0..4 {
        assert_eq!(app.requests.len(), 1, "tick {tick}");
        let (id, _) = app.requests.pop().unwrap();
        let error = if stale {
            service_failure("cursor_stale", "changed")
        } else {
            anyhow::anyhow!("HTTP 500")
        };
        app.accept(id, Err(error));
        for _ in 0..3 {
            app.refresh_if_changed();
        }
        assert!(app.requests.is_empty(), "retry before tick");
        if let Some(task) = &app.inspector {
            assert!(task.error.is_empty(), "{}", task.error);
        } else {
            assert!(!app.error, "{}", app.status);
        }
        app.idle_tick();
        app.refresh_if_changed();
    }
    assert_eq!(app.requests.len(), 1);
}

fn log_tab_burst() -> App {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    burst_overview(&mut app, 0);
    app.open().unwrap();
    burst_inspector(&mut app, 0);
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Log))
        .unwrap();
    app
}

fn refreshed_log(index: isize, n: u64) -> App {
    let mut app = log_tab_burst();
    let task =
        |n| json!({"record":burst_task(n),"page":{"items":burst_events(n),"next_cursor":null}});
    respond(&mut app, task(0));
    app.inspector.as_mut().unwrap().step(index);
    render(&mut app, 120, 24);
    page_change(&mut app, n);
    burst_overview(&mut app, n);
    respond(&mut app, task(n));
    app
}

fn work_reply() -> Value {
    let tmp = tempfile::tempdir().unwrap();
    let ledger = crate::ledger::Ledger::open(tmp.path().join("home")).unwrap();
    let dir = tmp.path().join("project");
    std::fs::create_dir(&dir).unwrap();
    let project = ledger.register(dir.to_str().unwrap()).unwrap();
    let call = |op, args: Value| ledger.native_call(&project, op, &args).unwrap();
    let id = call(
        "task_add",
        json!({"type":"task","title":"Task","author":{"kind":"owner"}}),
    )["id"]
        .take();
    let read = |op| call(op, json!({"task":id}));
    let data = json!({"record":read("task_show"),"flow":read("flow_status"),
        "page":call("task_decisions",json!({"task":id,"state":"open"})),
        "work":{"history":read("task_history"),"links":read("task_links"),
        "children":call("task_list",json!({"parent":id}))}});
    serde_json::from_str(&data.to_string().replace(&project, PROJECT)).unwrap()
}

fn refreshing_work() -> (App, Value) {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    burst_overview(&mut app, 0);
    let mut data = work_reply();
    data["work"]["history"]["next_cursor"] = "old".into();
    app.rows[0] = data["record"].clone();
    app.open().unwrap();
    respond(&mut app, data.clone());
    assert!(app.inspector.as_ref().unwrap().loaded);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    (app, data)
}

fn count_refresh_requests(mut app: App) {
    for tick in 0..5 {
        assert_eq!(app.requests.len(), 1, "tick {tick}");
        let (id, _) = app.requests.pop().unwrap();
        app.accept(id, Err(anyhow::anyhow!("HTTP 500")));
        for _ in 0..4 {
            app.refresh_if_changed();
        }
        assert!(app.requests.is_empty());
        app.idle_tick();
        app.refresh_if_changed();
    }
}

#[test]
fn navigation_discards_a_late_reply_and_uses_selected_scope_and_cursor() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('t'));
    let (old, _) = take_tool(&mut app, "task_list");
    app.project("/work/Beta".into());
    let (now, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["project"], "/work/Beta");
    let rows = app.rows.clone();
    app.accept(
        old,
        Ok(Reply::Data(json!({"items":[{"id":"old","title":"old"}]}))),
    );
    assert_eq!(app.rows, rows);
    app.accept(
        now,
        Ok(Reply::Data(json!({
            "items":[{"id":"T2","title":"Beta task"}],"next_cursor":{"after":4},"unavailable":[{"project":PROJECT}]
        }))),
    );
    assert_eq!(app.rows[0]["title"], "Beta task");
    assert!(
        app.status.contains("Unavailable projects: 1"),
        "{}",
        app.status
    );
    press(&mut app, KeyCode::Char(']'));
    let (id, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], json!({"after":4}));
    app.accept(
        id,
        Ok(Reply::Data(
            json!({"items":[{"id":"T3","title":"next row"}]}),
        )),
    );
    assert_eq!(app.rows.len(), 2);
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.status, "End of results");
}

#[test]
fn pagination_recovery_depends_only_on_the_service_code() {
    for filtered in [false, true] {
        for code in [
            Some("future_code"),
            Some("conflict"),
            None,
            Some("cursor_stale"),
        ] {
            let mut app = ready();
            app.project(PROJECT.into());
            if filtered {
                respond(&mut app, json!({"items":[]}));
                app.filter_tree(json!({"text":"shared"}));
            }
            respond(
                &mut app,
                json!({"items":[{"parent":null,"id":"A"}],"next_cursor":"next"}),
            );
            app.move_by(1);
            let original = app.selected().clone();
            app.open().unwrap();
            let (read, args) = take_tool(&mut app, "task_list");
            assert_eq!(args["cursor"], "next");
            let misleading = "cursor_stale: unrelated message";
            let failure = match code {
                Some("cursor_stale") => service_failure("cursor_stale", "Data changed"),
                Some(other) => service_failure(other, misleading),
                None => anyhow::anyhow!(misleading),
            };
            let display = failure.to_string();
            app.accept(read, Err(failure));
            if code == Some("cursor_stale") {
                if filtered {
                    assert_eq!(app.selected()["filter_more"], true);
                    assert!(!app.error);
                } else {
                    assert!(app.selected().get("page_owner").is_some());
                    assert!(!app.error);
                }
                let (_, args) = take_tool(&mut app, "task_list");
                assert!(args.get("cursor").is_none());
            } else {
                assert_eq!(app.selected(), original, "{code:?} filtered={filtered}");
                assert!(app.status.contains(&display));
                assert!(app.requests.is_empty());
            }
        }
    }
}

#[test]
fn overview_lists_refresh_second_page_selection() {
    for route in [
        Navigation::WorkspaceFlows,
        Navigation::Projects(ProjectSegment::Registered),
    ] {
        let mut app = ready();
        app.activate(Command::Navigate(route)).unwrap();
        if !app.requests.is_empty() {
            burst_overview(&mut app, 0);
        }
        let projects = (0..100)
            .map(|i| json!({"project":format!("/work/{i}"),"attention":0}))
            .collect::<Vec<_>>();
        let flows = (0..100)
            .map(|i| json!({"project":PROJECT,"task_id":format!("T{i}"),"state":"running"}))
            .collect();
        page_change(&mut app, 1);
        overview_reply(
            &mut app,
            json!({"projects":projects,"counts":{"blocked":0,"attention":0,"open_decisions":0}}),
            flows,
        );
        app.refresh_if_changed();
        let register_row = usize::from(route == Navigation::Projects(ProjectSegment::Registered));
        assert_eq!(app.rows.len(), 100 + register_row);
        app.loc.index = 50;
        render(&mut app, 80, 24);
        page_change(&mut app, 2);
        burst_overview(&mut app, 2);
        assert_eq!(app.rows.len(), 1 + register_row);
        assert_eq!(app.loc.index, 0);
        render(&mut app, 80, 24);
    }
}

#[test]
fn project_removal_refreshes_after_later_generations() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let status =
        json!({"projects": [], "counts": {"attention":0,"open_decisions": 0, "blocked": 0}});
    overview_reply(&mut app, status.clone(), vec![]);
    for generation in [5, crate::ledger::REMOVED_GENERATION.unsigned_abs()] {
        assert!(app.requests.is_empty());
        app.changed(changes::Update::Changed {
            project: "/one".into(),
            generation: Some(generation),
        });
        app.refresh_if_changed();
        assert!(
            matches!(app.requests.as_slice(), [(_, Query::Overview { .. })]),
            "generation {generation}"
        );
        overview_reply(&mut app, status.clone(), vec![]);
    }
}

#[test]
fn three_changes_coalesce_into_one_follow_up_overview() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::Overview { .. })]
    ));
    for (project, generation) in [("/one", Some(1)), ("/two", Some(2)), ("/one", Some(3))] {
        app.changed(changes::Update::Changed {
            project: project.into(),
            generation,
        });
        app.refresh_if_changed();
        assert_eq!(app.requests.len(), 1);
    }
    let status =
        json!({"projects": [], "counts": {"attention":0,"open_decisions": 0, "blocked": 0}});
    overview_reply(&mut app, status.clone(), vec![]);
    app.refresh_if_changed();
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::Overview { .. })]
    ));
    overview_reply(&mut app, status, vec![]);
    app.refresh_if_changed();
    assert!(app.requests.is_empty());
    app.changed(changes::Update::Changed {
        project: "/one".into(),
        generation: Some(2),
    });
    app.refresh_if_changed();
    assert!(app.requests.is_empty());
}

#[test]
fn workspace_timeline_follows_burst() {
    timeline_burst(Navigation::Timeline);
}

#[test]
fn project_timeline_follows_burst() {
    timeline_burst(Navigation::Timeline);
}

#[test]
fn covered_workspace_timeline_keeps_event() {
    covered_list_timeline(Navigation::Timeline);
}

#[test]
fn covered_project_timeline_keeps_event() {
    covered_list_timeline(Navigation::Timeline);
}

#[test]
fn covered_file_timeline_keeps_event() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let file = json!({"name":"log.txt","revision":7,"project":PROJECT,"source":"stored"});
    let opened = json!({"event_id":"E","type":"artifact_add","project":PROJECT,"revision":7,
        "artifact_change":{"name":"log.txt"}});
    respond(&mut app, json!({"items":[opened]}));
    press(&mut app, KeyCode::Enter);
    respond(&mut app, file);
    assert!(app.loc.view == View::File);
    page_change(&mut app, 3);
    burst_overview(&mut app, 3);
    press(&mut app, KeyCode::Esc);
    assert!(app.loc.view == View::Timeline);
    assert_eq!(app.requests.len(), 1, "expected Timeline refresh on return");
    let mut events = burst_events(3);
    events.push(opened.clone());
    respond(&mut app, json!({"items":events}));
    assert_eq!(app.rows, events);
    assert_eq!(app.selected(), opened);
}

#[test]
fn covered_task_timeline_keeps_event_under_inspector() {
    covered_task_timeline(false);
}

#[test]
fn covered_task_timeline_keeps_event_under_form() {
    covered_task_timeline(true);
}

#[test]
fn timeline_refresh_respects_navigation_during_the_read() {
    for details in [false, true] {
        let mut app = ready();
        press(&mut app, KeyCode::Char('3'));
        burst_list(&mut app, 0);
        page_change(&mut app, 1);
        burst_overview(&mut app, 1);
        if details {
            app.toggle_timeline_details();
        } else {
            press(&mut app, KeyCode::Down);
        }
        let selected = app.selected();
        burst_list(&mut app, 1);
        assert_eq!(app.selected(), selected);
        assert_eq!(app.timeline_details(&selected), details);
    }
}

#[test]
fn discarded_timeline_reply_after_reload() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    burst_list(&mut app, 0);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    let (id, _) = take_tool(&mut app, "timeline");
    app.load(false);
    burst_list(&mut app, 2);
    app.accept(id, Ok(Reply::Data(json!({"items":burst_events(1)}))));
    app.refresh_if_changed();
    assert!(
        app.requests.is_empty(),
        "older reply scheduled another refresh"
    );
    assert_eq!(app.rows[0]["text"], "tl 2");
}

#[test]
fn lists_refresh_after_burst() {
    for route in [
        Navigation::WorkspaceDecisions,
        Navigation::Decisions(app::DecisionFilter::Open),
        Navigation::ProjectFiles,
        Navigation::WorkspaceTasks,
    ] {
        let mut app = ready();
        press(&mut app, KeyCode::Char('p'));
        app.activate(Command::Navigate(route)).unwrap();
        burst_list(&mut app, 0);
        refresh_burst(&mut app, burst_list);
        assert_eq!(app.rows[0]["revision"], 11);
    }
}

#[test]
fn overview_views_refresh_after_burst() {
    for route in [
        Navigation::NeedsYou,
        Navigation::WorkspaceFlows,
        Navigation::Projects(ProjectSegment::Registered),
    ] {
        let mut app = ready();
        press(&mut app, KeyCode::Char('p'));
        app.activate(Command::Navigate(route)).unwrap();
        if !app.requests.is_empty() {
            burst_overview(&mut app, 0);
        }
        refresh_burst(&mut app, |_, _| {});
        let field = if app.loc.view == View::Projects(ProjectSegment::Registered) {
            "open_tasks"
        } else {
            "revision"
        };
        assert_eq!(app.rows[0][field], 11);
        if app.loc.view == View::Workspace {
            let screen = render(&mut app, 160, 40).0;
            assert!(
                screen.contains("RECENT EVENTS") && screen.contains("T11"),
                "{screen}"
            );
        }
    }
}

#[test]
fn task_tabs_refresh_after_burst() {
    use app::TaskTab::*;
    for tab in [Work, Decisions, Files, Log, Flow, Timeline] {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        burst_overview(&mut app, 0);
        app.open().unwrap();
        burst_inspector(&mut app, 0);
        if tab != Work {
            app.inspector_action(app::InspectorAction::Tab(tab))
                .unwrap();
            burst_inspector(&mut app, 0);
        }
        refresh_burst(&mut app, burst_inspector);
        let task = app.inspector.as_ref().unwrap();
        assert_eq!(task.tab, tab);
        assert_eq!(task.record["revision"], 11);
        if tab == Timeline {
            assert_eq!(task.questions[task.index]["text"], "tl 11");
        }
    }
}

#[test]
fn overview_refreshes_workspace_then_the_task_and_keeps_both_selections() {
    let task = json!({"project":PROJECT,"id":"T1","title":"Before","status":"blocked"});
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let overview = |task: &Value, count| {
        json!({
            "projects":[{"project":PROJECT,"attention":0}],"blocked":[task],
            "counts":{"attention":count + 1,"open_decisions":count,"blocked":1}
        })
    };
    overview_reply(&mut app, overview(&task, 1), vec![]);
    app.open().unwrap();
    respond(&mut app, json!({"record":task,"page":{"items":[]}}));
    let mut renamed = task.clone();
    renamed["title"] = "After".into();
    app.changed(changes::Update::Changed {
        project: PROJECT.into(),
        generation: Some(1),
    });
    app.refresh_if_changed();
    overview_reply(&mut app, overview(&renamed, 2), vec![]);
    assert_eq!(app.selected()["title"], "After");
    assert!(matches!(app.requests.as_slice(), [(_, Query::Task { .. })]));
    respond(&mut app, json!({"record":renamed,"page":{"items":[]}}));
    assert_eq!(app.inspector.as_ref().unwrap().record["title"], "After");
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.selected()["id"], "T1");
    assert!(render(&mut app, 120, 24).0.contains("Open decisions   2"));
}

#[test]
fn offline_waits_for_a_successful_overview_and_toasts_expire() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let status = json!({"projects": [{"project":PROJECT,"attention":0}], "counts": {"attention":0,"open_decisions":0, "blocked": 0}});
    overview_reply(&mut app, status.clone(), vec![]);
    app.changed(changes::Update::Offline("socket closed".into()));
    let (offline, _) = render(&mut app, 80, 24);
    let mut rows = offline.lines().map(str::trim);
    assert_eq!(rows.nth(3), Some("Ori daemon is not reachable."));
    assert_eq!(
        rows.next(),
        Some("Showing data from just now. Start it with ori serve; Ori reconnects on its own.")
    );
    assert!(rows.next_back().unwrap().contains("r retry"));
    app.changed(changes::Update::Online);
    assert!(!app.connected());
    app.refresh_if_changed();
    overview_reply(&mut app, status, vec![]);
    assert!(app.connected());
    assert!(app.connection_notice().is_none());
    app.toast("Registered");
    assert!(
        render(&mut app, 80, 24)
            .0
            .lines()
            .last()
            .unwrap()
            .contains("✓ Registered")
    );
    app.toast.as_mut().unwrap().expires = std::time::Instant::now();
    assert!(
        render(&mut app, 80, 24)
            .0
            .lines()
            .last()
            .unwrap()
            .contains("? keys")
    );
}

#[test]
fn refresh_waits_for_an_inflight_write_and_preserves_dirty_form_values() {
    let mut app = ready();
    edit_selected(&mut app);
    let original = app.selected();
    respond_to_edit(&mut app, original.clone());
    control(&mut app, 'u');
    paste(&mut app, "Unpublished title");
    control(&mut app, 's');
    let (write, _) = take_tool(&mut app, "task_update");
    app.changed(changes::Update::Changed {
        project: PROJECT.into(),
        generation: Some(2),
    });
    app.refresh_if_changed();
    assert!(app.requests.is_empty());
    app.accept(write, Err(service_failure("conflict", "Revision changed")));
    app.refresh_if_changed();
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
    respond(&mut app, json!({"items":[original],"next_cursor":null}));
    app.refresh_if_changed();
    let (history, scope) = take_tool(&mut app, "task_history");
    assert_eq!(scope["task"], "T1");
    app.accept(
        history,
        Ok(Reply::Data(
            json!({"events":[{"author":{"kind":"agent","agent":"reviewer"}}]}),
        )),
    );
    assert_eq!(
        app.deferred.as_deref(),
        Some("reviewer changed this task. Your draft is kept.")
    );
    assert!(
        matches!(&app.mode, Mode::Form(form) if form.fields[0].input.value == "Unpublished title")
    );
}

#[test]
fn workspace_refresh_reports_an_unreadable_project_until_retry_succeeds() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let healthy = json!({
        "projects":[{"project":PROJECT,"attention":0},{"project":"/work/Harbor","key":"HRB","attention":0}],
        "counts":{"attention":1,"open_decisions":0,"blocked":1},
        "blocked":[{"id":"ALP-T-1","project":PROJECT,"title":"Inspect source","status":"blocked"}]
    });
    overview_reply(&mut app, healthy.clone(), vec![]);
    let mut partial = healthy.clone();
    let fix = "Check the project folder, restore access and refresh.";
    partial["projects"][1]["key"] = json!(null);
    partial["projects"][1]["default_key"] = json!("HARBOR");
    partial["projects"][1]["error"] = json!({
        "code":"project_unavailable","message":"Cannot read the project folder: os error 2","fix":fix
    });
    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    overview_reply(&mut app, partial, vec![]);
    let screen = render(&mut app, 160, 30).0;
    assert!(
        !screen.contains("HRB") && !screen.contains("HARBOR"),
        "{screen}"
    );
    for text in ["Harbor", "Cannot read the project folder", fix, "r retry"] {
        assert!(screen.contains(text), "{text} missing\n{screen}");
    }

    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    overview_reply(&mut app, healthy, vec![]);
    let screen = render(&mut app, 160, 30).0;
    assert!(!screen.contains("Cannot read the project folder"));
    assert!(!screen.contains(fix));
    assert!(!screen.contains("r retry"));
}

#[test]
fn dispatch_handles_queue_backpressure_then_sends_the_retry() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let (requests, mut worker) = mpsc::channel(1);
    assert!(
        requests
            .try_send((0, Query::Overview { needs_you: false }))
            .is_ok()
    );

    dispatch(&mut app, &requests).unwrap();
    assert!(
        app.overview_error
            .as_deref()
            .unwrap()
            .contains("Request queue full")
    );
    assert!(matches!(worker.try_recv(), Ok((0, Query::Overview { .. }))));

    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    dispatch(&mut app, &requests).unwrap();
    assert!(matches!(worker.try_recv(), Ok((id, Query::Overview {..})) if id != 0));
}

#[test]
fn dispatch_reports_a_closed_worker() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let (requests, worker) = mpsc::channel(1);
    drop(worker);
    assert_eq!(
        dispatch(&mut app, &requests).unwrap_err().to_string(),
        "HTTP worker exited"
    );
}

#[test]
fn first_event_snapshot_shares_the_startup_overview_in_both_arrival_orders() {
    for events_first in [false, true] {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        if events_first {
            app.changed(changes::Update::Online);
        }
        overview_reply(
            &mut app,
            json!({"projects": [],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
            vec![],
        );
        if !events_first {
            app.changed(changes::Update::Online);
        }
        app.refresh_if_changed();
        assert!(app.connected());
        assert!(app.requests.is_empty());
    }
}

#[test]
fn unreachable_overview_preserves_the_workspace_until_manual_retry_succeeds() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('1'));
    let before = app.projects.clone();
    app.retry();
    app.refresh_if_changed();
    let (id, query) = app.requests.pop().unwrap();
    assert!(matches!(query, Query::Overview { .. }));
    app.accept(id, Err(service::Unreachable.into()));
    assert!(!app.connected());
    assert_eq!(app.projects, before);
    let (screen, _) = render(&mut app, 120, 24);
    assert!(screen.contains("Ori daemon is not reachable.") && screen.contains("r retry"));
    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    overview_reply(
        &mut app,
        json!({"projects": [{"project": PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
    assert!(app.connected());
}

#[test]
fn unknown_generation_always_refreshes() {
    let mut app = ready();
    for _ in 0..2 {
        app.changed(changes::Update::Changed {
            project: "/work/Beta".into(),
            generation: None,
        });
        app.refresh_if_changed();
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
            vec![],
        );
    }
}

#[tokio::test]
async fn follow_reports_offline_before_retrying() {
    let (tx, mut rx) = tokio::sync::mpsc::channel(1);
    let task = tokio::spawn(changes::follow(1, tx));
    let Some(changes::Update::Offline(message)) = rx.recv().await else {
        panic!("expected an offline update");
    };
    assert_eq!(
        message,
        "Ori is not running on 127.0.0.1:1. Start it with ori serve. Retrying in 1s."
    );
    task.abort();
}

#[test]
fn recheck_refresh_keeps_visible_children_and_current_selection() {
    let mut app = App::new(Start::Project(PROJECT.into()), jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":11}],"counts":{"attention":11,"open_decisions":11,"blocked":0}}),
        vec![],
    );
    let roots = json!({"items":[{"id":"A","has_children":true},{"id":"B"}]});
    respond(&mut app, roots.clone());
    respond(&mut app, json!({"items":[{"id":"C","parent":"A"}]}));
    app.refresh_tree();
    respond(&mut app, roots);
    assert_eq!(app.rows[1]["id"], "C");
    app.move_by(1);
    respond(
        &mut app,
        json!({"items":[{"id":"D","parent":"A"},{"id":"C","parent":"A"}]}),
    );
    assert_eq!(app.selected()["id"], "C");
}

#[test]
fn files_refresh_keeps_up_presses() {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::ProjectFiles))
        .unwrap();
    check_refresh_keeps_up_presses(app, "name");
}

#[test]
fn history_refresh_keeps_up_presses() {
    let mut app = ready();
    app.loc.owner = app.selected();
    app.activate(Command::Navigate(Navigation::History))
        .unwrap();
    check_refresh_keeps_up_presses(app, "event_id");
}

#[test]
fn timeline_file_back_during_refresh_allows_more() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let first = json!({"items":[{"event_id":"E","type":"artifact_add","project":PROJECT,
        "revision":7,"artifact_change":{"name":"log.txt"}}],"next_cursor":"more"});
    respond(&mut app, first.clone());
    press(&mut app, KeyCode::Char(']'));
    respond(
        &mut app,
        json!({"items":&burst_events(0)[..3],"next_cursor":"old"}),
    );
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(&mut app, first);
    let (refresh, _) = take_tool(&mut app, "timeline");
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"project":PROJECT,"name":"log.txt","revision":7}),
    );
    assert!(app.loc.view == View::File);
    app.back();
    assert!(app.loc.view == View::Timeline);
    press(&mut app, KeyCode::Char(']'));
    let (more, args) = take_tool(&mut app, "timeline");
    assert_eq!(args["cursor"], "old");
    app.accept(refresh, Ok(Reply::Data(json!({"items":[]}))));
    app.accept(
        more,
        Ok(Reply::Data(json!({"items":&burst_events(0)[..3]}))),
    );
    assert_eq!(app.rows.len(), 7);
    assert_eq!(app.selected()["event_id"], "E");
}

#[test]
fn timeline_refresh_more_keeps_selection() {
    let mut app = refreshing_timeline();
    app.next = json!("old");
    let selected = app.selected();
    let events = burst_events(30);
    respond(&mut app, json!({"items":&events[..3],"next_cursor":"more"}));
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.requests.len(), 1);
    respond(&mut app, json!({"items":&events[3..],"next_cursor":"new"}));
    assert_eq!(app.selected(), selected);
    assert_eq!(app.requests.len(), 1, "missing queued page");
    let (id, args) = take_tool(&mut app, "timeline");
    assert_eq!(args["cursor"], "new");
    app.accept(id, Ok(Reply::Data(json!({"items":[]}))));
    assert_eq!(app.selected(), selected);
}

#[test]
fn timeline_refresh_keeps_details_for_event_on_second_page() {
    let mut app = refreshing_timeline();
    app.toggle_timeline_details();
    let selected = app.selected();
    let rows = app.rows.clone();
    app.scroll = 2;
    respond(
        &mut app,
        json!({"items":&burst_events(30)[..3],"next_cursor":"more"}),
    );
    assert_eq!(app.rows, rows);
    assert_eq!(app.scroll, 2);
    assert!(app.next.is_null());
    assert!(app.timeline_details(&selected));
    respond(&mut app, json!({"items":&burst_events(30)[3..]}));
    assert!(app.timeline_details(&selected));
    assert_eq!(app.selected(), selected);
    assert_eq!(app.loc.index, 35);
}

#[test]
fn timeline_refresh_error_restores_valid_selection() {
    let mut app = refreshing_timeline();
    respond(
        &mut app,
        json!({"items":&burst_events(30)[..25],"next_cursor":"more"}),
    );
    app.move_by(15);
    assert_eq!(app.loc.index, 5);
    app.toggle_timeline_details();
    let selected = app.selected();
    let (id, _) = take_tool(&mut app, "timeline");
    app.accept(id, Err(anyhow::anyhow!("read failed")));
    assert_eq!(app.rows.len(), 6);
    assert!(app.loc.index < app.rows.len(), "index {}", app.loc.index);
    assert!(app.timeline_details(&selected));
    render(&mut app, 80, 24);
}

#[test]
fn regression_displaced_move() {
    let mut app = refreshing_timeline();
    app.select_row(2);
    let events = burst_events(1);
    respond(&mut app, json!({"items":&events[..3],"next_cursor":"next"}));
    press(&mut app, KeyCode::Down);
    respond(&mut app, json!({"items":&events[3..]}));
    assert_eq!(app.selected()["event_id"], "-3");
}

#[test]
fn regression_open_before_first_refresh_page() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    let first = json!({"items":[{"project":PROJECT,"id":"Q1","type":"decision","resolution":"open"}],"next_cursor":"more"});
    let decision = json!({"project":PROJECT,"id":"Q2","type":"decision","resolution":"open"});
    let second = json!({"items":[decision]});
    respond(&mut app, first.clone());
    press(&mut app, KeyCode::Char(']'));
    respond(&mut app, second.clone());
    app.select_row(1);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    let (refresh, _) = app.requests.pop().unwrap();
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.loc.owner["id"], "Q2");
    respond(&mut app, decision.clone());
    press(&mut app, KeyCode::Esc);
    respond(&mut app, first.clone());
    assert_eq!(app.requests.len(), 1, "missing second page on return");
    respond(&mut app, second);
    app.accept(refresh, Ok(Reply::Data(first)));
    assert_eq!(app.selected(), decision);
}

#[test]
fn regression_stale_refresh_waits_for_tick() {
    let mut app = refreshing_timeline();
    let rows = app.rows.clone();
    for attempt in 0..4 {
        app.refresh_if_changed();
        assert_eq!(app.requests.len(), 1);
        respond(
            &mut app,
            json!({"items":&burst_events(1)[..3],"next_cursor":"next"}),
        );
        let (id, _) = take_tool(&mut app, "timeline");
        if attempt == 3 {
            page_change(&mut app, 31);
            assert!(app.requests.is_empty());
        }
        app.accept(id, Err(service_failure("cursor_stale", "History changed")));
        assert_eq!(app.rows.len(), rows.len(), "stale refresh cleared Timeline");
        assert_eq!(app.rows, rows);
        assert!(!app.error, "{}", app.status);
        if attempt < 3 {
            assert!(app.requests.is_empty(), "same-turn stale retry");
            app.refresh_if_changed();
            assert!(app.requests.is_empty());
            app.idle_tick();
        }
    }
    app.refresh_if_changed();
    burst_overview(&mut app, 31);
    burst_list(&mut app, 31);
    assert_eq!(app.rows, burst_events(31));
    app.refresh_if_changed();
    assert!(app.requests.is_empty());
}

#[test]
fn stale_explicit_retry_reports_second_failure() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    for page in burst_events(0).chunks(3).take(2) {
        respond(&mut app, json!({"items":page,"next_cursor":"more"}));
        press(&mut app, KeyCode::Char(']'));
    }
    let (id, _) = take_tool(&mut app, "timeline");
    app.accept(id, Err(anyhow::anyhow!("Read failed")));
    check_read_retry(&mut app);
    burst_overview(&mut app, 31);
    for _ in 0..2 {
        respond(
            &mut app,
            json!({"items":&burst_events(1)[..3],"next_cursor":"next"}),
        );
        let (id, _) = take_tool(&mut app, "timeline");
        app.accept(id, Err(service_failure("cursor_stale", "History changed")));
    }
    assert!(app.error && app.status.contains("History changed"));
    assert!(app.requests.is_empty());
}

#[test]
fn regression_failed_second_page_preserves_move() {
    let mut app = refreshing_timeline();
    app.select_row(2);
    let rows = app.rows.clone();
    respond(
        &mut app,
        json!({"items":&burst_events(30)[..25],"next_cursor":"next"}),
    );
    press(&mut app, KeyCode::Up);
    let selected = app.selected();
    let (id, _) = take_tool(&mut app, "timeline");
    app.accept(id, Err(anyhow::anyhow!("read failed")));
    assert_eq!(app.rows, rows);
    assert_eq!(app.selected()["event_id"], selected["event_id"]);
    assert_eq!(app.selected(), rows[1]);
}

#[test]
fn regression_more_after_refresh() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":&burst_events(0)[..3],"next_cursor":"old"}),
    );
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    press(&mut app, KeyCode::Char(']'));
    respond(
        &mut app,
        json!({"items":&burst_events(1)[..3],"next_cursor":"new"}),
    );
    assert_eq!(app.requests.len(), 1, "missing queued page");
    let (id, args) = take_tool(&mut app, "timeline");
    assert_eq!(args["cursor"], "new");
    app.accept(id, Ok(Reply::Data(json!({"items":&burst_events(1)[3..]}))));
    assert_eq!(app.rows, burst_events(1));
}

#[test]
fn timeline_follow_uses_visible_layer_at_swap() {
    for covered in [false, true] {
        let mut app = refreshing_timeline();
        let events = burst_events(1);
        respond(&mut app, json!({"items":&events[..3],"next_cursor":"next"}));
        press(&mut app, KeyCode::Home);
        assert_eq!(app.selected()["event_id"], "0");
        if covered {
            app.toggle_projects();
        }
        respond(&mut app, json!({"items":&events[3..]}));
        assert_eq!(app.selected()["event_id"], if covered { "0" } else { "1" });
    }
}

#[test]
fn stale_refresh_discards_first_attempt() {
    let mut app = refreshing_timeline();
    let selected = app.selected();
    respond(
        &mut app,
        json!({"items":&burst_events(30)[..3],"next_cursor":"old"}),
    );
    let (id, _) = take_tool(&mut app, "timeline");
    app.accept(id, Err(service_failure("cursor_stale", "History changed")));
    app.idle_tick();
    app.refresh_if_changed();
    let (id, args) = take_tool(&mut app, "timeline");
    assert!(args.get("cursor").is_none());
    let events = burst_events(1);
    app.accept(
        id,
        Ok(Reply::Data(
            json!({"items":&events[..3],"next_cursor":"new"}),
        )),
    );
    let (id, args) = take_tool(&mut app, "timeline");
    assert_eq!(args["cursor"], "new");
    app.accept(id, Ok(Reply::Data(json!({"items":&events[3..]}))));
    assert_eq!(app.rows, events);
    assert_eq!(app.selected(), selected);
}

#[test]
fn closing_returned_task_restarts_list_reload() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('4'));
    let tasks = json!({"items":[burst_task(1)]});
    respond(&mut app, tasks.clone());
    press(&mut app, KeyCode::Enter);
    burst_inspector(&mut app, 1);
    let question = json!({"project":PROJECT,"id":"Q1","type":"decision","resolution":"open"});
    app.inspector_action(app::InspectorAction::Decision(question.clone()))
        .unwrap();
    respond(&mut app, question);
    press(&mut app, KeyCode::Esc);
    assert!(app.inspector.is_some());
    let (old, _) = app.requests.pop().unwrap();
    press(&mut app, KeyCode::Esc);
    app.accept(old, Ok(Reply::Data(json!({"items":[]}))));
    app.refresh_if_changed();
    assert_eq!(app.requests.len(), 1, "{}", app.status);
    respond(&mut app, tasks);
    assert_eq!(app.selected()["id"], "T1");
}

#[test]
fn timeline_retries_refresh_discarded_while_reading_file() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[{"event_id":"E","type":"artifact_add","project":PROJECT,
        "revision":7,"artifact_change":{"name":"log.txt"}}]}),
    );
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"project":PROJECT,"name":"log.txt","revision":7}),
    );
    assert!(app.loc.view == View::File);
    let updated = json!({"items":burst_events(1)});
    respond(&mut app, updated.clone());
    assert!(app.requests.is_empty());
    press(&mut app, KeyCode::Esc);
    app.refresh_if_changed();
    assert_eq!(app.requests.len(), 1, "stale row {}", app.selected());
    respond(&mut app, updated);
    assert_eq!(app.rows, burst_events(1));
}

#[test]
fn healthy_browse_lists_refresh_without_retry_hint() {
    for key in ['4', '3', '2'] {
        let mut app = ready();
        press(&mut app, KeyCode::Char(key));
        respond(&mut app, json!({"items":[]}));
        let screen = render(&mut app, 120, 24).0;
        assert!(!footer_row(&screen).contains("r retry"), "{screen}");
        press(&mut app, KeyCode::Char('r'));
        app.refresh_if_changed();
        assert!(
            matches!(app.requests.as_slice(), [(_, Query::Overview { .. })]),
            "expected refresh after pressing {key} then r"
        );
    }
}

#[test]
fn browse_read_error_offers_retry() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(anyhow::anyhow!("Cannot read timeline")));
    check_read_retry(&mut app);
}

#[test]
fn empty_filtered_tasks_refresh_selects_first_match() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('4'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('f'));
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Right);
    control(&mut app, 's');
    assert!(
        matches!(&app.requests.last().unwrap().1, Query::WorkspaceTasks(args) if args["tree_context"] == true)
    );
    respond(&mut app, json!({"items":[]}));
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"T1","context":true},{"project":PROJECT,"id":"T2","parent":"T1","context":false}]}),
    );
    assert_eq!(app.selected()["id"], "T2");
}

#[test]
fn more_during_return_preserves_loading_status() {
    let mut app = written_card(None);
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.status, "Loading…");
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.status, "Loading…");
}

#[test]
fn list_refresh_flag_stays_scoped_to_its_view() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[{"event_id":"E","type":"artifact_add","project":PROJECT,
        "revision":7,"artifact_change":{"name":"log.txt"}}]}),
    );
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    let (refresh, _) = take_tool(&mut app, "timeline");
    press(&mut app, KeyCode::Char('1'));
    app.accept(refresh, Ok(Reply::Data(json!({"items":burst_events(1)}))));
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
    press(&mut app, KeyCode::Char('4'));
    respond(&mut app, json!({"items":[burst_task(1)]}));
    app.refresh_if_changed();
    assert!(app.requests.is_empty(), "spurious refresh on All tasks");

    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[{"event_id":"E","type":"artifact_add","project":PROJECT,
        "revision":7,"artifact_change":{"name":"log.txt"}}]}),
    );
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"project":PROJECT,"name":"log.txt","revision":7,"task_id":"T1"}),
    );
    assert!(app.loc.view == View::File);
    let updated = json!({"items":burst_events(1)});
    respond(&mut app, updated.clone());
    press(&mut app, KeyCode::Char('o'));
    burst_inspector(&mut app, 1);
    let question = json!({"project":PROJECT,"id":"Q1","type":"decision","resolution":"open"});
    app.inspector_action(app::InspectorAction::Decision(question.clone()))
        .unwrap();
    respond(&mut app, question);
    app.refresh_if_changed();
    assert!(app.requests.is_empty(), "Decision stole Timeline refresh");
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Esc);
    assert!(app.loc.view == View::Timeline);
    app.refresh_if_changed();
    assert_eq!(app.requests.len(), 1, "restored Timeline did not refresh");
    respond(&mut app, updated.clone());
    assert_eq!(app.rows, burst_events(1));

    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[{"event_id":"E","type":"artifact_add","project":PROJECT,
        "revision":7,"artifact_change":{"name":"log.txt"}}]}),
    );
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"project":PROJECT,"name":"log.txt","revision":7}),
    );
    respond(&mut app, updated.clone());
    app.activate(Command::Navigate(Navigation::Timeline))
        .unwrap();
    respond(&mut app, updated);
    app.refresh_if_changed();
    assert!(app.requests.is_empty(), "direct reload did not clear flag");
}

#[test]
fn retry_hidden_on_detail_views_and_clears_workspace_error() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[{"event_id":"E","type":"artifact_add","project":PROJECT,
        "revision":7,"artifact_change":{"name":"log.txt"}}]}),
    );
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"project":PROJECT,"name":"log.txt","revision":7}),
    );
    assert!(app.loc.view == View::File);
    app.error("Could not save copy");
    let screen = render(&mut app, 120, 24).0;
    assert!(!footer_row(&screen).contains("r retry"), "{screen}");
    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    assert!(app.requests.is_empty(), "File view retried");

    let mut app = written_card(Some("Lamp"));
    press(&mut app, KeyCode::Char('h'));
    respond(
        &mut app,
        json!({"events":[{"event_id":"E1","type":"note","text":"Note","recorded_at":"2026-12-17T12:00:00Z"}]}),
    );
    press(&mut app, KeyCode::Enter);
    assert!(app.loc.view == View::HistoryEvent);
    app.error("Detail error");
    let screen = render(&mut app, 120, 24).0;
    assert!(!footer_row(&screen).contains("r retry"), "{screen}");
    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    assert!(app.requests.is_empty(), "HistoryEvent retried");

    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('1'));
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
    app.error("Cannot read workspace");
    check_read_retry(&mut app);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
    app.refresh_if_changed();
    assert!(!app.error && app.status.is_empty());
    let screen = render(&mut app, 120, 24).0;
    assert!(!footer_row(&screen).contains("r retry"), "{screen}");
    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::Overview { needs_you: true })]
    ));
}

#[test]
fn list_read_error_offers_retry_under_task_and_projects_layers() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('4'));
    let tasks = json!({"items":[burst_task(1)]});
    respond(&mut app, tasks.clone());
    press(&mut app, KeyCode::Enter);
    burst_inspector(&mut app, 1);
    app.activate(Command::Refresh).unwrap();
    app.refresh_if_changed();
    burst_overview(&mut app, 1);
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(anyhow::anyhow!("Cannot read tasks")));
    burst_inspector(&mut app, 1);
    assert_eq!(app.top_layer(), Layer::Task);
    assert!(app.inspector.as_ref().unwrap().error.is_empty());
    assert!(app.error);
    check_read_retry(&mut app);
    burst_overview(&mut app, 2);
    respond(&mut app, tasks);
    burst_inspector(&mut app, 2);
    app.refresh_if_changed();
    assert!(!app.error);
    let screen = render(&mut app, 120, 24).0;
    assert!(!footer_row(&screen).contains("r retry"), "{screen}");

    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(anyhow::anyhow!("Cannot read timeline")));
    app.toggle_projects();
    assert_eq!(app.top_layer(), Layer::Projects);
    check_read_retry(&mut app);
    burst_overview(&mut app, 1);
    respond(&mut app, json!({"items":burst_events(1)}));
    app.refresh_if_changed();
    assert!(!app.error);
    let screen = render(&mut app, 120, 24).0;
    assert!(!footer_row(&screen).contains("r retry"), "{screen}");
}

#[test]
fn more_during_foreground_read_preserves_status_and_request() {
    for key in [
        KeyCode::Char('3'),
        KeyCode::Char('2'),
        KeyCode::Char('4'),
        KeyCode::Char('A'),
    ] {
        let mut app = ready();
        press(&mut app, key);
        assert_eq!(app.status, "Loading…");
        assert_eq!(app.requests.len(), 1);
        let id = app.requests[0].0;
        press(&mut app, KeyCode::Char(']'));
        assert_eq!(app.status, "Loading…", "clobbered status for {key:?}");
        assert_eq!(app.requests.len(), 1, "duplicated request for {key:?}");
        assert_eq!(app.requests[0].0, id, "cancelled request for {key:?}");
    }

    let mut app = ready();
    press(&mut app, KeyCode::Char('t'));
    assert_eq!(app.status, "Loading…");
    let id = app.requests[0].0;
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.status, "Loading…");
    assert_eq!(app.requests.len(), 1);
    assert_eq!(app.requests[0].0, id);

    let mut app = written_card(Some("Lamp"));
    press(&mut app, KeyCode::Char('h'));
    assert_eq!(app.status, "Loading…");
    let id = app.requests[0].0;
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.status, "Loading…");
    assert_eq!(app.requests.len(), 1);
    assert_eq!(app.requests[0].0, id);
    let event =
        |id| json!({"event_id":id,"type":"note","text":id,"recorded_at":"2026-12-17T12:00:00Z"});
    respond(
        &mut app,
        json!({"events":[event("E1")],"next_cursor":"more"}),
    );
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.requests.len(), 1);
    let second = app.requests[0].0;
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.status, "Loading…");
    assert_eq!(app.requests.len(), 1);
    assert_eq!(app.requests[0].0, second);
    respond(&mut app, json!({"events":[event("E2")]}));
    assert_eq!(app.rows.len(), 2);

    for (key, page1, page2) in [
        (
            KeyCode::Char('2'),
            json!({"items":[{"project":PROJECT,"id":"Q1","resolution":"open"}],"next_cursor":"more"}),
            json!({"items":[{"project":PROJECT,"id":"Q2","resolution":"open"}]}),
        ),
        (
            KeyCode::Char('A'),
            json!({"items":[{"project":PROJECT,"name":"a.txt"}],"next_cursor":"more"}),
            json!({"items":[{"project":PROJECT,"name":"b.txt"}]}),
        ),
    ] {
        let mut app = ready();
        press(&mut app, key);
        respond(&mut app, page1);
        press(&mut app, KeyCode::Char(']'));
        assert_eq!(app.requests.len(), 1);
        let second = app.requests[0].0;
        press(&mut app, KeyCode::Char(']'));
        assert_eq!(app.status, "Loading…");
        assert_eq!(app.requests.len(), 1, "duplicated next page for {key:?}");
        assert_eq!(app.requests[0].0, second, "cancelled next page for {key:?}");
        respond(&mut app, page2);
        assert_eq!(app.rows.len(), 2);
    }

    let mut app = ready();
    press(&mut app, KeyCode::Enter);
    let task = json!({"record":{"id":"T1","title":"Beacon","project":PROJECT},"page":{"items":[]}});
    respond(&mut app, task);
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Timeline))
        .unwrap();
    respond(
        &mut app,
        json!({"record":{"id":"T1","title":"Beacon","project":PROJECT},
            "page":{"items":[event("E1")],"next_cursor":"more"}}),
    );
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.requests.len(), 1);
    let second = app.requests[0].0;
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.requests.len(), 1, "duplicated task timeline page");
    assert_eq!(app.requests[0].0, second, "cancelled task timeline page");
    respond(&mut app, json!({"items":[event("E2")]}));
    assert_eq!(app.inspector.as_ref().unwrap().questions.len(), 2);
}

#[test]
fn filtered_all_tasks_missing_selection_picks_first_match() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('4'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('f'));
    press(&mut app, KeyCode::Right);
    control(&mut app, 's');
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('6'));
    press(&mut app, KeyCode::Esc);
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"T1","context":true},{"project":PROJECT,"id":"T2","parent":"T1","context":false}]}),
    );
    assert_eq!(app.selected()["id"], "T2");

    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('4'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('f'));
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Right);
    control(&mut app, 's');
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"T0","context":false}]}),
    );
    assert_eq!(app.selected()["id"], "T0");
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"T1","context":true},{"project":PROJECT,"id":"T2","parent":"T1","context":false},{"project":PROJECT,"id":"T3","parent":"T1","context":false}]}),
    );
    assert_eq!(app.selected()["id"], "T2");

    app.select_row(2);
    assert_eq!(app.selected()["id"], "T3");
    page_change(&mut app, 2);
    burst_overview(&mut app, 2);
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"T1","context":true},{"project":PROJECT,"id":"T2","parent":"T1","context":false},{"project":PROJECT,"id":"T4","parent":"T1","context":false}]}),
    );
    assert_eq!(app.selected()["id"], "T2");
}

#[test]
fn interrupted_list_waits_for_browse_layer_and_shows_errors() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('4'));
    let tasks = json!({"items":[burst_task(1)]});
    respond(&mut app, tasks);
    press(&mut app, KeyCode::Enter);
    burst_inspector(&mut app, 1);
    let question = json!({"project":PROJECT,"id":"Q1","type":"decision","resolution":"open"});
    app.inspector_action(app::InspectorAction::Decision(question.clone()))
        .unwrap();
    respond(&mut app, question);
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Task);
    let _ = app.requests.pop().unwrap();
    press(&mut app, KeyCode::Char('e'));
    respond_to_edit(&mut app, burst_task(1));
    assert_eq!(app.top_layer(), Layer::Form);
    app.refresh_if_changed();
    assert!(
        !app.busy() && app.requests.is_empty(),
        "restarted under form"
    );
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Task);
    app.refresh_if_changed();
    assert!(
        !app.busy() && app.requests.is_empty(),
        "restarted under task"
    );
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Browse);
    app.refresh_if_changed();
    assert_eq!(app.requests.len(), 1);
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(anyhow::anyhow!("Cannot read tasks")));
    assert!(app.error);
    let screen = render(&mut app, 120, 24).0;
    assert!(
        screen.contains("Cannot read tasks") && footer_row(&screen).contains("r retry"),
        "{screen}"
    );
}

#[test]
fn interrupted_list_reload_keeps_stale_cursor_retry() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let mut events = burst_events(0);
    events[0]["task_id"] = json!("T1");
    respond(&mut app, json!({"items":&events[..3],"next_cursor":"more"}));
    press(&mut app, KeyCode::Char(']'));
    respond(&mut app, json!({"items":&events[3..]}));
    press(&mut app, KeyCode::Enter);
    burst_inspector(&mut app, 1);
    let question = json!({"project":PROJECT,"id":"Q1","type":"decision","resolution":"open"});
    app.inspector_action(app::InspectorAction::Decision(question.clone()))
        .unwrap();
    respond(&mut app, question);
    press(&mut app, KeyCode::Esc);
    respond(&mut app, json!({"items":&events[..3],"next_cursor":"old"}));
    let (page2, _) = take_tool(&mut app, "timeline");
    app.accept(
        page2,
        Err(service_failure("cursor_stale", "History changed")),
    );
    let _ = take_tool(&mut app, "timeline");
    press(&mut app, KeyCode::Esc);
    app.refresh_if_changed();
    respond(
        &mut app,
        json!({"items":&events[..3],"next_cursor":"stale"}),
    );
    let (page2, _) = take_tool(&mut app, "timeline");
    app.accept(
        page2,
        Err(service_failure("cursor_stale", "History changed")),
    );
    assert!(!app.error, "{}", app.status);
    let (retry1, args) = take_tool(&mut app, "timeline");
    assert!(args.get("cursor").is_none());
    app.accept(
        retry1,
        Ok(Reply::Data(
            json!({"items":&events[..3],"next_cursor":"fresh"}),
        )),
    );
    let (retry2, args) = take_tool(&mut app, "timeline");
    assert_eq!(args["cursor"], "fresh");
    app.accept(retry2, Ok(Reply::Data(json!({"items":&events[3..]}))));
    assert!(!app.error);
    assert_eq!(app.rows, events);
}

#[test]
fn all_tasks_background_failure() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('4'));
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"T1","title":"Pier"}]}),
    );
    let rows = app.rows.clone();
    assert!(!rows.is_empty());
    for (generation, code) in [(1, "internal"), (2, "cursor_stale")] {
        page_change(&mut app, generation);
        burst_overview(&mut app, generation);
        let (id, query) = app.requests.pop().unwrap();
        assert!(matches!(query, Query::WorkspaceTasks(_)));
        app.accept(id, Err(service_failure(code, "Read failed")));
        assert_eq!(app.rows, rows);
        assert!(!app.error && app.requests.is_empty(), "{}", app.status);
        app.refresh_if_changed();
        assert!(app.requests.is_empty());
        app.idle_tick();
        app.refresh_if_changed();
        assert!(matches!(
            app.requests.last().unwrap().1,
            Query::WorkspaceTasks(_)
        ));
        respond(
            &mut app,
            json!({"items":[{"project":PROJECT,"id":"T1","title":"Pier"}]}),
        );
    }
}

#[test]
fn stepped_list_failures() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('4'));
    burst_list(&mut app, 0);
    app.open().unwrap();
    burst_inspector(&mut app, 0);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    for generation in 1..=4 {
        let (id, query) = app.requests.pop().unwrap();
        assert!(matches!(query, Query::WorkspaceTasks(_)));
        app.accept(id, Err(anyhow::anyhow!("read failed")));
        app.refresh_if_changed();
        assert!(
            matches!(app.requests.as_slice(), [(_, Query::Task { .. })]),
            "list retry displaced inspector"
        );
        burst_inspector(&mut app, generation);
        for _ in 0..3 {
            app.refresh_if_changed();
            assert!(app.requests.is_empty(), "retry before tick or change");
        }
        page_change(&mut app, generation + 1);
        burst_overview(&mut app, generation + 1);
    }
}

#[test]
fn preview_retry() {
    for all in [true, false] {
        let mut app = ready();
        if all {
            press(&mut app, KeyCode::Char('p'));
            press(&mut app, KeyCode::Char('4'));
            burst_list(&mut app, 0);
        }
        app.request_page_details();
        let (id, query) = app.requests.pop().unwrap();
        assert!(matches!(query, Query::RowPreview { .. }));
        app.accept(id, Err(anyhow::anyhow!("read failed")));
        app.requests.clear();
        assert!(
            render(&mut app, 120, 24).0.contains("r retry"),
            "missing preview retry"
        );
        press(&mut app, KeyCode::Char('r'));
        app.refresh_if_changed();
        app.request_page_details();
        assert!(
            app.requests
                .iter()
                .any(|(_, q)| matches!(q, Query::RowPreview { .. }))
        );
    }
}

#[test]
fn ordinary_background_read_failure() {
    for route in [
        Navigation::Timeline,
        Navigation::WorkspaceDecisions,
        Navigation::History,
        Navigation::ProjectFiles,
    ] {
        let mut app = ready();
        app.loc.owner = app.selected();
        app.activate(Command::Navigate(route)).unwrap();
        if app.loc.view == View::History {
            respond(&mut app, json!({"events":[{"event_id":"1","type":"note"}]}));
        } else {
            burst_list(&mut app, 0);
        }
        let rows = app.rows.clone();
        assert!(!rows.is_empty());
        page_change(&mut app, 1);
        burst_overview(&mut app, 1);
        let (id, _) = app.requests.pop().unwrap();
        app.accept(id, Err(anyhow::anyhow!("read failed")));
        assert_eq!(app.rows, rows);
        assert!(!app.error, "{}", app.status);
        app.refresh_if_changed();
        assert!(app.requests.is_empty());
        app.idle_tick();
        app.refresh_if_changed();
        assert_eq!(app.requests.len(), 1);
    }
}

#[test]
fn more_preserves_error() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let (id, _) = take_tool(&mut app, "timeline");
    app.accept(id, Err(anyhow::anyhow!("read failed")));
    assert!(app.error);
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.status, "read failed");
}

#[tokio::test]
async fn idle_tick_during_frequent_events() {
    use tokio::time::{Duration, sleep, timeout};

    let mut next_tick = tokio::time::Instant::now() + IDLE_REDRAW;
    let mut events = 0;
    timeout(Duration::from_millis(1800), async {
        loop {
            tokio::select! {
                tick = wait_for_redraw(&mut next_tick, None, None) => if tick { break; },
                _ = sleep(Duration::from_millis(100)) => events += 1,
            }
        }
    })
    .await
    .expect("frequent events prevented the idle tick");
    assert!(events > 1);
}

#[test]
fn regression_file_preview() {
    let mut app = selection_views()
        .into_iter()
        .find(|(name, _)| *name == "A")
        .unwrap()
        .1;
    fail_preview(&mut app);
    let screen = render(&mut app, 120, 24).0;
    assert!(
        screen.contains("Could not read")
            && screen.contains("the selected row")
            && screen.contains("r retry"),
        "{screen}"
    );
    press(&mut app, KeyCode::Char('r'));
    assert!(matches!(
        app.requests.last(),
        Some((_, Query::RowPreview { file: true, .. }))
    ));
}

#[test]
fn regression_recovered_preview() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('4'));
    burst_list(&mut app, 0);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(anyhow::anyhow!("list unavailable")));
    fail_preview(&mut app);
    assert!(app.preview_failed());
    app.idle_tick();
    app.refresh_if_changed();
    burst_list(&mut app, 0);
    app.request_page_details();
    assert!(matches!(
        app.requests.last(),
        Some((_, Query::RowPreview { .. }))
    ));
}
#[test]
fn regression_history_retry() {
    retry_task_detail(false);
}
#[test]
fn regression_file_retry() {
    retry_task_detail(true);
}

#[test]
fn paging_pending_overview() {
    for view in [
        View::ProjectFiles,
        View::Timeline,
        View::History,
        View::Inbox(app::DecisionFilter::Open),
        View::Inbox(app::DecisionFilter::Answered),
        View::Inbox(app::DecisionFilter::All),
    ] {
        let mut app = batch_list(view);
        page_change(&mut app, 1);
        app.load(true);
        assert_eq!(app.requests.len(), 1, "sent old cursor during overview");
        burst_overview(&mut app, 1);
        assert!(
            matches!(app.requests.last(), Some((_, Query::Operation { args, .. })) if !args.contains_key("cursor"))
        );
        respond(
            &mut app,
            json!({"items":[page_row(1)],"next_cursor":"fresh"}),
        );
        assert_eq!(app.requests.len(), 1);
        respond(&mut app, json!({"items":[page_row(0)]}));
        assert_eq!(app.rows.len(), 2);
    }
}

#[test]
fn paging_stale_more() {
    for view in [
        View::ProjectFiles,
        View::Timeline,
        View::History,
        View::Inbox(app::DecisionFilter::Answered),
    ] {
        let mut app = batch_list(view);
        app.load(true);
        let (id, _) = app.requests.pop().unwrap();
        app.accept(id, Err(service_failure("cursor_stale", "changed")));
        assert!(!app.error, "stale first attempt");
        assert!(
            matches!(app.requests.last(), Some((_, Query::Operation { args, .. })) if !args.contains_key("cursor"))
        );
        respond(
            &mut app,
            json!({"items":[page_row(1)],"next_cursor":"fresh"}),
        );
        let (id, Query::Operation { args, .. }) = app.requests.pop().expect("missing extra page")
        else {
            panic!()
        };
        assert_eq!(args["cursor"], "fresh");
        app.accept(id, Err(service_failure("cursor_stale", "changed again")));
        assert!(app.error && app.requests.is_empty());
        app.load(true);
        assert!(
            app.requests.iter().all(
                |(_, q)| matches!(q, Query::Operation{args,..} if !args.contains_key("cursor"))
            )
        );
    }
}

#[test]
fn paging_burst_selection() {
    let mut app = refreshing_timeline();
    let selected = app.selected();
    let events = burst_events(4);
    for page in events.chunks(3).take(4) {
        assert_eq!(
            app.requests.len(),
            1,
            "selected event still beyond loaded pages"
        );
        respond(&mut app, json!({"items":page,"next_cursor":"next"}));
    }
    assert_eq!(app.selected(), selected);
    assert!(app.requests.is_empty());
}

#[test]
fn paging_new_marker() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(&mut app, json!({"items":burst_events(30)}));
    app.select_row(34);
    render(&mut app, 120, 20);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(&mut app, json!({"items":burst_events(33)}));
    assert!(render(&mut app, 120, 20).0.contains("↑ 3 new"));
    app.select_row(0);
    assert!(!render(&mut app, 120, 20).0.contains("↑ 3 new"));
    app.select_row(34);
    assert!(!render(&mut app, 120, 20).0.contains("↑ 3 new"));
}

#[test]
fn paging_answer_time() {
    let mut app = batch_list(View::Inbox(app::DecisionFilter::Answered));
    app.load(true);
    respond(&mut app, json!({"items":[]}));
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(
        &mut app,
        json!({"items":[{"id":"A","answered_at":"2026-12-17T12:00:00Z"}],"next_cursor":"next"}),
    );
    respond(
        &mut app,
        json!({"items":[{"id":"B","answered_at":"2026-12-17T12:00:00.001Z"}]}),
    );
    assert_eq!(app.rows[0]["id"], "A");
}

#[test]
fn paging_malformed_replies() {
    for (view, row) in [
        (
            View::AllTasks(app::TaskFilter::Current),
            json!({"project":PROJECT,"id":"T1"}),
        ),
        (View::ProjectFiles, json!({"name":"file"})),
        (View::Inbox(app::DecisionFilter::Open), json!({"id":"Q1"})),
        (View::Timeline, json!({"event_id":"1","type":"note"})),
        (View::History, json!({"event_id":"1","type":"note"})),
    ] {
        for key in row.as_object().unwrap().keys() {
            for invalid in [None, Some(json!([]))] {
                let mut app = ready();
                app.set_view(view.clone());
                app.load(false);
                let mut item = row.clone();
                item.as_object_mut().unwrap().remove(key);
                if let Some(value) = invalid {
                    item[key] = value;
                }
                respond(&mut app, json!({"items":[item]}));
                assert!(app.error, "accepted invalid {key}");
                render(&mut app, 120, 30);
            }
        }
    }
}

#[test]
fn paging_project_order() {
    let app = batch_list(View::Inbox(app::DecisionFilter::Answered));
    let rows = [
        json!({"project":"a"}),
        json!({"project":"b"}),
        json!({"project":"a"}),
    ];
    let indices = app
        .grouped_decisions(&rows)
        .into_iter()
        .flat_map(|(_, indices)| indices)
        .collect::<Vec<_>>();
    assert_eq!(indices, [0, 2, 1]);
}

#[test]
fn paging_invalid_project() {
    let mut app = ready();
    app.set_view(View::AllTasks(app::TaskFilter::Current));
    app.load(false);
    respond(&mut app, json!({"items":[{"id":"T1"}]}));
    assert!(app.error);
}

#[test]
fn paging_log_burst() {
    let mut app = log_tab_burst();
    let events = burst_events(2);
    respond(
        &mut app,
        json!({"record":burst_task(0),"page":{"items":&events[2..5]}}),
    );
    app.inspector.as_mut().unwrap().index = 2;
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(
        &mut app,
        json!({"record":burst_task(2),"page":{"items":&events[..3],"next_cursor":"more"}}),
    );
    assert!(
        matches!(app.requests.last(), Some((_, Query::TaskPage { .. }))),
        "lost selected log entry"
    );
    respond(&mut app, json!({"items":&events[3..]}));
    assert_eq!(app.inspector.as_ref().unwrap().index, 4);
}

#[test]
fn paging_bad_overview() {
    for field in ["projects", "counts"] {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        let mut status = json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}});
        status.as_object_mut().unwrap().remove(field);
        overview_reply(&mut app, status, vec![]);
        render(&mut app, 120, 30);
        assert!(app.overview_error.is_some());
    }
}

#[test]
fn paging_bad_background() {
    let mut app = batch_list(View::ProjectFiles);
    let old = app.rows.clone();
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(&mut app, json!({"items":false}));
    assert_eq!(app.rows, old);
    assert!(!app.error);
}

#[test]
fn paging_history_during_overview() {
    use service::TaskList;
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    burst_overview(&mut app, 0);
    app.open().unwrap();
    let task = |cursor: &str| json!({"record":burst_task(0),"page":{"items":[]},"work":{"history":{"events":[{"id":2,"type":"note"}],"next_cursor":cursor}}});
    respond(&mut app, task("old"));
    page_change(&mut app, 1);
    app.inspector_action(app::InspectorAction::More(TaskList::History, json!("old")))
        .unwrap();
    assert_eq!(app.requests.len(), 1, "sent old task history cursor");
    burst_overview(&mut app, 1);
    respond(&mut app, task("fresh"));
    let (id, Query::TaskPage { cursor, .. }) = app.requests.pop().unwrap() else {
        panic!()
    };
    assert_eq!(cursor, "fresh");
    app.accept(id, Err(service_failure("cursor_stale", "changed")));
    app.refresh_if_changed();
    respond(&mut app, task("restart"));
    let (id, Query::TaskPage { cursor, .. }) = app.requests.pop().unwrap() else {
        panic!()
    };
    assert_eq!(cursor, "restart");
    app.accept(id, Err(service_failure("cursor_stale", "changed again")));
    let task = app.inspector.as_ref().unwrap();
    assert!(task.error.contains("changed again"));
    assert!(task.work["history"]["next_cursor"].is_null());
}

#[test]
fn paging_bad_task_replies() {
    for (tab, row) in [
        (
            app::TaskTab::Timeline,
            json!({"event_id":"1","type":"note"}),
        ),
        (app::TaskTab::Log, json!({"event_id":"1","type":"log"})),
        (app::TaskTab::Files, json!({"name":"note"})),
        (app::TaskTab::Decisions, json!({"id":"Q1"})),
    ] {
        for key in row.as_object().unwrap().keys() {
            let mut app = ready();
            app.open().unwrap();
            burst_inspector(&mut app, 0);
            app.inspector_action(app::InspectorAction::Tab(tab))
                .unwrap();
            let mut invalid = row.clone();
            invalid.as_object_mut().unwrap().remove(key);
            respond(
                &mut app,
                json!({"record":burst_task(0),"page":{"items":[invalid]}}),
            );
            assert!(
                !app.inspector.as_ref().unwrap().error.is_empty(),
                "accepted {tab:?} without {key}"
            );
            render(&mut app, 120, 30);
        }
    }
}

#[test]
fn paging_removed_selection_stays_at_index() {
    let mut app = refreshing_timeline();
    let events = burst_events(30);
    respond(&mut app, json!({"items":&events[..3],"next_cursor":"more"}));
    respond(&mut app, json!({"items":&events[3..6]}));
    assert_eq!(app.loc.index, 5);
    page_change(&mut app, 31);
    burst_overview(&mut app, 31);
    let events = burst_events(31);
    respond(&mut app, json!({"items":&events[..3],"next_cursor":"more"}));
    respond(&mut app, json!({"items":&events[3..8]}));
    assert_eq!(app.loc.index, 5, "followed neighbouring event");
}

#[test]
fn paging_reply_fields() {
    for row in [
        json!({"id":"T1"}),
        json!({"source":"T1","target":"T2","relation":"relate"}),
    ] {
        for key in row.as_object().unwrap().keys() {
            let mut invalid = row.clone();
            invalid.as_object_mut().unwrap().remove(key);
            let mut details = TaskWriteDetails {
                record: burst_task(1),
                ..Default::default()
            };
            if key == "id" {
                assert!(
                    app::validate_reply(Reply::EditLatest(EditLatest {
                        record: invalid.clone(),
                        author: json!({})
                    }))
                    .is_err()
                );
                details.record = invalid;
            } else {
                details.links.push(invalid);
            }
            assert!(
                app::validate_reply(Reply::TaskWriteDetails(details)).is_err(),
                "accepted missing {key}"
            );
        }
    }
    assert!(
        app::validate_reply(Reply::Settings(service::Settings {
            semantic_search: false,
            semantic_fix: None
        }))
        .is_err()
    );
}

#[tokio::test]
async fn paging_bad_candidate() {
    struct Client;
    impl crate::native_client::OperationClient for Client {
        async fn operation(&self, name: &str, _: serde_json::Map<String, Value>) -> Result<Value> {
            Ok(match name {
                "task_show" => burst_task(1),
                "task_list" => json!({"items":[false]}),
                _ => unreachable!(),
            })
        }
    }
    let response = service::task_write_details(
        &Client,
        TaskWriteRequest::Form(form::TaskWrite::Link),
        operations::into_arguments(json!({"project":PROJECT,"task":"T1"})),
        vec![PROJECT.into()],
    )
    .await;
    assert!(response.is_err());
}

#[test]
fn paging_log_marker() {
    let mut app = log_tab_burst();
    let task = |n| json!({"record":burst_task(n),"page":{"items":burst_events(n)}});
    respond(&mut app, task(0));
    app.inspector.as_mut().unwrap().step(11);
    let (_, hits) = render(&mut app, 120, 24);
    assert!(
        !hits
            .iter()
            .any(|(_, h)| matches!(h, Hit::InspectorIndex(0)))
    );
    page_change(&mut app, 2);
    burst_overview(&mut app, 2);
    respond(&mut app, task(2));
    assert!(render(&mut app, 120, 24).0.contains("↑ 2 new"));
    app.inspector.as_mut().unwrap().step(-13);
    assert!(!render(&mut app, 120, 24).0.contains("↑ 2 new"));
}

#[test]
fn paging_recovery_cap() {
    let mut app = refreshing_timeline();
    let events = burst_events(80);
    for row in events.iter().take(2 + app::MAX_SELECTION_PAGES) {
        respond(&mut app, json!({"items":[row],"next_cursor":"more"}));
    }
    assert!(app.requests.is_empty());
    assert_eq!(app.loc.index, 5);
}

#[test]
fn paging_more_when_previous_page_was_last() {
    let mut app = refreshing_timeline();
    assert!(app.next.is_null());
    app.select_row(0);
    app.load(true);
    for page in burst_events(30).chunks(3).take(2) {
        respond(&mut app, json!({"items":page,"next_cursor":"more"}));
    }
    assert_eq!(app.requests.len(), 1, "ignored load more during refresh");
}

#[test]
fn paging_wrong_fields() {
    for (view, row) in [
        (View::History, json!({"type":"note","id":1})),
        (View::ProjectFiles, json!({"name":"note","revision":1})),
        (
            View::Inbox(app::DecisionFilter::Answered),
            json!({"id":"Q1","answered_at":"2026-12-17T12:00:00Z","revision":1}),
        ),
        (
            View::AllTasks(app::TaskFilter::Current),
            json!({"id":"T1","project":PROJECT,"status":"blocked","title":"Task","revision":1}),
        ),
    ] {
        for key in row.as_object().unwrap().keys() {
            let mut app = ready();
            app.set_view(view.clone());
            app.load(false);
            let mut invalid = row.clone();
            invalid[key] = json!([]);
            let field = if view == View::History {
                "events"
            } else {
                "items"
            };
            respond(&mut app, json!({field:[invalid]}));
            assert!(app.error, "accepted invalid {key}");
            render(&mut app, 120, 24);
        }
    }
}

#[test]
fn paging_work_history_marker() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    burst_overview(&mut app, 0);
    app.open().unwrap();
    let task = |n| json!({"record":burst_task(n),"page":{"items":[]},"work":{"history":{"events":burst_events(n)}}});
    respond(&mut app, task(0));
    let inspector = app.inspector.as_mut().unwrap();
    inspector.work_selected = true;
    inspector.step(12);
    render(&mut app, 120, 24);
    page_change(&mut app, 2);
    burst_overview(&mut app, 2);
    respond(&mut app, task(2));
    assert!(render(&mut app, 120, 24).0.contains("↑ 2 new"));
}

#[test]
fn paging_wrong_task_record() {
    for (key, value) in [
        ("title", json!(true)),
        ("revision", json!("bad")),
        ("status", json!({})),
    ] {
        let mut app = ready();
        app.open().unwrap();
        let mut record = burst_task(1);
        record[key] = value;
        respond(&mut app, json!({"record":record,"page":{"items":[]}}));
        assert!(
            !app.inspector.as_ref().unwrap().error.is_empty(),
            "accepted invalid {key}"
        );
    }
}

#[test]
fn refresh_log_top() {
    let mut app = refreshed_log(0, 1);
    let (screen, hits) = render(&mut app, 120, 24);
    assert!(
        hits.iter()
            .any(|(_, hit)| matches!(hit, Hit::InspectorIndex(0)))
    );
    assert!(screen.contains("tl 1") && !screen.contains("↑ 1 new"));
}

#[test]
fn refresh_log_hidden_count() {
    for index in [1, 11] {
        for n in [1, 2, 35] {
            let mut app = refreshed_log(index, n);
            let screen = render(&mut app, 120, 24).0;
            assert!(screen.contains(&format!("↑ {n} new")), "{index} {n}");
        }
    }
}

#[test]
fn refresh_tree_preserves_error_until_swap() {
    for filter in [false, true] {
        let mut app = ready();
        if filter {
            app.filter_tree(json!({"text":"Task"}));
        } else {
            app.refresh_tree();
        }
        respond(&mut app, refresh_roots(&["A"], Some("old")));
        app.load(true);
        let (id, _) = take_tool(&mut app, "task_list");
        app.accept(id, Err(anyhow::anyhow!("read failed")));
        let status = app.status.clone();
        assert!(app.error && status.contains("read failed"));
        page_change(&mut app, 1);
        burst_overview(&mut app, 1);
        for attempt in 0..2 {
            respond(&mut app, refresh_roots(&["A"], Some("fresh")));
            assert!(
                app.error && app.status == status,
                "before swap {}",
                app.status
            );
            let (id, _) = take_tool(&mut app, "task_list");
            if attempt == 0 {
                app.accept(id, Err(anyhow::anyhow!("background failure")));
                assert!(app.error && app.status == status);
                assert!(render(&mut app, 120, 24).0.contains("r retry"));
                app.idle_tick();
                app.refresh_if_changed();
            } else {
                app.accept(id, Ok(Reply::Data(refresh_roots(&["B"], None))));
                assert!(!app.error && app.status.is_empty());
            }
        }
    }
}

#[test]
fn refresh_tree_after_initial_child_failure() {
    let mut app = App::new(Start::Project(PROJECT.into()), jiff::tz::TimeZone::UTC);
    burst_overview(&mut app, 0);
    let mut roots = refresh_roots(&["A"], Some("next"));
    roots["items"][0]["has_children"] = true.into();
    respond(&mut app, roots.clone());
    let (id, _) = take_tool(&mut app, "task_list");
    app.accept(id, Err(anyhow::anyhow!("child failed")));
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(&mut app, roots);
    assert!(app.error && app.status.contains("child failed"));
    respond(&mut app, refresh_roots(&[], None));
    assert!(!app.error && app.requests.is_empty());
}

#[test]
fn refresh_tree_unavailable_at_swap() {
    let mut app = refreshing_tree(false);
    let mut roots = refresh_roots(&["X", "A"], Some("fresh"));
    roots["unavailable"] = json!([{"project":PROJECT,"error":"read failed"}]);
    respond(&mut app, roots);
    assert!(app.status.is_empty(), "{}", app.status);
    respond(&mut app, refresh_roots(&["B"], None));
    assert!(app.status.contains("Unavailable projects: 1"));
}

#[test]
fn refresh_tree_requested_more_failure() {
    for filter in [false, true] {
        let mut app = refreshing_tree(filter);
        press(&mut app, KeyCode::Char(']'));
        let (id, _) = take_tool(&mut app, "task_list");
        app.accept(id, Err(anyhow::anyhow!("more failed")));
        assert!(app.error && app.status.contains("more failed"));
    }
}

#[test]
fn refresh_tree_recovery_does_not_raise_demand() {
    for filter in [false, true] {
        let mut app = refreshing_tree(filter);
        respond(&mut app, refresh_roots(&["X", "A"], Some("fresh")));
        respond(&mut app, refresh_roots(&["B", "C"], Some("next")));
        assert_eq!(app.selected()["id"], "B");
        page_change(&mut app, 2);
        burst_overview(&mut app, 2);
        respond(&mut app, refresh_roots(&["A", "B"], Some("again")));
        assert!(app.requests.is_empty(), "redundant recovery page");
        assert_eq!(app.selected()["id"], "B");
    }
}

#[test]
fn refresh_tree_recovery_limit_does_not_grow() {
    for filter in [false, true] {
        let mut app = refreshing_tree(filter);
        for generation in 1..=2 {
            if generation == 2 {
                page_change(&mut app, generation);
                burst_overview(&mut app, generation);
            }
            for page in 0..=app::MAX_SELECTION_PAGES {
                let id = format!("T{generation}-{page}");
                respond(&mut app, refresh_roots(&[&id], Some(&id)));
            }
            assert!(app.requests.is_empty(), "generation {generation}");
        }
    }
}

#[test]
fn refresh_task_stale_already_queued() {
    let mut app = ready();
    let data = work_reply();
    app.rows[0] = data["record"].clone();
    app.open().unwrap();
    app.queue_current_task_for_test();
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(service_failure("cursor_stale", "changed")));
    app.refresh_if_changed();
    respond(&mut app, data);
    app.refresh_if_changed();
    assert!(app.requests.is_empty(), "duplicate task restart");
}

#[test]
fn buffered_tree_failure() {
    let mut app = refreshing_tree(false);
    let old = app.rows.clone();
    refresh_retries(&mut app, false);
    assert_eq!(app.rows, old);
}

#[test]
fn buffered_tree_stale_continuation() {
    let mut app = refreshing_tree(false);
    respond(&mut app, refresh_roots(&["X", "A"], Some("fresh")));
    let (id, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], "fresh");
    app.accept(id, Err(service_failure("cursor_stale", "changed")));
    assert!(app.requests.is_empty() && !app.error);
    assert_eq!(app.selected()["id"], "B");
    app.idle_tick();
    app.refresh_if_changed();
    refresh_retries(&mut app, true);
    respond(&mut app, refresh_roots(&["X", "A"], Some("again")));
    respond(&mut app, refresh_roots(&["B", "C"], None));
    assert_eq!(app.selected()["id"], "B");
}

#[test]
fn buffered_tree_filter_more() {
    let mut app = refreshing_tree(true);
    let before = app.rows.clone();
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.requests.len(), 1);
    respond(&mut app, refresh_roots(&["X", "A"], Some("fresh")));
    assert_eq!(app.rows, before);
    let (id, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], "fresh");
    app.accept(id, Ok(Reply::Data(refresh_roots(&["B", "C"], None))));
    assert_eq!(app.selected()["id"], "B");
}

#[test]
fn buffered_tree_superseded() {
    let mut app = refreshing_tree(false);
    let (old, _) = take_tool(&mut app, "task_list");
    app.refresh_tree();
    let (new, _) = take_tool(&mut app, "task_list");
    let mut page = refresh_roots(&["B"], None);
    page["items"][0]["has_children"] = true.into();
    app.accept(new, Ok(Reply::Data(page)));
    app.accept(old, Err(anyhow::anyhow!("late")));
    respond(&mut app, refresh_roots(&[], None));
    app.refresh_if_changed();
    assert!(app.requests.is_empty());
    assert_eq!(app.selected()["id"], "B");
}

#[test]
fn buffered_tree_diagnostic() {
    let mut app = ready();
    app.refresh_tree();
    let (id, _) = take_tool(&mut app, "task_list");
    app.accept(id, Err(anyhow::anyhow!("read failed")));
    app.load(true);
    assert!(
        app.error && app.status.contains("read failed"),
        "{}",
        app.status
    );
}

#[test]
fn buffered_tree_segment() {
    let mut app = ready();
    app.refresh_tree();
    respond(&mut app, refresh_roots(&["A", "B"], None));
    app.move_by(1);
    app.activate(Command::Navigate(Navigation::Tasks(app::TaskFilter::All)))
        .unwrap();
    respond(&mut app, refresh_roots(&["C", "D"], None));
    app.project(PROJECT.into());
    respond(&mut app, refresh_roots(&["X", "A", "B"], None));
    assert_eq!(app.selected()["id"], "B");
}

#[test]
fn buffered_tree_position() {
    let mut app = ready();
    app.refresh_tree();
    let mut roots = refresh_roots(&["A", "B"], None);
    roots["items"][1]["has_children"] = true.into();
    let mut children = refresh_roots(&["C"], None);
    children["items"][0]["parent"] = "B".into();
    children["items"][0]["type"] = "sub_task".into();
    respond(&mut app, roots.clone());
    respond(&mut app, children.clone());
    app.move_by(2);
    app.scroll = 1;
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    roots["items"]
        .as_array_mut()
        .unwrap()
        .insert(0, refresh_roots(&["X"], None)["items"][0].take());
    respond(&mut app, roots);
    assert_eq!(app.rows[0]["id"], "A");
    respond(&mut app, children);
    assert_eq!(app.selected()["id"], "C");
    assert_eq!(app.rows[2]["expanded"], true);
    assert_eq!(app.scroll, 2);
}

#[test]
fn buffered_task_failure() {
    let (mut app, data) = refreshing_work();
    refresh_retries(&mut app, false);
    let i = app.inspector.unwrap();
    assert_eq!(i.record, data["record"]);
    assert_eq!(i.work, data["work"]);
}

#[test]
fn buffered_task_stale() {
    let (mut app, _) = refreshing_work();
    refresh_retries(&mut app, true);
}

#[test]
fn buffered_task_superseded() {
    let (mut app, data) = refreshing_work();
    let (old, _) = app.requests.pop().unwrap();
    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    assert_eq!(app.requests.len(), 1);
    burst_overview(&mut app, 2);
    respond(&mut app, data.clone());
    app.accept(old, Err(anyhow::anyhow!("late")));
    app.refresh_if_changed();
    assert!(app.requests.is_empty());
    assert!(app.inspector.unwrap().error.is_empty());
}

#[test]
fn buffered_task_more_atomic() {
    let (mut app, old) = refreshing_work();
    press(&mut app, KeyCode::Char(']'));
    let mut data = old.clone();
    data["record"]["title"] = "Updated".into();
    data["record"]["counts"]["logs"] = 1.into();
    let mut event = data["work"]["history"]["events"][0].clone();
    event["id"] = 100.into();
    data["work"]["history"]["events"] = json!([event]);
    data["work"]["history"]["next_cursor"] = "fresh".into();
    respond(&mut app, data.clone());
    let i = app.inspector.as_ref().unwrap();
    assert_eq!(i.record, old["record"]);
    assert_eq!(i.work, old["work"]);
    let (id, Query::TaskPage { cursor, .. }) = app.requests.pop().unwrap() else {
        panic!()
    };
    assert_eq!(cursor, "fresh");
    let mut tail = old["work"]["history"].clone();
    tail["next_cursor"] = Value::Null;
    app.accept(id, Ok(Reply::Data(tail)));
    let i = app.inspector.unwrap();
    assert_eq!(i.record, data["record"]);
    assert_eq!(i.work["history"]["events"][0], event);
    assert_eq!(
        i.work["history"]["events"][1],
        old["work"]["history"]["events"][0]
    );
}

#[test]
fn buffered_task_position() {
    let (mut app, mut data) = refreshing_work();
    let mut event = data["work"]["history"]["events"][0].clone();
    let events = (1..=30)
        .rev()
        .map(|id| {
            event["id"] = id.into();
            event.clone()
        })
        .collect::<Vec<_>>();
    data["work"]["history"]["events"] = json!(events);
    respond(&mut app, data.clone());
    let i = app.inspector.as_mut().unwrap();
    i.work_selected = true;
    i.step(18);
    let first = |app: &mut App| {
        render(app, 120, 24)
            .1
            .into_iter()
            .find_map(|(_, hit)| match hit {
                Hit::InspectorIndex(index) => Some(index),
                _ => None,
            })
            .unwrap()
    };
    let before = first(&mut app);
    let selected = app.inspector.as_ref().unwrap().index;
    assert!(before > 0);
    page_change(&mut app, 2);
    burst_overview(&mut app, 2);
    event["id"] = 31.into();
    data["work"]["history"]["events"]
        .as_array_mut()
        .unwrap()
        .insert(0, event);
    respond(&mut app, data);
    assert_eq!(app.inspector.as_ref().unwrap().index, selected + 1);
    assert_eq!(first(&mut app), before + 1);
}

#[test]
fn buffered_task_incomplete() {
    for path in [
        "/record/status",
        "/record/counts",
        "/work/history",
        "/page",
        "/flow",
    ] {
        let (mut app, old) = refreshing_work();
        let mut data = old.clone();
        data["record"]["title"] = "Incomplete".into();
        *data.pointer_mut(path).unwrap() = Value::Null;
        respond(&mut app, data);
        let task = app.inspector.unwrap();
        assert!(task.error.is_empty());
        assert_eq!(task.record["title"], old["record"]["title"], "{path}");
        assert_eq!(task.work, old["work"]);
    }
}

#[test]
fn buffered_task_open_stale_once() {
    let mut app = ready();
    app.open().unwrap();
    for n in 0..2 {
        let (id, Query::Task { .. }) = app.requests.pop().expect("missing restart") else {
            panic!()
        };
        app.accept(id, Err(service_failure("cursor_stale", "changed")));
        app.refresh_if_changed();
        assert_eq!(app.inspector.as_ref().unwrap().error.is_empty(), n == 0);
    }
    assert!(app.requests.is_empty());
}

#[test]
fn buffered_tree_foreground_stale_once() {
    let mut app = ready();
    app.refresh_tree();
    let data = refresh_roots(&["A"], Some("cursor"));
    respond(&mut app, data.clone());
    app.load(true);
    refuse_page(&mut app);
    respond(&mut app, data);
    refuse_page(&mut app);
    assert!(app.error && app.requests.is_empty());
}
#[test]
fn buffered_tree_rate() {
    count_refresh_requests(refreshing_tree(false));
}
#[test]
fn buffered_task_rate() {
    count_refresh_requests(refreshing_work().0);
}

#[test]
fn buffered_tree_viewport() {
    let mut app = ready();
    app.refresh_tree();
    let mut data = refresh_roots(
        &[
            "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N",
        ],
        None,
    );
    respond(&mut app, data.clone());
    app.move_by(11);
    let first = |app: &mut App| {
        render(app, 80, 12)
            .1
            .into_iter()
            .find_map(|(_, hit)| match hit {
                Hit::Open(index) => Some(index),
                _ => None,
            })
            .unwrap()
    };
    let before = first(&mut app);
    assert!(before > 0);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    data["items"]
        .as_array_mut()
        .unwrap()
        .insert(0, refresh_roots(&["X"], None)["items"][0].take());
    respond(&mut app, data);
    assert_eq!(usize::from(app.scroll), before + 1);
    assert_eq!(first(&mut app), before + 1);
}

#[test]
fn buffered_tree_boundary() {
    let mut app = refreshing_tree(false);
    respond(&mut app, refresh_roots(&["X", "A"], Some("next")));
    let (id, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], "next");
    app.accept(id, Ok(Reply::Data(refresh_roots(&["B"], None))));
    assert_eq!(app.selected()["id"], "B");
}

#[test]
fn buffered_filter_after_failed_more() {
    let mut app = refreshing_tree(true);
    app.move_by(1);
    app.open().unwrap();
    assert_eq!(app.requests.len(), 1);
    respond(&mut app, refresh_roots(&["X", "A"], Some("next")));
    refuse_page(&mut app);
    assert!(!app.error && app.requests.len() == 1);
    respond(&mut app, refresh_roots(&["X", "A"], Some("retry")));
    respond(&mut app, refresh_roots(&["B"], None));
    assert_eq!(app.rows.len(), 3);
}

#[test]
fn buffered_tree_overview_more() {
    let mut app = ready();
    app.refresh_tree();
    respond(&mut app, refresh_roots(&["A", "B"], Some("old")));
    page_change(&mut app, 1);
    app.load(true);
    assert_eq!(app.requests.len(), 1);
    burst_overview(&mut app, 1);
    respond(&mut app, refresh_roots(&["A", "B"], Some("fresh")));
    let (id, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], "fresh");
    app.accept(id, Ok(Reply::Data(refresh_roots(&["C"], None))));
    assert_eq!(app.rows.len(), 3);
}

#[test]
fn buffered_task_background_recovery_failure() {
    let (mut app, old) = refreshing_work();
    let i = app.inspector.as_mut().unwrap();
    i.work_selected = true;
    let mut data = old.clone();
    data["record"]["title"] = "Updated".into();
    data["work"]["history"]["events"][0]["id"] = 100.into();
    data["work"]["history"]["next_cursor"] = "new".into();
    respond(&mut app, data);
    let (id, Query::TaskPage { cursor, .. }) = app.requests.pop().expect("identity recovery")
    else {
        panic!()
    };
    assert_eq!(cursor, "new");
    app.accept(id, Err(service_failure("cursor_stale", "changed")));
    app.refresh_if_changed();
    let i = app.inspector.as_ref().unwrap();
    assert_eq!(i.record, old["record"]);
    assert_eq!(i.work, old["work"]);
    assert!(i.error.is_empty() && app.requests.is_empty());
    app.idle_tick();
    app.refresh_if_changed();
    assert_eq!(app.requests.len(), 1);
}

#[test]
fn deep_timeline_refresh_seeks_beyond_loaded_pages() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let events = burst_events(15);
    for (i, row) in events[1..].iter().enumerate() {
        if i > 0 {
            press(&mut app, KeyCode::Char(']'));
        }
        respond(
            &mut app,
            json!({"items":[row],"next_cursor":(i<27).then(||format!("old-{i}"))}),
        );
    }
    app.select_row(27);
    let selected = app.selected();
    page_change(&mut app, 15);
    burst_overview(&mut app, 15);
    for (i, row) in events.iter().take(28).enumerate() {
        respond(
            &mut app,
            json!({"items":[row],"next_cursor":format!("new-{i}")}),
        );
    }
    assert_eq!(
        app.requests.len(),
        1,
        "selected {} instead of {}",
        app.selected()["event_id"],
        selected["event_id"]
    );
    respond(&mut app, json!({"items":[events[28]],"next_cursor":null}));
    assert_eq!(app.selected(), selected);
}

#[test]
fn log_refresh_keeps_selected_line() {
    let mut app = log_tab_burst();
    let task = |items: Vec<Value>| json!({"record":burst_task(0),"page":{"items":items,"next_cursor":null}});
    let mut events = burst_events(0);
    respond(&mut app, task(events.clone()));
    app.inspector.as_mut().unwrap().step(11);
    let line = |app: &mut App, index| {
        render(app, 120, 24).1.into_iter().find_map(|(rect, hit)| {
            matches!(hit, Hit::InspectorIndex(i) if i == index).then_some(rect.y)
        })
    };
    let before = line(&mut app, 11);
    assert!(before.is_some());
    page_change(&mut app, 2);
    burst_overview(&mut app, 2);
    events.insert(10, burst_events(1).remove(0));
    events.insert(0, burst_events(2).remove(0));
    respond(&mut app, task(events));
    assert_eq!(app.inspector.as_ref().unwrap().index, 13);
    assert_eq!(line(&mut app, 13), before);
    assert!(render(&mut app, 120, 24).0.contains("↑ 1 new"));
}

#[test]
fn live_unchanged_draft() {
    let mut app = written_card(None);
    paste(&mut app, "Green");
    app.retry();
    app.refresh_if_changed();
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":1}],"counts":{"attention":1,"open_decisions":1,"blocked":0}}),
        vec![],
    );
    let (id, args) = take_tool(&mut app, "task_show");
    assert_eq!(args, json!({"project":PROJECT,"task":"Q1"}));
    app.accept(id, Ok(Reply::Data(app.loc.owner.clone())));
    assert!(app.requests.is_empty());
    assert_eq!(app.deferred, None);
    for (field, value) in [("title", json!("New wording")), ("revision", json!(8))] {
        app.retry();
        app.refresh_if_changed();
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT,"attention":1}],"counts":{"attention":1,"open_decisions":1,"blocked":0}}),
            vec![],
        );
        let (id, _) = take_tool(&mut app, "task_show");
        let mut latest = app.loc.owner.clone();
        latest[field] = value;
        app.accept(id, Ok(Reply::Data(latest)));
        let (history, _) = take_tool(&mut app, "task_history");
        app.accept(
            history,
            Ok(Reply::Data(json!({"events":[{"author":{"kind":"owner"}}]}))),
        );
        assert_eq!(
            app.deferred.take().as_deref(),
            Some("You changed this task. Your draft is kept.")
        );
    }
}

#[test]
fn scoped_preview_rejects_reversed_replies_and_replaced_rows() {
    let mut app = ready();
    app.request_page_details();
    let (old, query) = app.requests.pop().unwrap();
    assert!(
        matches!(query,Query::RowPreview{args,..} if args["project"]==PROJECT && args["task"]=="T1")
    );
    press(&mut app, KeyCode::Tab);
    respond(
        &mut app,
        json!({"items":[{"id":"T1","title":"Other","revision":4,"status":"planned"}]}),
    );
    app.request_page_details();
    let (current, query) = app.requests.pop().unwrap();
    assert!(
        matches!(query,Query::RowPreview{args,..} if args["project"]=="/work/Beta" && args["task"]=="T1")
    );
    app.accept(current, Ok(Reply::Data(json!({"desc":"Beta description"}))));
    app.accept(old, Ok(Reply::Data(json!({"desc":"Old description"}))));
    assert_eq!(app.selected_preview()["desc"], "Beta description");
    app.rows[0]["revision"] = json!(5);
    assert!(app.selected_preview().is_null());
    app.request_page_details();
    let (last, _) = app.requests.pop().unwrap();
    app.rows.clear();
    app.accept(last, Ok(Reply::Data(json!({"desc":"Late description"}))));
    assert!(app.selected_preview().is_null());
}

#[test]
fn preview_selection_round_trip_invalidates_an_unobserved_transition() {
    let mut app = ready();
    app.rows
        .push(json!({"id":"T2","project":PROJECT,"title":"Another","revision":4}));
    app.request_page_details();
    let (old, _) = app.requests.pop().unwrap();
    app.select_row(1);
    app.select_row(0);
    app.accept(old, Ok(Reply::Data(json!({"desc":"old request"}))));
    assert!(app.selected_preview().is_null());
}

#[test]
fn flow_preview_rejects_a_response_with_a_different_flow_revision() {
    let mut app = ready();
    app.loc.view = View::AllFlows(app::FlowSegment::All);
    app.rows = vec![json!({"project":PROJECT,"task_id":"T1","state":"running","revision":7})];
    app.requests.clear();
    app.request_page_details();
    let (id, _) = app.requests.pop().expect("flow request");
    app.accept(
        id,
        Ok(Reply::Data(json!({"flow":{"revision":6,"open_passes":[]}}))),
    );
    assert!(app.selected_preview()["flow"].is_null());
}
