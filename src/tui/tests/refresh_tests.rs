use super::*;

fn refresh_burst(app: &mut App, reply: impl Fn(&mut App, u64)) {
    for (start, end) in [(1, 7), (8, 10), (11, 11)] {
        page_change(app, start);
        if start < end {
            page_change(app, start + 1);
        }
        let overview_only = app.inspector.is_none()
            && matches!(
                app.loc.view,
                View::Workspace | View::Projects(ProjectSegment::Registered)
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

fn initial_timeline(project: Option<&str>) -> App {
    let mut app = ready();
    app.loc.project = project.map(str::to_owned);
    app.activate(Command::Navigate(Navigation::Timeline))
        .unwrap();
    timeline_page(&mut app, project, 0);
    app
}

fn timeline_page(app: &mut App, project: Option<&str>, generation: u64) {
    let args = pending_operation(app, "timeline");
    if let Some(project) = project {
        assert_eq!(args["project"], project);
        assert!(!args.contains_key("all"));
    } else {
        assert_eq!(args["all"], true);
        assert!(!args.contains_key("project"));
    }
    burst_list(app, generation);
}

fn timeline_burst(project: Option<&str>) {
    let mut app = initial_timeline(project);
    refresh_burst(&mut app, |app, generation| {
        timeline_page(app, project, generation)
    });
    assert_eq!(app.rows[0]["text"], "tl 11");
    let screen = render(&mut app, 80, 24).0;
    assert!(screen.contains("more events"), "{screen}");
    assert_eq!(app.loc.index, 0);
}

fn covered_list_timeline(project: Option<&str>) {
    let mut app = initial_timeline(project);
    press(&mut app, KeyCode::Home);
    let opened = app.selected();
    press(&mut app, KeyCode::Enter);
    burst_inspector(&mut app, 0);
    page_change(&mut app, 3);
    burst_overview(&mut app, 3);
    timeline_page(&mut app, project, 3);
    burst_inspector(&mut app, 3);
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Browse);
    assert_eq!(app.rows[0]["text"], "tl 3");
    assert_eq!(app.selected(), opened);
}

fn burst_inspector_open() -> App {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    burst_overview(&mut app, 0);
    app.open().unwrap();
    burst_inspector(&mut app, 0);
    app
}

fn covered_task_timeline(form: bool) {
    let mut app = burst_inspector_open();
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

fn lantern_hit() -> Value {
    json!({"project":PROJECT,"artifact":"plan.md","snippet":"lantern"})
}

fn linked_file_page(task: &Value) -> Value {
    json!({"record":task,"page":{"items":[{"name":"lamp.pdf","task_id":task["id"],"source":"linked","revision":7}]}})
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
        respond(&mut app, linked_file_page(&task));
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

fn load_view(app: &mut App, view: View) {
    let workspace = matches!(view, View::AllTasks(_));
    if workspace {
        app.loc.project = None;
    }
    app.set_view(view);
    app.load(false);
    if workspace {
        let args = pending_operation(app, "task_list");
        assert_eq!(args["all"], true);
        assert_eq!(args["project_order"], json!([PROJECT, "/work/Beta"]));
        assert!(!args.contains_key("project"));
    }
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
                "project":PROJECT,"id":id,"parent":null,"type":"task","has_children":false,"context":false,"tags":[],"child_done":0,"child_total":0,
                "archived":false,"revision":1,"title":format!("Task {id}"),"status":"planned",
                "desc":"","needs_input":false,"finding_kind":null,"blocking":null,"affected":null,
                "severity":null,"assignee":null,"blocks":[],"blocks_count":0
            })
        })
        .collect::<Vec<_>>();
    json!({"generation":1,"unavailable":[],"items":items,"next_cursor":cursor})
}

fn tree_request(filtered: bool) -> App {
    let mut app = ready();
    if filtered {
        app.filter_tree(json!({"text":"Task"}));
    } else {
        app.refresh_tree();
    }
    let args = pending_operation(&app, "task_list");
    assert_eq!(args["project"], PROJECT);
    if filtered {
        assert_eq!(args["text"], "Task");
        assert_eq!(args["tree_context"], true);
    } else {
        assert_eq!(args["root"], true);
    }
    app
}

fn refreshing_tree(filter: bool) -> App {
    let mut app = tree_request(filter);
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
            assert!(app.view_error().is_none(), "{:?}", app.view_error());
        }
        app.idle_tick();
        app.refresh_if_changed();
    }
    assert_eq!(app.requests.len(), 1);
}

fn log_tab_burst() -> App {
    let mut app = burst_inspector_open();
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
    press(&mut app, KeyCode::Char('4'));
    let (old, _) = take_tool(&mut app, "task_list");
    app.project("/work/Beta".into());
    let (now, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["project"], "/work/Beta");
    let rows = app.rows.clone();
    app.accept(
        old,
        Ok(tasks_reply(json!({"items":[{"id":"old","title":"old"}]}))),
    );
    assert_eq!(app.rows, rows);
    app.accept(
        now,
        Ok(tasks_reply(json!({
            "items":[{"project":"/work/Beta","id":"T2","title":"Beta task"}],"next_cursor":"after4","unavailable":[{"project":PROJECT}]
        }))),
    );
    assert_eq!(app.rows[0]["title"], "Beta task");
    assert_eq!(app.rows[0]["project"], "/work/Beta");
    assert!(
        app.status.contains("Unavailable projects: 1"),
        "{}",
        app.status
    );
    press(&mut app, KeyCode::Char(']'));
    let (id, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], json!("after4"));
    assert_eq!(args["project"], "/work/Beta");
    app.accept(
        id,
        Ok(tasks_reply(
            json!({"unavailable":[],"items":[{"project":"/work/Beta","id":"T3","title":"next row"}]}),
        )),
    );
    assert_eq!(app.rows.len(), 2);
    for (row, id) in app.rows.iter().zip(["T2", "T3"]) {
        assert_eq!(row["project"], "/work/Beta");
        assert_eq!(row["id"], id);
    }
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
                    assert!(app.view_error().is_none());
                } else {
                    assert!(app.selected().get("page_owner").is_some());
                    assert!(app.view_error().is_none());
                }
                let (_, args) = take_tool(&mut app, "task_list");
                assert!(args.get("cursor").is_none());
            } else {
                assert_eq!(app.selected(), original, "{code:?} filtered={filtered}");
                assert!(app.view_error().unwrap_or_default().contains(&display));
                assert!(app.requests.is_empty());
            }
        }
    }
}

#[test]
fn projects_refresh_second_page_selection() {
    let route = Navigation::Projects(ProjectSegment::Registered);
    let mut app = ready();
    app.activate(Command::Navigate(route)).unwrap();
    if !app.requests.is_empty() {
        burst_overview(&mut app, 0);
    }
    let projects = (0..100)
        .map(|i| json!({"project":format!("/work/{i}"),"attention":0}))
        .collect::<Vec<_>>();
    page_change(&mut app, 1);
    overview_reply(
        &mut app,
        json!({"projects":projects,"counts":{"blocked":0,"attention":0,"open_decisions":0}}),
        vec![],
    );
    app.refresh_if_changed();
    let register_row = 1;
    assert_eq!(app.rows.len(), 100 + register_row);
    app.loc.index = 50;
    render(&mut app, 80, 24);
    page_change(&mut app, 2);
    burst_overview(&mut app, 2);
    assert_eq!(app.rows.len(), 1 + register_row);
    assert_eq!(app.loc.index, 0);
    render(&mut app, 80, 24);
}

#[test]
fn project_removal_refreshes_after_later_generations() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let status =
        json!({"projects": [], "counts": {"attention":0,"open_decisions": 0, "blocked": 0}});
    overview_reply(&mut app, status.clone(), vec![]);
    for generation in [5, crate::records::REMOVED_GENERATION.unsigned_abs()] {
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
    timeline_burst(None);
}

#[test]
fn project_timeline_follows_burst() {
    timeline_burst(Some(PROJECT));
}

#[test]
fn covered_workspace_timeline_keeps_event() {
    covered_list_timeline(None);
}

#[test]
fn covered_project_timeline_keeps_event() {
    covered_list_timeline(Some(PROJECT));
}

fn log_event() -> Value {
    json!({"event_id":"E","type":"artifact_add","project":PROJECT,"revision":7,"artifact_change":{"name":"log.txt"}})
}

fn log_timeline() -> App {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(&mut app, json!({"items":[log_event()]}));
    app
}

fn log_file() -> Value {
    json!({"project":PROJECT,"name":"log.txt","revision":7})
}

#[test]
fn covered_file_timeline_keeps_event() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let file = json!({"name":"log.txt","revision":7,"project":PROJECT,"source":"stored"});
    let opened = log_event();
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
    app.accept(id, Ok(page_reply(json!(burst_events(1)))));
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
        Navigation::WorkspaceFlows,
        Navigation::WorkspaceDecisions,
        Navigation::Decisions(app::DecisionFilter::Open),
        Navigation::FilesOrProjects,
        Navigation::WorkspaceTasks,
    ] {
        let mut app = ready();
        if route != Navigation::FilesOrProjects {
            press(&mut app, KeyCode::Char('p'));
        }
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
        let mut app = burst_inspector_open();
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
        let other = |id| json!({"project":PROJECT,"id":id,"title":id,"status":"blocked"});
        let blocked = if count == 1 {
            json!([other("T2"), task, other("T3")])
        } else {
            json!([other("T3"), other("T2"), task])
        };
        json!({"projects":[{"project":PROJECT,"attention":0}],"blocked":blocked,
            "counts":{"attention":count+3,"open_decisions":count,"blocked":3}})
    };
    let work = |record: &Value, ids: [&str; 3]| json!({"record":record,"page":{"items":[]},"work":{"children":refresh_roots(&ids,None)}});
    overview_reply(&mut app, overview(&task, 1), vec![]);
    app.select_row(1);
    assert_eq!(app.selected()["id"], "T1");
    app.open().unwrap();
    respond(&mut app, work(&task, ["A", "B", "C"]));
    press(&mut app, KeyCode::Down);
    let selected_child = |app: &App| {
        assert!(
            matches!(app.inspector.as_ref().unwrap().selected_action(),Some(app::InspectorAction::OpenPeer(row)) if row["id"]=="B")
        )
    };
    selected_child(&app);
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
    respond(&mut app, work(&renamed, ["C", "A", "B"]));
    selected_child(&app);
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
    let expires = app.toast.as_ref().unwrap().expires;
    assert!(
        render_at_instant(&mut app, 80, 24, jiff::Timestamp::UNIX_EPOCH, expires)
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
    empty_project_overview(&mut app);
    respond(&mut app, json!({"items":[original],"next_cursor":null}));
    app.refresh_if_changed();
    respond(&mut app, burst_task(5));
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
            .try_send((
                0,
                Query::Overview {
                    needs_you: None,
                    directory: None
                }
            ))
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
    empty_project_overview(&mut app);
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
        empty_project_overview(&mut app);
    }
}

#[tokio::test]
async fn removed_project_does_not_reappear_on_snapshot() {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = tokio::task::spawn_blocking(move || {
        let (mut socket, _) = listener.accept().unwrap();
        let mut buffer = [0; 4096];
        assert_ne!(socket.read(&mut buffer).unwrap(), 0);
        socket.write_all(concat!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n",
            "event: snapshot\ndata: {\"projects\":[{\"project\":\"/a\",\"generation\":1}]}\n\n",
            "event: change\ndata: {\"project\":\"/a\",\"generation\":0}\n\n",
            "event: snapshot\ndata: {\"projects\":[]}\n\n",
            "event: change\ndata: {\"project\":\"/b\",\"generation\":2}\n\n",
        ).as_bytes()).unwrap();
    });
    let (tx, mut rx) = tokio::sync::mpsc::channel(8);
    let task = tokio::spawn(changes::follow(port, tx));
    let mut next = async || {
        tokio::time::timeout(std::time::Duration::from_secs(3), rx.recv())
            .await
            .unwrap()
    };
    assert!(matches!(next().await, Some(changes::Update::Online)));
    for (path, stamp) in [("/a", 0), ("/b", 2)] {
        let Some(changes::Update::Changed {
            project,
            generation,
        }) = next().await
        else {
            panic!("expected {path}")
        };
        assert_eq!((project.as_str(), generation), (path, Some(stamp)));
    }
    task.abort();
    server.await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn follow_reports_offline_before_retrying() {
    use std::time::{Duration, Instant};
    use tokio::{task::yield_now, time::advance};

    // Release a private port for the refusal, then listen there for the retry.
    let address = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    let port = address.port();
    let (tx, mut rx) = tokio::sync::mpsc::channel(1);
    let task = tokio::spawn(changes::follow(port, tx));
    let deadline = Instant::now() + Duration::from_secs(3);
    while rx.is_empty() {
        assert!(
            Instant::now() < deadline,
            "no update after connection refusal"
        );
        yield_now().await;
    }
    let changes::Update::Offline(message) = rx.try_recv().unwrap() else {
        panic!("expected an offline update");
    };
    assert_eq!(
        message,
        format!("Ori is not running on 127.0.0.1:{port}. Start it with ori serve. Retrying in 1s.")
    );
    let listener = tokio::net::TcpListener::bind(address).await.unwrap();
    advance(Duration::from_millis(999)).await;
    // Give real loopback I/O a chance to arrive without advancing the retry clock.
    let before_retry = Instant::now() + Duration::from_millis(30);
    while Instant::now() < before_retry {
        tokio::select! {
            biased;
            _=listener.accept()=>panic!("retried before the advertised delay"),
            _=yield_now()=>{},
        }
    }
    assert!(rx.is_empty());
    advance(Duration::from_millis(1)).await;
    let _pending = loop {
        tokio::select! {
            biased;
            connection=listener.accept()=>break connection.unwrap(),
            _=yield_now()=>{
                assert!(Instant::now()<deadline,"retry did not connect");
            }
        }
    };
    assert!(rx.is_empty());
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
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
    app.activate(Command::Navigate(Navigation::FilesOrProjects))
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
    let first = json!({"items":[log_event()],"next_cursor":"more"});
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
    respond(&mut app, log_file());
    assert!(app.loc.view == View::File);
    app.back();
    assert!(app.loc.view == View::Timeline);
    press(&mut app, KeyCode::Char(']'));
    let (more, args) = take_tool(&mut app, "timeline");
    assert_eq!(args["cursor"], "old");
    app.accept(refresh, Ok(page_reply(json!([]))));
    app.accept(
        more,
        Ok(Reply::Data(
            json!({"unavailable":[],"items":&burst_events(0)[..3]}),
        )),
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
    app.accept(id, Ok(Reply::Data(json!({"unavailable":[],"items":[]}))));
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
    let first = list_fixture(
        json!({"items":[{"project":PROJECT,"id":"Q1","type":"decision","resolution":"open"}],"next_cursor":"more"}),
        service::TaskList::Decisions,
        PROJECT,
    );
    let mut decision = json!({"project":PROJECT,"id":"Q2","type":"decision","resolution":"open"});
    decision_fields(&mut decision, PROJECT);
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
        assert!(app.view_error().is_none(), "{:?}", app.view_error());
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
    assert!(
        app.view_error()
            .is_some_and(|text| text.contains("History changed"))
    );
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
    app.accept(
        id,
        Ok(Reply::Data(
            json!({"unavailable":[],"items":&burst_events(1)[3..]}),
        )),
    );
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
            json!({"unavailable":[],"items":&events[..3],"next_cursor":"new"}),
        )),
    );
    let (id, args) = take_tool(&mut app, "timeline");
    assert_eq!(args["cursor"], "new");
    app.accept(
        id,
        Ok(Reply::Data(json!({"unavailable":[],"items":&events[3..]}))),
    );
    assert_eq!(app.rows, events);
    assert_eq!(app.selected(), selected);
}

fn open_inspector_decision(app: &mut App) {
    let question = json!({"project":PROJECT,"id":"Q1","type":"decision","resolution":"open"});
    app.inspector_action(app::InspectorAction::Decision(question.clone()))
        .unwrap();
    respond(app, question);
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
    open_inspector_decision(&mut app);
    press(&mut app, KeyCode::Esc);
    assert!(app.inspector.is_some());
    let (old, _) = app.requests.pop().unwrap();
    press(&mut app, KeyCode::Esc);
    app.accept(old, Ok(page_reply(json!([]))));
    app.refresh_if_changed();
    assert_eq!(app.requests.len(), 1, "{}", app.status);
    respond(&mut app, tasks);
    assert_eq!(app.selected()["id"], "T1");
}

#[test]
fn timeline_retries_refresh_discarded_while_reading_file() {
    let mut app = log_timeline();
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    press(&mut app, KeyCode::Enter);
    respond(&mut app, log_file());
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
    workspace_task_filter(&mut app);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Right);
    control(&mut app, 's');
    assert!(
        matches!(&app.requests.last().unwrap().1, Query::Operation{args,..} if args["tree_context"] == true)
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
    let mut app = log_timeline();
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    let (refresh, _) = take_tool(&mut app, "timeline");
    press(&mut app, KeyCode::Char('1'));
    app.accept(refresh, Ok(page_reply(json!(burst_events(1)))));
    empty_project_overview(&mut app);
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('4'));
    assert!(matches!(app.loc.view, View::AllTasks(_)));
    assert_eq!(pending_operation(&app, "task_list")["all"], true);
    respond(&mut app, json!({"items":[burst_task(1)]}));
    app.refresh_if_changed();
    assert!(app.requests.is_empty(), "spurious refresh on All tasks");

    let mut app = log_timeline();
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
    open_inspector_decision(&mut app);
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

    let mut app = log_timeline();
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    press(&mut app, KeyCode::Enter);
    respond(&mut app, log_file());
    respond(&mut app, updated.clone());
    app.activate(Command::Navigate(Navigation::Timeline))
        .unwrap();
    respond(&mut app, updated);
    app.refresh_if_changed();
    assert!(app.requests.is_empty(), "direct reload did not clear flag");
}

#[test]
fn retry_hidden_on_detail_views_and_clears_workspace_error() {
    let mut app = log_timeline();
    press(&mut app, KeyCode::Enter);
    respond(&mut app, log_file());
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
    empty_project_overview(&mut app);
    app.error("Cannot read workspace");
    check_read_retry(&mut app);
    empty_project_overview(&mut app);
    app.refresh_if_changed();
    assert!(app.view_error().is_none() && app.status.is_empty());
    let screen = render(&mut app, 120, 24).0;
    assert!(!footer_row(&screen).contains("r retry"), "{screen}");
    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    assert!(matches!(
        app.requests.as_slice(),
        [(
            _,
            Query::Overview {
                needs_you: Some(_),
                ..
            }
        )]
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
    assert!(app.view_error().is_some());
    check_read_retry(&mut app);
    burst_overview(&mut app, 2);
    respond(&mut app, tasks);
    burst_inspector(&mut app, 2);
    app.refresh_if_changed();
    assert!(app.view_error().is_none());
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
    assert!(app.view_error().is_none());
    let screen = render(&mut app, 120, 24).0;
    assert!(!footer_row(&screen).contains("r retry"), "{screen}");
}

#[test]
fn more_during_foreground_read_preserves_status_and_request() {
    for key in [
        KeyCode::Char('3'),
        KeyCode::Char('2'),
        KeyCode::Char('4'),
        KeyCode::Char('6'),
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
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('4'));
    assert_eq!(pending_operation(&app, "task_list")["all"], true);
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
            KeyCode::Char('6'),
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
    workspace_task_filter(&mut app);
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
    workspace_task_filter(&mut app);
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
    open_inspector_decision(&mut app);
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
    assert!(app.view_error().is_some());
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
    open_inspector_decision(&mut app);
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
    assert!(app.view_error().is_none(), "{:?}", app.view_error());
    let (retry1, args) = take_tool(&mut app, "timeline");
    assert!(args.get("cursor").is_none());
    app.accept(
        retry1,
        Ok(Reply::Data(
            json!({"unavailable":[],"items":&events[..3],"next_cursor":"fresh"}),
        )),
    );
    let (retry2, args) = take_tool(&mut app, "timeline");
    assert_eq!(args["cursor"], "fresh");
    app.accept(
        retry2,
        Ok(Reply::Data(json!({"unavailable":[],"items":&events[3..]}))),
    );
    assert!(app.view_error().is_none());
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
        assert!(matches!(query, Query::Operation { .. }));
        app.accept(id, Err(service_failure(code, "Read failed")));
        assert_eq!(app.rows, rows);
        assert!(
            app.view_error().is_none() && app.requests.is_empty(),
            "{:?}",
            app.view_error()
        );
        app.refresh_if_changed();
        assert!(app.requests.is_empty());
        app.idle_tick();
        app.refresh_if_changed();
        assert!(matches!(
            app.requests.last().unwrap().1,
            Query::Operation { .. }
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
        assert!(matches!(query, Query::Operation { .. }));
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
        Navigation::FilesOrProjects,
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
        assert!(app.view_error().is_none(), "{:?}", app.view_error());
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
    assert!(app.view_error().is_some());
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.view_error().unwrap_or_default(), "read failed");
}

#[tokio::test(start_paused = true)]
async fn idle_tick_during_frequent_events() {
    use tokio::time::{Duration, Instant, advance, timeout};
    let mut next_tick = Instant::now() + IDLE_REDRAW;
    let deadline = next_tick;
    let mut events = 0;
    for _ in 0..9 {
        advance(Duration::from_millis(100)).await;
        tokio::select! {
            biased;
            _ = wait_for_redraw(&mut next_tick,None,None)=>panic!("early idle tick"),
            _ = std::future::ready(())=>events+=1,
        }
        assert_eq!(next_tick, deadline);
    }
    advance(Duration::from_millis(100)).await;
    assert!(
        timeout(
            Duration::from_millis(1),
            wait_for_redraw(&mut next_tick, None, None)
        )
        .await
        .expect("frequent events prevented the idle tick")
    );
    assert!(events > 1);
    assert_eq!(next_tick, deadline + IDLE_REDRAW);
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
        assert!(app.view_error().is_none(), "stale first attempt");
        assert!(app.list_page().unwrap().more());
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
        assert!(app.view_error().is_some() && app.requests.is_empty());
        assert!(app.list_page().unwrap().more());
        app.load(true);
        assert!(!app.requests.is_empty());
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
                load_view(&mut app, view.clone());
                let (id, query) = app.requests.pop().unwrap();
                let mut page = fixture_data(&query, json!({"items":[row]}), PROJECT);
                let item = &mut page["items"][0];
                item.as_object_mut().unwrap().remove(key);
                if let Some(value) = invalid {
                    item[key] = value;
                }
                app.accept(id, fixture_reply(&query, page));
                assert!(app.view_error().is_some(), "accepted invalid {key}");
                render(&mut app, 120, 30);
            }
        }
    }
}

#[test]
fn paging_project_order() {
    let mut app = ready();
    app.loc.project = None;
    app.set_view(View::Inbox(app::DecisionFilter::Answered));
    app.load(false);
    let (_, args) = take_tool(&mut app, "task_decisions");
    assert_eq!(args["project_order"], json!(app.projects));
}

#[test]
fn paging_invalid_project() {
    let mut app = ready();
    load_view(&mut app, View::AllTasks(app::TaskFilter::Current));
    let (id, _) = app.requests.pop().unwrap();
    let mut row = json!({"id":"T1"});
    task_summary(&mut row, PROJECT);
    row.as_object_mut().unwrap().remove("project");
    app.accept(
        id,
        page_response("task_list", json!({"items":[row],"unavailable":[]})),
    );
    assert!(app.view_error().is_some());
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
    assert!(app.view_error().is_none());
}

#[test]
fn short_history_pages_keep_depth_on_stale_extension() {
    use service::TaskList::History;
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    burst_overview(&mut app, 0);
    app.open().unwrap();
    let mut data = json!({"record":burst_task(0),"page":{"items":[]}});
    let history = |first, count, cursor| json!({"events":(first..first+count).rev().map(|id| json!({"id":id,"type":"note"})).collect::<Vec<_>>(),"next_cursor":cursor});
    data["work"]["history"] = history(9, 5, "second");
    respond(&mut app, data.clone());
    assert!(app.requests.is_empty());
    app.inspector_action(app::InspectorAction::More(History, json!("second")))
        .unwrap();
    respond(&mut app, history(3, 6, "third"));
    assert_eq!(
        app.inspector.as_ref().unwrap().work["history"]["events"]
            .as_array()
            .unwrap()
            .len(),
        11
    );
    app.inspector_action(app::InspectorAction::More(History, json!("third")))
        .unwrap();
    stale_page(&mut app);
    app.refresh_if_changed();
    let [(_, Query::Task { loaded, .. })] = app.requests.as_slice() else {
        panic!("expected replay")
    };
    assert_eq!(loaded.history, 2);
    data["work"]["history"] = history(3, 32, "fresh-third");
    data["work"]["history"]["pages"] = 2.into();
    respond(&mut app, data);
    assert!(
        matches!(app.requests.as_slice(), [(_,Query::TaskPage { list: History, cursor, .. })] if cursor == "fresh-third")
    );
    respond(&mut app, history(1, 2, "fourth"));
    let task = app.inspector.as_ref().unwrap();
    assert_eq!(task.work["history"]["events"].as_array().unwrap().len(), 34);
    assert_eq!(task.work["history"]["next_cursor"], "fourth");
}

#[test]
fn work_refresh_seeks_displaced_notes_children_and_distinct_links() {
    use service::TaskList::*;
    for (list, key, rows) in [
        (
            Notes,
            "notes",
            ["3", "2", "1"].map(|id| json!({"event_id":id,"type":"note","text":id})),
        ),
        (
            Children,
            "children",
            ["C", "B", "A"].map(|id| json!({"id":id,"title":id})),
        ),
        (
            Links,
            "links",
            [
                listed_link("T", "A", "block", "A"),
                listed_link("T", "B", "block", "B"),
                listed_link("T", "B", "duplicate", "B"),
            ],
        ),
    ] {
        let (mut app, mut data) = refreshing_work();
        data["work"][key] = json!({"items":&rows[1..],"next_cursor":"old"});
        respond(&mut app, data.clone());
        let task = app.inspector.as_mut().unwrap();
        task.index = 1;
        page_change(&mut app, 2);
        burst_overview(&mut app, 2);
        data["work"][key] = json!({"items":&rows[..2],"next_cursor":"fresh"});
        respond(&mut app, data);
        assert!(
            matches!(app.requests.as_slice(), [(_,Query::TaskPage { list: section, cursor, .. })] if *section == list && cursor == "fresh"),
            "{key}"
        );
        respond(&mut app, json!({"items":[rows[2]]}));
        assert_eq!(app.inspector.as_ref().unwrap().index, 2, "{key}");
    }
}

#[test]
fn files_refresh_seeks_the_selected_task_and_name() {
    let mut app = burst_inspector_open();
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Files))
        .unwrap();
    let file = |id| json!({"task_id":id,"name":"report"});
    let read = |first, second| json!({"record":burst_task(0),"page":{"items":[file(first),file(second)],"next_cursor":"next"}});
    respond(&mut app, read("B", "C"));
    app.inspector.as_mut().unwrap().index = 1;
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    assert!(matches!(
        app.requests.as_slice(),
        [(
            _,
            Query::Task {
                tab: app::TaskTab::Files,
                ..
            }
        )]
    ));
    respond(&mut app, read("A", "B"));
    assert!(
        matches!(app.requests.as_slice(), [(_,Query::TaskPage { list: service::TaskList::Files, cursor, .. })] if cursor == "next")
    );
    respond(&mut app, json!({"items":[file("C")]}));
    assert_eq!(app.inspector.as_ref().unwrap().index, 2);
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
    assert_eq!(task.work["history"]["next_cursor"], "old");
    press(&mut app, KeyCode::Char(']'));
    assert!(matches!(
        app.requests.last(),
        Some((_, Query::TaskPage { .. }))
    ));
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
    let record = task_detail(burst_task(1), PROJECT);
    let edit = |record| {
        app::validate_reply(Reply::EditLatest(EditLatest {
            record,
            author: json!({}),
        }))
    };
    let write = |record, links| {
        app::validate_reply(Reply::TaskWriteDetails(TaskWriteDetails {
            record,
            links,
            ..Default::default()
        }))
    };
    let link = listed_link("T1", "T2", "relate", "");
    edit(record.clone()).unwrap();
    write(record.clone(), vec![]).unwrap();
    write(record.clone(), vec![link.clone()]).unwrap();
    let mut missing = record.clone();
    missing.as_object_mut().unwrap().remove("id");
    for reply in [edit(missing.clone()), write(missing, vec![])] {
        assert_eq!(
            reply.err().expect("accepted task without id").to_string(),
            "Missing task id"
        );
    }
    for key in link.as_object().unwrap().keys() {
        let mut invalid = link.clone();
        invalid.as_object_mut().unwrap().remove(key);
        let result = write(record.clone(), vec![invalid]);
        assert_eq!(
            result.err().expect("accepted malformed link").to_string(),
            "Invalid link",
            "missing {key}"
        );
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
    #[derive(Clone)]
    struct Client;
    impl crate::client_transfer::OperationClient for Client {
        async fn operation(
            &self,
            name: &str,
            args: serde_json::Map<String, Value>,
        ) -> Result<Value> {
            assert_eq!(args["project"], PROJECT);
            match (name, args.get("task").and_then(Value::as_str)) {
                ("task_show", Some("T1")) => Ok(task_detail(burst_task(1), PROJECT)),
                ("task_show", Some("T2")) => {
                    let mut row = task_detail(json!({"id":"T2","title":"Invalid peer"}), PROJECT);
                    row["counts"]["links"] = Value::Null;
                    Ok(row)
                }
                _ => anyhow::bail!("Unexpected {name} {args:?}"),
            }
        }
    }
    let mut app = ready();
    app.write_on_task(form::TaskWrite::Link).unwrap();
    worker_reply(&mut app, Client).await;
    assert!(matches!(&app.mode, Mode::Form(f) if f.is_write(form::TaskWrite::Link)));
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "T2");
    app.request_choices(app.picker_deadline().unwrap());
    worker_reply(&mut app, Client).await;
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("Missing or invalid counts.links"),
        "{screen}"
    );
    assert!(!screen.contains("Invalid peer"));
    assert!(app.picker_deadline().is_none() && app.requests.is_empty());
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
    assert_eq!(app::MAX_SELECTION_PAGES, 16);
    let events = burst_events(80);
    for row in events.iter().take(2 + 16) {
        respond(&mut app, json!({"items":[row],"next_cursor":"more"}));
    }
    assert!(app.requests.is_empty());
    assert_eq!(app.loc.index, 5);
}

#[test]
fn finished_timeline_refresh_stops_at_the_loaded_page_count() {
    let mut app = refreshing_timeline();
    assert!(app.next.is_null());
    app.select_row(0);
    app.load(true);
    for page in burst_events(30).chunks(3).take(2) {
        respond(&mut app, json!({"items":page,"next_cursor":"more"}));
    }
    assert!(app.requests.is_empty(), "read beyond the two loaded pages");
    assert_eq!(app.next, "more");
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
            load_view(&mut app, view.clone());
            let mut invalid = row.clone();
            invalid[key] = json!([]);
            let field = if view == View::History {
                "events"
            } else {
                "items"
            };
            respond(&mut app, json!({field:[invalid]}));
            assert!(app.view_error().is_some(), "accepted invalid {key}");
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
            let (screen, hits) = render(&mut app, 120, 24);
            let visible = |row| {
                hits.iter()
                    .any(|(_, hit)| matches!(hit, Hit::InspectorIndex(i) if *i == row))
            };
            assert!(visible(index as usize + n as usize), "{screen}");
            if index == 1 && n <= 2 {
                assert!(visible(0), "{screen}");
            }
            assert_eq!(
                screen.contains(&format!("↑ {n} new")),
                index == 11,
                "{screen}"
            );
        }
    }
}

#[test]
fn refresh_tree_preserves_error_until_swap() {
    for filter in [false, true] {
        let mut app = paged_tree(filter);
        app.load(true);
        respond(&mut app, refresh_roots(&["B"], Some("next")));
        app.load(true);
        let (id, _) = take_tool(&mut app, "task_list");
        app.accept(id, Err(anyhow::anyhow!("read failed")));
        let status = app.view_error().unwrap();
        assert!(status.contains("read failed"));
        page_change(&mut app, 1);
        burst_overview(&mut app, 1);
        for attempt in 0..2 {
            respond(&mut app, refresh_roots(&["A"], Some("fresh")));
            assert!(
                app.view_error().as_ref() == Some(&status),
                "before swap {:?}",
                app.view_error()
            );
            let (id, _) = take_tool(&mut app, "task_list");
            if attempt == 0 {
                app.accept(id, Err(anyhow::anyhow!("background failure")));
                assert!(app.view_error().as_ref() == Some(&status));
                assert!(render(&mut app, 120, 24).0.contains("r retry"));
                app.idle_tick();
                app.refresh_if_changed();
            } else {
                app.accept(id, Ok(Reply::Data(refresh_roots(&["B"], None))));
                assert!(app.view_error().is_none() && app.status.is_empty());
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
    assert!(
        app.view_error()
            .is_some_and(|text| text.contains("child failed"))
    );
    respond(&mut app, refresh_roots(&[], None));
    assert!(app.view_error().is_none() && app.requests.is_empty());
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
        assert!(
            app.view_error()
                .is_some_and(|text| text.contains("more failed"))
        );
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
    assert!(app.requests.is_empty() && app.view_error().is_none());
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
        app.view_error()
            .is_some_and(|text| text.contains("read failed")),
        "{:?}",
        app.view_error()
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
    app.viewport.first = 1;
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
    assert_eq!(app.viewport.first, 2);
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
fn new_rows_stop_at_the_surviving_first_visible_row() {
    let rows = |s: &str| s.chars().map(|id| json!({"id":id})).collect::<Vec<_>>();
    let mut viewport = picker::ListViewport::default();
    viewport.place(2);
    viewport.refresh(&rows("abcd"), &rows("xcyd"));
    assert_eq!(viewport.first, 1);
    assert_eq!(viewport.marker(1).as_deref(), Some("↑ 1 new"));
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
    assert!(app.view_error().is_some() && app.requests.is_empty());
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
    assert_eq!(app.viewport.first, before + 1);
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
    assert!(app.view_error().is_none() && app.requests.len() == 1);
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
fn selected_option_is_monitored_before_entering_a_reason() {
    let mut app = ready();
    review_first_option(&mut app);
    page_change(&mut app, 2);
    burst_overview(&mut app, 2);
    let (id, args) = take_tool(&mut app, "task_show");
    assert_eq!(args["task"], "Q1");
    let mut latest = app.loc.owner.clone();
    latest["options"] = json!(["First revised", "Second"]);
    app.accept(id, Ok(decision_reply(latest)));
    let (id, _) = take_tool(&mut app, "task_history");
    app.accept(id, Ok(Reply::Data(json!({"events":[]}))));
    assert!(app.deferred.is_some());
    assert!(footer_row(&render(&mut app, 120, 40).0).contains("Ctrl+R reload"));
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Decision);
}

#[test]
fn changes_during_draft_comparison_get_one_followup() {
    for changed in [false, true] {
        let mut app = ready();
        review_first_option(&mut app);
        paste(&mut app, "Green");
        page_change(&mut app, 2);
        burst_overview(&mut app, 2);
        let (id, scope) = take_tool(&mut app, "task_show");
        for generation in [3, 4] {
            page_change(&mut app, generation);
            burst_overview(&mut app, generation);
            assert!(app.requests.is_empty());
        }
        app.accept(id, Ok(Reply::Data(app.loc.owner.clone())));
        app.refresh_if_changed();
        let (id, recheck) = take_tool(&mut app, "task_show");
        assert_eq!(recheck, scope);
        let mut latest = app.loc.owner.clone();
        if changed {
            latest["revision"] = 8.into();
        }
        app.accept(id, Ok(Reply::Data(latest)));
        if changed {
            let (id, _) = take_tool(&mut app, "task_history");
            app.accept(id, Ok(Reply::Data(json!({"events":[]}))));
        }
        app.refresh_if_changed();
        assert_eq!(app.deferred.is_some(), changed);
        assert!(app.requests.is_empty());
    }
}

fn respond_to_t1_inspector(app: &mut App, revision: u64) {
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Task { project, id, .. })] if project == PROJECT && id == "T1")
    );
    burst_inspector(app, revision);
}

fn begin_inspector_edit(app: &mut App) {
    respond_to_t1_inspector(app, 5);
    press(app, KeyCode::Char('e'));
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::TaskWriteDetails { scope, .. })] if scope["project"] == PROJECT && scope["task"] == "T1")
    );
    respond_to_edit(app, burst_task(5));
}

fn take_t1_comparison(app: &mut App) -> u64 {
    assert_eq!(app.requests.len(), 1);
    let (id, scope) = take_tool(app, "task_show");
    assert_eq!(scope, json!({"project":PROJECT,"task":"T1"}));
    id
}

#[test]
fn draft_rechecks_after_overlapping_change() {
    let mut app = blocked_workspace();
    app.open().unwrap();
    begin_inspector_edit(&mut app);
    control(&mut app, 'u');
    paste(&mut app, "Local title");

    page_change(&mut app, 1);
    burst_overview(&mut app, 5);
    let first = take_t1_comparison(&mut app);
    let held = task_detail(burst_task(5), PROJECT);
    page_change(&mut app, 2);
    burst_overview(&mut app, 6);
    assert!(app.requests.is_empty());
    app.accept(first, Ok(Reply::Data(held)));
    app.refresh_if_changed();
    assert!(app.deferred.is_none());
    let latest = take_t1_comparison(&mut app);
    app.accept(latest, Ok(Reply::Data(task_detail(burst_task(6), PROJECT))));
    assert_eq!(app.requests.len(), 1);
    let (history, scope) = take_tool(&mut app, "task_history");
    assert_eq!(scope, json!({"project":PROJECT,"task":"T1","limit":1}));
    app.accept(
        history,
        Ok(Reply::Data(
            json!({"events":[{"author":{"kind":"agent","agent":"reviewer"}}]}),
        )),
    );
    app.refresh_if_changed();
    let screen = render(&mut app, 140, 40).0;
    assert!(
        screen.contains("reviewer changed this task. Your draft is kept."),
        "{screen}"
    );
    assert!(screen.contains("Local title"), "{screen}");
    assert!(app.requests.is_empty() && !app.busy());
}

#[test]
fn discard_refreshes_inspector_and_covered_decision() {
    let mut app = ready();
    review_first_option(&mut app);
    press(&mut app, KeyCode::Esc);
    app.open_decision_owner().unwrap();
    begin_inspector_edit(&mut app);
    paste(&mut app, " draft");
    page_change(&mut app, 1);
    burst_overview(&mut app, 6);
    let read = take_t1_comparison(&mut app);
    app.accept(read, Ok(Reply::Data(task_detail(burst_task(5), PROJECT))));
    assert!(app.requests.is_empty());
    let mut decision = app.loc.owner.clone();
    decision["revision"] = json!(8);
    decision["title"] = json!("Updated question");

    press(&mut app, KeyCode::Esc);
    assert!(app.requests.is_empty());
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.top_layer(), Layer::Task);
    app.refresh_if_changed();
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Decision(args))] if args["project"] == PROJECT && args["task"] == "Q1")
    );
    respond(&mut app, decision);
    app.refresh_if_changed();
    respond_to_t1_inspector(&mut app, 6);
    assert_eq!(app.inspector.as_ref().unwrap().record["revision"], 6);
    app.refresh_if_changed();
    assert!(app.requests.is_empty() && !app.busy());
    press(&mut app, KeyCode::Esc);
    app.refresh_if_changed();
    assert!(app.inspector.is_none());
    assert!(app.loc.view == View::Decision);
    assert_eq!(app.loc.project.as_deref(), Some(PROJECT));
    assert_eq!(app.loc.owner["id"], "Q1");
    assert_eq!(app.loc.owner["revision"], 8);
    assert_eq!(app.loc.owner["title"], "Updated question");
    assert!(app.requests.is_empty() && !app.busy());
}

#[test]
fn clean_browse_task_forms_monitor_the_reviewed_revision() {
    for write in [
        form::TaskWrite::Edit,
        form::TaskWrite::Status,
        form::TaskWrite::Archive,
    ] {
        let mut app = blocked_workspace();
        app.write_on_task(write).unwrap();
        respond_to_task_write(
            &mut app,
            write,
            TaskWriteDetails {
                record: burst_task(1),
                ..Default::default()
            },
        );
        page_change(&mut app, 2);
        burst_overview(&mut app, 2);
        let (id, args) = take_tool(&mut app, "task_show");
        assert_eq!(args["task"], "T1");
        app.accept(id, Ok(Reply::Data(task_detail(burst_task(2), PROJECT))));
        let (history, _) = take_tool(&mut app, "task_history");
        app.accept(history, Ok(Reply::Data(json!({"events":[]}))));
        assert!(app.deferred.is_some());
        assert!(app.requests.is_empty());
    }
}

#[test]
fn inspector_draft_release_refreshes_the_covered_decision_and_inspector() {
    let mut app = ready();
    review_first_option(&mut app);
    app.close_review();
    app.open_decision_owner().unwrap();
    burst_inspector(&mut app, 1);
    app.write_on_task(form::TaskWrite::Note).unwrap();
    respond_to_task_write(
        &mut app,
        form::TaskWrite::Note,
        TaskWriteDetails {
            record: burst_task(1),
            ..Default::default()
        },
    );
    paste(&mut app, "Draft");
    page_change(&mut app, 2);
    burst_overview(&mut app, 2);
    let (id, args) = take_tool(&mut app, "task_show");
    assert_eq!(args["task"], "T1");
    app.accept(id, Ok(Reply::Data(task_detail(burst_task(1), PROJECT))));
    assert!(app.requests.is_empty(), "no duplicate comparison");
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Enter);
    app.refresh_if_changed();
    let (id, args) = take_tool(&mut app, "task_show");
    assert_eq!(args["task"], "Q1");
    app.accept(id, Ok(decision_reply(app.loc.owner.clone())));
    app.refresh_if_changed();
    assert_eq!(app.requests.len(), 1, "after covered read");
    assert!(
        matches!(app.requests[0].1, Query::Task { .. }),
        "inspector read next"
    );
    burst_inspector(&mut app, 2);
    app.refresh_if_changed();
    assert!(app.requests.is_empty());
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

fn stale_workspace_page(app: &mut App) {
    stale_page(app);
    app.refresh_if_changed();
    let status = app.overview.as_ref().unwrap().status.clone();
    overview_reply(app, status, vec![]);
    let args = pending_operation(app, "task_list");
    assert_eq!(args["project_order"], json!([PROJECT, "/work/Beta"]));
    assert!(!args.contains_key("cursor"));
}

fn stale_page(app: &mut App) {
    let (id, _) = app.requests.pop().expect("continuation");
    app.accept(id, Err(service_failure("cursor_stale", "changed")));
}

fn fail_read(app: &mut App) {
    let (id, _) = app.requests.pop().expect("pending read");
    app.accept(id, Err(anyhow::anyhow!("read failed")));
}

fn paged_tree(filtered: bool) -> App {
    let mut app = tree_request(filtered);
    respond(&mut app, refresh_roots(&["A"], Some("old")));
    app
}

#[test]
fn failed_overview_allows_page_retry() {
    for mut app in [
        batch_list(View::Timeline),
        paged_tree(false),
        paged_tree(true),
    ] {
        press(&mut app, KeyCode::End);
        page_change(&mut app, 1);
        press(&mut app, KeyCode::Char(']'));
        assert!(app.queued_more());
        fail_read(&mut app);
        press(&mut app, KeyCode::Enter);
        assert!(app.busy(), "retry dropped after overview failure");
    }
}

#[test]
fn failed_overview_drops_tree_page_demand() {
    for mut app in [paged_tree(false), paged_tree(true)] {
        page_change(&mut app, 1);
        press(&mut app, KeyCode::Char(']'));
        fail_read(&mut app);
        page_change(&mut app, 2);
        assert!(!app.list_page().unwrap().loading());
        burst_overview(&mut app, 2);
        respond(&mut app, refresh_roots(&["A"], Some("fresh")));
        assert!(app.requests.is_empty());
    }
}

#[test]
fn skipped_projects_refresh_leaves_no_page_queued() {
    let mut app = ready();
    app.set_view(View::Projects(ProjectSegment::Registered));
    app.load(false);
    page_change(&mut app, 1);
    // Exercise overview cleanup independently of the finished-list guard.
    app.next = json!("old");
    app.load(true);
    assert!(app.queued_more());
    burst_overview(&mut app, 1);
    assert!(!app.queued_more());
}

#[test]
fn deferred_decision_refresh_leaves_no_page_queued() {
    let mut app = ready();
    review_first_option(&mut app);
    paste(&mut app, "Draft reason");
    page_change(&mut app, 1);
    app.next = json!("old");
    app.load(true);
    assert!(app.queued_more());
    burst_overview(&mut app, 1);
    assert!(!app.queued_more());
}

#[test]
fn queued_tree_page_reports_failure() {
    for mut app in [paged_tree(false), paged_tree(true)] {
        page_change(&mut app, 1);
        press(&mut app, KeyCode::Char(']'));
        burst_overview(&mut app, 1);
        respond(&mut app, refresh_roots(&["A"], Some("fresh")));
        fail_read(&mut app);
        assert!(
            app.view_error()
                .is_some_and(|text| text.contains("read failed"))
        );
        assert_eq!(app.pending_page_action().copied(), None);
    }
}

#[test]
fn finished_list_ignores_bracket_during_overview() {
    let mut app = batch_list(View::Timeline);
    app.next = Value::Null;
    page_change(&mut app, 1);
    press(&mut app, KeyCode::Char(']'));
    assert!(!app.queued_more());
    burst_overview(&mut app, 1);
    assert_eq!(app.pending_page_action().copied(), None);
}

#[test]
fn finished_list_ignores_bracket_during_refresh() {
    let mut app = batch_list(View::Timeline);
    app.next = Value::Null;
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.pending_page_action().copied(), None);
    respond(
        &mut app,
        json!({"items":[page_row(0)],"next_cursor":"fresh"}),
    );
    assert!(app.requests.is_empty());
}

fn check_failed_activation(mut app: App, replay: bool) {
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Enter);
    if replay {
        stale_page(&mut app);
    }
    assert_eq!(
        app.pending_page_action().copied(),
        Some(app::PageAction { select_added: true })
    );
    fail_read(&mut app);
    assert!(app.view_error().is_some());
    assert_eq!(app.pending_page_action().copied(), None);
}

#[test]
fn failed_browse_page_clears_activation() {
    check_failed_activation(batch_list(View::Timeline), false);
}

#[test]
fn failed_replacement_clears_activation() {
    check_failed_activation(batch_list(View::Timeline), true);
}

#[test]
fn failed_needs_page_clears_activation() {
    check_failed_activation(blocked_workspace(), false);
}

fn paged_log() -> App {
    let mut app = log_tab_burst();
    respond(
        &mut app,
        json!({"record":burst_task(0),"page":{"items":burst_events(0),"next_cursor":"old"}}),
    );
    press(&mut app, KeyCode::End);
    app
}

fn replay_log(app: &mut App) {
    respond(
        app,
        json!({"record":burst_task(1),"page":{"items":burst_events(0),"next_cursor":"new"}}),
    );
}

fn buffered_log() -> App {
    let mut app = paged_log();
    page_change(&mut app, 1);
    press(&mut app, KeyCode::Enter);
    burst_overview(&mut app, 1);
    replay_log(&mut app);
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::TaskPage { .. })]
    ));
    app
}

#[test]
fn inspector_preflight_shows_browse_status() {
    for key in ['c', 's'] {
        let mut browse = ready();
        press(&mut browse, KeyCode::Char(key));
        let mut inspector = paged_log();
        press(&mut inspector, KeyCode::Char(']'));
        press(&mut inspector, KeyCode::Char(key));
        for app in [&mut browse, &mut inspector] {
            let screen = render(app, 120, 40).0;
            assert!(
                footer_row(&screen).contains("Loading…"),
                "{key}: {}",
                footer_row(&screen)
            );
        }
    }
}

#[test]
fn inspector_preflight_preserves_log_page() {
    for supersede in [false, true] {
        let mut app = paged_log();
        press(&mut app, KeyCode::Char(']'));
        let (late, Query::TaskPage { .. }) = app.requests.pop().unwrap() else {
            panic!("expected Log continuation")
        };
        press(&mut app, KeyCode::Char('c'));
        assert!(app.task_page_pending());
        let (prepare, _) = take_task_write(&mut app, form::TaskWrite::Note);
        if supersede {
            press(&mut app, KeyCode::Char('N'));
        }
        app.accept(
            prepare,
            Ok(write_reply(TaskWriteDetails {
                record: burst_task(0),
                ..Default::default()
            })),
        );
        let write = if supersede {
            form::TaskWrite::Add
        } else {
            form::TaskWrite::Note
        };
        assert!(matches!(&app.mode, Mode::Form(form) if form.is_write(write)));
        app.accept(late, Err(anyhow::anyhow!("superseded")));
        app.refresh_if_changed();
        assert!(matches!(app.requests.as_slice(), [(_, Query::Task { .. })]));
        respond(
            &mut app,
            json!({"record":burst_task(0),"page":{"items":burst_events(0),"next_cursor":"fresh"}}),
        );
        assert!(
            matches!(app.requests.as_slice(), [(_, Query::TaskPage { cursor, .. })] if cursor == "fresh")
        );
        respond(&mut app, json!({"items":[page_row(90)]}));
        press(&mut app, KeyCode::Esc);
        assert!(render(&mut app, 120, 40).0.contains("tl 90"));
    }
}

#[test]
fn saved_log_replays_buffered_page() {
    let mut app = buffered_log();
    let (late, _) = app.requests.pop().unwrap();
    press(&mut app, KeyCode::Char('L'));
    paste(&mut app, "Review complete");
    app.submit().unwrap();
    let (save, _) = take_tool(&mut app, "task_log");
    app.accept(save, Ok(Reply::Data(json!({"event_id":"saved"}))));
    app.accept(late, Err(anyhow::anyhow!("superseded")));
    app.refresh_if_changed();
    assert!(matches!(app.requests.as_slice(), [(_, Query::Task { .. })]));
    respond(
        &mut app,
        json!({"record":burst_task(2),"page":{"items":burst_events(0),"next_cursor":"fresh"}}),
    );
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::TaskPage { cursor, .. })] if cursor == "fresh"),
        "save lost the requested page"
    );
}

#[test]
fn stale_decisions_retry_extends_after_overview_failure() {
    let mut app = ready();
    app.loc.project = None;
    press(&mut app, KeyCode::Char('2'));
    let page = |cursor| json!({"items":[{"project":PROJECT,"id":"A","type":"decision","title":"First"}],"next_cursor":cursor});
    respond(&mut app, page("old"));
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Enter);
    stale_page(&mut app);
    app.refresh_if_changed();
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::Overview { .. })]
    ));
    fail_read(&mut app);
    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    burst_overview(&mut app, 2);
    respond(&mut app, page("fresh"));
    app.refresh_if_changed();
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Operation { args, .. })] if args["cursor"] == "fresh"),
        "retry stopped at the committed depth"
    );
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"B","type":"decision","title":"Second"}]}),
    );
    assert_eq!(app.selected()["id"], "B");
}

#[test]
fn tree_refresh_drops_failure_for_exhausted_branch() {
    let mut app = paged_tree(false);
    press(&mut app, KeyCode::Char(']'));
    fail_read(&mut app);
    assert_eq!(app.view_error().as_deref(), Some("read failed"));
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(&mut app, refresh_roots(&["A"], None));
    assert_eq!(app.view_error(), None);
}

fn disconnect_read(app: &mut App) {
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(service::Unreachable.into()));
    app.refresh_if_changed();
}

#[test]
fn unloaded_tree_recovers_on_reconnect_or_retry() {
    for filtered in [false, true] {
        for retry in [false, true] {
            let mut app = App::new(Start::Project(PROJECT.into()), jiff::tz::TimeZone::UTC);
            burst_overview(&mut app, 0);
            app.changed(changes::Update::Online);
            if filtered {
                respond(&mut app, refresh_roots(&["A"], None));
                app.filter_tree(json!({"text":"Task"}));
            }
            disconnect_read(&mut app);
            let screen = render(&mut app, 140, 36).0;
            assert!(
                screen.contains("No data loaded yet.")
                    && !screen.contains("No open tasks.")
                    && !screen.contains("No tasks match")
                    && !screen.contains("Loading tasks"),
                "{screen}"
            );
            assert_eq!(app.browse_error(), None);
            if retry {
                check_read_retry(&mut app);
            } else {
                reconnect(&mut app);
            }
            burst_overview(&mut app, 1);
            let screen = render(&mut app, 140, 36).0;
            assert!(
                screen.contains("Loading tasks…"),
                "filtered={filtered}, retry={retry}, requests={} {screen}",
                app.requests.len()
            );
            respond(&mut app, refresh_roots(&["B"], None));
            assert_eq!(app.selected()["id"], "B");
            page_change(&mut app, 2);
            burst_overview(&mut app, 2);
            disconnect_read(&mut app);
            let screen = render(&mut app, 140, 36).0;
            assert!(
                screen.contains("Showing data from")
                    && screen.contains("Task B")
                    && !screen.contains("No data loaded yet."),
                "{screen}"
            );
        }
    }
}

#[test]
fn first_page_age_follows_the_open_view() {
    for view in [
        View::AllTasks(app::TaskFilter::Current),
        View::History,
        View::Decision,
        View::Projects(ProjectSegment::Registered),
        View::Task,
        View::File,
        View::HistoryEvent,
    ] {
        let mut app = ready();
        app.loc.owner = match view {
            View::History => app.selected(),
            View::Decision => {
                json!({"id":"Q1","type":"decision","title":"Which lamp?","resolution":"open"})
            }
            View::HistoryEvent => burst_events(0).remove(0),
            View::File => {
                json!({"name":"report.txt","task_id":"T1","source":"stored","revision":5,"versions":[]})
            }
            _ => {
                app.loc.project = None;
                Value::Null
            }
        };
        load_view(&mut app, view.clone());
        let pending = matches!(view, View::AllTasks(_) | View::History | View::Decision);
        if pending {
            disconnect_read(&mut app);
        } else {
            app.changed(changes::Update::Offline("closed".into()));
        }
        let screen = render(&mut app, 140, 36).0;
        assert_eq!(
            screen.contains("No data loaded yet."),
            pending,
            "{} {screen}",
            view.title()
        );
        assert_eq!(app.browse_error(), None, "{}", view.title());
    }
}

#[test]
fn loaded_tree_keeps_age_after_failed_refresh() {
    let mut app = paged_tree(false);
    app.refresh_tree();
    fail_read(&mut app);
    app.changed(changes::Update::Offline("closed".into()));
    let screen = render(&mut app, 140, 36).0;
    assert!(
        screen.contains("Showing data from") && screen.contains("Task A"),
        "{screen}"
    );
    assert_eq!(app.browse_error().as_deref(), Some("read failed"));
}

#[test]
fn loaded_decision_keeps_options_offline() {
    let question = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Which lamp?",
        "resolution":"open","revision":7,"options_total":2,"options":["First","Second"]});
    let mut app = decision_card(question);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    disconnect_read(&mut app);
    let screen = render(&mut app, 140, 36).0;
    assert!(
        screen.contains("Showing data from")
            && screen.contains("Second")
            && !screen.contains("No data loaded yet."),
        "{screen}"
    );
    assert_eq!(app.browse_error(), None);
}

#[test]
fn timeline_filter_before_first_page_recovers_on_reconnect() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    take_tool(&mut app, "timeline");
    press(&mut app, KeyCode::Char('L'));
    assert!(
        matches!(app.requests.last(), Some((_, Query::Operation { args, .. })) if args.get("groups").is_some())
    );
    disconnect_read(&mut app);
    let screen = render(&mut app, 140, 36).0;
    assert!(
        screen.contains("No data loaded yet.") && !screen.contains("No matching events."),
        "{screen}"
    );
    reconnect(&mut app);
    burst_overview(&mut app, 1);
    burst_list(&mut app, 1);
    assert!(!app.rows.is_empty());
}

#[test]
fn unloaded_workspace_waits_for_its_sections() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('1'));
    disconnect_read(&mut app);
    let screen = render(&mut app, 140, 36).0;
    assert!(
        screen.contains("No data loaded yet.") && !screen.contains("Nothing needs you"),
        "{screen}"
    );
    reconnect(&mut app);
    burst_overview(&mut app, 1);
    assert_eq!(app.selected()["id"], "T1");
}

#[test]
fn unloaded_picker_has_no_empty_result() {
    let mut app = ready();
    press(&mut app, KeyCode::Char(':'));
    respond(&mut app, json!({"items":[]}));
    paste(&mut app, "lantern");
    app.request_choices(app.picker_deadline().unwrap());
    disconnect_read(&mut app);
    let screen = render(&mut app, 120, 36).0;
    assert!(
        !screen.contains("No matching commands") && !screen.contains("Loading…"),
        "{screen}"
    );
}

#[test]
fn flows_and_files_wait_for_their_first_reply() {
    let mut incorrect = Vec::new();
    for (key, empty) in [('5', "No flows in this state."), ('6', "No files yet.")] {
        let mut app = ready();
        press(&mut app, KeyCode::Char(key));
        let screen = render(&mut app, 140, 36).0;
        if screen.contains(empty)
            || !screen
                .lines()
                .any(|line| line.trim_start().starts_with("Loading…"))
        {
            incorrect.push(key);
        }
    }
    assert!(
        incorrect.is_empty(),
        "views without a loading line: {incorrect:?}"
    );
}

#[test]
fn unreachable_first_page_is_not_empty() {
    for (key, empty) in [
        ('2', "No decisions"),
        ('3', "No matching events."),
        ('5', "No flows in this state."),
        ('6', "No files yet."),
    ] {
        let mut app = ready();
        press(&mut app, KeyCode::Char(key));
        let (id, _) = app.requests.pop().unwrap();
        app.accept(id, Err(service::Unreachable.into()));
        assert_eq!(app.browse_error(), None);
        let screen = render(&mut app, 140, 36).0;
        assert!(
            screen.contains("Ori daemon is not reachable.")
                && screen.contains("r retry")
                && !screen.contains(empty)
                && !screen.contains("PREVIEW")
                && !screen.contains("Showing data from"),
            "{screen}"
        );
        check_read_retry(&mut app);
        burst_overview(&mut app, 1);
        respond(&mut app, json!({"items":[]}));
        let screen = render(&mut app, 140, 36).0;
        assert!(
            screen.contains(empty) && !screen.contains("not reachable"),
            "{screen}"
        );

        page_change(&mut app, 2);
        burst_overview(&mut app, 2);
        burst_list(&mut app, 2);
        let rows = app.rows.clone();
        assert!(!rows.is_empty());
        page_change(&mut app, 3);
        burst_overview(&mut app, 3);
        let (id, _) = app.requests.pop().unwrap();
        app.accept(id, Err(service::Unreachable.into()));
        assert_eq!(app.rows, rows);
        let screen = render(&mut app, 140, 36).0;
        assert!(
            screen.contains("Showing data from") && !screen.contains(empty),
            "{screen}"
        );
    }
}

fn work_refresh_with_notes() -> App {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    burst_overview(&mut app, 0);
    app.open().unwrap();
    let events = burst_events(19);
    respond(
        &mut app,
        json!({"record":burst_task(0),"work":{
            "notes":{"items":events[..16],"next_cursor":"old notes"},
            "history":{"events":events[..16],"next_cursor":"old history"}
        }}),
    );
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    app
}

fn refreshed_work(notes: Option<&str>) -> Value {
    let events = burst_events(20);
    json!({"record":burst_task(1),"work":{
        "notes":{"items":events[..16],"next_cursor":notes},
        "history":{"events":events[..16],"next_cursor":"history"}
    }})
}

#[test]
fn notes_extension_survives_history_seek() {
    check_notes_and_history(false);
}

#[test]
fn exhausted_notes_allow_history_seek() {
    check_notes_and_history(true);
}

fn check_notes_and_history(exhausted: bool) {
    let mut app = work_refresh_with_notes();
    press(&mut app, KeyCode::Char(']'));
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Up);
    let events = burst_events(20);
    respond(&mut app, refreshed_work((!exhausted).then_some("notes")));
    if !exhausted {
        assert!(
            matches!(app.requests.as_slice(), [(_, Query::TaskPage { cursor, .. })] if cursor == "notes")
        );
        respond(
            &mut app,
            json!({"items":events[16..32],"next_cursor":"notes 3"}),
        );
    }
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::TaskPage { cursor, .. })] if cursor == "history")
    );
    respond(
        &mut app,
        json!({"events":events[16..32],"next_cursor":"history 3"}),
    );
    assert!(app.requests.is_empty(), "unexpected third page");
    let task = app.inspector.unwrap();
    assert_eq!(
        task.work["notes"]["items"].as_array().unwrap().len(),
        if exhausted { 16 } else { 32 }
    );
    assert_eq!(task.work["notes"]["next_cursor"].is_null(), exhausted);
    assert!(
        matches!(task.selected_action(), Some(app::InspectorAction::History(event)) if event["event_id"] == events[16]["event_id"])
    );
}

fn pending_project_details(app: &mut App) -> u64 {
    app.request_page_details();
    take_project_details(app)
}

fn take_project_details(app: &mut App) -> u64 {
    let index = app
        .requests
        .iter()
        .position(|(_, q)| matches!(q, Query::ProjectPage(_)))
        .unwrap();
    app.requests.remove(index).0
}

#[test]
fn history_seek_does_not_send_queued_notes() {
    let mut app = work_refresh_with_notes();
    app.loc.project = Some(PROJECT.into());
    let project = pending_project_details(&mut app);
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Up);
    respond(&mut app, refreshed_work(Some("notes")));
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::TaskPage { cursor, .. })] if cursor == "history")
    );
    press(&mut app, KeyCode::Home);
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.task_page_list(), Some(service::TaskList::Notes));
    app.accept(project, Err(service::Unreachable.into()));
    assert!(!app.task_page_pending());
    respond(&mut app, json!({"events":burst_events(20)[16..32]}));
    assert!(app.requests.is_empty());
}

#[test]
fn served_notes_survive_unrelated_disconnect() {
    let mut app = work_refresh_with_notes();
    app.loc.project = Some(PROJECT.into());
    let project = pending_project_details(&mut app);
    press(&mut app, KeyCode::Char(']'));
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Up);
    respond(&mut app, refreshed_work(Some("notes")));
    assert!(app.task_page_action().is_some());
    let notes = &burst_events(100)[..16];
    respond(&mut app, json!({"items":notes,"next_cursor":"notes 3"}));
    app.accept(project, Err(service::Unreachable.into()));
    assert_eq!(
        app.inspector.as_ref().unwrap().work["notes"]["next_cursor"],
        "old notes"
    );
    assert!(matches!(app.requests.as_slice(), [(_, Query::TaskPage {
            list: service::TaskList::History, cursor, ..
        })] if cursor == "history"));
    assert!(app.task_page_pending());
    assert_eq!(app.task_page_action(), None);
    respond(&mut app, json!({"events":burst_events(20)[16..32]}));
    assert!(!app.task_page_pending());
    let section = &app.inspector.as_ref().unwrap().work["notes"];
    assert_eq!(section["next_cursor"], "notes 3");
    let items = section["items"].as_array().unwrap();
    assert_eq!(items.len(), 32);
    assert_eq!(&items[16..], notes);
}

#[test]
fn served_branch_survives_sibling_read() {
    check_branch_during_sibling_read(false);
}

#[test]
fn exhausted_branch_survives_sibling_read() {
    check_branch_during_sibling_read(true);
}

fn check_branch_during_sibling_read(exhausted: bool) {
    let mut app = ready();
    let mut roots = refresh_roots(&["A", "B"], None);
    for row in roots["items"].as_array_mut().unwrap() {
        row["has_children"] = true.into();
    }
    let children = |id: &str, cursor| {
        let mut page = refresh_roots(&[id], cursor);
        page["items"][0]["parent"] = "A".into();
        page
    };
    app.refresh_tree();
    respond(&mut app, roots.clone());
    respond(&mut app, children("C", Some("old")));
    respond(&mut app, refresh_roots(&[], None));
    app.move_by(2);
    assert_eq!(app.selected()["page_owner"], "A");
    let project = pending_project_details(&mut app);
    page_change(&mut app, 1);
    press(&mut app, KeyCode::Enter);
    burst_overview(&mut app, 1);
    respond(&mut app, roots);
    respond(&mut app, children("C", (!exhausted).then_some("fresh")));
    if !exhausted {
        respond(&mut app, children("D", Some("next")));
    }
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Operation { args, .. })] if args["parent"] == "B")
    );
    app.accept(project, Err(service::Unreachable.into()));
    assert!(app.list_page().unwrap().loading());
    respond(&mut app, refresh_roots(&[], None));
    if !exhausted {
        assert_eq!(app.selected()["id"], "D");
    }
    assert!(!app.list_page().unwrap().loading());
}

#[test]
fn inspector_activation_waits_for_task_read() {
    let mut app = paged_log();
    page_change(&mut app, 1);
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.task_page_action(), None);
    burst_overview(&mut app, 1);
    assert!(app.task_page_pending());
    assert_eq!(app.task_page_action(), None);
    fail_read(&mut app);
    assert_eq!(app.task_page_action(), None);
}

#[test]
fn inspector_bracket_waits_for_task_read() {
    let mut app = paged_log();
    page_change(&mut app, 1);
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.task_page_action(), None);
    fail_read(&mut app);
    press(&mut app, KeyCode::Char(']'));
    assert!(matches!(
        app.requests.last(),
        Some((_, Query::TaskPage { .. }))
    ));
}

#[test]
fn failed_inspector_page_clears_activation() {
    let mut app = paged_log();
    press(&mut app, KeyCode::Enter);
    assert_eq!(
        app.task_page_action(),
        Some(app::PageAction { select_added: true })
    );
    fail_read(&mut app);
    assert_eq!(app.task_page_action(), None);
}

#[test]
fn bracket_retries_after_returning_from_decision() {
    let (mut app, record) = selected_inspector(Some(json!({"items":[]})));
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Decisions))
        .unwrap();
    respond(
        &mut app,
        json!({"record":record,"page":{"items":[{"id":"Q1","title":"Choose","resolution":"open","parent":"T1"}],"next_cursor":"old"}}),
    );
    press(&mut app, KeyCode::Char(']'));
    assert!(matches!(
        app.requests.pop(),
        Some((_, Query::TaskPage { .. }))
    ));
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.top_layer(), Layer::Decision);
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Task);
    assert!(
        !app.task_page_pending(),
        "discarded page still blocks the inspector"
    );
    press(&mut app, KeyCode::Char(']'));
    assert!(matches!(
        app.requests.last(),
        Some((_, Query::TaskPage { .. }))
    ));
}

fn scrolled_tree_after_bracket() -> App {
    let mut app = ready();
    app.filter_tree(json!({"text":"Task"}));
    let ids = (0..30).map(|n| format!("T{n}")).collect::<Vec<_>>();
    let ids = ids.iter().map(String::as_str).collect::<Vec<_>>();
    respond(&mut app, refresh_roots(&ids, Some("old")));
    press(&mut app, KeyCode::End);
    let first = first_visible(&mut app);
    assert!(first > 0);
    press(&mut app, KeyCode::Char(']'));
    respond(&mut app, refresh_roots(&["B"], Some("more")));
    assert_eq!(first_visible(&mut app), first + 1);
    assert_eq!(app.selected()["id"], "B");
    app
}

#[test]
fn bracket_then_clear_filter_shows_first_match() {
    let mut app = scrolled_tree_after_bracket();
    press(&mut app, KeyCode::Char('X'));
    respond(&mut app, refresh_roots(&["A", "B", "C"], None));
    assert_eq!(app.loc.index, 0);
    assert_eq!(first_visible(&mut app), 0);
}

#[test]
fn bracket_then_live_refresh_shows_shorter_tree() {
    let mut app = scrolled_tree_after_bracket();
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(&mut app, refresh_roots(&["A", "B", "C"], None));
    assert_eq!(app.rows.len(), 3);
    assert_eq!(app.viewport.first, 2);
    assert_eq!(app.selected()["id"], "B");
    assert_eq!(first_visible(&mut app), 0);
}

#[test]
fn bracket_then_resize_reveals_selection() {
    let mut app = batch_list(View::Timeline);
    app.rows.extend((1..20).map(page_row));
    app.move_by(15);
    render(&mut app, 120, 24);
    assert_eq!(app.viewport.first, 0);
    press(&mut app, KeyCode::Char(']'));
    respond(&mut app, json!({"items":[page_row(20)]}));
    event(&mut app, Event::Resize(120, 10), &vec![]).unwrap();
    let (screen, hits) = render(&mut app, 120, 10);
    assert!(
        hits.iter().any(|(_, hit)| matches!(hit, Hit::Open(15))),
        "{screen}"
    );
}

#[test]
fn bracket_on_branch_continuation_cancels_activation_on_left() {
    let mut app = ready();
    app.refresh_tree();
    respond(&mut app, json!({"items":[{"id":"A","has_children":true}]}));
    respond(
        &mut app,
        json!({"items":[{"id":"B","parent":"A"}],"next_cursor":"next"}),
    );
    press(&mut app, KeyCode::End);
    assert!(app.load_more_selected());
    press(&mut app, KeyCode::Char(']'));
    press(&mut app, KeyCode::Right);
    assert!(app.pending_page_action().unwrap().select_added);
    press(&mut app, KeyCode::Left);
    assert_eq!(app.selected()["id"], "A");
    assert!(!app.pending_page_action().unwrap().select_added);
    press(&mut app, KeyCode::Right);
    assert_eq!(app.selected()["id"], "B");
    press(&mut app, KeyCode::Down);
    assert!(app.load_more_selected());
    respond(
        &mut app,
        json!({"items":[{"id":"C","parent":"A"}],"next_cursor":"more"}),
    );
    assert!(app.load_more_selected());
    assert_eq!(app.loc.index, 3);
}

#[test]
fn repeated_bracket_keeps_selection_visible_on_failure() {
    let mut app = scrolled_tree_after_bracket();
    let first = first_visible(&mut app);
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(first_visible(&mut app), first);
    fail_read(&mut app);
    let (screen, hits) = render(&mut app, 80, 16);
    assert!(
        hits.iter()
            .any(|(_, hit)| matches!(hit, Hit::Open(i) if *i == app.loc.index)),
        "{screen}"
    );
}

#[test]
fn bracket_replay_clamps_first_before_drawing() {
    let mut app = scrolled_tree_after_bracket();
    press(&mut app, KeyCode::Char(']'));
    stale_page(&mut app);
    respond(&mut app, refresh_roots(&["A", "B", "C"], None));
    assert_eq!(app.rows.len(), 3);
    assert!(
        app.viewport.first < app.rows.len(),
        "first={}",
        app.viewport.first
    );
}

#[test]
fn failed_page_clears_pending_action() {
    for mut app in [
        batch_list(View::Timeline),
        paged_tree(false),
        paged_tree(true),
    ] {
        press(&mut app, KeyCode::Char(']'));
        fail_read(&mut app);
        assert_eq!(app.pending_page_action().copied(), None);
    }
}

#[test]
fn stale_replay_shrinking_the_list_keeps_activation() {
    let mut app = batch_list(View::Timeline);
    app.rows.push(page_row(1));
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Enter);
    stale_page(&mut app);
    respond(
        &mut app,
        json!({"items":[page_row(0)],"next_cursor":"fresh"}),
    );
    respond(&mut app, json!({"items":[],"next_cursor":"next"}));
    assert!(app.load_more_selected());
    respond(
        &mut app,
        json!({"items":[page_row(2)],"next_cursor":"more"}),
    );
    assert_eq!(app.selected()["event_id"], "2");
}

#[test]
fn ignored_bracket_preserves_paging_state() {
    for mut app in [batch_list(View::Timeline), paged_tree(false)] {
        page_change(&mut app, 1);
        press(&mut app, KeyCode::Char(']'));
        assert_eq!(
            app.pending_page_action().copied(),
            None,
            "only the overview is in flight"
        );
        burst_overview(&mut app, 1);
        assert!(matches!(
            app.pending_page_action().copied(),
            Some(app::PageAction {
                select_added: false
            })
        ));
    }

    for queued in [true, false] {
        let mut app = batch_list(View::Timeline);
        page_change(&mut app, 1);
        if !queued {
            burst_overview(&mut app, 1);
        }
        press(&mut app, KeyCode::End);
        press(&mut app, KeyCode::Enter);
        press(&mut app, KeyCode::Char(']'));
        if queued {
            press(&mut app, KeyCode::Up);
            press(&mut app, KeyCode::Down);
            burst_overview(&mut app, 1);
        }
        respond(
            &mut app,
            json!({"items":[page_row(0)],"next_cursor":"fresh"}),
        );
        respond(
            &mut app,
            json!({"items":[page_row(1)],"next_cursor":"more"}),
        );
        assert_eq!(app.load_more_selected(), queued);
        assert_eq!(app.pending_page_action().copied(), None);
    }
    let mut timeline = batch_list(View::Timeline);
    timeline.next = Value::Null;
    for mut app in [timeline, ready(), workspace_with_unreadable_projects(0)] {
        press(&mut app, KeyCode::Char(']'));
        assert!(app.requests.is_empty());
        assert_eq!(app.pending_page_action().copied(), None);
    }
}

#[test]
fn stale_browse_selects_first_added() {
    for view in [
        View::Timeline,
        View::History,
        View::ProjectFiles,
        View::AllFlows(app::FlowSegment::All),
    ] {
        let row = |n| {
            let mut row = page_row(n);
            row["state"] = "running".into();
            row["task_id"] = format!("T{n}").into();
            row
        };
        for replaced in [false, true] {
            let mut app = ready();
            app.loc.owner = app.selected();
            load_view(&mut app, view.clone());
            respond(&mut app, json!({"items":[row(1)],"next_cursor":"old"}));
            press(&mut app, KeyCode::End);
            press(&mut app, KeyCode::Enter);
            stale_page(&mut app);
            respond(&mut app, json!({"items":[row(0)],"next_cursor":"fresh"}));
            if replaced {
                respond(&mut app, json!({"items":[],"next_cursor":"next"}));
            } else {
                respond(&mut app, json!({"items":[row(1),row(2)]}));
            }
            assert_eq!(app.selected()["id"], "Q0");
            assert!(app.requests.is_empty());
        }
    }
}

#[test]
fn timeline_paging_keeps_first_event_on_replay() {
    let mut app = batch_list(View::Timeline);
    press(&mut app, KeyCode::Char(']'));
    stale_page(&mut app);
    respond(
        &mut app,
        json!({"items":[page_row(1)],"next_cursor":"fresh"}),
    );
    respond(&mut app, json!({"items":[page_row(0)]}));
    assert_eq!(app.selected()["event_id"], "0");
}

#[test]
fn browse_continuation_respects_input_and_movement() {
    for stale in [false, true] {
        for (key, moves, expected) in [
            (Some(KeyCode::Enter), &[][..], 1),
            (None, &[], 1),
            (Some(KeyCode::Char(']')), &[], 1),
            (Some(KeyCode::Char(']')), &[KeyCode::Up, KeyCode::Down], 2),
            (Some(KeyCode::Enter), &[KeyCode::Up], 0),
            (Some(KeyCode::Enter), &[KeyCode::Up, KeyCode::Down], 2),
        ] {
            let mut app = batch_list(View::ProjectFiles);
            if let Some(key) = key {
                press(&mut app, KeyCode::End);
                press(&mut app, key);
            } else {
                handle_hit(&mut app, Hit::Preview(1)).unwrap();
            }
            if stale {
                stale_page(&mut app);
                respond(
                    &mut app,
                    json!({"items":[page_row(0)],"next_cursor":"fresh"}),
                );
            }
            for code in moves {
                press(&mut app, *code);
            }
            respond(
                &mut app,
                json!({"items":[page_row(1)],"next_cursor":"more"}),
            );
            assert_eq!(app.loc.index, expected, "{key:?} {moves:?} stale={stale}");
        }
    }
}

#[test]
fn stale_tree_selects_first_added_in_display_order() {
    for filtered in [false, true] {
        for replaced in [false, true] {
            let mut app = paged_tree(filtered);
            press(&mut app, KeyCode::End);
            press(&mut app, KeyCode::Enter);
            refuse_page(&mut app);
            respond(&mut app, refresh_roots(&["X"], Some("fresh")));
            if replaced {
                respond(&mut app, refresh_roots(&[], Some("more")));
            } else {
                respond(&mut app, refresh_roots(&["A", "B"], None));
            }
            assert_eq!(
                app.selected()["id"],
                "X",
                "filtered={filtered} replaced={replaced}"
            );
        }
    }
}

#[test]
fn tree_bracket_selects_first_added() {
    for filtered in [false, true] {
        for stale in [false, true] {
            let mut app = paged_tree(filtered);
            press(&mut app, KeyCode::End);
            press(&mut app, KeyCode::Char(']'));
            if stale {
                refuse_page(&mut app);
                respond(&mut app, refresh_roots(&["X", "A"], Some("fresh")));
            }
            respond(&mut app, refresh_roots(&["B"], Some("more")));
            assert_eq!(app.selected()["id"], if stale { "X" } else { "B" });
        }
    }
}

#[tokio::test]
async fn needs_bracket_selects_first_added() {
    let row = |id| json!({"id":id,"project":PROJECT,"status":"blocked","title":"Example"});
    for stale in [false, true] {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT}],"counts":{"attention":3,"open_decisions":0,"blocked":3},"blocked":[row("A")],"needs_next":{"blocked":"old"}}),
            vec![],
        );
        press(&mut app, KeyCode::End);
        press(&mut app, KeyCode::Char(']'));
        if stale {
            needs_you_tests::replay_section(
                &mut app,
                "old",
                vec![row("X"), row("A")],
                json!("more"),
            )
            .await;
        } else {
            respond(
                &mut app,
                json!({"items":[row("B")],"next_cursor":"more","pages":2}),
            );
        }
        assert_eq!(app.selected()["id"], if stale { "X" } else { "B" });
    }
}

#[test]
fn unavailable_line_counts_in_browse_position() {
    let position = |app: &App| {
        let page = app.list_page().unwrap();
        (page.position, page.loaded, page.unread)
    };
    let mut app = workspace_with_unreadable_projects(2);
    assert_eq!(position(&app), (1, 10, false));
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[page_row(1)],"next_cursor":"more"}),
    );
    assert_eq!(position(&app), (1, 2, true));
    press(&mut app, KeyCode::Down);
    assert_eq!(position(&app), (2, 2, true));
    assert_eq!(app.loc.index, 0);
    press(&mut app, KeyCode::Down);
    assert_eq!(position(&app), (2, 2, true));
    assert!(app.load_more_selected());
    press(&mut app, KeyCode::Home);
    app.rows.clear();
    app.next = Value::Null;
    assert_eq!(position(&app), (1, 1, false));
}

#[test]
fn unavailable_projects_cannot_target_the_first_record() {
    for key in ['e', 's', 'c', 'x', 'i'] {
        let mut app = workspace_with_unreadable_projects(2);
        if key == 'i' {
            press(&mut app, KeyCode::Char('3'));
            respond(
                &mut app,
                json!({"items":[{"project":PROJECT,"event_id":"E","type":"note","task_id":"T1"}]}),
            );
        }
        assert!(app.unavailable_line_selected());
        press(&mut app, KeyCode::Char(key));
        assert!(app.requests.is_empty(), "{key}");
        assert!(!app.selected_timeline_details());
        assert!(app.target().is_none());
        press(&mut app, KeyCode::Down);
        if key == 'i' {
            press(&mut app, KeyCode::Char('i'));
            assert!(app.selected_timeline_details());
        } else {
            assert_eq!(app.target().unwrap().record["id"], "ALP-T-1");
        }
    }
}

#[test]
fn inspector_bracket_keeps_first_log_entry_on_replay() {
    let mut app = log_tab_burst();
    let read =
        |n| json!({"record":burst_task(n),"page":{"items":burst_events(n),"next_cursor":"next"}});
    respond(&mut app, read(0));
    press(&mut app, KeyCode::Char(']'));
    stale_page(&mut app);
    respond(&mut app, read(1));
    respond(&mut app, json!({"items":[]}));
    let task = app.inspector.as_ref().unwrap();
    assert_eq!(task.questions[task.index]["event_id"], "0");
    assert_eq!(task.scroll, 0);
}

#[test]
fn stale_child_page_ignores_new_roots() {
    let mut app = ready();
    app.refresh_tree();
    let parent = json!({"id":"P","has_children":true});
    respond(&mut app, json!({"items":[parent]}));
    let child = |id| json!({"id":id,"parent":"P"});
    respond(&mut app, json!({"items":[child("A")],"next_cursor":"old"}));
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Enter);
    refuse_page(&mut app);
    respond(&mut app, json!({"items":[{"id":"R"},parent]}));
    respond(
        &mut app,
        json!({"items":[child("X"),child("A")],"next_cursor":"fresh"}),
    );
    respond(&mut app, json!({"items":[child("B")],"next_cursor":"more"}));
    assert_eq!(app.selected()["id"], "X");
}

#[test]
fn bracket_preserves_inspector_scroll_on_replay() {
    let mut app = log_tab_burst();
    let page =
        json!({"record":burst_task(15),"page":{"items":burst_events(15),"next_cursor":"next"}});
    respond(&mut app, page.clone());
    press(&mut app, KeyCode::End);
    render(&mut app, 120, 24);
    let scroll = app.inspector.as_ref().unwrap().scroll;
    assert!(scroll > 0);
    press(&mut app, KeyCode::Char(']'));
    stale_page(&mut app);
    respond(&mut app, page);
    respond(
        &mut app,
        json!({"items":[page_row(100)],"next_cursor":"more"}),
    );
    for _ in 0..2 {
        let (screen, hits) = render(&mut app, 120, 24);
        let task = app.inspector.as_ref().unwrap();
        assert_eq!(task.scroll, scroll);
        assert!(
            hits.iter().any(
                |(cell, hit)| matches!(hit,Hit::InspectorIndex(i) if *i==task.index)
                    && screen
                        .lines()
                        .nth(cell.y as usize)
                        .unwrap()
                        .contains(theme::SELECTION_BAR)
            ),
            "{screen}"
        );
    }
    press(&mut app, KeyCode::Up);
    press(&mut app, KeyCode::Down);
    let screen = render(&mut app, 120, 24).0;
    assert!(screen.contains(app::LOAD_MORE), "{screen}");
}

#[test]
fn bracket_replay_keeps_the_visible_log_body_when_the_heading_is_above_the_viewport() {
    let mut app = log_tab_burst();
    let mut entries = burst_events(15);
    entries[0]["text"] = json!("one\ntwo\nthree");
    let page = json!({"record":burst_task(15),"page":{"items":entries,"next_cursor":"next"}});
    respond(&mut app, page.clone());
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::PageDown);
    let before = render(&mut app, 120, 24).0;
    assert!(
        before.contains("▌tl 13") && before.matches('▌').count() == 1,
        "{before}"
    );
    let scroll = app.inspector.as_ref().unwrap().scroll;
    press(&mut app, KeyCode::Char(']'));
    stale_page(&mut app);
    respond(&mut app, page);
    respond(&mut app, json!({"items":[page_row(100)]}));
    let after = render(&mut app, 120, 24).0;
    assert_eq!(app.inspector.as_ref().unwrap().scroll, scroll, "{after}");
}

#[test]
fn last_bracket_page_draws_task_in_load_more_slot() {
    let mut app = ready();
    let ids = (0..130).map(|n| format!("T{n}")).collect::<Vec<_>>();
    let ids = ids.iter().map(String::as_str).collect::<Vec<_>>();
    app.refresh_tree();
    respond(&mut app, refresh_roots(&ids[..50], Some("second")));
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Enter);
    respond(&mut app, refresh_roots(&ids[50..100], Some("last")));
    press(&mut app, KeyCode::End);
    let (before, hits) = render(&mut app, 120, 36);
    assert!(footer_row(&before).contains("100/100+"), "{before}");
    let slot = hits
        .iter()
        .find(|(_, hit)| matches!(hit, Hit::Preview(100)))
        .unwrap()
        .0
        .y;
    let first = app.viewport.first;

    press(&mut app, KeyCode::Char(']'));
    respond(&mut app, refresh_roots(&ids[100..], None));
    let (after, hits) = render(&mut app, 120, 36);
    assert!(footer_row(&after).contains("101/130"), "{after}");
    assert_eq!(app.viewport.first, first);
    assert_eq!(app.loc.index, 100);
    assert!(
        hits.iter()
            .any(|(rect, hit)| rect.y == slot && matches!(hit, Hit::Open(100))),
        "{after}"
    );
    let line = after.lines().nth(usize::from(slot)).unwrap();
    assert!(
        line.contains('▌') && line.contains("Task T100") && !line.contains("more rows"),
        "{line}"
    );
}

#[test]
fn timeline_bracket_selects_first_added_in_place() {
    let mut app = batch_list(View::Timeline);
    app.rows.extend((1..50).map(page_row));
    press(&mut app, KeyCode::End);
    let (before, _) = render(&mut app, 120, 36);
    assert!(footer_row(&before).contains("50/50+"), "{before}");
    let first = app.viewport.first;
    press(&mut app, KeyCode::Char(']'));
    let items = (50..75).map(page_row).collect::<Vec<_>>();
    respond(&mut app, json!({"items":items,"next_cursor":"more"}));
    let (after, hits) = render(&mut app, 120, 36);
    assert!(footer_row(&after).contains("51/75+"), "{after}");
    assert_eq!(app.viewport.first, first);
    assert_eq!(app.loc.index, 50);
    assert!(
        hits.iter()
            .any(|(rect, hit)| rect.height > 0 && matches!(hit, Hit::Open(50))),
        "{after}"
    );
}

#[test]
fn tree_bracket_preserves_rendered_scroll() {
    for filtered in [false, true] {
        let mut app = tree_request(filtered);
        let ids = (0..50).map(|i| format!("T{i}")).collect::<Vec<_>>();
        let ids = ids.iter().map(String::as_str).collect::<Vec<_>>();
        respond(&mut app, refresh_roots(&ids[..20], Some("old")));
        press(&mut app, KeyCode::End);
        render(&mut app, 80, 13);
        let first = app.viewport.first;
        assert!(first > 0);
        press(&mut app, KeyCode::Char(']'));
        respond(&mut app, refresh_roots(&ids[20..], Some("more")));
        assert_eq!(app.selected()["id"], "T20");
        let screen = render(&mut app, 80, 13).0;
        assert!(list_part(&screen, "Task T20").contains('▌'), "{screen}");
        assert_eq!(app.viewport.first, first, "filtered={filtered}");
    }
}

#[test]
fn browse_bracket_preserves_rendered_scroll() {
    let mut changes = Vec::new();
    for view in [
        View::Timeline,
        View::History,
        View::ProjectFiles,
        View::AllFlows(app::FlowSegment::All),
        View::Inbox(app::DecisionFilter::Open),
        View::AllTasks(app::TaskFilter::Current),
        View::Workspace,
    ] {
        let rows = |range: std::ops::Range<u64>| {
            range
                .map(|n| {
                    let mut row = page_row(n);
                    row["task_id"] = format!("T{n}").into();
                    row["state"] = "running".into();
                    row["status"] = "blocked".into();
                    row["resolution"] = "open".into();
                    row["title"] = format!("Example {n}").into();
                    row
                })
                .collect::<Vec<_>>()
        };
        let mut app = if view == View::Workspace {
            let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
            overview_reply(
                &mut app,
                json!({"projects":[{"project":PROJECT}],"counts":{"attention":40,"open_decisions":0,"blocked":40},"blocked":rows(0..20),"needs_next":{"blocked":"old"}}),
                vec![],
            );
            app
        } else {
            let mut app = ready();
            app.loc.owner = if view == View::History {
                app.selected()
            } else {
                Value::Null
            };
            load_view(&mut app, view.clone());
            respond(&mut app, json!({"items":rows(0..20),"next_cursor":"old"}));
            app
        };
        press(&mut app, KeyCode::End);
        press(&mut app, KeyCode::Up);
        assert_eq!(app.loc.index, 19);
        let first = first_visible(&mut app);
        press(&mut app, KeyCode::Char(']'));
        respond(
            &mut app,
            json!({"items":rows(20..40),"next_cursor":"more","pages":2}),
        );
        assert_eq!(app.loc.index, 19, "{}", view.title());
        let after = first_visible(&mut app);
        if first != after {
            changes.push((view.title().to_owned(), first, after));
        }
        check_last_bracket_page(&mut app, 120, 16, json!({"items":rows(40..50),"pages":3}));
        assert_eq!(app.loc.index, 40, "{}", view.title());
    }
    assert!(changes.is_empty(), "{changes:?}");
}

#[test]
fn timeline_footer_keeps_position_and_unavailable_count() {
    let mut app = workspace_with_unreadable_projects(1);
    press(&mut app, KeyCode::Char('3'));
    respond(&mut app, json!({"items":[page_row(0)]}));
    let screen = render(&mut app, 60, 24).0;
    let footer = footer_row(&screen);
    assert!(
        footer.trim_end().ends_with("1/1 · Unavailable projects: 1"),
        "{footer}"
    );
    assert!(footer.contains("Enter open · ? keys"), "{footer}");
    assert!(!footer.contains("r retry"), "{footer}");
}

#[test]
fn bracket_replay_keeps_first_when_insertions_fit() {
    let mut app = ready();
    app.refresh_tree();
    respond(
        &mut app,
        refresh_roots(&["A", "B", "C", "D", "E"], Some("old")),
    );
    app.move_by(3);
    render(&mut app, 120, 13);
    assert_eq!(app.viewport.first, 0);
    press(&mut app, KeyCode::Char(']'));
    stale_page(&mut app);
    respond(
        &mut app,
        refresh_roots(
            &["A", "B", "C", "W", "X", "Y", "Z", "U", "V"],
            Some("fresh"),
        ),
    );
    respond(&mut app, refresh_roots(&["D", "E", "F"], Some("more")));
    let screen = render(&mut app, 120, 13).0;
    assert_eq!(app.selected()["id"], "D");
    assert!(list_part(&screen, "Task D").contains('▌'), "{screen}");
    assert_eq!(app.viewport.first, 0);
    assert!(screen.contains("Task A"));
}

#[test]
fn timeline_bracket_keeps_selected_record_details() {
    let mut app = batch_list(View::Timeline);
    app.rows.extend((1..8).map(page_row));
    app.move_by(7);
    press(&mut app, KeyCode::Char('i'));
    let before = render(&mut app, 80, 16).0;
    let first = app.viewport.first;
    assert!(first > 0 && before.contains("Event 7 ·"), "{before}");
    press(&mut app, KeyCode::Char(']'));
    stale_page(&mut app);
    let mut rows = app.rows.clone();
    rows.insert(0, page_row(100));
    let replay = json!({"items":rows,"next_cursor":"fresh"});
    respond(&mut app, replay);
    respond(
        &mut app,
        json!({"items":[page_row(8)],"next_cursor":"more"}),
    );
    let after = render(&mut app, 80, 16).0;
    assert!(after.contains("Event 7 ·"), "{after}");
    assert_eq!(app.viewport.first, first + 1, "{after}");
}

#[test]
fn bracket_last_page_starts_a_new_project() {
    let mut app = ready();
    load_view(&mut app, View::AllTasks(app::TaskFilter::Current));
    let items = (0..30)
        .map(|i| json!({"project":PROJECT,"id":format!("T{i}"),"title":"Original"}))
        .collect::<Vec<_>>();
    respond(&mut app, json!({"items":items,"next_cursor":"old"}));
    press(&mut app, KeyCode::End);
    let first = first_visible(&mut app);
    press(&mut app, KeyCode::Char(']'));
    let row = json!({"project":"/work/Beta","id":"T31","title":"New project task"});
    respond(&mut app, json!({"items":[row]}));
    let screen = render(&mut app, 80, 16).0;
    assert!(
        list_part(&screen, "New project task").contains('▌'),
        "{screen}"
    );
    assert_eq!(app.viewport.first, first + 1);
}

#[test]
fn bracket_last_page_starts_a_new_day() {
    let mut app = batch_list(View::Timeline);
    app.rows.extend((1..25).map(page_row));
    press(&mut app, KeyCode::End);
    let first = first_visible(&mut app);
    press(&mut app, KeyCode::Char(']'));
    let mut row = page_row(25);
    row["recorded_at"] = "2026-12-16T04:11:00Z".into();
    respond(&mut app, json!({"items":[row]}));
    let screen = render(&mut app, 80, 16).0;
    assert!(list_part(&screen, "04:11").contains('▌'), "{screen}");
    assert_eq!(app.viewport.first, first + 2);
}

#[test]
fn bracket_tree_wrap_keeps_first_and_selected_roots() {
    let mut app = ready();
    app.refresh_tree();
    let mut roots = refresh_roots(
        &[
            "P", "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O",
        ],
        None,
    );
    roots["items"][0]["has_children"] = true.into();
    respond(&mut app, roots);
    let child = |id| json!({"id":id,"parent":"P"});
    respond(&mut app, json!({"items":[child("X")],"next_cursor":"old"}));
    press(&mut app, KeyCode::End);
    let first = first_visible(&mut app);
    assert!(first > 2);
    press(&mut app, KeyCode::Char(']'));
    respond(
        &mut app,
        json!({"items":[child("Y"),child("Z")],"next_cursor":"more"}),
    );
    assert_eq!(app.selected()["id"], "O");
    assert_eq!(first_visible(&mut app), first + 2);
}

#[test]
fn bracket_after_change_preserves_remapped_selection() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let rows = (0..20).map(|i| json!({"id":format!("T{i}"),"project":PROJECT,"status":"blocked","title":format!("Blocked task {i}")})).collect::<Vec<_>>();
    let status = json!({"projects":[{"project":PROJECT}],"counts":{"attention":21,"open_decisions":0,"blocked":21},"blocked":rows,"needs_next":{"blocked":"old"}});
    overview_reply(&mut app, status.clone(), vec![]);
    app.move_by(15);
    assert!(first_visible(&mut app) > 0);
    page_change(&mut app, 1);
    press(&mut app, KeyCode::Char(']'));
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::Overview { .. })]
    ));
    let mut next = status;
    next["blocked"].as_array_mut().unwrap().swap(0, 15);
    overview_reply(&mut app, next, vec![]);
    assert_eq!(app.loc.index, 0);
    assert_eq!(app.selected()["title"], "Blocked task 15");
    let first = first_visible(&mut app);
    respond(&mut app, json!({"items":[burst_task(1)],"pages":2}));
    assert_eq!(first_visible(&mut app), first);
    app.refresh_if_changed();
    assert_eq!(app.loc.index, 0);
    let screen = render(&mut app, 80, 16).0;
    assert!(
        list_part(&screen, "Blocked task 15").contains('▌'),
        "{screen}"
    );
}

#[test]
fn bracket_needs_wrap_keeps_first_and_selected_tasks() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let tasks = (0..20)
        .map(|i| json!({"id":format!("T{i}"),"project":PROJECT,"title":format!("Task {i}")}))
        .collect::<Vec<_>>();
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"attention":21,"open_decisions":0,"blocked":1},
        "blocked":[burst_task(0)],"needs_next":{"blocked":"old"},"in_progress_roots":tasks}),
        vec![],
    );
    press(&mut app, KeyCode::End);
    let first = first_visible(&mut app);
    assert!(first > 1);
    press(&mut app, KeyCode::Char(']'));
    respond(
        &mut app,
        json!({"items":[{"id":"B","project":PROJECT,"status":"blocked"}],"pages":2,"next_cursor":"more"}),
    );
    assert_eq!(app.selected()["id"], "T19");
    assert_eq!(first_visible(&mut app), first + 1);
}

#[test]
fn bracket_shorter_replay_shows_all_remaining_project_tasks() {
    let mut app = ready();
    load_view(&mut app, View::AllTasks(app::TaskFilter::Current));
    let tasks = (0..30)
        .map(|i| json!({"project":PROJECT,"id":format!("T{i}"),"title":"Task"}))
        .collect::<Vec<_>>();
    respond(&mut app, json!({"items":tasks,"next_cursor":"old"}));
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Up);
    let first = first_visible(&mut app);
    assert!(first > 10);
    press(&mut app, KeyCode::Char(']'));
    stale_workspace_page(&mut app);
    respond(
        &mut app,
        json!({"items":[tasks[0],tasks[first]],"next_cursor":"fresh"}),
    );
    respond(&mut app, json!({"items":[tasks[29]]}));
    assert_eq!(app.selected()["id"], "T29");
    assert_eq!(first_visible(&mut app), 0);
}

fn replay_without_first_visible_task(workspace: bool) {
    let mut app = ready();
    if workspace {
        load_view(&mut app, View::AllTasks(app::TaskFilter::Current));
    } else {
        app.refresh_tree();
    }
    let mut tasks = (0..30)
        .map(|i| json!({"project":PROJECT,"id":format!("T{i}"),"title":"Task"}))
        .collect::<Vec<_>>();
    respond(&mut app, json!({"items":tasks,"next_cursor":"old"}));
    app.select_row(16);
    assert_eq!(app.selected()["id"], "T16");
    app.viewport.first = 12;
    render(&mut app, 80, 20);
    assert_eq!(app.viewport.first, 12);
    press(&mut app, KeyCode::Char(']'));
    if workspace {
        stale_workspace_page(&mut app);
    } else {
        stale_page(&mut app);
    }
    tasks.remove(12);
    respond(&mut app, json!({"items":tasks,"next_cursor":"fresh"}));
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"T30","title":"Task"}]}),
    );
    assert_eq!(app.selected()["id"], "T16");
    render(&mut app, 80, 20);
    assert_eq!(app.viewport.first, 12);
    assert_eq!(app.rows[app.viewport.first]["id"], "T13");
}

#[test]
fn all_tasks_replay_keeps_position_when_first_row_is_deleted() {
    replay_without_first_visible_task(true);
}

#[test]
fn tree_replay_keeps_position_when_first_row_is_deleted() {
    replay_without_first_visible_task(false);
}

#[test]
fn unscrolled_browse_refresh_shows_insertions_above_selection() {
    let mut shifted = Vec::new();
    for view in [
        View::AllTasks(app::TaskFilter::Current),
        View::Tree(app::TaskFilter::Current),
        View::Inbox(app::DecisionFilter::Open),
        View::ProjectFiles,
    ] {
        for count in [1, 30] {
            let mut app = ready();
            if matches!(view, View::Tree(_)) {
                app.refresh_tree();
            } else {
                load_view(&mut app, view.clone());
            }
            let row = |i| json!({"project":PROJECT,"id":format!("T{i}"),"name":format!("file{i}"),"title":format!("Row {i}"),"resolution":"open"});
            let mut rows = (0..count).map(row).collect::<Vec<_>>();
            respond(&mut app, json!({"items":rows}));
            press(&mut app, KeyCode::Home);
            assert_eq!(first_visible(&mut app), 0);
            page_change(&mut app, 1);
            burst_overview(&mut app, 1);
            rows.insert(0, row(100));
            respond(&mut app, json!({"items":rows}));
            assert_eq!(app.rows[0]["id"], "T100", "{}", view.title());
            assert_eq!(app.selected()["id"], "T0", "{}", view.title());
            let first = first_visible(&mut app);
            if first != 0 {
                shifted.push((view.title().to_owned(), count, first));
            }
        }
    }
    assert!(shifted.is_empty(), "(view, count, first) {shifted:?}");
}

#[test]
fn taller_files_window_fills_with_complete_pairs_of_lines() {
    let mut app = ready();
    app.set_view(View::ProjectFiles);
    app.load(false);
    let files = (0..10)
        .map(|i| json!({"name":format!("file{i}")}))
        .collect::<Vec<_>>();
    respond(&mut app, json!({"items":files}));
    press(&mut app, KeyCode::End);
    render(&mut app, 120, 18);
    assert_eq!(app.viewport.first, 3);
    event(&mut app, Event::Resize(120, 23), &vec![]).unwrap();
    let (screen, hits) = render(&mut app, 120, 23);
    let rows = hits
        .iter()
        .filter(|(_, hit)| matches!(hit, Hit::Open(_)))
        .map(|(rect, _)| rect)
        .collect::<Vec<_>>();
    assert!(rows.iter().all(|r| r.height == 2), "{screen}");
    assert_eq!(rows.len(), 9, "{screen}");
    for (i, rect) in rows.iter().enumerate() {
        assert_eq!(usize::from(rect.y), 3 + 2 * i);
        assert!(
            screen
                .lines()
                .nth(usize::from(rect.y))
                .unwrap()
                .contains(&format!("file{}", i + 1)),
            "{screen}"
        );
    }
    assert_eq!(app.viewport.first, 1, "{screen}");
    assert_eq!(rows.last().unwrap().bottom(), 21, "{screen}");
}

#[test]
fn taller_tasks_window_repeats_each_project_heading_once() {
    let mut app = ready();
    load_view(&mut app, View::AllTasks(app::TaskFilter::Current));
    let rows = (0..25).map(|i| json!({"id":format!("T{i}"),"title":"Task","project":if i < 20 {PROJECT} else {"/work/Beta"}})).collect::<Vec<_>>();
    respond(&mut app, json!({"items":rows}));
    press(&mut app, KeyCode::End);
    render(&mut app, 80, 10);
    let screen = render(&mut app, 80, 16).0;
    assert_eq!(app.viewport.first, 15, "{screen}");
    assert_eq!(screen.matches("shown · open").count(), 2, "{screen}");
    let headings = screen
        .lines()
        .enumerate()
        .filter(|(_, row)| row.contains("shown · open"))
        .map(|(i, row)| (i, row.trim()))
        .collect::<Vec<_>>();
    assert_eq!(
        headings,
        [
            (3, "Alpha    20 shown · open"),
            (9, "Beta    5 shown · open")
        ]
    );
    for (i, id) in [(4, "T15"), (8, "T19"), (10, "T20"), (14, "T24")] {
        assert!(screen.lines().nth(i).unwrap().contains(id), "{screen}");
    }
    assert!(list_part(&screen, "T24").contains('▌'), "{screen}");
}

#[test]
fn empty_last_page_fills_the_continuation_line() {
    let mut failures = Vec::new();
    for view in [View::AllTasks(app::TaskFilter::Current), View::Timeline] {
        let mut app = ready();
        load_view(&mut app, view.clone());
        let rows = (0..25).map(page_row).collect::<Vec<_>>();
        respond(&mut app, json!({"items":rows,"next_cursor":"next"}));
        press(&mut app, KeyCode::End);
        press(&mut app, KeyCode::Up);
        let first = first_visible(&mut app);
        assert!(first > 0);
        press(&mut app, KeyCode::Char(']'));
        respond(&mut app, json!({"items":[]}));
        assert_eq!(app.loc.index, 24);
        assert!(!app.has_load_more_row());
        let after = first_visible(&mut app);
        if after + 1 != first {
            failures.push((view.title().to_owned(), first, after));
        }
    }
    assert!(failures.is_empty(), "(view, before, after) {failures:?}");
}

fn refresh_project_window(popup: bool) {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::Projects(
        ProjectSegment::Registered,
    )))
    .unwrap();
    if !app.requests.is_empty() {
        burst_overview(&mut app, 0);
    }
    let mut projects = (10..50)
        .map(|n| project_row(&format!("/work/P{n}")))
        .collect::<Vec<_>>();
    let update = |app: &mut App, generation, projects: &[Value]| {
        page_change(app, generation);
        overview_reply(
            app,
            json!({"projects":projects,"counts":{"blocked":0,"attention":0,"open_decisions":0}}),
            vec![],
        );
        app.refresh_if_changed();
    };
    update(&mut app, 1, &projects);
    if popup {
        press(&mut app, KeyCode::Char('P'));
        app.set_focused_project(Some(25), true);
    } else {
        app.select_row(25);
    }
    let first = |app: &mut App| {
        let (screen, hits) = render(app, 80, 16);
        hits.iter()
            .find_map(|(_, hit)| match hit {
                Hit::Project(path) if popup => Some(path.clone()),
                Hit::Open(i) if !popup => {
                    Some(app.rows[*i]["project"].as_str().unwrap().to_owned())
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("{screen}"))
    };
    first(&mut app);
    press(&mut app, KeyCode::Up);
    let before = first(&mut app);
    assert_ne!(before, "/work/P10");
    projects.insert(0, project_row("/work/P00"));
    if popup {
        projects.push(project_row("/work/P33a"));
    }
    update(&mut app, 2, &projects);
    assert_eq!(first(&mut app), before);
}

#[test]
fn projects_refresh_preserves_window() {
    refresh_project_window(false);
}

#[test]
fn project_popup_refresh_preserves_window() {
    refresh_project_window(true);
}

#[test]
fn unavailable_refresh_preserves_window() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let status = |start| {
        let projects = (start..40).map(|n|json!({"project":format!("/work/P{n}"),"error":{"code":"not_found","message":"offline","fix":"Retry."}})).collect::<Vec<_>>();
        json!({"projects":projects,"counts":{"blocked":0,"attention":0,"open_decisions":0}})
    };
    overview_reply(&mut app, status(10), vec![]);
    app.open_unavailable();
    app.move_by(18);
    let first = |app: &mut App| {
        let screen = render(app, 80, 16).0;
        screen
            .lines()
            .find(|line| line.contains("offline"))
            .unwrap_or_else(|| panic!("{screen}"))
            .to_owned()
    };
    let before = first(&mut app);
    press(&mut app, KeyCode::Up);
    page_change(&mut app, 1);
    overview_reply(&mut app, status(9), vec![]);
    assert_eq!(first(&mut app), before);
}

fn scrolled_return_list(app: &mut App) {
    app.viewport.first = 10;
    app.select_row(12);
    assert_eq!(first_visible(app), 10, "{}", app.loc.view.title());
}

#[test]
fn returning_reads_remap_first_visible_record() {
    let mut shifted = Vec::new();
    for view in [
        View::Inbox(app::DecisionFilter::Open),
        View::ProjectFiles,
        View::Timeline,
        View::History,
        View::AllTasks(app::TaskFilter::Current),
        View::AllFlows(app::FlowSegment::All),
    ] {
        let mut app = ready();
        if view == View::History {
            app.loc.owner = app.selected();
        } else {
            app.loc.owner = Value::Null;
        }
        load_view(&mut app, view.clone());
        let row = |n| {
            let mut row = page_row(n);
            row["task_id"] = format!("T{n}").into();
            row["state"] = "running".into();
            row["title"] = format!("Record {n}").into();
            row["resolution"] = "open".into();
            row
        };
        let mut rows = (0..35).map(row).collect::<Vec<_>>();
        respond(&mut app, json!({"items":rows}));
        scrolled_return_list(&mut app);
        app.activate(Command::Navigate(Navigation::Projects(
            ProjectSegment::Registered,
        )))
        .unwrap();
        press(&mut app, KeyCode::Esc);
        assert!(app.loc.view == view, "{}", view.title());
        render(&mut app, 80, 16);
        rows.insert(0, row(99));
        respond(&mut app, json!({"items":rows}));
        let first = first_visible(&mut app);
        if first != 11 || app.loc.index != 13 {
            shifted.push((view.title().to_owned(), first, app.loc.index));
        }
    }
    assert!(shifted.is_empty(), "(view, first, selected) {shifted:?}");
}

#[test]
fn returning_cached_timeline_keeps_first_visible_event() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let mut events = burst_events(30);
    events[12] = log_event();
    respond(&mut app, json!({"items":events}));
    scrolled_return_list(&mut app);
    press(&mut app, KeyCode::Enter);
    respond(&mut app, log_file());
    assert!(app.loc.view == View::File);
    press(&mut app, KeyCode::Esc);
    assert!(app.loc.view == View::Timeline);
    assert_eq!(app.selected()["event_id"], "E");
    assert_eq!(first_visible(&mut app), 10);
}

#[test]
fn returning_overview_lists_remap_first_visible_record() {
    let mut shifted = Vec::new();
    for view in [View::Workspace, View::Projects(ProjectSegment::Registered)] {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        let projects = (10..50)
            .map(|n| project_row(&format!("/work/P{n}")))
            .collect::<Vec<_>>();
        let blocked = (10..50)
            .map(|n| json!({
                "project":"/work/P10", "id":format!("T{n}"), "title":"Blocked", "status":"blocked"
            }))
            .collect::<Vec<_>>();
        overview_reply(
            &mut app,
            json!({"projects":projects,"blocked":blocked,"counts":{"attention":40,"open_decisions":0,"blocked":40}}),
            vec![],
        );
        if view != View::Workspace {
            app.activate(Command::Navigate(Navigation::Projects(
                ProjectSegment::Registered,
            )))
            .unwrap();
        }
        scrolled_return_list(&mut app);
        app.activate(Command::Navigate(Navigation::Timeline))
            .unwrap();
        assert!(app.busy());
        let status = &mut app.overview.as_mut().unwrap().status;
        if view == View::Workspace {
            status["blocked"]
                .as_array_mut()
                .unwrap()
                .insert(0, burst_task(1));
        } else {
            app.projects.insert(0, "/work/P00".into());
            status["projects"]
                .as_array_mut()
                .unwrap()
                .insert(0, project_row("/work/P00"));
        }
        press(&mut app, KeyCode::Esc);
        assert!(app.loc.view == view);
        assert!(!app.busy(), "left Timeline pending over {}", view.title());
        let first = first_visible(&mut app);
        if first != 11 || app.loc.index != 13 {
            shifted.push((view.title().to_owned(), first, app.loc.index));
        }
    }
    assert!(shifted.is_empty(), "(view, first, selected) {shifted:?}");
}

#[test]
fn failed_continuation_retries_current_section_after_refresh() {
    let mut app = blocked_workspace();
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Enter);
    fail_read(&mut app);
    assert_eq!(app.rows.len(), 2);
    app.retry();
    app.refresh_if_changed();
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Enter);
    let (
        id,
        Query::Needs {
            cursor,
            section: app::NeedsQuery::Blocked,
            ..
        },
    ) = app.requests.pop().unwrap()
    else {
        panic!("expected blocked section")
    };
    assert_eq!(cursor, "fresh");
    app.accept(id,Ok(tasks_reply(json!({"unavailable":[],"items":[{"project":PROJECT,"id":"T2","title":"New","status":"blocked"}],"pages":2}))));
    assert_eq!(app.selected()["id"], "T2");
}

#[test]
fn second_stale_reply_preserves_committed_page() {
    let mut app = batch_list(View::Timeline);
    let committed = app.rows.clone();
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Enter);
    stale_page(&mut app);
    respond(&mut app, json!({"items":[page_row(3)],"next_cursor":"new"}));
    stale_page(&mut app);
    assert!(app.view_error().is_some() && app.requests.is_empty());
    assert_eq!(app.rows, committed);
    assert_eq!(app.next, "old");
}

#[test]
fn offline_page_failure_names_the_read_and_keeps_the_cursor() {
    let mut app = batch_list(View::Timeline);
    let rows = app.rows.clone();
    app.changed(changes::Update::Offline("socket closed".into()));
    press(&mut app, KeyCode::Char(']'));
    let (id, _) = app.requests.pop().expect("next page");
    app.accept(id, Err(service::Unreachable.into()));
    assert_eq!(app.rows, rows);
    assert_eq!(app.loc.index, 0);
    for (width, height) in [(100, 30), (28, 9)] {
        let screen = render(&mut app, width, height).0;
        assert!(
            screen.contains("Load more failed")
                && screen.contains("daemon")
                && screen
                    .lines()
                    .any(|line| line.split('│').next().unwrap().trim() == "Load more"),
            "{screen}"
        );
    }
    press(&mut app, KeyCode::Char(']'));
    assert!(
        matches!(app.requests.last(), Some((_,Query::Operation {args,..})) if args["cursor"]=="old")
    );
    assert!(!render(&mut app, 100, 30).0.contains("Load more failed"));
}

#[test]
fn unreachable_page_names_the_read_before_the_offline_update() {
    let mut app = batch_list(View::Timeline);
    press(&mut app, KeyCode::Char(']'));
    let (id, _) = app.requests.pop().expect("next page");
    app.accept(id, Err(service::Unreachable.into()));
    let screen = render(&mut app, 100, 30).0;
    assert!(
        screen.contains("Load more failed") && screen.contains("daemon"),
        "{screen}"
    );
}

fn blocked_status(cursor: &str) -> Value {
    json!({"projects":[project_row(PROJECT)],"counts":{"attention":2,"blocked":2,"open_decisions":0},
        "blocked":[burst_task(0)],"needs_next":{"blocked":cursor}})
}

fn blocked_workspace() -> App {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(&mut app, blocked_status("old"), vec![]);
    app
}

fn extend_blocked(app: &mut App) {
    press(app, KeyCode::End);
    press(app, KeyCode::Enter);
}

fn queue_blocked_during_overview(app: &mut App) {
    extend_blocked(app);
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::Overview { .. })]
    ));
    assert!(app.list_page().unwrap().loading() && app.loading_section(1));
    assert!(render(app, 100, 24).0.contains("Loading…"));
}

fn blocked_extension_after_overview() -> App {
    let mut app = blocked_workspace();
    page_change(&mut app, 1);
    queue_blocked_during_overview(&mut app);
    let mut status = blocked_status("fresh");
    status["blocked"] = json!([burst_task(1)]);
    overview_reply(&mut app, status, vec![]);
    assert_eq!(app.rows[0]["revision"], 1);
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Needs { cursor, .. })] if cursor == "fresh")
    );
    app
}

fn deliver_blocked_extension(app: &mut App) {
    respond(
        app,
        json!({"items":[{"project":PROJECT,"id":"T2","status":"blocked"}],"pages":2}),
    );
}

fn finish_blocked_extension(app: &mut App) {
    deliver_blocked_extension(app);
    assert_eq!(app.selected()["id"], "T2");
}

fn replay_extended_blocked(app: &mut App) {
    app.refresh_if_changed();
    let [
        (
            _,
            Query::Overview {
                needs_you: Some(request),
                ..
            },
        ),
    ] = app.requests.as_slice()
    else {
        panic!("expected one replacement overview after extending Blocked");
    };
    assert_eq!(request.pages, [1, 2, 1, 1]);
    let mut status = blocked_status("next");
    status["blocked"] = json!([burst_task(1), app.selected()]);
    overview_reply(app, status, vec![]);
    assert_eq!(app.rows[0]["revision"], 1);
    assert_eq!(app.selected()["id"], "T2");
}

#[test]
fn changed_project_waits_for_blocked_extension() {
    let mut app = blocked_workspace();
    extend_blocked(&mut app);
    page_change(&mut app, 1);
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::Needs { .. })]
    ));
    finish_blocked_extension(&mut app);
    replay_extended_blocked(&mut app);
}

fn reconnect(app: &mut App) {
    app.changed(changes::Update::Offline("socket closed".into()));
    app.changed(changes::Update::Online);
    app.refresh_if_changed();
}

#[test]
fn reconnect_checks_note_revision() {
    check_draft_reconnect(form::TaskWrite::Note);
}

#[test]
fn reconnect_checks_link_revision() {
    check_draft_reconnect(form::TaskWrite::Link);
}

fn check_draft_reconnect(write: form::TaskWrite) {
    for revision in [165, 166] {
        let mut app = blocked_workspace();
        app.open().unwrap();
        respond(
            &mut app,
            json!({"record":burst_task(164),"page":{"items":[]}}),
        );
        app.write_on_task(write).unwrap();
        respond_to_task_write(
            &mut app,
            write,
            TaskWriteDetails {
                record: burst_task(165),
                ..Default::default()
            },
        );
        if write == form::TaskWrite::Link {
            press(&mut app, KeyCode::Tab);
        }
        paste(&mut app, "T42");
        reconnect(&mut app);
        overview_reply(&mut app, blocked_status("fresh"), vec![]);
        let (id, scope) = take_tool(&mut app, "task_show");
        assert_eq!(scope, json!({"project":PROJECT,"task":"T1"}));
        app.accept(
            id,
            Ok(Reply::Data(task_detail(burst_task(revision), PROJECT))),
        );
        let history_requested = !app.requests.is_empty();
        if history_requested {
            let (history, scope) = take_tool(&mut app, "task_history");
            assert_eq!(scope, json!({"project":PROJECT,"task":"T1","limit":1}));
            app.accept(
                history,
                Ok(Reply::Data(
                    json!({"events":[{"author":{"kind":"agent","agent":"reviewer"}}]}),
                )),
            );
        }
        assert!(app.requests.is_empty());
        let text = render(&mut app, 140, 40).0;
        assert!(text.contains("T42"), "{text}");
        assert_eq!(
            text.contains("reviewer changed this task. Your draft is kept."),
            revision == 166,
            "{text}"
        );
        assert_eq!(app.deferred.is_some(), revision == 166);
        assert_eq!(history_requested, revision == 166);
    }
}

#[test]
fn blocked_extension_waits_for_reconnect_overview() {
    let mut app = blocked_workspace();
    reconnect(&mut app);
    queue_blocked_during_overview(&mut app);
    assert!(app.connection_notice().is_some());
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    assert!(app.connected());
    assert!(!app.refuse_offline_write());
    finish_blocked_extension(&mut app);
    app.refresh_if_changed();
    assert!(app.requests.is_empty());
}

#[test]
fn blocked_extension_uses_refreshed_cursor() {
    let mut app = blocked_extension_after_overview();
    finish_blocked_extension(&mut app);
    app.refresh_if_changed();
    assert!(app.requests.is_empty());
    assert_eq!(app.rows[0]["revision"], 1);
}

#[test]
fn overview_keeps_extended_blocked_page() {
    let mut app = blocked_extension_after_overview();
    deliver_blocked_extension(&mut app);
    app.refresh_if_changed();
    assert_eq!(
        app.overview.as_ref().unwrap().needs.as_ref().unwrap().pages[1],
        2
    );
    assert_eq!(app.selected()["id"], "T2");
}

#[test]
fn overview_keeps_failed_blocked_extension_error() {
    let mut app = blocked_extension_after_overview();
    fail_read(&mut app);
    app.refresh_if_changed();
    assert!(
        app.view_error()
            .is_some_and(|text| text.contains("read failed")),
        "lost error: {:?}",
        app.view_error()
    );
    assert!(app.load_more_selected());
}

fn check_timeline_loading(queued: bool) {
    let mut app = batch_list(View::Timeline);
    press(&mut app, KeyCode::End);
    assert!(app.load_more_selected());
    page_change(&mut app, 1);
    if !queued {
        burst_overview(&mut app, 1);
    }
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.queued_more(), queued);
    assert_eq!(app.requests.len(), 1);
    let screen = render(&mut app, 100, 24).0;
    let hints = bindings::hints(&app);
    assert!(
        app.list_page().unwrap().loading()
            && screen.contains("Loading…")
            && !hints
                .iter()
                .any(|h| matches!(h.id, bindings::HintId::Open | bindings::HintId::More)),
        "{screen}"
    );
    if queued {
        burst_overview(&mut app, 1);
    }
    respond(&mut app, json!({"items":[page_row(0)],"next_cursor":"new"}));
    assert!(app.list_page().unwrap().loading());
    respond(&mut app, json!({"items":[],"next_cursor":"third"}));
    assert!(
        app.list_page().unwrap().loading(),
        "empty extension still reading"
    );
    respond(
        &mut app,
        json!({"items":[page_row(1)],"next_cursor":"more"}),
    );
    assert!(!app.list_page().unwrap().loading());
    assert_eq!(app.rows.len(), 2);
}

#[test]
fn timeline_loading_during_queued_extension() {
    check_timeline_loading(true);
}

#[test]
fn timeline_loading_during_background_extension() {
    check_timeline_loading(false);
}

#[test]
fn overview_after_extension_uses_committed_depth_and_preserves_errors() {
    for success in [true, false] {
        let mut app = blocked_workspace();
        extend_blocked(&mut app);
        page_change(&mut app, 1);
        if success {
            finish_blocked_extension(&mut app);
        } else {
            fail_read(&mut app);
        }
        app.refresh_if_changed();
        let [
            (
                _,
                Query::Overview {
                    needs_you: Some(request),
                    ..
                },
            ),
        ] = app.requests.as_slice()
        else {
            panic!("expected one overview")
        };
        assert_eq!(request.pages[1], 1 + usize::from(success));
        let mut status = blocked_status("fresh");
        if success {
            status["blocked"] = json!([burst_task(1), app.selected()]);
        }
        overview_reply(&mut app, status, vec![]);
        if success {
            assert_eq!(app.selected()["id"], "T2");
        } else {
            assert!(
                app.view_error()
                    .is_some_and(|text| text.contains("read failed"))
            );
        }
    }
}

fn failed_blocked_extension_during_reconnect(mut app: App, overview_first: bool) -> App {
    overview_reply(&mut app, blocked_status("old"), vec![]);
    if overview_first {
        reconnect(&mut app);
        queue_blocked_during_overview(&mut app);
        overview_reply(&mut app, blocked_status("fresh"), vec![]);
        assert!(app.connected());
        fail_read(&mut app);
    } else {
        extend_blocked(&mut app);
        reconnect(&mut app);
        assert!(matches!(
            app.requests.as_slice(),
            [(_, Query::Needs { .. })]
        ));
        fail_read(&mut app);
        app.refresh_if_changed();
        assert_eq!(app.requests.len(), 1);
        overview_reply(&mut app, blocked_status("fresh"), vec![]);
    }
    app.refresh_if_changed();
    assert!(app.requests.is_empty());
    assert!(
        app.connected(),
        "reconnect overview lost: {:?}",
        app.connection_notice()
    );
    assert!(!app.refuse_offline_write());
    assert!(
        app.view_error().is_some() && render(&mut app, 100, 24).0.contains("read failed"),
        "lost extension error: {:?}",
        app.view_error()
    );
    app
}

#[test]
fn failed_blocked_extension_before_reconnect_overview() {
    failed_blocked_extension_during_reconnect(
        App::new(Start::Workspace, jiff::tz::TimeZone::UTC),
        false,
    );
}

#[test]
fn failed_blocked_extension_after_reconnect_overview() {
    failed_blocked_extension_during_reconnect(
        App::new(Start::Workspace, jiff::tz::TimeZone::UTC),
        true,
    );
}

#[test]
fn failed_filtered_extension_stays_committed_during_live_replacement() {
    let mut app = paged_tree(true);
    press(&mut app, KeyCode::Char(']'));
    fail_read(&mut app);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(&mut app, refresh_roots(&["A"], Some("fresh")));
    assert!(app.requests.is_empty(), "unexpected filtered continuation");
}

#[test]
fn earlier_workspace_retry_keeps_a_later_extension_error() {
    let mut app = blocked_workspace();
    app.changed(changes::Update::Online);
    app.error("older error");
    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    queue_blocked_during_overview(&mut app);
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    fail_read(&mut app);
    app.refresh_if_changed();
    assert!(app.requests.is_empty());
    assert!(
        app.view_error()
            .is_some_and(|text| text.contains("read failed")),
        "lost error: {:?}",
        app.view_error()
    );
}

#[test]
fn project_details_preserve_failed_extension_after_reconnect() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('1'));
    let mut app = failed_blocked_extension_during_reconnect(app, true);
    let error = app.view_error().unwrap();
    let id = pending_project_details(&mut app);
    app.accept(id, Ok(Reply::Data(json!({"project":PROJECT}))));
    assert_eq!(app.view_error().unwrap(), error);
}

fn replay_stale_extension(app: &mut App) {
    let (id, Query::Needs { request, .. }) = app.requests.pop().unwrap() else {
        panic!("expected extension")
    };
    let mut status = app.overview.as_ref().unwrap().status.clone();
    status["needs_next"]["blocked"] = json!("next");
    status["blocked"] = json!([burst_task(2),{"project":PROJECT,"id":"T2","status":"blocked"}]);
    section_fixture(&mut status, PROJECT);
    app.accept(
        id,
        Ok(Reply::Overview(Overview {
            status,
            needs: Some(request),
            resolution: None,
        })),
    );
    assert_eq!(app.rows[0]["revision"], 2);
    assert_eq!(app.selected()["id"], "T2");
}

#[test]
fn stale_extension_after_overview_needs_no_extra_read() {
    let mut app = blocked_extension_after_overview();
    replay_stale_extension(&mut app);
    app.refresh_if_changed();
    assert!(
        app.requests.is_empty(),
        "redundant overview after full replay"
    );
}

#[test]
fn change_during_stale_extension_runs_once_after_replay() {
    let mut app = blocked_workspace();
    extend_blocked(&mut app);
    page_change(&mut app, 1);
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::Needs { .. })]
    ));
    replay_stale_extension(&mut app);
    replay_extended_blocked(&mut app);
    app.refresh_if_changed();
    assert!(app.requests.is_empty());
}

#[test]
fn filtered_first_page_retry_retains_selection_search_depth() {
    let mut app = ready();
    app.filter_tree(json!({"text":"Task"}));
    fail_read(&mut app);
    app.retry();
    app.refresh_if_changed();
    burst_overview(&mut app, 1);
    respond(&mut app, refresh_roots(&["A", "B"], Some("old")));
    app.move_by(1);
    page_change(&mut app, 2);
    burst_overview(&mut app, 2);
    for page in 0..=app::MAX_SELECTION_PAGES {
        assert_eq!(
            app.requests.len(),
            1,
            "missing selection search page {page}"
        );
        let id = format!("T{page}");
        respond(&mut app, refresh_roots(&[&id], Some(&id)));
    }
    assert!(app.requests.is_empty());
}

#[test]
fn workspace_retry_queued_during_extension_keeps_later_failure() {
    let mut app = blocked_workspace();
    app.changed(changes::Update::Offline("socket closed".into()));
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Enter);
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::Needs { .. })]
    ));
    assert!(bindings::can_retry(&app));
    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    assert_eq!(app.requests.len(), 1);
    fail_read(&mut app);
    assert!(
        app.view_error()
            .is_some_and(|text| text.contains("read failed"))
    );
    app.refresh_if_changed();
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    assert!(
        app.view_error()
            .is_some_and(|text| text.contains("read failed")),
        "queued retry cleared later failure: {:?}",
        app.view_error()
    );
}

fn blocked_project_details() -> App {
    let mut app = ready();
    press(&mut app, KeyCode::Char('1'));
    overview_reply(&mut app, blocked_status("old"), vec![]);
    press(&mut app, KeyCode::End);
    app.request_page_details();
    app
}

fn project_workspace_with_failed_details() -> App {
    let mut app = blocked_project_details();
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::ProjectPage(_))]
    ));
    fail_read(&mut app);
    assert!(
        app.view_error()
            .is_some_and(|text| text.contains("Could not read the project"))
    );
    app
}

#[test]
fn project_details_recovery_clears_its_own_error() {
    let mut app = project_workspace_with_failed_details();
    page_change(&mut app, 1);
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    assert!(
        app.view_error()
            .is_some_and(|text| text.contains("Could not read the project"))
    );
    app.request_page_details();
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::ProjectPage(_))]
    ));
    respond(&mut app, json!({"project":PROJECT}));
    assert!(
        app.view_error().is_none()
            && !render(&mut app, 100, 24)
                .0
                .contains("Could not read the project"),
        "recovered project error: {:?}",
        app.view_error()
    );
}

#[test]
fn extension_recovery_reveals_unresolved_project_error() {
    let mut app = project_workspace_with_failed_details();
    extend_blocked(&mut app);
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(anyhow::anyhow!("extension failed")));
    assert!(
        app.view_error()
            .is_some_and(|text| text.contains("extension failed"))
    );
    extend_blocked(&mut app);
    finish_blocked_extension(&mut app);
    assert!(
        app.view_error()
            .is_some_and(|text| text.contains("Could not read the project")),
        "lost project failure: {:?}",
        app.view_error()
    );
}

#[test]
fn failed_overview_still_runs_queued_extension() {
    let mut app = blocked_workspace();
    page_change(&mut app, 1);
    queue_blocked_during_overview(&mut app);
    fail_read(&mut app);
    app.refresh_if_changed();
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Needs { cursor, .. })] if cursor == "old")
    );
    finish_blocked_extension(&mut app);
    assert!(app.overview_error.is_some());
}

#[test]
fn queued_extension_keeps_its_section_and_respects_movement() {
    let mut app = blocked_workspace();
    page_change(&mut app, 1);
    queue_blocked_during_overview(&mut app);
    press(&mut app, KeyCode::Up);
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    respond(
        &mut app,
        json!({"items":[{"id":"T2","project":PROJECT,"status":"blocked"}],"pages":2}),
    );
    assert_eq!(app.selected()["id"], "T1");
}

#[test]
fn queued_extension_ends_when_its_cursor_disappears() {
    let mut app = blocked_workspace();
    page_change(&mut app, 1);
    queue_blocked_during_overview(&mut app);
    let mut status = blocked_status("unused");
    status["needs_next"] = json!({"in_progress_roots":"other"});
    overview_reply(&mut app, status, vec![]);
    assert!(app.requests.is_empty());
    assert!(!app.list_page().unwrap().loading());
}

#[test]
fn workspace_user_retry_acknowledges_existing_extension_error() {
    let mut app = blocked_workspace();
    extend_blocked(&mut app);
    fail_read(&mut app);
    check_read_retry(&mut app);
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    assert!(app.view_error().is_none() && app.status.is_empty());
}

#[test]
fn stale_extension_does_not_clear_a_failed_overview() {
    let mut app = blocked_workspace();
    page_change(&mut app, 1);
    fail_read(&mut app);
    assert!(app.overview_error.is_some());
    extend_blocked(&mut app);
    replay_stale_extension(&mut app);
    assert!(app.overview_error.is_some());
}

#[test]
fn later_change_waits_for_the_already_queued_section() {
    let mut app = blocked_workspace();
    page_change(&mut app, 1);
    queue_blocked_during_overview(&mut app);
    page_change(&mut app, 2);
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Needs { cursor, .. })] if cursor == "fresh")
    );
    finish_blocked_extension(&mut app);
    replay_extended_blocked(&mut app);
}

#[test]
fn project_details_leave_unrelated_workspace_errors_alone() {
    let mut app = blocked_project_details();
    app.error("Could not open task");
    respond(&mut app, json!({"project":PROJECT}));
    assert!(
        app.view_error().as_deref() == Some("Could not open task"),
        "{:?}",
        app.view_error()
    );
}

#[test]
fn extension_leaves_unrelated_workspace_errors_alone() {
    let mut app = blocked_workspace();
    extend_blocked(&mut app);
    app.error("Could not open task");
    finish_blocked_extension(&mut app);
    assert!(
        app.view_error().as_deref() == Some("Could not open task"),
        "{:?}",
        app.view_error()
    );
}

fn file_palette_destination(label: &str) -> App {
    let mut app = log_timeline();
    press(&mut app, KeyCode::Enter);
    respond(&mut app, log_file());
    assert!(app.loc.view == View::File);
    press(&mut app, KeyCode::Char(':'));
    respond(&mut app, json!({"items":[]}));
    let index = app
        .commands
        .as_ref()
        .unwrap()
        .labels()
        .position(|name| name == label)
        .unwrap();
    app.run_command(index).unwrap();
    app
}

#[test]
fn returning_to_saved_file_drops_queued_section() {
    for (key, back) in [
        (KeyCode::Enter, KeyCode::Backspace),
        (KeyCode::Char(']'), KeyCode::Esc),
    ] {
        let mut app = file_palette_destination("Needs you");
        overview_reply(&mut app, blocked_status("old"), vec![]);
        page_change(&mut app, 1);
        if key == KeyCode::Enter {
            press(&mut app, KeyCode::End);
        }
        press(&mut app, key);
        assert!(app.loading_section(1));
        press(&mut app, back);
        assert!(app.loc.view == View::File);
        let owner = app.loc.owner.clone();
        assert_eq!(owner["name"], "log.txt");
        let rows = app.rows.clone();
        let queued = app.queued_more();
        overview_reply(&mut app, blocked_status("fresh"), vec![]);
        let sent = matches!(app.requests.last(), Some((_, Query::Needs { .. })));
        if sent {
            respond(&mut app, json!({"items":[burst_task(1)],"pages":2}));
        }
        assert_eq!(app.loc.owner, owner);
        assert_eq!(app.rows, rows);
        assert!(!queued && !sent && app.requests.is_empty());
    }
}

#[test]
fn queued_section_waits_for_workspace_data_after_timeline_overview() {
    for more in [true, false] {
        let mut app = blocked_workspace();
        press(&mut app, KeyCode::Char('3'));
        respond(&mut app, json!({"items":[]}));
        page_change(&mut app, 1);
        assert!(matches!(
            app.requests.as_slice(),
            [(
                _,
                Query::Overview {
                    needs_you: None,
                    ..
                }
            )]
        ));
        press(&mut app, KeyCode::Esc);
        assert!(app.loc.view == View::Workspace);
        queue_blocked_during_overview(&mut app);
        let mut summary = blocked_status("old");
        summary["needs_next"] = Value::Null;
        summary["blocked"] = Value::Null;
        overview_reply(&mut app, summary, vec![]);
        assert!(app.needs_missing());
        assert!(app.loading_section(1), "lost queued Blocked page");
        assert!(matches!(
            app.requests.as_slice(),
            [(
                _,
                Query::Overview {
                    needs_you: Some(_),
                    ..
                }
            )]
        ));
        let mut status = blocked_status("fresh");
        if !more {
            status["needs_next"] = Value::Null;
        }
        overview_reply(&mut app, status, vec![]);
        if more {
            assert!(
                matches!(app.requests.as_slice(), [(_, Query::Needs { cursor, .. })] if cursor == "fresh")
            );
            finish_blocked_extension(&mut app);
        }
        assert!(!app.list_page().unwrap().loading() && app.requests.is_empty());
    }
}

#[test]
fn returning_to_saved_file_drops_queued_list_pages() {
    for label in ["Tasks", "Timeline"] {
        let mut app = file_palette_destination(label);
        if label == "Tasks" {
            respond(&mut app, refresh_roots(&["A"], Some("old")));
        } else {
            respond(&mut app, json!({"items":[page_row(0)],"next_cursor":"old"}));
        }
        page_change(&mut app, 1);
        press(&mut app, KeyCode::Char(']'));
        assert!(app.queued_more(), "{label}");
        press(&mut app, KeyCode::Esc);
        assert!(app.loc.view == View::File);
        assert!(!app.queued_more(), "still queued on return from {label}");
        burst_overview(&mut app, 1);
        assert!(app.requests.is_empty());
    }
}

#[test]
fn changing_tree_filters_drops_a_queued_branch_page() {
    let mut app = paged_tree(false);
    page_change(&mut app, 1);
    press(&mut app, KeyCode::Char(']'));
    assert!(app.queued_more());
    app.filter_tree(json!({"text":"other"}));
    assert!(
        !app.queued_more(),
        "old tree page still queued for new filter"
    );
}

#[test]
fn unrelated_timeline_change_cannot_strand_a_project_section() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('1'));
    overview_reply(&mut app, blocked_status("old"), vec![]);
    press(&mut app, KeyCode::Char('3'));
    respond(&mut app, json!({"items":[]}));
    app.changed(changes::Update::Changed {
        project: "/work/Beta".into(),
        generation: Some(1),
    });
    app.refresh_if_changed();
    press(&mut app, KeyCode::Esc);
    queue_blocked_during_overview(&mut app);
    empty_project_overview(&mut app);
    assert!(
        matches!(
            app.requests.as_slice(),
            [(
                _,
                Query::Overview {
                    needs_you: Some(_),
                    ..
                }
            )]
        ),
        "no overview for missing project queues"
    );
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    finish_blocked_extension(&mut app);
}

#[test]
fn missing_needs_after_failure_can_be_requested_again() {
    for key in [KeyCode::Enter, KeyCode::Char(']'), KeyCode::Char('r')] {
        let mut app = blocked_workspace();
        press(&mut app, KeyCode::Char('3'));
        respond(&mut app, json!({"items":[]}));
        page_change(&mut app, 1);
        press(&mut app, KeyCode::Esc);
        queue_blocked_during_overview(&mut app);
        let mut summary = blocked_status("old");
        summary["needs_next"] = Value::Null;
        summary["blocked"] = Value::Null;
        overview_reply(&mut app, summary, vec![]);
        assert!(app.needs_missing());
        fail_read(&mut app);
        app.refresh_if_changed();
        assert!(!app.loading_section(1) && app.requests.is_empty());
        assert!(render(&mut app, 100, 24).0.contains("read failed"));
        press(&mut app, key);
        app.refresh_if_changed();
        assert!(
            matches!(
                app.requests.as_slice(),
                [(
                    _,
                    Query::Overview {
                        needs_you: Some(_),
                        ..
                    }
                )]
            ),
            "{key:?}"
        );
        overview_reply(&mut app, blocked_status("fresh"), vec![]);
        if key != KeyCode::Char('r') {
            finish_blocked_extension(&mut app);
        }
    }
}

fn retry_tree_page(filtered: bool) {
    let mut app = paged_tree(filtered);
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Enter);
    fail_read(&mut app);
    check_read_retry(&mut app);
    burst_overview(&mut app, 1);
    respond(&mut app, refresh_roots(&["A"], Some("fresh")));
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Operation{args,..})] if args["cursor"] == "fresh"),
        "missing second page"
    );
    respond(&mut app, refresh_roots(&["B"], None));
    assert!(app.rows.iter().any(|row| row["id"] == "B"));
}

#[test]
fn retry_failed_root_page() {
    retry_tree_page(false);
}

#[test]
fn retry_failed_filtered_page() {
    retry_tree_page(true);
}

#[test]
fn retry_failed_section_page() {
    let mut app = blocked_workspace();
    extend_blocked(&mut app);
    fail_read(&mut app);
    check_read_retry(&mut app);
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    assert!(matches!(app.requests.as_slice(), [(_, Query::Needs{cursor,..})] if cursor == "fresh"));
    finish_blocked_extension(&mut app);
}

fn loading_blocked_with_waiting() -> App {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let mut status = blocked_status("old");
    status["waiting"] = json!([{"project":PROJECT,"task_id":"T3","state":"waiting"}]);
    status["needs_next"]["waiting"] = json!("wait");
    overview_reply(&mut app, status, vec![]);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    app
}

#[test]
fn waiting_page_follows_inflight_blocked_page() {
    let mut app = loading_blocked_with_waiting();
    assert!(app.loading_section(1));
    press(&mut app, KeyCode::End);
    assert_eq!(app.selected()["needs_more"], 2);
    press(&mut app, KeyCode::Enter);
    assert!(app.loading_section(1) && app.loading_section(2));
    assert_eq!(app.requests.len(), 1);
    deliver_blocked_extension(&mut app);
    app.refresh_if_changed();
    assert!(matches!(app.requests.as_slice(), [(_, Query::Needs{cursor,..})] if cursor == "wait"));
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"task_id":"T4","state":"waiting"}],"pages":2}),
    );
    assert_eq!(app.selected()["task_id"], "T4");
}

#[test]
fn closing_task_preserves_blocked_read() {
    let mut app = blocked_workspace();
    press(&mut app, KeyCode::Char(']'));
    press(&mut app, KeyCode::Enter);
    assert!(app.inspector.is_some());
    press(&mut app, KeyCode::Esc);
    assert!(app.inspector.is_none());
    deliver_blocked_extension(&mut app);
    assert!(app.rows.iter().any(|row| row["id"] == "T2"));
    assert_eq!(app.selected()["id"], "T1");
}

fn newly_unavailable_on_page(enter: bool) {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let mut status = blocked_status("old");
    status["blocked"] = json!(
        (1..=30)
            .map(|n| json!({"project":PROJECT,"id":format!("T{n}"),"status":"blocked"}))
            .collect::<Vec<_>>()
    );
    overview_reply(&mut app, status, vec![]);
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Up);
    let first = first_visible(&mut app);
    assert!(first > 0);
    press(&mut app, KeyCode::Up);
    if enter {
        extend_blocked(&mut app);
    } else {
        press(&mut app, KeyCode::Char(']'));
    }
    respond(
        &mut app,
        json!({
            "items":[{"project":PROJECT,"id":"T31","status":"blocked"}],"pages":2,
            "unavailable":[{"project":"/B","error":{"message":"bad"}},{"project":"/C","error":{"message":"bad"}}]
        }),
    );
    assert!(app.unavailable_line_applies());
    assert!(!app.unavailable_line_selected());
    assert_eq!(app.selected()["id"], if enter { "T31" } else { "T29" });
    if !enter {
        assert_eq!(first_visible(&mut app), first);
    }
}

#[test]
fn new_warning_keeps_bracket_selection() {
    newly_unavailable_on_page(false);
}

#[test]
fn new_warning_keeps_enter_selection() {
    newly_unavailable_on_page(true);
}

#[test]
fn both_workspace_failures_visible_before_retry() {
    let mut app = blocked_workspace();
    page_change(&mut app, 1);
    queue_blocked_during_overview(&mut app);
    for message in ["overview failed", "section failed"] {
        let (id, _) = app.requests.pop().unwrap();
        app.accept(id, Err(anyhow::anyhow!(message)));
        app.refresh_if_changed();
    }
    let screen = render(&mut app, 100, 24).0;
    assert!(
        screen.contains("overview failed") && screen.contains("section failed"),
        "{screen}"
    );
    check_read_retry(&mut app);
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    finish_blocked_extension(&mut app);
}

#[test]
fn reconnect_ends_unreachable_page_notice() {
    let mut app = blocked_workspace();
    extend_blocked(&mut app);
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(service::Unreachable.into()));
    assert!(render(&mut app, 100, 24).0.contains("Load more failed"));
    reconnect(&mut app);
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    assert!(app.connected() && !app.refuse_offline_write());
    let screen = render(&mut app, 100, 24).0;
    assert!(
        !screen.contains("unreachable")
            && !screen.contains("Load more failed")
            && !screen.contains("not reachable"),
        "{screen}"
    );
}

#[test]
fn timeline_failure_stays_on_timeline() {
    let mut app = blocked_workspace();
    press(&mut app, KeyCode::Char('3'));
    fail_read(&mut app);
    assert!(render(&mut app, 100, 24).0.contains("read failed"));
    press(&mut app, KeyCode::Esc);
    assert!(app.loc.view == View::Workspace);
    assert_eq!(app.selected()["id"], "T1");
    assert!(!render(&mut app, 100, 24).0.contains("read failed"));
}

#[test]
fn inline_timeline_caption_describes_escape() {
    let mut app = blocked_workspace();
    press(&mut app, KeyCode::Char('3'));
    let tags = (0..16)
        .map(|i| format!("{i:02}{}", "a".repeat(46)))
        .collect::<Vec<_>>();
    respond(
        &mut app,
        json!({"items":[{"type":"updated","task_id":"T1","event_id":"e","project":PROJECT,"tags_added":tags,"patch":{}}]}),
    );
    press(&mut app, KeyCode::Char('i'));
    let screen = render(&mut app, 80, 24).0;
    let caption = screen
        .lines()
        .find(|line| line.contains(bindings::SCROLL_DETAILS.label()))
        .expect("tall details");
    press(&mut app, KeyCode::Esc);
    assert!(app.loc.view == View::Workspace);
    assert!(caption.contains(&bindings::BACK.caption()), "{caption}");
}

#[test]
fn retry_failed_timeline_page() {
    let mut app = batch_list(View::Timeline);
    press(&mut app, KeyCode::Char(']'));
    fail_read(&mut app);
    check_read_retry(&mut app);
    burst_overview(&mut app, 1);
    respond(
        &mut app,
        json!({"items":[page_row(0)],"next_cursor":"fresh"}),
    );
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Operation{args,..})] if args["cursor"] == "fresh")
    );
}

#[test]
fn section_success_does_not_dismiss_other_section_failure() {
    let mut app = loading_blocked_with_waiting();
    fail_read(&mut app);
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"task_id":"T4","state":"waiting"}],"pages":2}),
    );
    assert!(
        app.view_error()
            .is_some_and(|text| text.contains("read failed"))
    );
}

#[test]
fn failed_page_remains_retryable_after_live_replacement() {
    let mut app = paged_tree(false);
    press(&mut app, KeyCode::Char(']'));
    fail_read(&mut app);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(&mut app, refresh_roots(&["A"], Some("fresh")));
    assert!(app.requests.is_empty());
    check_read_retry(&mut app);
    burst_overview(&mut app, 2);
    respond(&mut app, refresh_roots(&["A"], Some("latest")));
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Operation{args,..})] if args["cursor"] == "latest")
    );
}

#[test]
fn unreachable_project_details_end_with_reconnect() {
    let mut app = blocked_project_details();
    let (id, Query::ProjectPage(_)) = app.requests.pop().unwrap() else {
        panic!("project page")
    };
    app.accept(id, Err(service::Unreachable.into()));
    reconnect(&mut app);
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    assert!(app.connected());
    assert!(app.view_error().is_none(), "{:?}", app.view_error());
}

#[test]
fn form_cancel_keeps_page_failure() {
    let mut app = paged_tree(false);
    press(&mut app, KeyCode::Char(']'));
    fail_read(&mut app);
    for key in ['f', '/', 'e'] {
        press(&mut app, KeyCode::Char(key));
        if key == 'e' {
            let record = app.selected();
            respond_to_task_write(
                &mut app,
                form::TaskWrite::Edit,
                TaskWriteDetails {
                    record,
                    ..Default::default()
                },
            );
        }
        assert_ne!(app.top_layer(), Layer::Browse);
        press(&mut app, KeyCode::Esc);
        let screen = render(&mut app, 120, 24).0;
        assert!(
            screen.contains("read failed") && footer_row(&screen).contains("r retry"),
            "{key}: {screen}"
        );
    }
}

#[test]
fn form_cancel_keeps_first_page_failure() {
    let mut app = ready();
    app.filter_tree(json!({"text":"Task"}));
    fail_read(&mut app);
    press(&mut app, KeyCode::Char('f'));
    press(&mut app, KeyCode::Esc);
    let screen = render(&mut app, 120, 24).0;
    assert!(
        app.view_error().is_some()
            && screen.contains("read failed")
            && !screen.contains("No open tasks"),
        "{screen}"
    );
}

#[test]
fn filter_change_keeps_overview_error() {
    for view in [
        View::Timeline,
        View::Tree(app::TaskFilter::Current),
        View::AllTasks(app::TaskFilter::Current),
    ] {
        let mut app = ready();
        app.set_view(view.clone());
        if matches!(view, View::AllTasks(_)) {
            app.loc.project = None;
        }
        page_change(&mut app, 1);
        fail_read(&mut app);
        if view == View::Timeline {
            press(&mut app, KeyCode::Char('L'));
        } else {
            press(&mut app, KeyCode::Char('f'));
            paste(&mut app, "Task");
            control(&mut app, 's');
        }
        respond(&mut app, json!({"items":[]}));
        assert!(
            app.filters_active() && app.overview_error.is_some(),
            "{}",
            view.title()
        );
        press(&mut app, KeyCode::Char('X'));
        respond(&mut app, json!({"items":[]}));
        assert!(!app.filters_active() && app.overview_error.is_some());
    }
    let mut app = blocked_workspace();
    page_change(&mut app, 1);
    fail_read(&mut app);
    press(&mut app, KeyCode::Char('3'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Esc);
    assert!(app.overview_error.is_some());
    page_change(&mut app, 2);
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    assert!(app.overview_error.is_none());
}

#[test]
fn overview_error_over_search_omits_list_failure() {
    let mut app = blocked_workspace();
    extend_blocked(&mut app);
    fail_read(&mut app);
    page_change(&mut app, 1);
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(anyhow::anyhow!("overview failed")));
    press(&mut app, KeyCode::Char('/'));
    let screen = render(&mut app, 120, 24).0;
    assert!(
        screen.contains("overview failed") && !screen.contains("read failed"),
        "{screen}"
    );
    press(&mut app, KeyCode::Esc);
    let screen = render(&mut app, 120, 24).0;
    assert!(screen.contains("overview failed") && screen.contains("read failed"));
}

#[test]
fn page_success_keeps_action_failure() {
    let mut app = batch_list(View::Timeline);
    press(&mut app, KeyCode::Char(']'));
    fail_read(&mut app);
    app.error("action failed");
    let error = app.view_error().unwrap();
    assert!(
        error.contains("read failed") && error.contains("action failed"),
        "{error}"
    );
    press(&mut app, KeyCode::Char(']'));
    respond(&mut app, json!({"items":[page_row(1)]}));
    assert_eq!(app.view_error().as_deref(), Some("action failed"));
}

#[test]
fn timeline_retry_overview_failure_preserves_page() {
    let mut app = batch_list(View::Timeline);
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Enter);
    fail_read(&mut app);
    check_read_retry(&mut app);
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(anyhow::anyhow!("overview failed")));
    let screen = render(&mut app, 120, 24).0;
    assert!(
        screen.contains("overview failed") && screen.contains("read failed"),
        "{screen}"
    );
    press(&mut app, KeyCode::Enter);
    assert_eq!(take_tool(&mut app, "timeline").1["cursor"], "old");
}

#[test]
fn vanished_page_failure_does_not_return() {
    let mut app = batch_list(View::Timeline);
    press(&mut app, KeyCode::Char(']'));
    fail_read(&mut app);
    for (generation, cursor) in [(1, None), (2, Some("fresh"))] {
        page_change(&mut app, generation);
        burst_overview(&mut app, generation);
        respond(
            &mut app,
            json!({"items":[page_row(0)],"next_cursor":cursor}),
        );
        assert!(app.view_error().is_none());
    }
}

#[test]
fn project_failure_follows_project_tabs() {
    let mut app = project_workspace_with_failed_details();
    press(&mut app, KeyCode::Char('4'));
    assert!(
        app.view_error()
            .is_some_and(|s| s.contains("Could not read the project"))
    );
    app.set_view(View::AllFlows(app::FlowSegment::Active));
    assert!(app.view_error().is_some());
    app.project("/work/Beta".into());
    assert!(app.view_error().is_none());
}

#[test]
fn flow_segment_change_drops_page_failure() {
    for key in ['5', '2', '4'] {
        let mut app = ready();
        press(&mut app, KeyCode::Char(key));
        let page = json!({"items":[{"project":PROJECT,"id":"T1","task_id":"T1","state":"running","title":"Beacon"}],"next_cursor":"more"});
        respond(&mut app, page.clone());
        press(&mut app, KeyCode::Char(']'));
        fail_read(&mut app);
        assert_eq!(app.view_error().as_deref(), Some("read failed"));
        let before = app.loc.view.clone();
        press(&mut app, KeyCode::Char('v'));
        assert!(app.loc.view != before, "{key}");
        respond(&mut app, page);
        assert!(app.view_error().is_none(), "{key}: {:?}", app.view_error());
        assert!(!bindings::can_retry(&app));
    }
}

fn failed_section_retry() -> App {
    let mut app = blocked_workspace();
    extend_blocked(&mut app);
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(anyhow::anyhow!("section failed")));
    check_read_retry(&mut app);
    assert!(app.loading_section(1));
    app
}

#[test]
fn unreachable_retry_keeps_section_failure() {
    let mut app = failed_section_retry();
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(service::Unreachable.into()));
    app.refresh_if_changed();
    assert!(
        !app.loading_section(1) && app.requests.is_empty(),
        "sent section offline"
    );
    reconnect(&mut app);
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    assert!(app.requests.is_empty() && render(&mut app, 120, 24).0.contains("section failed"));
    check_read_retry(&mut app);
    overview_reply(&mut app, blocked_status("new"), vec![]);
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Needs { cursor, .. })] if cursor == "new")
    );
}

#[test]
fn reconnect_overview_precedes_queued_section() {
    let mut app = failed_section_retry();
    reconnect(&mut app);
    fail_read(&mut app);
    app.refresh_if_changed();
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Overview { .. })]),
        "sent stale section before reconnect overview"
    );
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Needs { cursor, .. })] if cursor == "fresh")
    );
}

#[test]
fn applied_overview_serves_section_before_next_reconnect_read() {
    let mut app = blocked_workspace();
    page_change(&mut app, 1);
    queue_blocked_during_overview(&mut app);
    reconnect(&mut app);
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Needs { cursor, .. })] if cursor == "fresh")
    );
    finish_blocked_extension(&mut app);
    app.refresh_if_changed();
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::Overview { .. })]
    ));
}

fn both_section_cursors() -> Value {
    let mut status = blocked_status("fresh");
    status["waiting"] = json!([{"project":PROJECT,"task_id":"T3","state":"waiting"}]);
    status["needs_next"]["waiting"] = json!("waiting");
    status
}

fn queue_both_sections() -> App {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(&mut app, both_section_cursors(), vec![]);
    page_change(&mut app, 1);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Enter);
    assert!(app.loading_section(1) && app.loading_section(2));
    app
}

#[test]
fn vanished_cursor_advances_to_next_section() {
    for waiting in [true, false] {
        let mut app = queue_both_sections();
        let mut status = both_section_cursors();
        status["needs_next"]["blocked"] = Value::Null;
        if !waiting {
            status["needs_next"]["waiting"] = Value::Null;
            page_change(&mut app, 2);
        }
        overview_reply(&mut app, status, vec![]);
        assert!(!app.loading_section(1));
        if waiting {
            assert!(
                matches!(app.requests.as_slice(), [(_, Query::Needs { cursor, .. })] if cursor == "waiting")
            );
        } else {
            assert!(matches!(
                app.requests.as_slice(),
                [(_, Query::Overview { .. })]
            ));
        }
    }
}

#[test]
fn changes_between_sections_do_not_starve_either_read() {
    let mut app = queue_both_sections();
    page_change(&mut app, 2);
    overview_reply(&mut app, both_section_cursors(), vec![]);
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Needs { cursor, .. })] if cursor == "fresh")
    );
    page_change(&mut app, 3);
    respond(&mut app, json!({"items":[],"pages":2}));
    app.refresh_if_changed();
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Overview { .. })]),
        "queued overview must run between sections"
    );
    page_change(&mut app, 4);
    overview_reply(&mut app, both_section_cursors(), vec![]);
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Needs { cursor, .. })] if cursor == "waiting")
    );
}

fn recover_tree_page(filtered: bool, stale: bool) {
    let mut app = paged_tree(filtered);
    press(&mut app, KeyCode::Char(']'));
    fail_read(&mut app);
    assert_eq!(app.view_error().as_deref(), Some("read failed"));
    if stale {
        press(&mut app, KeyCode::Char(']'));
        stale_page(&mut app);
    } else {
        page_change(&mut app, 1);
        burst_overview(&mut app, 1);
        press(&mut app, KeyCode::Char(']'));
    }
    respond(&mut app, refresh_roots(&["A"], Some("fresh")));
    respond(&mut app, refresh_roots(&["B"], Some("next")));
    assert_eq!(app.rows[1]["id"], "B");
    assert_eq!(app.view_error(), None);
}

#[test]
fn build_page_success_clears_failure() {
    for filtered in [false, true] {
        recover_tree_page(filtered, false);
    }
}

#[test]
fn stale_branch_page_success_clears_failure() {
    for filtered in [false, true] {
        recover_tree_page(filtered, true);
    }
}

fn interrupt_tree_build(filtered: bool, enter: bool) -> App {
    let mut app = paged_tree(filtered);
    let task = app.selected();
    if enter {
        press(&mut app, KeyCode::End);
        press(&mut app, KeyCode::Enter);
    } else {
        press(&mut app, KeyCode::Char(']'));
    }
    stale_page(&mut app);
    let (old, _) = take_tool(&mut app, "task_list");
    assert!(app.busy());
    if enter {
        // Load more has no task to edit. Submitting a new task also interrupts the build.
        press(&mut app, KeyCode::Char('N'));
        press(&mut app, KeyCode::Tab);
        paste(&mut app, "New task");
        control(&mut app, 's');
        let (id, _) = take_tool(&mut app, "task_add");
        app.accept(id, Err(anyhow::anyhow!("refused")));
        app.discard_form();
    } else {
        app.write_on_task(form::TaskWrite::Edit).unwrap();
        respond_to_edit(&mut app, task);
        assert_eq!(app.top_layer(), Layer::Form);
        press(&mut app, KeyCode::Esc);
    }
    app.accept(old, Ok(Reply::Data(refresh_roots(&["old"], None))));
    assert!(!app.busy());
    assert!(
        app.list_page().unwrap().loading(),
        "interrupted page lost its loading state"
    );
    app
}

fn finish_interrupted_build(mut app: App, enter: bool) {
    app.refresh_if_changed();
    assert_eq!(app.top_layer(), Layer::Browse);
    assert_eq!(
        app.pending_page_action().map(|a| a.select_added),
        Some(enter)
    );
    respond(&mut app, refresh_roots(&["A"], Some("fresh")));
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Operation { args, .. })] if args["cursor"] == "fresh")
    );
    respond(&mut app, refresh_roots(&["B"], Some("next")));
    assert!(app.requests.is_empty());
    assert_eq!(app.selected()["id"], if enter { "B" } else { "A" });
}

#[test]
fn interrupted_build_keeps_requested_page() {
    for filtered in [false, true] {
        for enter in [true, false] {
            finish_interrupted_build(interrupt_tree_build(filtered, enter), enter);
        }
    }
}

fn continue_tree_build(filtered: bool, enter: bool, retry: bool) {
    let mut app = refreshing_tree(filtered);
    let (old, _) = take_tool(&mut app, "task_list");
    if enter {
        press(&mut app, KeyCode::End);
        press(&mut app, KeyCode::Enter);
    } else {
        press(&mut app, KeyCode::Char(']'));
    }
    assert_eq!(app.pending_page_action().unwrap().select_added, enter);
    if retry {
        app.error("action failed");
        check_read_retry(&mut app);
        app.accept(old, Ok(Reply::Data(refresh_roots(&["old"], None))));
        burst_overview(&mut app, 2);
        respond(&mut app, refresh_roots(&["A", "B"], Some("fresh")));
    } else {
        find(&mut app, "lantern");
        respond(&mut app, json!({"items":[lantern_hit()]}));
        press(&mut app, KeyCode::Enter);
        assert!(matches!(
            app.requests.as_slice(),
            [(_, Query::FileDetails(_))]
        ));
        app.accept(
            old,
            Ok(Reply::Data(refresh_roots(&["A", "B"], Some("fresh")))),
        );
        fail_read(&mut app);
        press(&mut app, KeyCode::Esc);
        app.refresh_if_changed();
        assert_eq!(app.top_layer(), Layer::Browse);
    }
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Operation { args, .. })] if args["cursor"] == "fresh")
    );
    respond(&mut app, refresh_roots(&["C"], Some("next")));
    assert_eq!(app.selected()["id"], if enter { "C" } else { "B" });
    assert!(app.requests.is_empty());
}

#[test]
fn retry_keeps_requested_build_page() {
    for filtered in [false, true] {
        for enter in [false, true] {
            continue_tree_build(filtered, enter, true);
        }
    }
}

#[test]
fn failed_search_file_keeps_requested_build_page() {
    for filtered in [false, true] {
        for enter in [false, true] {
            continue_tree_build(filtered, enter, false);
            let mut app = interrupt_tree_build(filtered, enter);
            find(&mut app, "lantern");
            respond(&mut app, json!({"items":[lantern_hit()]}));
            press(&mut app, KeyCode::Enter);
            assert!(matches!(
                app.requests.as_slice(),
                [(_, Query::FileDetails(_))]
            ));
            app.refresh_if_changed();
            fail_read(&mut app);
            press(&mut app, KeyCode::Esc);
            finish_interrupted_build(app, enter);
        }
    }
}

#[test]
fn applying_timeline_filter_keeps_action_failure() {
    let mut app = batch_list(View::Timeline);
    app.error("action failed");
    press(&mut app, KeyCode::Char('f'));
    control(&mut app, 's');
    respond(&mut app, json!({"items":[]}));
    assert_eq!(app.top_layer(), Layer::Browse);
    assert_eq!(app.view_error().as_deref(), Some("action failed"));
}

#[test]
fn unreachable_page_waits_for_input_after_reconnect() {
    let mut app = blocked_workspace();
    extend_blocked(&mut app);
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(service::Unreachable.into()));
    assert_eq!(app.rows[0]["id"], "T1");
    reconnect(&mut app);
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    app.refresh_if_changed();
    assert!(app.requests.is_empty() && !app.loading_section(1));
    let screen = render(&mut app, 100, 24).0;
    assert!(
        screen.contains("Load more")
            && !screen.contains("offline")
            && !screen.contains("Load more failed"),
        "{screen}"
    );
    assert_eq!(app.rows[0]["id"], "T1");
    press(&mut app, KeyCode::Char(']'));
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Needs { cursor, .. })] if cursor == "fresh")
    );
}

fn retry_log_page(app: &mut App, moved: bool) {
    assert!(
        app.inspector
            .as_ref()
            .unwrap()
            .error
            .contains("read failed")
    );
    if moved {
        press(app, KeyCode::Up);
        press(app, KeyCode::End);
    }
    check_read_retry(app);
    burst_overview(app, 2);
    respond(
        app,
        json!({"record":burst_task(2),"page":{"items":burst_events(0),"next_cursor":"fresh"}}),
    );
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::TaskPage { cursor, .. })] if cursor == "fresh"),
        "retry stopped at the committed depth"
    );
    assert_eq!(app.task_page_action().unwrap().select_added, !moved);
    let mut entry = burst_events(0).remove(0);
    entry["event_id"] = json!("-14");
    respond(app, json!({"items":[entry],"next_cursor":"another"}));
    let task = app.inspector.as_ref().unwrap();
    assert!(task.error.is_empty());
    assert_eq!(task.questions.len(), 15);
    assert_eq!(task.index, if moved { 15 } else { 14 });
}

#[test]
fn retry_failed_inspector_page() {
    for moved in [false, true] {
        let mut app = paged_log();
        press(&mut app, KeyCode::Enter);
        fail_read(&mut app);
        retry_log_page(&mut app, moved);
    }
}

#[test]
fn retry_failed_inspector_page_after_refresh_and_failed_overview() {
    let mut app = buffered_log();
    fail_read(&mut app);
    check_read_retry(&mut app);
    fail_read(&mut app);
    retry_log_page(&mut app, false);
}

#[test]
fn unreachable_inspector_refresh_keeps_page_failure() {
    let mut app = paged_log();
    press(&mut app, KeyCode::Enter);
    fail_read(&mut app);
    check_read_retry(&mut app);
    burst_overview(&mut app, 1);
    let (id, query) = app.requests.pop().unwrap();
    assert!(matches!(query, Query::Task { .. }));
    app.accept(id, Err(service::Unreachable.into()));
    assert!(app.connection_notice().is_some());
    assert_eq!(app.inspector.as_ref().unwrap().error, "read failed");
}

#[test]
fn inspector_page_failure_survives_reconnect_until_page_is_read() {
    let mut app = paged_log();
    press(&mut app, KeyCode::Enter);
    fail_read(&mut app);
    assert!(render(&mut app, 120, 32).0.contains("read failed"));
    reconnect(&mut app);
    burst_overview(&mut app, 1);
    replay_log(&mut app);
    assert!(app.requests.is_empty());
    assert!(render(&mut app, 120, 32).0.contains("read failed"));
    check_read_retry(&mut app);
    assert!(!render(&mut app, 120, 32).0.contains("read failed"));
    burst_overview(&mut app, 2);
    respond(
        &mut app,
        json!({"record":burst_task(2),"page":{"items":burst_events(0),"next_cursor":null}}),
    );
    assert!(app.requests.is_empty() && app.inspector.as_ref().unwrap().error.is_empty());
}

#[test]
fn online_retry_queued_during_extension_keeps_later_failure() {
    let mut app = blocked_workspace();
    page_change(&mut app, 1);
    fail_read(&mut app);
    assert!(app.overview_error.is_some() && app.connection_notice().is_none());
    extend_blocked(&mut app);
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::Needs { .. })]
    ));
    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    assert_eq!(app.requests.len(), 1);
    fail_read(&mut app);
    app.refresh_if_changed();
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    assert!(app.overview_error.is_none());
    assert_eq!(app.view_error().as_deref(), Some("read failed"));
    assert!(app.requests.is_empty());
}

#[test]
fn offline_enter_requests_one_plain_or_branch_page() {
    for mut app in [batch_list(View::Timeline), paged_tree(false)] {
        app.changed(changes::Update::Offline("socket closed".into()));
        press(&mut app, KeyCode::End);
        press(&mut app, KeyCode::Enter);
        assert!(
            matches!(app.requests.as_slice(), [(_, Query::Operation { args, .. })] if args["cursor"] == "old")
        );
    }
}

#[test]
fn timeline_filter_failure_leaves_with_its_form() {
    for retry in [true, false] {
        let mut app = batch_list(View::Timeline);
        press(&mut app, KeyCode::Char('f'));
        control(&mut app, 's');
        fail_read(&mut app);
        assert!(render(&mut app, 120, 24).0.contains("read failed"));
        if retry {
            control(&mut app, 's');
            respond(&mut app, json!({"items":[]}));
        } else {
            press(&mut app, KeyCode::Esc);
        }
        assert_eq!(app.top_layer(), Layer::Browse);
        assert_eq!(app.view_error(), None);
    }
}

#[test]
fn timeline_log_toggle_recovers_its_list_failure() {
    let mut app = batch_list(View::Timeline);
    press(&mut app, KeyCode::Char('L'));
    fail_read(&mut app);
    assert_eq!(app.view_error().as_deref(), Some("read failed"));
    press(&mut app, KeyCode::Char('L'));
    respond(&mut app, json!({"items":[]}));
    assert_eq!(app.view_error(), None);
}

#[test]
fn decision_context_retry_removes_its_failure() {
    let mut app = written_card(Some("Blue"));
    app.toggle_decision_context();
    assert!(matches!(
        app.requests.last(),
        Some((_, Query::DecisionContext { .. }))
    ));
    fail_read(&mut app);
    assert_eq!(app.view_error().as_deref(), Some("read failed"));
    app.toggle_decision_context();
    app.toggle_decision_context();
    respond(&mut app, json!("Full description"));
    assert_eq!(app.view_error(), None);
}

fn file_versions() -> (Value, Value) {
    (
        json!({"name":"report.txt","task_id":"T1","source":"stored","revision":5}),
        json!({"versions":[{"revision":5}],"next_cursor":"next"}),
    )
}

fn inspector_with_versions() -> App {
    let mut app = ready();
    let (file, versions) = file_versions();
    let task = app.selected();
    files_tab(&mut app, json!({"record":task,"page":{"items":[]}}));
    respond(&mut app, json!({"record":task,"page":{"items":[file]}}));
    press(&mut app, KeyCode::Enter);
    respond(&mut app, versions);
    press(&mut app, KeyCode::Char('i'));
    app
}

#[test]
fn revision_retry_removes_its_failure() {
    for layered in [true, false] {
        let mut app = if layered {
            inspector_with_versions()
        } else {
            let mut app = ready();
            let (file, versions) = file_versions();
            app.set_view(View::File);
            app.loc.owner = file;
            fill(&mut app.loc.owner, versions);
            app.loc.owner["show_details"] = true.into();
            app
        };
        press(&mut app, KeyCode::Char(']'));
        fail_read(&mut app);
        assert!(render(&mut app, 120, 24).0.contains("read failed"));
        press(&mut app, KeyCode::Char(']'));
        respond(&mut app, json!({"versions":[{"revision":4}]}));
        assert_eq!(app.view_error(), None);
        assert_eq!(app.revisions().unwrap()["versions"][1]["revision"], 4);
    }
}

#[test]
fn open_form_alone_owns_refusal() {
    let mut app = refused_register_form();
    let Mode::Form(form) = &mut app.mode else {
        panic!("registration form")
    };
    assert!(form.error.contains("Directory could not be read"));
    form.error.clear();
    assert_eq!(app.view_error(), None);
}

#[test]
fn cancelling_forms_preserves_previous_action_error() {
    for key in ['e', 'f'] {
        let mut app = ready();
        app.error("action failed");
        press(&mut app, KeyCode::Char(key));
        if key == 'e' {
            let record = app.selected();
            respond_to_edit(&mut app, record);
        }
        assert_eq!(app.top_layer(), Layer::Form);
        press(&mut app, KeyCode::Esc);
        assert_eq!(app.view_error().as_deref(), Some("action failed"), "{key}");
    }
}

#[test]
fn unreachable_section_drops_waiting_request() {
    for dispatch_offline in [true, false] {
        let mut app = queue_both_sections();
        overview_reply(&mut app, both_section_cursors(), vec![]);
        let (id, Query::Needs { cursor, .. }) = app.requests.pop().unwrap() else {
            panic!("Blocked request")
        };
        assert_eq!(cursor, "fresh");
        app.accept(id, Err(service::Unreachable.into()));
        if dispatch_offline {
            app.refresh_if_changed();
            assert!(app.requests.is_empty() && !app.loading_section(2));
        }
        reconnect(&mut app);
        overview_reply(&mut app, both_section_cursors(), vec![]);
        assert!(
            app.requests.is_empty() && !app.loading_section(2),
            "Waiting resumed without a key"
        );
        press(&mut app, KeyCode::Enter);
        assert!(
            matches!(app.requests.as_slice(), [(_, Query::Needs { cursor, .. })] if cursor == "waiting")
        );
    }
}

#[test]
fn direct_tree_page_survives_edit() {
    for filtered in [false, true] {
        let mut app = paged_tree(filtered);
        let task = app.selected();
        press(&mut app, KeyCode::Char(']'));
        let (old, args) = take_tool(&mut app, "task_list");
        assert_eq!(args["cursor"], "old");
        press(&mut app, KeyCode::Char('e'));
        respond_to_edit(&mut app, task);
        press(&mut app, KeyCode::Esc);
        app.accept(old, Ok(tasks_reply(refresh_roots(&["obsolete"], None))));
        app.refresh_if_changed();
        respond(&mut app, refresh_roots(&["A"], Some("fresh")));
        assert!(
            matches!(app.requests.as_slice(), [(_, Query::Operation { args, .. })] if args["cursor"] == "fresh"),
            "direct extension lost"
        );
        respond(&mut app, refresh_roots(&["B"], Some("next")));
        assert_eq!(app.selected()["id"], "A");
        assert!(app.requests.is_empty());
    }
}

#[test]
fn background_tree_build_keeps_interrupted_extension() {
    for filtered in [false, true] {
        let mut app = paged_tree(filtered);
        let task = app.selected();
        press(&mut app, KeyCode::Char(']'));
        stale_page(&mut app);
        let (old, _) = take_tool(&mut app, "task_list");
        press(&mut app, KeyCode::Char('e'));
        respond_to_edit(&mut app, task);
        assert_eq!(app.top_layer(), Layer::Form);
        page_change(&mut app, 1);
        burst_overview(&mut app, 1);
        let (background, _) = take_tool(&mut app, "task_list");
        app.accept(old, Ok(tasks_reply(refresh_roots(&["obsolete"], None))));
        press(&mut app, KeyCode::Esc);
        app.error("action failed");
        check_read_retry(&mut app);
        app.accept(
            background,
            Ok(tasks_reply(refresh_roots(&["obsolete"], None))),
        );
        burst_overview(&mut app, 2);
        respond(&mut app, refresh_roots(&["A"], Some("fresh")));
        assert!(
            matches!(app.requests.as_slice(), [(_, Query::Operation { args, .. })] if args["cursor"] == "fresh"),
            "background build lost the request"
        );
        respond(&mut app, refresh_roots(&["B"], Some("next")));
        assert!(app.requests.is_empty());
    }
}

#[test]
fn foreground_replacement_hides_list_error_until_reply() {
    for mut app in [
        batch_list(View::Timeline),
        paged_tree(false),
        paged_tree(true),
    ] {
        if matches!(app.loc.view, View::Tree(_)) {
            app.refresh_tree();
        } else {
            app.load(false);
        }
        fail_read(&mut app);
        assert_eq!(app.view_error().as_deref(), Some("read failed"));
        check_read_retry(&mut app);
        burst_overview(&mut app, 1);
        assert_eq!(app.view_error(), None);
        fail_read(&mut app);
        assert_eq!(app.view_error().as_deref(), Some("read failed"));
    }
}

#[path = "read_tables_tests.rs"]
mod read_tables;

#[test]
fn unrelated_overview_error_preserves_direct_tree_request() {
    let mut app = paged_tree(false);
    app.changed(changes::Update::Changed {
        project: "/work/Beta".into(),
        generation: Some(1),
    });
    app.refresh_if_changed();
    let (overview, Query::Overview { .. }) = app.requests.pop().unwrap() else {
        panic!("expected overview")
    };
    press(&mut app, KeyCode::Char(']'));
    let (page, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], "old");
    app.accept(overview, Err(anyhow::anyhow!("overview failed")));
    app.refresh_if_changed();
    app.accept(page, Err(anyhow::anyhow!("tree page failed")));
    assert!(app.browse_error().unwrap().contains("tree page failed"));
}

#[test]
fn removed_project_refreshes_order_before_stale_replay() {
    let mut app = ready();
    app.loc.project = None;
    let beta = "/work/Beta";
    let last = "/work/Last";
    app.projects.push(last.into());
    app.overview.as_mut().unwrap().status["projects"] =
        json!([{"project":PROJECT},{"project":beta},{"project":last}]);
    let row = |project, id| json!({"project":project,"id":id,"type":"decision","title":"Example"});
    press(&mut app, KeyCode::Char('2'));
    respond(
        &mut app,
        json!({"items":[row(PROJECT,"A")],"next_cursor":"old","next_project":beta}),
    );
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Enter);
    let (id, args) = take_tool(&mut app, "task_decisions");
    assert_eq!(args["project_order"], json!([PROJECT, beta, last]));
    app.changed(changes::Update::Changed {
        project: beta.into(),
        generation: Some(2),
    });
    app.refresh_if_changed();
    app.accept(
        id,
        Err(service_failure("cursor_stale", "Workspace changed")),
    );
    app.refresh_if_changed();
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::Overview { .. })]
    ));
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT},{"project":last}],"counts":{"attention":0,"open_decisions":2,"blocked":0}}),
        vec![],
    );
    app.refresh_if_changed();
    assert!(
        matches!(app.requests.last(), Some((_, Query::Operation { args, .. }))
            if args["project_order"] == json!([PROJECT, last]) && !args.contains_key("cursor"))
    );
    respond(
        &mut app,
        json!({"items":[row(PROJECT,"A")],"next_cursor":"fresh","next_project":last}),
    );
    app.refresh_if_changed();
    respond(&mut app, json!({"items":[row(last,"C")]}));
    app.refresh_if_changed();
    assert_eq!(app.selected()["id"], "C");
}
