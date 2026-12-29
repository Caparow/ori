use super::*;

fn queued_search_file_activation() -> (App, u64) {
    let mut app = ready();
    find(&mut app, "lantern");
    respond(
        &mut app,
        json!({"items":[
            {"project":PROJECT,"task_id":"Q1","task_title":"Which lantern?","task_type":"decision","field":"question"},
            {"project":PROJECT,"artifact":"plan.md","snippet":"The lantern goes on berth 1."}
        ]}),
    );
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"id":"Q1","type":"decision","title":"Which lantern?","status":"planned"}),
    );
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Search);
    assert!(app.busy());
    let (refresh, _) = take_tool(&mut app, "task_list");

    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    (app, refresh)
}

fn assert_search_file_activation_cancelled(mut app: App, refresh: u64) {
    app.accept(
        refresh,
        Ok(Reply::Data(json!({"unavailable":[],"items":[]}))),
    );
    assert!(
        app.requests
            .iter()
            .all(|(_, query)| !matches!(query, Query::FileDetails(_))),
        "invalidated search requested file details"
    );
    assert_eq!(app.top_layer(), Layer::Search);
    assert!(app.loc.view != View::File);
}

#[test]
fn search_refusal_preserves_fix_lines() {
    let mut app = ready();
    find(&mut app, "lamp");
    let (id, _) = take_tool(&mut app, "search_query");
    app.accept(
        id,
        Err(service::ServiceError {
            code: Some(crate::error::ErrorCode::Conflict),
            message: "Unavailable".into(),
            fix: "Check settings.\nTry again.".into(),
            detail: Value::Null,
        }
        .into()),
    );
    let screen = render(&mut app, 120, 40).0;
    assert!(
        panel_text(&screen, "Search")
            .lines()
            .any(|line| line.trim() == "Try again."),
        "{screen}"
    );
}

#[test]
fn all_project_search_results_label_the_project_not_its_key() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"key":"ALP","attention":0}],
          "counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
    find(&mut app, "opal");
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"task_id":"ALP-T-1","task_title":"Beacon","field":"title","snippet":"Beacon opal"}]}),
    );
    let screen = render(&mut app, 140, 36).0;
    let row = screen
        .lines()
        .find(|line| line.contains("ALP-T-1"))
        .unwrap_or_else(|| panic!("{screen}"));
    assert!(row.contains("Alpha"), "{screen}");
    assert!(!row.contains(" ALP "), "{screen}");
}

#[test]
fn search_stops_after_fifteen_empty_pages() {
    let mut app = ready();
    find(&mut app, "opal");
    for n in 1..=15 {
        respond(&mut app, json!({"items":[],"next_cursor":n.to_string()}));
        app.request_search();
    }
    assert!(app.requests.is_empty());
    assert!(app.list_page().unwrap().more());
}

#[test]
fn search_moves_to_more_without_reading_and_replays_stale_pages() {
    let mut app = ready();
    find(&mut app, "opal");
    let first = json!({"items":[{"project":PROJECT,"task_id":"A","task_title":"Opal","field":"title","snippet":"opal"}],"next_cursor":"next"});
    respond(&mut app, first.clone());
    press(&mut app, KeyCode::Down);
    app.request_search();
    assert!(app.requests.is_empty());
    assert_eq!(app.search.as_ref().unwrap().selected, 1);
    let screen = render(&mut app, 100, 24).0;
    assert!(
        screen.contains("Load more") && !footer_row(&screen).contains("] load more"),
        "{screen}"
    );
    press(&mut app, KeyCode::Enter);
    app.request_search();
    let (id, args) = take_tool(&mut app, "search_query");
    assert_eq!(args["limit"], 25);
    app.accept(id, Err(service_failure("cursor_stale", "stale")));
    app.request_search();
    respond(&mut app, first);
    app.request_search();
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"task_id":"B","task_title":"Opal","field":"title","snippet":"opal"}]}),
    );
    let search = app.search.as_ref().unwrap();
    assert_eq!(search.results.len(), 2);
    assert_eq!(search.selected, 1);
    assert!(!render(&mut app, 100, 24).0.contains("Load more"));
}

#[test]
fn search_log_hit_opens_the_log_tab() {
    let mut app = ready();
    find(&mut app, "opal");
    respond(
        &mut app,
        json!({"items":[
            {"project":PROJECT,"task_id":"T1","task_title":"Beacon","field":"log","artifact":"measurements","source":null,"snippet":"opal"},
            {"project":PROJECT,"task_id":"T1","task_title":"Beacon","field":"title","snippet":"Beacon opal"}
        ]}),
    );
    press(&mut app, KeyCode::Enter);
    assert!(
        matches!(app.requests.last(), Some((_, Query::Task { id, tab: app::TaskTab::Log, .. })) if id == "T1")
    );
}

#[test]
fn search_file_group_keeps_owner_when_another_page_adds_a_task() {
    let mut app = ready();
    find(&mut app, "opal");
    let file = |owner: Value, field: &str| json!({"project":PROJECT,"task_id":owner,"source_kind":"file","artifact":"opal.txt","field":field,"snippet":"Sparklingopal"});
    respond(
        &mut app,
        json!({"items":[file(Value::Null,"file"),file(json!("T1"),"name"),file(json!("T1"),"file"),file(json!("T2"),"file")],"next_cursor":"c"}),
    );
    assert_eq!(app.search.as_ref().unwrap().results.files.len(), 3);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Tab);
    assert!(footer_row(&render(&mut app, 120, 40).0).contains("] load more"));
    press(&mut app, KeyCode::Char(']'));
    app.request_search();
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"task_id":"T1","task_title":"Beacon","field":"title","snippet":"opal"}]}),
    );
    let screen = render(&mut app, 80, 24).0;
    assert!(
        screen
            .lines()
            .any(|l| l.contains("▌") && l.contains("opal.txt") && l.contains("T1")),
        "{screen}"
    );
    press(&mut app, KeyCode::Enter);
    assert!(
        matches!(app.requests.last(),Some((_,Query::FileDetails(args))) if args["name"]=="opal.txt" && args["task"]=="T1" && args["project"]==PROJECT)
    );
    respond(
        &mut app,
        json!({"name":"opal.txt","task":"T1","source":"stored"}),
    );
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.search.as_ref().unwrap().selected, 2);
}

#[test]
fn search_ranked_markdown_preserves_unicode_highlights_and_literal_modes() {
    use ratatui::style::Modifier;
    let mut app = ready();
    find(&mut app, "Lighthouseaudit");
    let raw = "## **Résumé** and `Lighthouseaudit`";
    let hits = json!({"items":[{"project":PROJECT,"task_id":"T2","task_title":"Other","field":"title","snippet":"Lighthouseaudit"},
        {"project":PROJECT,"task_id":"T1","task_title":"Beacon","field":"note","snippet":raw,
        "highlights":[{"start_byte":5,"end_byte":13},{"start_byte":21,"end_byte":36}]}]});
    respond(&mut app, hits.clone());
    let (buffer, _) = render_buffer(&mut app, 80, 24, jiff::Timestamp::UNIX_EPOCH);
    let (y, line) = buffer
        .content()
        .chunks(80)
        .enumerate()
        .find_map(|(y, row)| {
            let line = row
                .iter()
                .map(ratatui::buffer::Cell::symbol)
                .collect::<String>();
            line.contains("Résumé").then_some((y, line))
        })
        .unwrap();
    assert!(line.contains("Résumé and Lighthouseaudit"), "{line}");
    for word in ["Résumé", "Lighthouseaudit"] {
        let x = line[..line.find(word).unwrap()].chars().count();
        for col in x..x + word.chars().count() {
            assert_eq!(
                buffer[(col as u16, y as u16)].fg,
                theme::Theme::Terminal
                    .palette()
                    .style(theme::Role::Attention)
                    .fg
                    .unwrap()
            );
            assert!(
                buffer[(col as u16, y as u16)]
                    .modifier
                    .contains(Modifier::BOLD)
            );
        }
        assert!(
            !buffer[((x - 1) as u16, y as u16)]
                .modifier
                .contains(Modifier::BOLD)
        );
    }
    for key in [KeyCode::Tab, KeyCode::Tab] {
        press(&mut app, key);
    }
    let mut hits = hits;
    let start = raw.find("Lighthouseaudit").unwrap();
    hits["items"][1]["highlights"] =
        json!([{"start_byte":start,"end_byte":start+"Lighthouseaudit".len()}]);
    for mode in ["exact", "regex"] {
        press(&mut app, KeyCode::Right);
        app.request_search();
        assert_eq!(pending_operation(&app, "search_query")["mode"], mode);
        respond(&mut app, hits.clone());
        for width in [80, 120, 160] {
            let screen = render(&mut app, width, 24).0;
            assert!(screen.contains(raw), "{screen}");
        }
    }
}

#[test]
fn search_closed_visibility_and_status_never_contradict_each_other() {
    let mut app = ready();
    find(&mut app, "opal");
    respond(&mut app, json!({"items":[]}));
    for _ in 0..5 {
        press(&mut app, KeyCode::Tab);
    }
    press(&mut app, KeyCode::Left);
    press(&mut app, KeyCode::Char(' '));
    press(&mut app, KeyCode::Char(' '));
    app.request_search();
    let (id, args) = take_tool(&mut app, "search_query");
    assert_eq!(args["active_only"], false);
    assert_eq!(args["archived"], false);
    assert_eq!(args["status"], json!(["closed"]));
    app.accept(id, Ok(Reply::Data(search_page(json!({"items":[]})))));
    for _ in 0..2 {
        press(&mut app, KeyCode::BackTab);
    }
    press(&mut app, KeyCode::Left);
    app.request_search();
    let (_, args) = take_tool(&mut app, "search_query");
    assert_eq!(args["active_only"], true);
    assert!(args.get("archived").is_none(), "{args}");
    assert!(args.get("status").is_none(), "{args}");
    let screen = render(&mut app, 120, 36).0;
    assert!(
        screen.contains("closed hidden") && screen.contains("Status: Any"),
        "{screen}"
    );
}

fn closed_search_filter() -> App {
    let mut app = ready();
    find(&mut app, "opal");
    respond(&mut app, json!({"items":[]}));
    for _ in 0..3 {
        press(&mut app, KeyCode::Tab);
    }
    assert!(app.search.as_ref().unwrap().focus == app::search::Focus::Closed);
    app
}

#[test]
fn search_visibility_order_is_hidden_shown_archived_without_wrapping() {
    let mut app = closed_search_filter();
    let query = |app: &mut App, key: KeyCode| {
        press(app, key);
        app.request_search();
        let args = app
            .requests
            .iter()
            .any(|(_, query)| matches!(query, Query::Operation { .. }));
        let sent = args.then(|| {
            let (id, args) = take_tool(app, "search_query");
            app.accept(id, Ok(Reply::Data(search_page(json!({"items":[]})))));
            args
        });
        (sent, render(app, 120, 36).0)
    };
    let (args, screen) = query(&mut app, KeyCode::Left);
    let args = args.expect("query after Left");
    assert_eq!(args["active_only"], true);
    assert!(args.get("archived").is_none(), "{args}");
    assert!(screen.contains("closed hidden"), "{screen}");
    let (args, screen) = query(&mut app, KeyCode::Left);
    assert!(
        args.is_none() && screen.contains("closed hidden"),
        "{screen}"
    );
    let (args, screen) = query(&mut app, KeyCode::Right);
    let args = args.expect("query after Right");
    assert_eq!(
        (&args["active_only"], &args["archived"]),
        (&json!(false), &json!(false))
    );
    assert!(screen.contains("closed shown"), "{screen}");
    let (args, screen) = query(&mut app, KeyCode::Right);
    let args = args.expect("query after second Right");
    assert!(
        args.get("archived").is_none() && args["active_only"] == false,
        "{args}"
    );
    assert!(screen.contains("archived shown"), "{screen}");
    let (args, screen) = query(&mut app, KeyCode::Right);
    assert!(
        args.is_none() && screen.contains("archived shown"),
        "{screen}"
    );
}

#[test]
fn search_status_closed_returns_closed_hidden_to_closed_shown_and_archived_keeps_status() {
    let mut app = closed_search_filter();
    press(&mut app, KeyCode::Left);
    assert!(render(&mut app, 120, 36).0.contains("closed hidden"));
    for _ in 0..2 {
        press(&mut app, KeyCode::Tab);
    }
    press(&mut app, KeyCode::Left);
    press(&mut app, KeyCode::Char(' '));
    press(&mut app, KeyCode::Char(' '));
    let screen = render(&mut app, 120, 36).0;
    assert!(
        screen.contains("closed shown") && screen.contains("Status: Closed"),
        "{screen}"
    );
    for _ in 0..2 {
        press(&mut app, KeyCode::BackTab);
    }
    press(&mut app, KeyCode::Right);
    let screen = render(&mut app, 120, 36).0;
    assert!(
        screen.contains("archived shown") && screen.contains("Status: Closed"),
        "{screen}"
    );
}

#[test]
fn no_match_hint_depends_on_the_visibility_state() {
    let mut app = ready();
    find(&mut app, "zzz");
    let (id, _) = app.requests.pop().expect("search request");
    app.accept(id, Ok(Reply::Data(search_page(json!({"items":[]})))));
    let hint = |app: &App| {
        app.search
            .as_ref()
            .unwrap()
            .message()
            .expect("no-match message")
            .0
            .into_owned()
    };
    assert_eq!(
        hint(&app),
        "No matches for “zzz”. Tab to the filters and choose archived shown, or clear the type, status, field and tag filters; Ctrl+R resets them."
    );
    for _ in 0..3 {
        press(&mut app, KeyCode::Tab);
    }
    let settle = |app: &mut App, key| {
        press(app, key);
        app.request_search();
        let (id, _) = take_tool(app, "search_query");
        app.accept(id, Ok(Reply::Data(search_page(json!({"items":[]})))));
    };
    settle(&mut app, KeyCode::Left);
    assert_eq!(
        hint(&app),
        "No matches for “zzz”. Tab to the filters and choose closed shown or archived shown, or clear the type, status, field and tag filters; Ctrl+R resets them."
    );
    settle(&mut app, KeyCode::Right);
    settle(&mut app, KeyCode::Right);
    assert_eq!(
        hint(&app),
        "No matches for “zzz”. Clear the type, status, field and tag filters; Ctrl+R resets them."
    );
    let screen = render(&mut app, 160, 36).0;
    assert!(
        screen.contains("Clear the type, status, field and tag filters"),
        "{screen}"
    );
}

#[test]
fn ctrl_r_resets_search_visibility_to_closed_shown() {
    let mut app = closed_search_filter();
    press(&mut app, KeyCode::Left);
    control(&mut app, 'r');
    assert!(render(&mut app, 120, 36).0.contains("closed shown"));
    app.request_search();
    let (_, args) = take_tool(&mut app, "search_query");
    assert_eq!(
        (&args["active_only"], &args["archived"]),
        (&json!(false), &json!(false))
    );
}

#[test]
fn search_groups_tasks_and_project_files_and_restores_selection() {
    let mut app = ready();
    find(&mut app, "目標");
    let (id, args) = take_tool(&mut app, "search_query");
    assert_eq!(
        args,
        json!({"project":PROJECT,"text":"目標","mode":"ranked","limit":25,"verbose":true,"active_only":false,"archived":false})
    );
    let hit = |project: &str, task: &str, field: &str| {
        json!({
            "project":project,"task_id":task,"task_title":"Inspect source","task_status":"in-progress","field":field,"snippet":"目標",
        })
    };
    app.accept(
        id,
        Ok(Reply::Data(search_page(json!({"items":[
        hit(PROJECT, "T1", "description"), hit(PROJECT, "T1", "description"),
        hit(PROJECT, "T1", "note"), hit(PROJECT, "T1", "requirements"),
        {"project":PROJECT,"artifact":"plan.md","snippet":"目標"},
        {"project":PROJECT,"artifact":"plan.md","snippet":"目標"}
    ],"next_cursor":"next"})))),
    );
    press(&mut app, KeyCode::Down);
    app.more_search_results();
    app.request_search();
    let (id, args) = take_tool(&mut app, "search_query");
    assert_eq!(args["cursor"], "next");
    app.accept(
        id,
        Ok(Reply::Data(search_page(json!({"items":[
            hit(PROJECT, "T1", "title"), hit("/work/Beta", "T1", "title")
        ]})))),
    );
    for (w, h) in [(80, 24), (120, 40), (160, 40)] {
        let screen = render(&mut app, w, h).0;
        assert!(
            panel_text(&screen, "Search")
                .lines()
                .any(|s| s.contains("Stored & linked files ("))
        );
        assert!(screen.lines().position(|s| s.contains("plan.md")).unwrap() < 20);
    }
    let search = app.search.as_ref().unwrap();
    assert_eq!(search.results.tasks.len(), 2);
    assert_eq!(search.results.tasks[0].fields.len(), 2);
    assert!(search.results.tasks[0].title.is_some());
    assert_eq!(search.results.files.len(), 1);
    assert_eq!(search.selected, 2);
    press(&mut app, KeyCode::Enter);
    let (_, query) = app.requests.last().unwrap();
    assert!(
        matches!(query, Query::FileDetails(args) if args["project"] == PROJECT && args["name"] == "plan.md")
    );
    respond(&mut app, json!({"name":"plan.md","source":"stored"}));
    assert!(app.loc.view == View::File);
    press(&mut app, KeyCode::Esc);
    let search = app.search.as_ref().unwrap();
    assert_eq!(search.editor.value, "目標");
    assert_eq!(search.selected, 2);
    assert!(
        app.requests
            .iter()
            .all(|(_, query)| !matches!(query, Query::Settings))
    );
    app.requests.clear();

    press(&mut app, KeyCode::Up);
    press(&mut app, KeyCode::Enter);
    let (_, query) = app.requests.last().unwrap();
    assert!(
        matches!(query, Query::Task { project, id, .. } if project == "/work/Beta" && id == "T1")
    );
    respond(
        &mut app,
        json!({"record":{"project":"/work/Beta","id":"T1","title":"Inspect source"}}),
    );
    assert_eq!(app.top_layer(), app::Layer::Task);
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), app::Layer::Search);
    assert_eq!(app.search.as_ref().unwrap().selected, 1);
}

#[test]
fn changing_search_after_file_dispatch_cancels_its_reply() {
    for failure in [false, true] {
        let (mut app, refresh) = queued_search_file_activation();
        app.accept(
            refresh,
            Ok(Reply::Data(json!({"unavailable":[],"items":[]}))),
        );
        let (id, Query::FileDetails(_)) = app.requests.pop().unwrap() else {
            panic!("file activation")
        };
        press(&mut app, KeyCode::Char('s'));
        let reply = if failure {
            Err(anyhow::anyhow!("obsolete refusal"))
        } else {
            Ok(Reply::Data(json!({"name":"plan.md","source":"stored"})))
        };
        app.accept(id, reply);
        assert_eq!(app.top_layer(), Layer::Search);
        assert_eq!(app.search.as_ref().unwrap().editor.value, "lanterns");
        assert!(!render(&mut app, 120, 40).0.contains("obsolete refusal"));
    }
}

#[test]
fn opening_a_file_does_not_clear_failed_search_paging() {
    let mut app = ready();
    find(&mut app, "lantern");
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"artifact":"plan.md","snippet":"lantern"}],"next_cursor":"next"}),
    );
    app.more_search_results();
    app.request_search();
    let (id, args) = take_tool(&mut app, "search_query");
    assert_eq!(args["cursor"], "next");
    app.accept(id, Err(anyhow::anyhow!("paging refusal")));
    press(&mut app, KeyCode::Enter);
    respond(&mut app, json!({"name":"plan.md","source":"stored"}));
    assert!(app.loc.view == View::File);
    press(&mut app, KeyCode::Esc);
    assert!(app.search_message().unwrap().0.contains("paging refusal"));
    app.more_search_results();
    app.request_search();
    let (_, retry) = take_tool(&mut app, "search_query");
    assert_eq!(retry, args);
}

#[test]
fn interrupted_first_search_waits_for_a_successful_empty_page() {
    let mut app = ready();
    find(&mut app, "lantern");
    let (id, args) = take_tool(&mut app, "search_query");
    app.accept(id, Err(service::Unreachable.into()));
    app.changed(changes::Update::Online);
    settings(&mut app, true, None);
    assert!(
        !app.search_message()
            .is_some_and(|(s, _)| s.contains("No matches"))
    );
    app.request_search();
    let (id, retry) = take_tool(&mut app, "search_query");
    assert_eq!(retry, args);
    app.accept(id, Ok(Reply::Data(search_page(json!({"items":[]})))));
    assert!(app.search_message().unwrap().0.contains("No matches"));
}

#[test]
fn unentered_facets_show_selected_values() {
    let mut app = ready();
    find(&mut app, "lamp");
    respond(&mut app, json!({"items":[]}));
    for _ in 0..4 {
        press(&mut app, KeyCode::Tab);
    }
    for (i, label) in ["Type: Any", "Status: Any", "Field: Any"]
        .into_iter()
        .enumerate()
    {
        assert_eq!(app.search.as_ref().unwrap().facets()[i].1, label);
        press(&mut app, KeyCode::Tab);
    }
}

#[test]
fn stepping_facets_keeps_the_loaded_selection_and_cursor() {
    let mut app = ready();
    find(&mut app, "lamp");
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"task_id":"T1"}],"next_cursor":"second"}),
    );
    app.more_search_results();
    app.request_search();
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"task_id":"T2"}],"next_cursor":"third"}),
    );
    app.search.as_mut().unwrap().select(1);
    for _ in 0..4 {
        press(&mut app, KeyCode::Tab);
    }
    press(&mut app, KeyCode::Char(' '));
    press(&mut app, KeyCode::Right);
    app.request_search();
    assert!(app.requests.is_empty());
    let search = app.search.as_ref().unwrap();
    assert_eq!(search.selected, 1);
    assert_eq!(search.results.tasks.len(), 2);
    app.more_search_results();
    app.request_search();
    let (_, args) = take_tool(&mut app, "search_query");
    assert_eq!(args["cursor"], "third");
}

#[test]
fn search_file_activation_cancelled_by_query_edit() {
    let (mut app, refresh) = queued_search_file_activation();
    press(&mut app, KeyCode::Char('s'));
    assert_eq!(app.search.as_ref().unwrap().editor.value, "lanterns");
    assert_search_file_activation_cancelled(app, refresh);
}

#[test]
fn search_file_activation_cancelled_by_scope_change() {
    let (mut app, refresh) = queued_search_file_activation();
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Right);
    assert!(app.search.as_ref().unwrap().results.files.is_empty());
    assert_search_file_activation_cancelled(app, refresh);
}

#[test]
fn search_file_activation_waits_for_the_browse_refresh_after_escaping_a_result() {
    let (mut app, refresh) = queued_search_file_activation();
    app.accept(
        refresh,
        Ok(Reply::Data(json!({"unavailable":[],"items":[]}))),
    );
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::FileDetails(args))]
            if args["project"] == PROJECT && args["name"] == "plan.md"),
        "activation should open the file after the refresh"
    );
    respond(&mut app, json!({"name":"plan.md","source":"stored"}));
    assert!(app.loc.view == View::File);
    press(&mut app, KeyCode::Esc);
    let search = app.search.as_ref().unwrap();
    assert_eq!(search.editor.value, "lantern");
    assert_eq!(search.selected, 1);
}

#[test]
fn search_uses_a_decisions_question_as_its_title_match() {
    let mut app = ready();
    find(&mut app, "lantern");
    respond(
        &mut app,
        json!({"items":[
            {"project":PROJECT,"task_id":"Q1","task_title":"Which lantern?","task_type":"decision",
                "field":"question","snippet":"Which lantern?","highlights":[{"start_byte":6,"end_byte":13}]},
            {"project":PROJECT,"task_id":"Q1","field":"description","snippet":"Test the lantern."},
            {"project":PROJECT,"task_id":"Q1","field":"note","snippet":"Inspect the lantern."}
        ]}),
    );
    let result = &app.search.as_ref().unwrap().results.tasks[0];
    assert_eq!(
        result.title.as_ref().map(|hit| &hit["field"]),
        Some(&json!("question"))
    );
    assert_eq!(
        result
            .fields
            .iter()
            .map(|hit| hit["field"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["description", "note"]
    );
    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        screen
            .lines()
            .any(|line| line.contains("Q1") && line.contains("Which lantern?"))
    );
    assert_eq!(screen.matches("Which lantern?").count(), 1);
    for theme in THEMES {
        let (buffer, hits) =
            render_buffer_with_theme(&mut app, 120, 40, jiff::Timestamp::UNIX_EPOCH, theme);
        let rows = hits
            .iter()
            .filter_map(|(r, h)| matches!(h, Hit::SearchResult(0)).then_some(*r))
            .collect::<Vec<_>>();
        assert_eq!(rows.len(), 3);
        assert_record_selection(
            &buffer,
            theme,
            Rect {
                height: 3,
                ..rows[0]
            },
        );
        assert_eq!(rows[2].y, rows[0].y + 2);
    }
    let (_, hits) = render(&mut app, 80, 24);
    let note = hits
        .iter()
        .rev()
        .find(|(_, hit)| matches!(hit, Hit::SearchResult(0)))
        .unwrap()
        .0;
    mouse(
        &mut app,
        &hits,
        note,
        MouseEventKind::Down(MouseButton::Left),
    );
    assert!(
        matches!(app.requests.last(), Some((_, Query::Decision(args))) if args["project"] == PROJECT && args["task"] == "Q1")
    );
}

#[test]
fn search_rereads_settings_on_reconnect_without_refreshing_on_project_changes() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('/'));
    for key in [KeyCode::Tab, KeyCode::Tab, KeyCode::Left] {
        press(&mut app, key);
    }
    settings(&mut app, false, Some("The daemon's specific fix."));
    respond(&mut app, json!({"items":[]}));
    assert!(
        render(&mut app, 80, 24)
            .0
            .contains("The daemon's specific fix.")
    );
    press(&mut app, KeyCode::BackTab);
    press(&mut app, KeyCode::BackTab);
    paste(&mut app, "lantern");
    app.request_search();
    assert!(app.requests.is_empty());
    app.changed(changes::Update::Changed {
        project: PROJECT.into(),
        generation: Some(42),
    });
    assert!(app.requests.is_empty());
    app.changed(changes::Update::Offline("Disconnected".into()));
    app.changed(changes::Update::Online);
    settings(&mut app, true, None);
    app.request_search();
    let (_, args) = take_tool(&mut app, "search_query");
    assert_eq!(args["mode"], "semantic");
    assert_eq!(args["text"], "lantern");
}

#[test]
fn search_keeps_the_browse_view_live_and_renders_at_each_design_size() {
    use ratatui::style::{Color, Modifier};
    use theme::Role;
    let mut app = ready();
    find(&mut app, "lantern");
    respond(
        &mut app,
        json!({"items":[
            {"project":PROJECT,"task_id":"BCN-M-4","task_title":"Commission the lantern","task_status":"in-progress",
                "field":"title","snippet":"Commission the lantern","highlights":[{"start_byte":15,"end_byte":22}]},
            {"project":PROJECT,"task_id":"BCN-M-4","source_label":"Description","field":"description",
                "snippet":"Before the lantern test."},
            {"project":PROJECT,"task_id":"BCN-D-7","task_title":"Lantern rotation drifts","task_status":"blocked",
                "field":"title","snippet":"Lantern rotation drifts","highlights":[{"start_byte":0,"end_byte":7}]},
            {"project":PROJECT,"artifact":"harbour-plan.md","snippet":"The lantern goes on berth 1.","highlights":[{"start_byte":4,"end_byte":11}]}
        ]}),
    );
    app.changed(changes::Update::Changed {
        project: PROJECT.into(),
        generation: Some(42),
    });
    app.refresh_if_changed();
    overview_reply(
        &mut app,
        json!({
            "projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}
        }),
        vec![],
    );
    let (id, _) = take_tool(&mut app, "task_list");
    app.accept(
        id,
        Ok(tasks_reply(
            json!({"unavailable":[],"items":[{"project":PROJECT,"id":"T1","title":"Updated below search"}]}),
        )),
    );
    assert_eq!(app.rows[0]["title"], "Updated below search");

    for theme in THEMES {
        let palette = theme.palette();
        for (width, height) in [(80, 24), (120, 40), (160, 40)] {
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            terminal
                .draw(|frame| {
                    let (_, outcome) = screen::draw(
                        frame,
                        &app,
                        &palette,
                        jiff::Timestamp::UNIX_EPOCH,
                        std::time::Instant::now(),
                    );
                    app.apply_frame(outcome);
                })
                .unwrap();
            let buffer = terminal.backend().buffer();
            let lines = buffer
                .content()
                .chunks(usize::from(width))
                .map(|line| {
                    line.iter()
                        .map(ratatui::buffer::Cell::symbol)
                        .collect::<String>()
                })
                .collect::<Vec<_>>();
            assert!(
                lines.iter().any(|line| line.contains("/ lantern▏")),
                "{theme:?} {width}"
            );
            assert!(
                lines
                    .iter()
                    .any(|line| line.contains("In Alpha · Best match · closed shown")),
                "{theme:?} {width}"
            );
            assert!(
                lines
                    .iter()
                    .any(|line| line.contains("▌BCN-M-4") && line.contains("In progress")),
                "{lines:?}"
            );
            let y = lines
                .iter()
                .position(|line| line.contains("Lantern rotation drifts"))
                .unwrap();
            let x = lines[y].find("Lantern rotation drifts").unwrap();
            let x = unicode_width::UnicodeWidthStr::width(&lines[y][..x]);
            let match_cell = &buffer[(x as u16, y as u16)];
            assert!(match_cell.modifier.contains(Modifier::BOLD));
            assert_eq!(
                match_cell.fg,
                palette.style(Role::Attention).fg.unwrap_or(Color::Reset)
            );
            let heading = lines
                .iter()
                .position(|s| s.contains("Stored & linked files ("))
                .unwrap();
            assert!(lines[heading + 1].contains("harbour-plan.md") && heading < 18);
            let file = &lines[heading + 1];
            let x = file[..file.find("lantern").unwrap()].chars().count();
            let matched = &buffer[(x as u16, heading as u16 + 1)];
            assert!(matched.modifier.contains(Modifier::BOLD));
            assert_eq!(
                matched.fg,
                palette.style(Role::Attention).fg.unwrap_or(Color::Reset)
            );
            let setting = lines.iter().position(|s| s.contains("Best match")).unwrap();
            let x = lines[setting][..lines[setting].find("Best match").unwrap()]
                .chars()
                .count();
            assert_eq!(
                buffer[(x as u16, setting as u16)].fg,
                palette.style(Role::Muted).fg.unwrap_or(Color::Reset)
            );
            let footer = lines.last().unwrap();
            assert!(
                footer.contains("3 matches") && !footer.contains("? keys"),
                "{footer}"
            );
        }
    }
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.rows[0]["title"], "Updated below search");
}

#[test]
fn compact_passages_show_the_match_and_word_boundaries_with_display_labels() {
    let mut app = ready();
    find(&mut app, "merge");
    let text = "head of the document. Context before the target merge between stores with Japanese 日本語, more context after the result and a long closing phrase.";
    let start = text.find("merge").unwrap();
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"task_id":"S1","task_title":"Keep writes","field":"description","source_label":"Description","source_kind":"entry","snippet":text,"snippet_truncated_start":true,"snippet_truncated_end":true,"highlights":[{"start_byte":start,"end_byte":start+5}]}]}),
    );
    let (screen, _) = render(&mut app, 80, 24);
    let line = screen.lines().find(|l| l.contains("description")).unwrap();
    assert!(line.contains("merge") && line.contains('…'), "{line}");
    let shown = line.split('…').nth(1).unwrap();
    let begin = text.find(shown).unwrap();
    assert!(begin == 0 || text[..begin].ends_with(char::is_whitespace));
    let finish = begin + shown.len();
    assert!(finish == text.len() || text[finish..].starts_with(char::is_whitespace));
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|frame| {
            let (_, outcome) = screen::draw(
                frame,
                &app,
                &theme::Theme::Terminal.palette(),
                jiff::Timestamp::UNIX_EPOCH,
                std::time::Instant::now(),
            );
            app.apply_frame(outcome);
        })
        .unwrap();
    let buf = terminal.backend().buffer();
    let y = screen.lines().position(|l| l == line).unwrap() as u16;
    let x = line[..line.find("merge").unwrap()].chars().count() as u16;
    assert!(
        buf[(x, y)]
            .modifier
            .contains(ratatui::style::Modifier::BOLD)
    );
}

#[test]
fn question_mark_is_text_in_search_and_title_but_opens_keys_from_a_choice() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('/'));
    press(&mut app, KeyCode::Char('?'));
    assert_eq!(app.search.as_ref().unwrap().editor.value, "?");
    assert!(
        !render(&mut app, 120, 24)
            .0
            .lines()
            .last()
            .unwrap()
            .contains("? keys")
    );
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Char('?'));
    assert!(app.has_layer(app::Layer::Keys));
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Esc);
    app.project(PROJECT.into());
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('N'));
    press(&mut app, KeyCode::Char('?'));
    assert!(app.has_layer(Layer::Keys));
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Char('?'));
    assert!(matches!(&app.mode, Mode::Form(form) if form.fields[1].input.value == "?"));
    assert!(
        !render(&mut app, 120, 24)
            .0
            .lines()
            .last()
            .unwrap()
            .contains("? keys")
    );
}

#[test]
fn slash_opens_search_from_a_choice_and_types_in_a_text_field() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('N'));
    press(&mut app, KeyCode::Right);
    press(&mut app, KeyCode::Char('/'));
    assert_eq!(app.top_layer(), app::Layer::Search);
    press(&mut app, KeyCode::Esc);
    assert!(matches!(&app.mode, Mode::Form(form) if form.choice_focus() && form.dirty()));
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Char('/'));
    assert!(matches!(&app.mode, Mode::Form(form) if form.fields[1].input.value == "/"));
}

#[test]
fn search_scope_mode_and_closed_controls_refresh_the_query_and_discard_stale_replies() {
    let mut app = ready();
    find(&mut app, "lamp");
    let (old, args) = take_tool(&mut app, "search_query");
    assert_eq!(args["project"], PROJECT);
    for key in [
        KeyCode::Tab,
        KeyCode::Right,
        KeyCode::Tab,
        KeyCode::Right,
        KeyCode::Tab,
        KeyCode::Right,
    ] {
        press(&mut app, key);
    }
    app.accept(
        old,
        Ok(Reply::Data(search_page(
            json!({"items":[{"project":PROJECT,"task_id":"old"}]}),
        ))),
    );
    assert_eq!(app.search.as_ref().unwrap().results.len(), 0);
    app.request_search();
    let (read, args) = take_tool(&mut app, "search_query");
    assert_eq!(
        args,
        json!({"text":"lamp","all":true,"mode":"exact","active_only":false,"limit":25,"verbose":true})
    );
    app.accept(read, Ok(Reply::Data(search_page(json!({"items":[]})))));
    press(&mut app, KeyCode::Esc);
    assert!(app.loc.view == View::Tree(crate::tui::app::TaskFilter::Current));
}

#[test]
fn empty_workspace_search_omits_result_actions() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('1'));
    press(&mut app, KeyCode::Char('/'));
    settings(&mut app, true, None);
    let screen = render(&mut app, 120, 40).0;
    let footer = footer_row(&screen);
    assert!(
        !footer.contains("Enter open") && !footer.contains("↑↓ results"),
        "{footer}"
    );
    press(&mut app, KeyCode::Tab);
    let buffer = render_buffer(&mut app, 120, 40, jiff::Timestamp::UNIX_EPOCH).0;
    let screen = render(&mut app, 120, 40).0;
    let (y, line) = screen
        .lines()
        .enumerate()
        .find(|(_, line)| line.contains("All projects") && line.contains("closed shown"))
        .unwrap();
    let x = line.find("All projects").unwrap();
    let x = unicode_width::UnicodeWidthStr::width(&line[..x]);
    assert!(
        !buffer[(x as u16, y as u16)]
            .modifier
            .intersects(ratatui::style::Modifier::UNDERLINED | ratatui::style::Modifier::BOLD)
    );
}

#[test]
fn live_minimum_search() {
    let mut app = ready();
    app.open_search();
    let s = render(&mut app, 28, 9).0;
    assert!(s.contains("Alpha") || s.contains("All projects"), "{s}");
    assert_eq!(s.lines().nth(3).unwrap().trim(), "In Alpha");
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('1'));
    app.open_search();
    let s = render(&mut app, 28, 9).0;
    assert_eq!(s.lines().nth(3).unwrap().trim(), "All projects", "{s}");
}

#[test]
fn search_facets_restart_after_a_pending_page_and_preserve_focus() {
    use app::search::Focus;
    let mut app = ready();
    press(&mut app, KeyCode::Char('/'));
    settings(&mut app, true, None);
    paste(&mut app, "Lamp");
    press(&mut app, KeyCode::Tab);
    for _ in 0..5 {
        press(&mut app, KeyCode::Tab);
        if matches!(
            app.search.as_ref().unwrap().focus,
            Focus::Type | Focus::Status
        ) {
            press(&mut app, KeyCode::Char(' '));
            press(&mut app, KeyCode::Char(' '));
        }
        press(&mut app, KeyCode::Right);
    }
    press(&mut app, KeyCode::Char(' '));
    for _ in 1..6 {
        press(&mut app, KeyCode::Right);
    }
    press(&mut app, KeyCode::Char(' '));
    app.request_search();
    let (id, args) = take_tool(&mut app, "search_query");
    assert_eq!(
        args,
        json!({"text":"Lamp","project":PROJECT,"mode":"exact","active_only":false,"limit":25,"verbose":true,"type":[crate::vocabulary::KINDS[0]],"status":[form::statuses()[0]],"field":["question","option","answer","reason"]})
    );
    app.accept(
        id,
        Ok(Reply::Data(search_page(
            json!({"items":[{"project":PROJECT,"task_id":"T1"}],"next_cursor":"older"}),
        ))),
    );
    app.more_search_results();
    app.request_search();
    let (old, args) = take_tool(&mut app, "search_query");
    assert_eq!(args["cursor"], "older");
    press(&mut app, KeyCode::Char('x'));
    app.accept(
        old,
        Ok(Reply::Data(search_page(
            json!({"items":[{"project":PROJECT,"task_id":"old"}]}),
        ))),
    );
    app.request_search();
    let (id, args) = take_tool(&mut app, "search_query");
    assert!(args.get("field").is_none() && args.get("cursor").is_none());
    assert_eq!(args["type"], json!([crate::vocabulary::KINDS[0]]));
    app.accept(
        id,
        Ok(Reply::Data(search_page(
            json!({"items":[{"project":PROJECT,"task_id":"new"}]}),
        ))),
    );
    let search = app.search.as_ref().unwrap();
    assert!(search.focus == Focus::Field && search.results.len() == 1);
    assert_eq!(search.results.tasks[0].record["task_id"], "new");
    press(&mut app, KeyCode::BackTab);
    assert!(app.search.as_ref().unwrap().focus == Focus::Status);
    control(&mut app, 'r');
    assert!(app.search.as_ref().unwrap().focus == Focus::Query);
    app.request_search();
    let (_, args) = take_tool(&mut app, "search_query");
    assert_eq!(
        args,
        json!({"text":"Lamp","project":PROJECT,"mode":"exact","active_only":false,"archived":false,"limit":25,"verbose":true})
    );
}

#[test]
fn search_reset_keeps_the_mode_and_the_scope() {
    use app::search::Focus;
    let mut app = ready();
    find(&mut app, "Lamp");
    respond(&mut app, json!({"items":[]}));
    {
        let search = app.search.as_mut().unwrap();
        search.set_focus(Focus::Mode);
        search.change(1);
        search.set_focus(Focus::Scope);
        search.change(1);
    }
    control(&mut app, 'r');
    app.request_search();
    let (_, args) = take_tool(&mut app, "search_query");
    assert_eq!(args["all"], true);
    assert_eq!(args["mode"], "exact");
    assert!(args.get("project").is_none(), "{args}");
}

#[test]
fn search_facets_hold_several_values() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('/'));
    settings(&mut app, true, None);
    paste(&mut app, "Lamp");
    for _ in 0..4 {
        press(&mut app, KeyCode::Tab);
    }
    let label = crate::presentation::kind_label;
    let (first, second) = (crate::vocabulary::KINDS[0], crate::vocabulary::KINDS[1]);
    press(&mut app, KeyCode::Char(' '));
    press(&mut app, KeyCode::Char(' '));
    press(&mut app, KeyCode::Right);
    assert_eq!(
        app.search.as_ref().unwrap().facets()[0].1,
        format!("Type: {} (1)", label(second))
    );
    press(&mut app, KeyCode::Char(' '));
    assert_eq!(
        app.search.as_ref().unwrap().facets()[0].1,
        format!("Type: {} ✓ (2)", label(second))
    );
    app.request_search();
    let (_, args) = take_tool(&mut app, "search_query");
    assert_eq!(args["type"], json!([first, second]));
    press(&mut app, KeyCode::Tab);
    assert_eq!(
        app.search.as_ref().unwrap().facets()[0].1,
        format!("Type: {}, {}", label(first), label(second))
    );
    press(&mut app, KeyCode::BackTab);
    press(&mut app, KeyCode::Char('x'));
    press(&mut app, KeyCode::Tab);
    assert_eq!(app.search.as_ref().unwrap().facets()[0].1, "Type: Any");
}

#[test]
fn search_hits_show_flow_marks_only_on_task_rows() {
    let mut app = ready();
    find(&mut app, "lamp");
    respond(
        &mut app,
        json!({"items":[
            {"project":PROJECT,"task_id":"T1","task_title":"Lamp one","field":"note","source_kind":"entry","snippet":"lamp","flow_state":"running"},
            {"project":PROJECT,"task_id":"T2","task_title":"Lamp two","field":"title","snippet":"Lamp two","flow_state":null},
            {"project":PROJECT,"task_id":"T3","task_title":"Lamp three","field":"id","flow_state":"waiting","wait_key":"reply"},
            {"project":PROJECT,"task_id":"T4","artifact":"lamp.txt","field":"file","snippet":"lamp"},
            {"project":PROJECT,"task_id":"T6","task_type":"decision","task_title":"Lamp six","field":"title","source_kind":"decision","flow_state":null},
            {"project":PROJECT,"task_id":"T5","task_title":"Lamp five","field":"note","source_kind":"entry","snippet":"lamp","flow_state":null}
        ]}),
    );
    for (frame, glyph) in crate::presentation::SPIN_FRAMES.iter().enumerate() {
        app.animation = Animation::at_frame(frame as u64);
        let screen = render(&mut app, 120, 36).0;
        assert!(screen.contains(&format!("T1 {glyph} Lamp one")), "{screen}");
        assert!(screen.contains("T2 ◌ Lamp two"));
        assert!(screen.contains("T3 ◐ Lamp three"));
        assert!(screen.contains("T4 · lamp.txt"));
        assert!(screen.contains("T5 ◌ Lamp five"));
        assert!(screen.contains("T6   Lamp six"), "{screen}");
    }
}

#[test]
fn search_hit_on_an_archived_task_shows_archived_in_place_of_the_status() {
    for (archived, expected) in [
        (json!(true), true),
        (json!(false), false),
        (Value::Null, false),
    ] {
        let mut app = ready();
        find(&mut app, "lamp");
        respond(
            &mut app,
            json!({"items":[{"project":PROJECT,"task_id":"T1","task_title":"Lamp","task_status":"closed",
                "task_archived":archived,"field":"title","snippet":"Lamp"}]}),
        );
        let screen = render(&mut app, 120, 36).0;
        let row = screen
            .lines()
            .find(|line| line.contains("Lamp") && line.contains("T1"))
            .unwrap_or_else(|| panic!("{screen}"));
        assert_eq!(row.contains("Archived"), expected, "{row}");
        assert_eq!(row.contains("Closed"), !expected, "{row}");
        if expected {
            assert!(!row.contains("✓") && !row.contains("●"), "{row}");
        }
    }
}

fn on_type_filter() -> App {
    let mut app = lamp_search();
    for _ in 0..4 {
        press(&mut app, KeyCode::Tab);
    }
    app
}

fn lamp_search() -> App {
    let mut app = ready();
    find(&mut app, "lamp");
    respond(&mut app, json!({"items":[]}));
    app
}

#[test]
fn search_uses_the_book_words_for_mode_groups_and_total() {
    let mut app = lamp_search();
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Right);
    app.request_search();
    respond(
        &mut app,
        json!({"items":[
            {"project":PROJECT,"task_id":"T1","task_title":"Lamp","task_status":"planned","field":"title","snippet":"Lamp"},
            {"project":PROJECT,"artifact":"lamp.txt","task_id":"T1","field":"file","snippet":"lamp.txt"}]}),
    );
    let screen = render(&mut app, 120, 36).0;
    assert!(screen.contains("Exact text"), "{screen}");
    for expected in [
        "Tasks & decisions (1)",
        "Stored & linked files (1)",
        "2 matches",
    ] {
        assert!(screen.contains(expected), "{expected} {screen}");
    }
}

#[test]
fn the_search_engine_line_uses_the_book_mode_names() {
    let mut app = lamp_search();
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);
    for mode in ["Best match", "Exact text", "Pattern"] {
        let screen = render(&mut app, 120, 36).0;
        for engine in ["FTS", "Exact literal", "Regular expression"] {
            assert!(!screen.contains(engine), "{mode}: {screen}");
        }
        let engine_line = screen
            .lines()
            .filter(|line| line.contains(&format!("{mode}│")))
            .count();
        assert!(engine_line > 0, "{mode}: {screen}");
        press(&mut app, KeyCode::Right);
        app.request_search();
        respond(&mut app, json!({"items":[]}));
    }
}

mod search_filter_hint {
    use super::*;

    #[test]
    fn the_footer_says_how_a_filter_is_entered() {
        let mut app = on_type_filter();
        let screen = render(&mut app, 120, 36).0;
        let footer = footer_row(&screen);
        assert!(footer.contains("Space enter a filter"), "{screen}");
    }
}

mod search_filter_entry {
    use super::*;

    fn footer(app: &mut App) -> String {
        footer_row(&render(app, 120, 36).0).to_owned()
    }

    fn type_cell(app: &mut App) -> String {
        let screen = render(app, 120, 36).0;
        screen
            .lines()
            .find(|line| line.contains("Type:"))
            .unwrap_or_else(|| panic!("{screen}"))
            .to_owned()
    }

    #[test]
    fn space_enters_the_filter_without_toggling_a_value() {
        let mut app = on_type_filter();
        assert!(footer(&mut app).contains("Space enter a filter"));
        press(&mut app, KeyCode::Char(' '));
        let cell = type_cell(&mut app);
        assert!(!cell.contains('✓') && !cell.contains("(1)"), "{cell}");
        let hints = footer(&mut app);
        for hint in ["Space toggle", "←→ value", "x clear"] {
            assert!(hints.contains(hint), "{hint}: {hints}");
        }
        press(&mut app, KeyCode::Char(' '));
        assert!(type_cell(&mut app).contains('✓'));
    }

    #[test]
    fn escape_leaves_the_filter_before_it_closes_search() {
        let mut app = on_type_filter();
        press(&mut app, KeyCode::Char(' '));
        press(&mut app, KeyCode::Esc);
        assert!(app.search.is_some());
        assert!(footer(&mut app).contains("Space enter a filter"));
        press(&mut app, KeyCode::Esc);
        assert!(app.search.is_none());
    }
}

mod search_coverage {
    use super::*;

    fn searched(reply: Value, width: u16, height: u16) -> String {
        let mut app = ready();
        find(&mut app, "opal");
        respond(&mut app, reply);
        let (screen, _) = render(&mut app, width, height);
        screen
    }

    #[test]
    fn narrow_search_keeps_the_unavailable_count_whole() {
        let screen = searched(json!({"items":[],"unavailable_count":13}), 48, 24);
        assert!(screen.contains("Unavailable sources: 13"), "{screen}");
    }

    #[test]
    fn unread_sources_are_counted_in_the_summary_line() {
        for (width, height) in [(80, 24), (120, 36)] {
            let screen = searched(json!({"items":[],"unavailable_count":3}), width, height);
            let summary = screen
                .lines()
                .find(|line| line.contains("closed shown"))
                .unwrap_or_else(|| panic!("{screen}"));
            assert!(
                summary.contains("Unavailable sources: 3"),
                "{width}: {screen}"
            );
        }
    }

    #[test]
    fn unreadable_project_search_shows_the_cause_without_filter_advice() {
        let screen = searched(
            json!({"items":[],"unavailable_count":1,"coverage":[{"project":PROJECT,
                "state":"unavailable","error":{"code":"project_unavailable",
                    "message":"Cannot read the project: Permission denied.",
                    "fix":"Check permissions."}}]}),
            160,
            36,
        );
        assert!(screen.contains("Alpha could not be searched"), "{screen}");
        assert!(screen.contains("Permission denied"), "{screen}");
        assert!(!screen.contains("Tab to the filters"), "{screen}");
        assert!(!screen.contains("No matches for"), "{screen}");
    }

    #[test]
    fn a_search_without_hits_keeps_its_no_match_message_beside_an_unsearchable_project() {
        let reply = json!({"items":[],"unavailable_count":1,"coverage":[{"project":"/work/garbage",
            "state":"unavailable","error":{"code":"project_unavailable",
                "message":"Cannot read the project folder: No such file (os error 2).",
                "fix":"Check the project folder."}}]});
        let mut app = workspace_with_unreadable_projects(1);
        find(&mut app, "opal");
        respond(&mut app, reply);
        let screen = render(&mut app, 160, 36).0;
        let (before, after) = screen.split_once("No matches for “opal”").unwrap();
        assert!(before.contains("garbage could not be searched"), "{screen}");
        assert!(after.contains("Tab to the filters"), "{screen}");
    }

    #[test]
    fn an_unsearchable_project_shows_the_served_cause_without_the_lead_in() {
        let reply = json!({"items":[],"coverage":[{"project":"/work/Alpha","state":"unavailable",
            "error":{"code":"project_unavailable",
                "message":"Cannot read the project folder: Permission denied (os error 13) (/work/Alpha)",
                "cause":"Permission denied (os error 13)",
                "fix":"Check the project folder."}}]});
        let screen = searched(reply, 160, 36);
        let flat = screen
            .lines()
            .map(|line| line.split('│').nth(1).unwrap_or(line).trim())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            flat.contains("Alpha could not be searched: Permission denied (os error 13). Check the project folder."),
            "{screen}"
        );
        assert!(!flat.contains("Cannot read the project folder"), "{screen}");
    }

    #[test]
    fn an_unsearchable_project_is_named() {
        let reply = json!({"items":[],"coverage":[{"project":"/work/Alpha","state":"unavailable",
            "error":{"code":"project_unavailable",
                "message":"Cannot read the project folder: No such file (os error 2).",
                "fix":"Check the project folder."}}]});
        for (width, height) in [(80, 24), (120, 36)] {
            let screen = searched(reply.clone(), width, height);
            let flat = screen
                .lines()
                .map(|line| line.split('│').nth(1).unwrap_or(line).trim())
                .collect::<Vec<_>>()
                .join(" ");
            assert!(
                flat.contains("Alpha could not be searched: Cannot read the project folder"),
                "{width}: {screen}"
            );
        }
    }
}

#[test]
fn tags_facet_is_inert_when_empty_and_retains_selections_by_name() {
    let mut app = ready();
    app.open_search();
    settings(&mut app, true, None);
    press(&mut app, KeyCode::BackTab);
    assert!(render(&mut app, 120, 36).0.contains("Tag: None"));
    for key in [KeyCode::Left, KeyCode::Right, KeyCode::Char(' ')] {
        press(&mut app, key);
    }
    assert!(!app.search.as_ref().unwrap().inside_filter);
    respond(
        &mut app,
        json!({"items":[{"tag":"api","count":2},{"tag":"web","count":1}]}),
    );
    for key in [
        KeyCode::Char(' '),
        KeyCode::Char(' '),
        KeyCode::Right,
        KeyCode::Char(' '),
    ] {
        press(&mut app, key);
    }
    assert!(render(&mut app, 120, 36).0.contains("Tag: #web ✓ (2)"));
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "ship");
    app.request_search();
    let (id, args) = take_tool(&mut app, "search_query");
    assert_eq!(args["tag"], json!(["api", "web"]));
    app.accept(id, Ok(Reply::Data(search_page(json!({"items":[]})))));
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Right);
    app.request_search();
    respond(
        &mut app,
        json!({"items":[{"tag":"web","count":4},{"tag":"ux","count":2}]}),
    );
    app.request_search();
    let (_, args) = take_tool(&mut app, "search_query");
    assert_eq!(args["all"], true);
    assert_eq!(args["tag"], json!(["web"]));
    assert!(render(&mut app, 120, 36).0.contains("Tag: #web"));
}

#[test]
fn tags_visibility_uses_the_same_scope_as_search_and_ignores_stale_replies() {
    let mut app = ready();
    app.open_search();
    settings(&mut app, true, None);
    let tags_request = |app: &mut App| {
        let (id, Query::TaskTags(args)) = app.requests.pop().unwrap() else {
            panic!("expected tag counts")
        };
        (id, Value::Object(args))
    };
    let (old, args) = tags_request(&mut app);
    assert_eq!(
        args,
        json!({"project":PROJECT,"active_only":false,"archived":false})
    );
    for _ in 0..3 {
        press(&mut app, KeyCode::Tab);
    }
    press(&mut app, KeyCode::Left);
    app.request_search();
    let (new, args) = tags_request(&mut app);
    assert_eq!(args, json!({"project":PROJECT,"active_only":true}));
    app.accept(new, Ok(page_reply(json!([]))));
    app.accept(old, Ok(page_reply(json!([{"tag":"old","count":1}]))));
    assert!(render(&mut app, 120, 36).0.contains("Tag: None"));
    for _ in 0..4 {
        press(&mut app, KeyCode::Tab);
    }
    press(&mut app, KeyCode::Char(' '));
    assert!(!app.search.as_ref().unwrap().inside_filter);
    press(&mut app, KeyCode::BackTab);
    for _ in 0..3 {
        press(&mut app, KeyCode::Right);
    }
    for _ in 0..2 {
        press(&mut app, KeyCode::Char(' '));
    }
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "api");
    app.request_search();
    let (query, args) = take_tool(&mut app, "search_query");
    assert_eq!(args["field"], json!(["tag"]));
    assert!(args.get("tag").is_none());
    app.accept(query, Ok(Reply::Data(search_page(json!({"items":[{"project":PROJECT, "task_id":"T1", "field":"tag",
        "source_label":"Tags", "snippet":"#api #web", "highlights":[{"start_byte":1,"end_byte":4}]}]})))));
    let screen = render(&mut app, 120, 36).0;
    assert!(
        screen
            .lines()
            .any(|line| line.contains("Tags") && line.contains("#api #web")),
        "{screen}"
    );
}

fn selected_tag_search() -> App {
    let mut app = ready();
    app.open_search();
    settings(&mut app, true, None);
    respond(
        &mut app,
        json!({"items":[{"tag":"closed-only","count":1}],"unavailable":[]}),
    );
    for key in [
        KeyCode::BackTab,
        KeyCode::Char(' '),
        KeyCode::Char(' '),
        KeyCode::Tab,
    ] {
        press(&mut app, key);
    }
    app
}

#[test]
fn tags_reply_between_visibility_change_and_dispatch_cannot_clear_selection() {
    let mut app = selected_tag_search();
    for _ in 0..3 {
        press(&mut app, KeyCode::Tab);
    }
    press(&mut app, KeyCode::Left);
    app.request_search();
    let (hidden, Query::TaskTags(_)) = app.requests.pop().unwrap() else {
        panic!()
    };
    press(&mut app, KeyCode::Right);
    app.accept(
        hidden,
        Ok(Reply::Data(json!({"items":[], "unavailable":[]}))),
    );
    app.request_search();
    respond(
        &mut app,
        json!({"items":[{"tag":"closed-only","count":1}],"unavailable":[]}),
    );
    assert!(render(&mut app, 120, 36).0.contains("Tag: #closed-only"));
}

#[test]
fn tags_partial_counts_do_not_claim_absence_or_drop_a_selected_tag() {
    let mut app = selected_tag_search();
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Right);
    app.request_search();
    respond(
        &mut app,
        json!({"items":[],"unavailable":[{"project":PROJECT,"error":{"message":"offline"}}]}),
    );
    let screen = render(&mut app, 120, 36).0;
    assert!(
        screen.contains("Tag: #closed-only") && screen.contains("Unavailable projects: 1"),
        "{screen}"
    );
    press(&mut app, KeyCode::BackTab);
    paste(&mut app, "note");
    app.request_search();
    assert_eq!(
        take_tool(&mut app, "search_query").1["tag"],
        json!(["closed-only"])
    );
}

#[test]
fn search_replay_compares_task_and_file_identities() {
    for files in [false, true] {
        for new_first in [true, false] {
            let hit = |owner, token| json!({"project":PROJECT,"task_id":owner,"artifact":files.then_some("opal"),"field":"title","hit":token});
            let mut app = ready();
            find(&mut app, "opal");
            respond(&mut app, json!({"items":[hit("A",1)],"next_cursor":"old"}));
            press(&mut app, KeyCode::Down);
            press(&mut app, KeyCode::Enter);
            app.request_search();
            let (id, _) = take_tool(&mut app, "search_query");
            app.accept(id, Err(service_failure("cursor_stale", "changed")));
            app.request_search();
            respond(
                &mut app,
                json!({"items":[hit(if new_first {"X"}else{"A"},2),hit(if new_first {"A"}else{"X"},3)],"next_cursor":"fresh"}),
            );
            app.request_search();
            respond(&mut app, json!({"items":[hit("B",4)],"next_cursor":"more"}));
            let search = app.search.as_ref().unwrap();
            if new_first {
                assert_eq!(app.search.as_ref().unwrap().selected, 0);
            } else {
                assert_eq!(search.selected, 1);
            }
            let hit = if files {
                &search.results.files[search.selected]
            } else {
                &search.results.tasks[search.selected].record
            };
            assert_eq!(hit["task_id"], "X");
        }
    }
}

#[test]
fn search_bracket_selects_first_added() {
    let mut app = ready();
    find(&mut app, "opal");
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"task_id":"A"}],"next_cursor":"old"}),
    );
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Char(']'));
    app.request_search();
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"task_id":"B"}],"next_cursor":"more"}),
    );
    assert_eq!(app.search.as_ref().unwrap().selected, 1);
    assert_eq!(
        app.search.as_ref().unwrap().results.tasks[1].record["task_id"],
        "B"
    );
    press(&mut app, KeyCode::Char(']'));
    app.request_search();
    assert_eq!(pending_operation(&app, "search_query")["cursor"], "more");
}

#[test]
fn search_replacement_with_same_count_stops_on_new_file() {
    let mut app = ready();
    find(&mut app, "opal");
    let file =
        |owner, token| json!({"project":PROJECT,"task_id":owner,"artifact":"opal","hit":token});
    respond(
        &mut app,
        json!({"items":[file("A",1),file("B",2)],"next_cursor":"old"}),
    );
    handle_hit(&mut app, Hit::SearchResult(2)).unwrap();
    app.request_search();
    let (id, _) = take_tool(&mut app, "search_query");
    app.accept(id, Err(service_failure("cursor_stale", "changed")));
    app.request_search();
    respond(
        &mut app,
        json!({"items":[file("A",3)],"next_cursor":"fresh"}),
    );
    app.request_search();
    respond(
        &mut app,
        json!({"items":[file("X",4)],"next_cursor":"more"}),
    );
    app.request_search();
    assert!(app.requests.is_empty());
    assert_eq!(app.search.as_ref().unwrap().selected, 1);
    assert_eq!(
        app.search.as_ref().unwrap().results.files[1]["task_id"],
        "X"
    );
}

fn search_continuation(items: Vec<Value>, cursor: &str) -> App {
    let mut app = ready();
    find(&mut app, "opal");
    respond(&mut app, json!({"items":items,"next_cursor":cursor}));
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::End);
    app
}

#[test]
fn search_bracket_preserves_rendered_scroll() {
    let rows = |start| {
        (start..start + 20)
            .map(|i| json!({"project":PROJECT,"task_id":format!("T{i}"),"title":"opal"}))
            .collect::<Vec<_>>()
    };
    let mut app = search_continuation(rows(0), "old");
    let first = first_visible(&mut app);
    press(&mut app, KeyCode::Char(']'));
    app.request_search();
    respond(&mut app, json!({"items":rows(20),"next_cursor":"more"}));
    assert_eq!(app.search.as_ref().unwrap().selected, 20);
    assert_eq!(first_visible(&mut app), first + 1);
    press(&mut app, KeyCode::End);
    let first = first_visible(&mut app);
    press(&mut app, KeyCode::Char(']'));
    app.request_search();
    respond(&mut app, json!({"items":rows(40)}));
    assert_eq!(first_visible(&mut app), first + 1);
    assert_eq!(app.search.as_ref().unwrap().selected, 40);
}

#[test]
fn returning_to_search_more_cancels_activation() {
    let mut app = ready();
    find(&mut app, "opal");
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"artifact":"opal"}],"next_cursor":"old"}),
    );
    handle_hit(&mut app, Hit::SearchResult(1)).unwrap();
    app.request_search();
    let (id, _) = take_tool(&mut app, "search_query");
    handle_hit(&mut app, Hit::SearchResult(0)).unwrap();
    assert_eq!(app.search.as_ref().unwrap().selected, 0);
    press(&mut app, KeyCode::Down);
    app.accept(
        id,
        Ok(Reply::Data(search_page(
            json!({"items":[{"project":PROJECT,"artifact":"opal2"}],"next_cursor":"more"}),
        ))),
    );
    assert_eq!(app.search.as_ref().unwrap().selected, 2);
}

#[test]
fn search_bracket_keeps_first_file_when_tasks_arrive_above_it() {
    let files = (0..20)
        .map(|i| json!({"project":PROJECT,"artifact":format!("opal{i}")}))
        .collect::<Vec<_>>();
    let mut app = search_continuation(files, "old");
    press(&mut app, KeyCode::Up);
    let first = first_visible(&mut app);
    let first_file = app.search.as_ref().unwrap().results.files[first].clone();
    press(&mut app, KeyCode::Char(']'));
    app.request_search();
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"task_id":"T1"}],"next_cursor":"more"}),
    );
    assert_eq!(app.search.as_ref().unwrap().selected, 20);
    assert_eq!(first_visible(&mut app), first + 1);
    let visible = first_visible(&mut app);
    let results = &app.search.as_ref().unwrap().results;
    assert_eq!(results.files[visible - results.tasks.len()], first_file);
}

#[test]
fn search_bracket_last_page_starts_files() {
    let tasks = (0..20)
        .map(|i| json!({"project":PROJECT,"task_id":format!("T{i}"),"field":"title"}))
        .collect::<Vec<_>>();
    let mut app = search_continuation(tasks, "old");
    let first = first_visible(&mut app);
    press(&mut app, KeyCode::Char(']'));
    app.request_search();
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"artifact":"opal.txt"}]}),
    );
    let screen = render(&mut app, 80, 16).0;
    assert!(list_part(&screen, "opal.txt").contains('▌'), "{screen}");
    assert!(screen.contains("Stored & linked files"), "{screen}");
    assert!(first_visible(&mut app) > first);
}

#[test]
fn unscrolled_search_shows_tasks_inserted_before_files() {
    let mut app = ready();
    find(&mut app, "opal");
    let files = (0..20)
        .map(|i| json!({"project":PROJECT,"artifact":format!("opal{i}")}))
        .collect::<Vec<_>>();
    respond(&mut app, json!({"items":files,"next_cursor":"next"}));
    press(&mut app, KeyCode::Tab);
    assert_eq!(first_visible(&mut app), 0);
    press(&mut app, KeyCode::Char(']'));
    app.request_search();
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"task_id":"T1","field":"title"}]}),
    );
    assert_eq!(app.search.as_ref().unwrap().selected, 1);
    assert_eq!(first_visible(&mut app), 0);
}

#[test]
fn empty_last_search_page_fills_the_continuation_line() {
    let tasks = (0..20)
        .map(|i| json!({"project":PROJECT,"task_id":format!("T{i}"),"field":"title"}))
        .collect::<Vec<_>>();
    let mut app = search_continuation(tasks, "next");
    press(&mut app, KeyCode::Up);
    let first = first_visible(&mut app);
    press(&mut app, KeyCode::Char(']'));
    app.request_search();
    respond(&mut app, json!({"items":[]}));
    assert_eq!(app.search.as_ref().unwrap().selected, 19);
    assert_eq!(first_visible(&mut app), first - 1);
}

#[test]
fn partial_tag_counts_yield_to_the_result_heading_under_a_wrapped_error() {
    let mut app = footer_tests::state("search-query");
    app.search.as_mut().unwrap().tag_unavailable = 1;
    app.overview_error = Some(wrapped_read_error());
    for width in [28, 40] {
        let (screen, _) = render(&mut app, width, 9);
        assert!(
            screen.contains("Read failed")
                && screen.contains("Tasks & decisions")
                && screen.contains("▌T0"),
            "{screen}"
        );
    }
    app.overview_error = None;
    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        screen.contains("Partial tag counts") && screen.contains("Tasks & decisions"),
        "{screen}"
    );
}

#[test]
fn search_continuation_has_one_enter_action_and_none_while_loading() {
    for settings in [true, false] {
        let mut app = ready();
        find(&mut app, "opal");
        respond(
            &mut app,
            json!({"items":[{"project":PROJECT,"task_id":"A","task_title":"Opal","field":"title","snippet":"opal"}],"next_cursor":"next"}),
        );
        if settings {
            press(&mut app, KeyCode::Tab);
        }
        press(&mut app, KeyCode::Down);
        assert!(app.load_more_focused());
        let footer = footer_row(&render(&mut app, 200, 32).0).to_owned();
        press(&mut app, KeyCode::Enter);
        app.request_search();
        assert!(app.list_page().unwrap().loading());
        let pending = footer_row(&render(&mut app, 200, 32).0).to_owned();
        assert!(
            footer.matches("Enter").count() == 1
                && footer.contains("Enter load more")
                && !pending.contains("Enter"),
            "{footer}\n{pending}"
        );
    }
}

#[test]
fn pinned_log_keeps_its_task_destination() {
    let mut app = ready();
    find(&mut app, "sample");
    respond(
        &mut app,
        json!({"items":[
            {"project":PROJECT,"task_id":"A","task_title":"Root","field":"log",
             "artifact":"measurements","source":null,"revision":"43","snippet":"sample"},
            {"project":PROJECT,"task_id":"A","field":"file","artifact":"measurements",
             "source":"stored","revision":"2","snippet":"sample"}
        ]}),
    );
    let results = &app.search.as_ref().unwrap().results;
    assert_eq!((results.tasks.len(), results.files.len()), (1, 1));
    press(&mut app, KeyCode::Enter);
    assert!(matches!(app.requests.last(),
        Some((_, Query::Task { id, tab: app::TaskTab::Log, .. })) if id == "A"));
}

#[test]
fn interrupted_search_replay_keeps_committed_depth() {
    let mut app = ready();
    find(&mut app, "sample");
    let page = |id: &str| json!({"items":[{"project":PROJECT,"task_id":id,"task_title":"Sample","field":"title"}],"next_cursor":id});
    for (id, cursor) in [("A", None), ("B", Some("A")), ("C", Some("B"))] {
        assert!(
            matches!(app.requests.last(), Some((_, Query::Operation { name, .. })) if name == "search_query"),
            "initial {id}"
        );
        let Some((_, Query::Operation { args, .. })) = app.requests.last() else {
            panic!("missing {id}")
        };
        assert_eq!(args.get("cursor").cloned(), cursor.map(Value::from));
        respond(&mut app, page(id));
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Enter);
        app.request_search();
    }
    for attempt in 0..2 {
        let (id, args) = take_tool(&mut app, "search_query");
        assert_eq!(args["cursor"], "C");
        app.accept(id, Err(service_failure("cursor_stale", "changed")));
        app.request_search();
        if attempt == 0 {
            assert!(!pending_operation(&app, "search_query").contains_key("cursor"));
            let (id, _) = take_tool(&mut app, "search_query");
            app.accept(id, Err(service::Unreachable.into()));
            app.changed(changes::Update::Offline("closed".into()));
            app.changed(changes::Update::Online);
            app.refresh_if_changed();
            overview_reply(
                &mut app,
                json!({"projects":[{"project":PROJECT}],"counts":{"blocked":0,"attention":0,"open_decisions":0}}),
                vec![],
            );
            app.refresh_if_changed();
            press(&mut app, KeyCode::Enter);
            app.request_search();
        }
    }
    for (id, cursor) in [
        ("X", None),
        ("A", Some("X")),
        ("B", Some("A")),
        ("C", Some("B")),
    ] {
        assert!(
            matches!(app.requests.last(), Some((_, Query::Operation { name, .. })) if name == "search_query"),
            "missing page {id}"
        );
        let Some((_, Query::Operation { args, .. })) = app.requests.last() else {
            panic!("missing {id}")
        };
        assert_eq!(args.get("cursor").cloned(), cursor.map(Value::from));
        respond(&mut app, page(id));
        app.request_search();
    }
    assert_eq!(app.search.as_ref().unwrap().results.len(), 4);
    assert_eq!(
        app.search
            .as_ref()
            .unwrap()
            .results
            .tasks
            .iter()
            .map(|task| task.record["task_id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["X", "A", "B", "C"]
    );
}

#[test]
fn search_replay_ignores_changed_log_pins() {
    let mut app = ready();
    find(&mut app, "sample");
    let log = |pin| {
        json!({"project":PROJECT, "task_id":"A", "task_title":"Root",
        "field":"log", "source":null, "artifact":pin, "snippet":"sample"})
    };
    respond(
        &mut app,
        json!({"items":[log("old")],"next_cursor":"stale"}),
    );
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    app.request_search();
    let (id, _) = take_tool(&mut app, "search_query");
    app.accept(id, Err(service_failure("cursor_stale", "changed")));
    app.request_search();
    respond(
        &mut app,
        json!({"items":[log("new")],"next_cursor":"fresh"}),
    );
    app.request_search();
    respond(
        &mut app,
        json!({"items":[log("another"),{"project":PROJECT,"task_id":"B","field":"title"}]}),
    );
    let search = app.search.as_ref().unwrap();
    assert_eq!(search.results.len(), 2);
    assert_eq!(search.selected, 1);
}
