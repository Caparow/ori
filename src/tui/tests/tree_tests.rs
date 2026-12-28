use super::*;

fn start_tree_refresh(more: bool) -> (App, u64, Value, Value) {
    let mut app = App::new(Start::Project(PROJECT.into()), jiff::tz::TimeZone::UTC);
    let status = json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}});
    overview_reply(&mut app, status.clone(), vec![]);
    let roots = json!({"unavailable":[],"items":[{"id":"A","title":"Parent","has_children":true},{"id":"B","title":"Closed","has_children":true,"status":"closed"}]});
    let mut children = json!({"unavailable":[],"items":[{"id":"C","title":"Child","parent":"A"},{"id":"D","title":"Sibling","parent":"A"}],"next_cursor":more.then_some("cursor")});
    if more {
        children["items"]
            .as_array_mut()
            .unwrap()
            .extend((3..=30).map(|n| json!({"id":format!("C{n}"),"parent":"A","title":"Task"})));
    }
    respond(&mut app, roots.clone());
    respond(&mut app, children.clone());
    app.move_by(1);
    app.changed(changes::Update::Changed {
        project: PROJECT.into(),
        generation: Some(3),
    });
    app.refresh_if_changed();
    overview_reply(&mut app, status, vec![]);
    let (id, _) = take_tool(&mut app, "task_list");
    (app, id, roots, children)
}

fn assert_tree_selection(app: &mut App, id: &str, title: &str) {
    let frame = render(app, 120, 40).0;
    assert!(
        frame.contains(title)
            && app.selected()["id"] == id
            && frame
                .lines()
                .any(|line| line.contains("▌") && line.split_whitespace().any(|word| word == id)),
        "expected {id} {title}, got {}\n{frame}",
        app.selected()["id"]
    );
}

fn finish_pages(app: &mut App, mut children: Value) {
    let (id, args) = take_tool(app, "task_list");
    assert_eq!(args["parent"], "A");
    assert!(args.get("cursor").is_none());
    children["next_cursor"] = json!("fresh");
    app.accept(id, Ok(tasks_reply(children)));
    let (id, args) = take_tool(app, "task_list");
    assert_eq!(args["cursor"], "fresh");
    app.accept(id,Ok(tasks_reply(json!({"unavailable":[],"items":(31..=35).map(|n|json!({"id":format!("E{n}"),"parent":"A","title":"Extra"})).collect::<Vec<_>>()}))));
    assert_eq!(app.rows.iter().filter(|r| r["parent"] == "A").count(), 35);
    assert!(app.view_error().is_none() && !render(app, 80, 24).0.contains("Refresh changed"));
}

fn during_build(key: KeyCode) {
    let (mut app, id, roots, children) = start_tree_refresh(true);
    app.move_by(30);
    press(&mut app, key);
    assert!(
        app.requests.is_empty(),
        "sent displayed cursor during build"
    );
    assert!(render(&mut app, 80, 24).0.contains("Loading"));
    app.move_by(-1);
    app.accept(id, Ok(tasks_reply(roots)));
    finish_pages(&mut app, children);
    assert_eq!(app.selected()["id"], "C30");
    assert!(app.requests.is_empty());
}

fn idle_pages() -> (App, Value, Value) {
    let (mut app, id, roots, children) = start_tree_refresh(true);
    app.accept(id, Ok(tasks_reply(roots.clone())));
    respond(&mut app, children.clone());
    app.move_by(30);
    press(&mut app, KeyCode::Enter);
    (app, roots, children)
}

fn inspect_parent(app: &mut App) {
    press(app, KeyCode::Enter);
    assert!(app.inspector.is_some());
    press(app, KeyCode::Esc);
}

fn interrupted_tree(clear_filter: bool, action: fn(&mut App)) {
    let mut app = App::new(Start::Project(PROJECT.into()), jiff::tz::TimeZone::UTC);
    empty_project_overview(&mut app);
    let roots = json!({"unavailable":[],"items":[{"id":"A","title":"Parent","has_children":true},
        {"id":"B","title":"Closed","has_children":true,"status":"closed"}]});
    respond(&mut app, roots.clone());
    let children = json!({"unavailable":[],"items":[{"id":"C","parent":"A","title":"Child"}],"next_cursor":"next"});
    if clear_filter {
        respond(&mut app, children.clone());
        app.filter_tree(json!({"text":"Parent"}));
        respond(&mut app, roots.clone());
        press(&mut app, KeyCode::Char('X'));
        respond(&mut app, roots.clone());
    }
    interrupt_branch(&mut app, action, roots, children);
    check_tree_controls(&mut app, "next");
}

fn interrupt_branch(app: &mut App, action: fn(&mut App), roots: Value, children: Value) {
    let (id, args) = take_tool(app, "task_list");
    assert_eq!(args["parent"], "A");
    action(app);
    assert!(app.inspector.is_none() && app.search.is_none() && matches!(app.mode, Mode::Browse));
    app.refresh_if_changed();
    let restarted = app.busy() && matches!(app.requests.last(), Some((_, Query::Operation { .. })));
    app.accept(id, Ok(tasks_reply(children.clone())));
    if restarted {
        let (id, args) = take_tool(app, "task_list");
        assert_eq!(args["root"], true);
        app.accept(id, Ok(tasks_reply(roots)));
        let (id, args) = take_tool(app, "task_list");
        assert_eq!(args["parent"], "A");
        assert!(args["cursor"].is_null());
        app.accept(id, Ok(tasks_reply(children)));
    }
    assert!(app.busy() || app.status != "Loading…", "orphaned Loading…");
    assert_eq!(app.rows[0]["expanded"], true);
    assert_eq!(app.rows[1]["id"], "C");
}

fn check_tree_controls(app: &mut App, cursor: &str) {
    assert_ne!(app.status, "Loading…");
    assert!(!app.busy());
    app.loc.index = app.rows.len() - 1;
    press(app, KeyCode::Right);
    let (id, args) = take_tool(app, "task_list");
    assert_eq!(args["parent"], "B");
    app.accept(id, Ok(tasks_reply(json!({"unavailable":[],"items":[]}))));
    app.loc.index = app
        .rows
        .iter()
        .position(|r| r["page_owner"] == "A")
        .unwrap();
    press(app, KeyCode::Enter);
    let (_, args) = take_tool(app, "task_list");
    assert_eq!(args["cursor"], cursor);
}

fn assert_no_tree_action(app: &App) {
    assert_eq!(app.top_layer(), Layer::Browse);
    assert!(app.inspector.is_none());
    assert!(app.requests.is_empty());
    assert!(app.rows.is_empty(), "hidden selection: {}", app.selected());
    assert!(app.selected().is_null());
}

fn assert_tree_loading(app: &mut App, old: &str) {
    let frame = render(app, 120, 40).0;
    assert!(!frame.contains(old), "still showing {old}");
    assert!(frame.contains("Loading tasks…"), "{frame}");
}

fn arrow_navigation_tree(has_children: bool) -> App {
    let mut app = ready();
    app.rows[0]["has_children"] = json!(has_children);
    app
}

#[test]
fn a_task_row_carries_the_flow_mark_after_the_id_and_the_status_at_the_end() {
    for width in [80, 100, 160] {
        let mut app = ready();
        let row = list_part(&render(&mut app, width, 30).0, "Inspect source");
        assert!(
            !row.trim_start_matches([' ', '▌']).starts_with('◐'),
            "{row}"
        );
        assert!(row.contains("T1 ◌ Inspect source"), "{row}");
        assert!(row.ends_with("  In progress"), "{row}");
        assert!(!row.contains("◐ In progress"), "{row}");
    }
}

#[test]
fn a_task_row_shows_the_status_as_a_bracketed_glyph_when_the_list_is_narrow() {
    let mut app = ready();
    let row = list_part(&render(&mut app, 40, 30).0, "Inspect");
    assert!(row.ends_with("[◐]"), "{row}");
    assert!(!row.contains("In progress"), "{row}");
}

#[test]
fn the_running_flow_mark_spins_through_the_frames_and_is_a_dot_without_animation() {
    let spin: Vec<String> = (0..8)
        .map(|frame| mark_at_frame("running", frame, theme::Theme::Dark).0)
        .collect();
    assert_eq!(spin, ["◐", "◓", "◑", "◒", "◐", "◓", "◑", "◒"]);
    let mut app = flow_app("running", "in-progress");
    assert_eq!(
        row_cell(&mut app, theme::Theme::Dark, " Inspect source", -1).0,
        "●"
    );
}

#[test]
fn the_waiting_flow_mark_glows_in_four_steps_on_a_truecolor_theme() {
    let theme = theme::Theme::Dark;
    let colours: Vec<_> = (0..4)
        .map(|frame| mark_at_frame("waiting", frame, theme).1.fg)
        .collect();
    assert_eq!(colours[1], colours[3]);
    assert_ne!(colours[0], colours[1]);
    assert_ne!(colours[1], colours[2]);
    assert_eq!(colours[2], theme.palette().style(theme::Role::Needs).fg);
    assert_eq!(mark_at_frame("waiting", 0, theme).0, "◐");
    assert_eq!(mark_at_frame("waiting", 5, theme).1.fg, colours[1]);
}

#[test]
fn only_the_glyph_of_a_blocked_task_glows() {
    let theme = theme::Theme::Dark;
    let fg = |width, frame, muted, needle: &str, offset: usize| {
        let mut app = flow_app("absent", "blocked");
        app.rows[1]["context"] = json!(muted);
        app.animation = Animation::at_frame(frame);
        let (buffer, _) =
            render_buffer_with_theme(&mut app, width, 30, jiff::Timestamp::UNIX_EPOCH, theme);
        buffer
            .content()
            .chunks(usize::from(width))
            .find_map(|row| {
                let text: String = row.iter().map(|c| c.symbol()).collect();
                if !text.contains("T1") {
                    return None;
                }
                let at = text.find(needle)?;
                Some(row[text[..at].chars().count() + offset].style().fg)
            })
            .unwrap_or_else(|| panic!("missing status {needle}"))
    };
    let failure = theme.palette().style(theme::Role::Failure).fg;
    for (width, needle, pulse, still) in [(80, "■ Blocked", 0, 2), (40, "[■]", 1, 0)] {
        assert_ne!(
            fg(width, 0, false, needle, pulse),
            fg(width, 2, false, needle, pulse)
        );
        for frame in 0..=2 {
            assert_eq!(fg(width, frame, false, needle, still), failure);
            assert_eq!(
                fg(width, frame, true, needle, pulse),
                theme.palette().style(theme::Role::Muted).fg
            );
        }
    }
}

#[test]
fn every_flow_state_shows_its_still_form_with_animation_off() {
    for (state, glyph) in [
        ("absent", "◌"),
        ("running", "●"),
        ("waiting", "◐"),
        ("paused", "◇"),
        ("closed", "✓"),
    ] {
        let mut app = flow_app(state, "in-progress");
        assert!(!app.animation.enabled());
        let (symbol, _) = row_cell(&mut app, theme::Theme::Dark, " Inspect source", -1);
        assert_eq!(symbol, glyph, "{state}");
        assert!(!app.animated_on_screen, "{state}");
    }
}

#[test]
fn a_task_row_marks_its_flow_state_without_the_word() {
    for (state, mark) in [
        ("running", "●"),
        ("waiting", "◐"),
        ("paused", "◇"),
        ("closed", "✓"),
    ] {
        let mut app = ready();
        app.rows[0]["flow_state"] = json!(state);
        if state == "waiting" {
            app.rows[0]["wait_key"] = json!("pier-check");
        }
        let row = list_part(&render(&mut app, 160, 30).0, "Inspect source");
        assert!(
            !row.contains("Paused") && !row.contains("Closed") && !row.contains("pier-check"),
            "{row}"
        );
        assert!(row.contains(&format!("T1 {mark} Inspect source")), "{row}");
        assert!(
            !row.contains("await:") && !row.contains("Running") && !row.contains("Waiting"),
            "{row}"
        );
    }
}

#[test]
fn project_tree_loads_again_after_leaving_during_a_request() {
    let mut app = ready();
    assert!(render(&mut app, 120, 40).0.contains("Inspect source"));
    press(&mut app, KeyCode::Tab);
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::BackTab);
    let (stale, _) = take_tool(&mut app, "task_list");
    press(&mut app, KeyCode::Tab);
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::BackTab);
    app.accept(stale, Ok(tasks_reply(json!({"items":[]}))));
    respond(&mut app, json!({"items":[{"id":"T1","title":"New title"}]}));
    assert!(render(&mut app, 120, 40).0.contains("New title"));
}

#[test]
fn tree_paginates_each_parent_and_retries_stale_children_without_losing_roots() {
    let mut app = App::new(Start::Project(PROJECT.into()), jiff::tz::TimeZone::UTC);
    empty_project_overview(&mut app);
    let root = json!("A");
    let other = json!("B");
    let sub = json!("S");
    let third = json!("C");
    respond(
        &mut app,
        json!({"items":[{"id":root,"has_children":true},{"id":other}],"next_cursor":"roots1"}),
    );
    let (read, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["parent"], root);
    assert_eq!(args["limit"], 50);
    app.move_by(1);
    app.accept(
        read,
        Ok(tasks_reply(
            json!({"unavailable":[],"items":[{"id":sub,"parent":root}],"next_cursor":"children1"}),
        )),
    );
    assert_eq!(app.selected()["id"], other);
    app.move_by(-1);
    app.arrow(true).unwrap();
    let (read, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], json!("children1"));
    app.accept(
        read,
        Err(service_failure("cursor_stale", "project changed")),
    );
    assert_eq!(app.selected()["page_owner"], root);
    let (read, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["root"], true);
    assert!(args.get("cursor").is_none());
    app.accept(read,Ok(tasks_reply(json!({"unavailable":[],"items":[{"id":root,"has_children":true},{"id":other}],"next_cursor":"roots2"}))));
    let (read, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["parent"], root);
    assert_eq!(args["limit"], 50);
    assert!(args.get("cursor").is_none());
    app.accept(
        read,
        Ok(tasks_reply(
            json!({"unavailable":[],"items":[{"id":sub,"parent":root}]}),
        )),
    );
    app.move_by(100);
    assert_eq!(app.selected()["page_owner"], Value::Null);
    app.open().unwrap();
    let (read, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], json!("roots2"));
    app.accept(
        read,
        Ok(tasks_reply(
            json!({"unavailable":[],"items":[{"id":third}]}),
        )),
    );
    assert_eq!(app.selected()["id"], third);
    assert_eq!(app.rows.len(), 4);
    assert!(!app.arrow_labels().0.1 && !app.arrow_labels().1.1);
}

fn filtered_tree_page() -> (App, Value) {
    let mut app = ready();
    app.filter_tree(json!({"text":"shared"}));
    let first = json!({"items":[{"id":"A","title":"shared"}],"next_cursor":"next"});
    respond(&mut app, first.clone());
    (app, first)
}

#[test]
fn enter_does_not_repeat_a_pending_filtered_tree_page() {
    let (mut app, _) = filtered_tree_page();
    press(&mut app, KeyCode::End);
    assert!(app.load_more_selected());
    press(&mut app, KeyCode::Enter);
    let (read, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], "next");
    let screen = render(&mut app, 140, 40).0;
    assert!(!footer_row(&screen).contains("load more"), "{screen}");
    press(&mut app, KeyCode::Enter);
    assert!(app.requests.is_empty(), "Enter repeated the pending read");
    app.accept(
        read,
        Ok(tasks_reply(json!({"items":[{"id":"B","title":"shared"}]}))),
    );
    assert_eq!(app.selected()["id"], "B");
}

#[test]
fn a_filtered_tree_page_waits_for_the_overview_and_refresh() {
    let (mut app, first) = filtered_tree_page();
    page_change(&mut app, 3);
    press(&mut app, KeyCode::End);
    assert!(app.load_more_selected());
    press(&mut app, KeyCode::Enter);
    let check_waiting = |app: &mut App| {
        let screen = render(app, 140, 40).0;
        let footer = footer_row(&screen);
        assert!(!footer.contains("load more"), "{footer}");
        assert!(screen.contains("Loading…"), "{screen}");
    };
    check_waiting(&mut app);
    burst_overview(&mut app, 3);
    check_waiting(&mut app);
    respond(&mut app, first);
    let (read, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], "next");
    app.accept(
        read,
        Ok(tasks_reply(json!({"items":[{"id":"B","title":"shared"}]}))),
    );
    assert_eq!(app.selected()["id"], "B");
}

#[test]
fn a_tree_page_queued_behind_refresh_is_not_offered_again() {
    let (mut app, id, roots, children) = start_tree_refresh(true);
    app.move_by(30);
    assert!(app.load_more_selected());
    press(&mut app, KeyCode::Enter);
    let screen = render(&mut app, 140, 40).0;
    let footer = footer_row(&screen);
    assert!(!footer.contains("load more"), "{footer}");
    press(&mut app, KeyCode::Enter);
    assert!(app.requests.is_empty());
    app.accept(id, Ok(tasks_reply(roots)));
    finish_pages(&mut app, children);
    assert_tree_selection(&mut app, "E31", "Extra");
}

#[test]
fn filtered_tree_marks_its_page_loading_when_requested_by_key() {
    let (mut app, _) = filtered_tree_page();
    press(&mut app, KeyCode::Char(']'));
    let screen = render(&mut app, 100, 24).0;
    assert!(
        !screen.contains("Load more") && screen.contains("Loading…"),
        "{screen}"
    );
    respond(&mut app, json!({"items":[{"id":"B","title":"shared"}]}));
    assert_eq!(app.selected()["id"], "A");
}

#[test]
fn returning_to_an_earlier_tree_visit_restores_filters_and_child() {
    let mut app = ready();
    app.project(PROJECT.into());
    respond(&mut app, json!({"items":[{"id":"A"}]}));
    app.filter_tree(json!({"text":"first"}));
    let matches = json!({"items":[{"id":"A","context":true},{"id":"B","parent":"A"},{"id":"C","parent":"A"}]});
    respond(&mut app, matches.clone());
    press(&mut app, KeyCode::End);
    assert_eq!(app.selected()["id"], "C");
    press(&mut app, KeyCode::Char('3'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('4'));
    respond(&mut app, matches);
    app.filter_tree(json!({"text":"second"}));
    respond(&mut app, json!({"items":[{"id":"X"}]}));
    assert_eq!(app.selected()["id"], "X");
    press(&mut app, KeyCode::Esc);
    assert!(app.loc.view == View::Timeline);
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Esc);
    let (read, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["text"], "first");
    assert_eq!(args["exclude_decisions"], true);
    app.accept(read,Ok(tasks_reply(json!({"items":[{"id":"A","context":true},{"id":"C","parent":"A"},{"id":"B","parent":"A"}]}))));
    assert_eq!(app.selected()["id"], "C");
}

fn workspace_tasks() -> App {
    let mut app = ready();
    app.loc.project = None;
    app.activate(Command::Navigate(Navigation::WorkspaceTasks))
        .unwrap();
    app
}

#[test]
fn workspace_filter_expands_matches_independently_of_unfiltered_folds() {
    let mut app = workspace_tasks();
    let rows = json!({"items":[{"project":PROJECT,"id":"A"},{"project":PROJECT,"id":"B","parent":"A"},
        {"project":"/work/Beta","id":"A"},{"project":"/work/Beta","id":"B","parent":"A"}]});
    respond(&mut app, rows.clone());
    press(&mut app, KeyCode::Left);
    assert_eq!(app.rows.len(), 3);
    press(&mut app, KeyCode::Char('f'));
    paste(&mut app, "harbour");
    control(&mut app, 's');
    let mut filtered = rows.clone();
    filtered["items"][0]["context"] = true.into();
    filtered["items"][2]["context"] = true.into();
    respond(&mut app, filtered);
    assert_eq!(app.rows.len(), 4);
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Left);
    press(&mut app, KeyCode::Left);
    assert_eq!(app.rows.len(), 3);
    assert_eq!(app.rows[1]["project"], PROJECT);
    press(&mut app, KeyCode::Char('X'));
    respond(&mut app, rows);
    assert_eq!(app.rows.len(), 3);
    assert_eq!(app.rows[1]["project"], "/work/Beta");
}

#[test]
fn filtered_parent_disclosure_and_arrows_use_only_loaded_descendants() {
    let mut app = ready();
    app.project(PROJECT.into());
    respond(&mut app, json!({"items":[{"id":"A"}]}));
    app.filter_tree(json!({"text":"first"}));
    respond(
        &mut app,
        json!({"items":[{"id":"A","context":true},{"id":"B","parent":"A"}]}),
    );
    assert_eq!(app.selected()["id"], "B");
    press(&mut app, KeyCode::Left);
    assert_eq!(app.selected()["id"], "A");
    let (_, hit) = render(&mut app, 100, 24)
        .1
        .into_iter()
        .find(|(_, h)| matches!(h, Hit::TreeToggle(0)))
        .unwrap();
    handle_hit(&mut app, hit).unwrap();
    assert_eq!(app.rows.len(), 1);
    press(&mut app, KeyCode::Right);
    assert_eq!(app.rows.len(), 2);
    press(&mut app, KeyCode::Right);
    assert_eq!(app.selected()["id"], "B");
    press(&mut app, KeyCode::Left);
    press(&mut app, KeyCode::Left);
    assert_eq!(app.rows.len(), 1);
    assert!(app.requests.is_empty());
}

#[test]
fn filtered_tree_refresh_replays_pages_and_restores_identity_or_position() {
    let mut app = ready();
    app.project(PROJECT.into());
    let row = |id: &str| {
        let mut row = json!({"parent":null,"id":id});
        task_summary(&mut row, PROJECT);
        row
    };
    respond(&mut app, json!({"items":[row("A")]}));
    app.filter_tree(json!({"text":"shared"}));
    respond(&mut app, json!({"items":[row("A")],"next_cursor":"old"}));
    app.move_by(1);
    assert_eq!(app.selected()["title"], "Load more");
    app.arrow(true).unwrap();
    respond(&mut app, json!({"items":[row("B"),row("C")]}));
    app.move_by(1);
    assert_eq!(app.selected(), row("C"));
    // Keep C when its position changes in the refreshed pages.
    app.refresh_tree();
    respond(&mut app, json!({"items":[row("A")],"next_cursor":"fresh"}));
    let (read, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], "fresh");
    app.accept(read, Ok(tasks_reply(json!({"items":[row("C"),row("D")]}))));
    assert_eq!(app.selected(), row("C"));
    // C has left the filter. Prefer the surviving row in its former position.
    app.refresh_tree();
    respond(&mut app, json!({"items":[row("A")],"next_cursor":"new"}));
    respond(&mut app, json!({"items":[row("D"),row("E")]}));
    assert_eq!(app.selected(), row("D"));
}

#[test]
fn tree_switch_discards_inflight_children_and_validates_new_parent_identity() {
    let mut app = ready();
    let root = json!("A");
    app.project(PROJECT.into());
    respond(&mut app, json!({"items":[{"id":root,"has_children":true}]}));
    let (old, _) = take_tool(&mut app, "task_list");
    app.project("/work/Beta".into());
    let (new, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["project"], "/work/Beta");
    app.accept(
        old,
        Ok(tasks_reply(
            json!({"items":[{"project":PROJECT,"parent":root,"id":"OLD","title":"old project"}]}),
        )),
    );
    assert!(app.rows.is_empty());
    assert!(app.view_error().is_none());
    app.accept(
        new,
        Ok(tasks_reply(
            json!({"unavailable":[],"items":[{"id":root,"has_children":true}]}),
        )),
    );
    respond(&mut app, json!({"items":[{"parent":"B","id":"S"}]}));
    assert!(
        app.view_error()
            .unwrap_or_default()
            .contains("Different parent")
    );
    assert_eq!(app.selected()["id"], root);
}

#[test]
fn folded_page_advances_until_visible_and_keeps_selection() {
    let mut app = workspace_tasks();
    let row = |id: &str, parent: Option<&str>| json!({"project":PROJECT,"id":id,"parent":parent});
    respond(
        &mut app,
        json!({"items":[row("A",None),row("B",Some("A"))],"next_cursor":"first"}),
    );
    app.fold_loaded_tree(false);
    press(&mut app, KeyCode::Char(']'));
    respond(
        &mut app,
        json!({"items":[row("C",Some("A"))],"next_cursor":"second"}),
    );
    assert!(!app.requests.is_empty());
    respond(&mut app, json!({"items":[row("D",None)]}));
    assert_eq!(app.selected()["id"], "A");
    assert_eq!(app.rows[1]["id"], "D");
}

#[test]
fn workspace_tasks_can_continue_after_empty_projects() {
    let mut app = workspace_tasks();
    empty_pages_until_manual_read(&mut app, "task_list", json!({"items":[]}));
    assert!(render(&mut app, 80, 24).0.contains("Load more"));
    press(&mut app, KeyCode::Enter);
    assert!(!app.requests.is_empty());
    assert_eq!(take_tool(&mut app, "task_list").1["cursor"], "15");
}

#[test]
fn workspace_task_headings_count_loaded_descendants_and_mark_the_continuing_project() {
    let mut app = workspace_tasks();
    respond(
        &mut app,
        json!({"items":[
        {"project":PROJECT,"id":"T1"},
        {"project":PROJECT,"id":"T2","parent":"T1"}
    ],"next_cursor":"next","next_project":PROJECT}),
    );
    app.fold_loaded_tree(false);
    assert_eq!(app.rows.len(), 1);
    let screen = render(&mut app, 120, 40).0;
    assert!(screen.contains("2+ shown · open"), "{screen}");
    press(&mut app, KeyCode::Char(']'));
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"T3"}],
        "next_cursor":"boundary","next_project":"/work/Beta"}),
    );
    let screen = render(&mut app, 120, 40).0;
    assert!(screen.contains("3 shown · open"), "{screen}");
}

#[test]
fn workspace_tasks_continue_and_retry() {
    let mut app = workspace_tasks();
    let first =
        json!({"items":[{"project":PROJECT,"id":"A","title":"First"}],"next_cursor":"next"});
    respond(&mut app, first.clone());
    press(&mut app, KeyCode::End);
    assert!(render(&mut app, 80, 24).0.contains("Load more"));
    press(&mut app, KeyCode::Enter);
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(service_failure("cursor_stale", "changed")));
    app.refresh_if_changed();
    let status = app.overview.as_ref().unwrap().status.clone();
    overview_reply(&mut app, status, vec![]);
    respond(&mut app, first);
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"B","title":"Second"}]}),
    );
    assert_eq!(app.rows.len(), 2);
    assert_eq!(app.selected()["id"], "B");
    assert!(!render(&mut app, 80, 24).0.contains("Load more"));
}

#[test]
fn all_tasks_keeps_identity_and_status_with_a_wide_project_name() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('4'));
    let project = format!("/work/{}", "東京🚢".repeat(30));
    respond(
        &mut app,
        json!({"items":[{"project":project,"id":"T1","title":"Verify harbour lights","status":"in-progress"}]}),
    );
    for width in [50, 80] {
        let (screen, _) = render(&mut app, width, 24);
        assert!(
            screen
                .lines()
                .any(|line| line.contains("…") && line.contains("1 shown"))
                && screen.lines().any(|line| line.contains("T1")
                    && line.contains("Verify")
                    && line.contains("In progress")),
            "{screen}"
        );
    }
}

#[test]
fn project_tree_uses_text_markers_for_attention() {
    let mut app = ready();
    app.project(PROJECT.into());
    respond(
        &mut app,
        json!({"items":[
            {"id":"ALP-T-1","title":"Review","status":"planned"},
            {"id":"ALP-T-2","title":"Inspect","status":"blocked","needs_input":true,
             "severity":"high","blocking":true,"blocks":["ALP-T-3"],"blocks_count":1}
        ]}),
    );
    let screen = render(&mut app, 80, 24).0;
    let row = screen
        .lines()
        .find(|line| line.contains("ALP-T-2"))
        .unwrap();
    assert!(row.contains("■ Blocked"), "{row}");
    assert!(
        row.contains("High") && !row.trim_start().starts_with('!'),
        "{row}"
    );
}

#[test]
fn tree_keeps_severity_before_blocks() {
    let mut app = ready();
    app.rows = vec![
        json!({"project":PROJECT,"id":"HARBOR-D-7","title":"Replace the harbour power feed",
        "type":"defect","status":"blocked","severity":"high","blocking":true,
        "blocks":["HARBOR-T-100","HARBOR-T-101","HARBOR-T-102"],"blocks_count":3}),
    ];
    let screen = render(&mut app, 92, 24).0;
    let row = list_part(&screen, "HARBOR-D-7");
    assert!(row.contains("High") && !row.contains("Blocks"), "{row}");
}

#[test]
fn project_tree_keeps_ids_status_and_frame_05_title() {
    let mut app = ready();
    app.project(PROJECT.to_owned());
    let title = "Lantern rotation drifts";
    respond(&mut app, json!({"items":[]}));
    app.rows = vec![json!({"project":PROJECT,"id":"BCN-D-7","title":title,
        "type":"defect","status":"blocked","severity":"high","depth":1,
        "blocking":true,"blocks":["BCN-S-5"],"blocks_count":1})];

    for width in 60..=160 {
        let height = if width == 120 { 40 } else { 24 };
        let screen = render(&mut app, width, height).0;
        let row = screen
            .lines()
            .find(|line| line.contains("▌") && line.contains("BCN-D-7"))
            .unwrap_or_else(|| panic!("{width}: {screen}"));
        assert!(row.contains("■ Blocked"), "{width}: {row}");
        if matches!(width, 80 | 120) {
            assert!(row.contains(title), "{width}: {row}");
        }
        if width == 80 {
            assert!(row.contains("High") && !row.contains("Blocks"), "{row}");
        }
        if width == 160 {
            assert!(
                row.find("High").unwrap() < row.find("Blocks BCN-S-5").unwrap(),
                "{row}"
            );
        }
    }
}

#[test]
fn project_tree_footer_counts_loaded_rows_in_the_active_segment() {
    let mut app = ready();
    app.project(PROJECT.to_owned());
    for ((_, segment, command), total) in app::TASK_SEGMENTS.into_iter().zip([46, 50, 19]) {
        if segment != crate::tui::app::TaskFilter::Current {
            let (_, hits) = render(&mut app, 120, 40);
            let (_, hit) = hits
                .into_iter()
                .find(|(_, hit)| matches!(hit,Hit::Cmd(cmd) if *cmd==command))
                .unwrap();
            handle_hit(&mut app, hit).unwrap();
        }
        assert!(app.loc.view == View::Tree(segment), "{command:?}");
        let mut rows: Vec<_> = (1..=total)
            .map(|n| json!({"id":format!("BCN-T-{n}"),"title":"Check the lights","status":"planned"}))
            .collect();
        rows[0]["assignee"] = "Harbour engineer".into();
        respond(&mut app, json!({"items": rows}));
        let screen = render(&mut app, 80, 24).0;
        let footer = footer_row(&screen);
        assert!(
            footer.contains(&format!("1/{total}")),
            "{command:?}: {screen}"
        );
    }
}

#[test]
fn project_tree_packs_markers_as_in_frame_05() {
    let mut app = ready();
    app.project(PROJECT.to_owned());
    respond(&mut app, json!({"items":[]}));
    app.rows = vec![
        json!({"project":PROJECT,"id":"BCN-D-7","title":"Lantern rotation drifts","depth":1,
            "type":"defect","status":"blocked","severity":"high","blocking":true,
            "blocks":["BCN-S-5"],"blocks_count":1}),
        json!({"project":PROJECT,"id":"BCN-D-9","title":"Replace the harbour power feed","depth":0,
            "type":"defect","status":"planned","severity":"medium","blocking":true,"has_children":true,"assignee":"Electrician",
            "blocks":["BCN-T-10","BCN-T-11","BCN-T-12"],"blocks_count":5}),
        json!({"id":"BCN-D-15","title":"Approve the feed shutdown","depth":2,
            "type":"defect","status":"blocked","severity":"critical","blocking":true,"blocks_count":0}),
        json!({"id":"BCN-T-10","title":"Rewire berth 1","depth":3,"status":"in-progress","needs_input":true}),
        json!({"id":"BCN-T-8","title":"Order spare lantern parts","depth":1,"status":"planned"}),
    ];
    app.request_page_details();
    let requests = std::mem::take(&mut app.requests);
    let (preview, _) = requests
        .iter()
        .find(|(_, query)| matches!(query, Query::RowPreview { blocked: true, .. }))
        .unwrap();
    app.accept(
        *preview,
        Ok(Reply::Data(
            json!({"reason":"Waiting for the replacement motor.",
        "blocked_at":"1970-01-01T00:00:00Z"}),
        )),
    );
    app.overview.as_mut().unwrap().status["decisions_open"] =
        json!([{"project":PROJECT,"title":"Choose","id":"Q1"}]);
    for (width, height, list_width) in [(80, 24, 80), (100, 40, 61), (120, 40, 79), (160, 40, 106)]
    {
        for selected in [0, 1] {
            app.loc.index = selected;
            let (screen, hits) = render(&mut app, width, height);
            let lines: Vec<_> = screen.lines().collect();
            let rows: Vec<_> = hits
                .iter()
                .filter_map(|(rect, hit)| matches!(hit, Hit::Open(_)).then_some(*rect))
                .collect();
            assert_eq!(rows.len(), app.rows.len(), "{screen}");
            let list_x = 0;
            for row in &rows {
                assert_eq!(row.height, 1, "{screen}");
                let marker = 2;
                assert_eq!(
                    (row.x, row.width),
                    (list_x + marker, list_width - marker),
                    "{screen}"
                );
            }
            let line = |y| {
                lines[usize::from(y)]
                    .chars()
                    .skip(usize::from(list_x))
                    .take(usize::from(list_width))
                    .collect::<String>()
            };
            for (index, pair) in rows.windows(2).enumerate() {
                assert_eq!(
                    pair[1].y - pair[0].y,
                    1,
                    "{width} columns, selection {selected}, row {index}\n{screen}"
                );
            }
            let last = *rows.last().unwrap();
            assert!(line(last.y + 1).trim().is_empty(), "{screen}");
            let rows = <[Rect; 5]>::try_from(rows).unwrap();
            let [defect, many, parent, needs, plain] = rows.map(|rect| line(rect.y));
            for (row, id) in [&defect, &many, &parent, &needs, &plain]
                .into_iter()
                .zip(["BCN-D-7", "BCN-D-9", "BCN-D-15", "BCN-T-10", "BCN-T-8"])
            {
                assert!(row.split_whitespace().any(|word| word == id), "{row}");
            }
            if selected == 1 {
                println!("{width} columns, {list_width}-cell list");
                for index in [0, 1, 2, 4] {
                    println!("|{}|", lines[usize::from(rows[index].y)]);
                }
            }
            let defect = defect.replacen(theme::SELECTION_BAR, " ", 1);
            assert!(
                defect.contains("BCN-D-7 ◌ Lantern rotation drifts")
                    && defect.trim_end().ends_with("Blocked"),
                "{defect}"
            );
            assert!(
                plain.contains("BCN-T-8 ◌ Order spare lantern parts")
                    && plain.trim_end().ends_with("Planned"),
                "{plain}"
            );
            let column = |row: &str, word: &str| row.find(word).map(|at| row[..at].chars().count());
            assert_eq!(
                column(&needs, "In progress"),
                column(&defect, "■ Blocked"),
                "{needs}"
            );
            assert!(needs.trim_end().ends_with("In progress"));
            assert!(
                many.contains("Medium") && parent.contains("Critical"),
                "{screen}"
            );
            assert!(screen.contains("PREVIEW ·"), "{screen}");
            if selected == 0 && width >= 100 {
                assert!(screen.contains("replacement motor"), "{screen}");
            }
            if width >= 100 {
                assert!(screen.contains("ALPHA STATUS"));

                assert_eq!(
                    lines[usize::from(last.y)]
                        .chars()
                        .nth(usize::from(last.right())),
                    Some('│'),
                    "{screen}"
                );
            } else {
                assert_eq!(last.right(), width, "{screen}");
            }
            assert_eq!(screen.matches(theme::SELECTION_BAR).count(), 1);
            for (rect, hit) in hits {
                if matches!(hit, Hit::Open(_) | Hit::TreeToggle(_)) {
                    assert!(rect.bottom() < height && rect.right() <= last.right());
                }
            }
        }
    }
    for width in [99, 100, 120] {
        let (screen, _) = render(&mut app, width, 40);
        assert!(screen.contains("All Projects"));
        key(
            &mut app,
            KeyEvent::new(KeyCode::Char('P'), KeyModifiers::NONE),
        )
        .unwrap();
        assert!(app.project_popup());
        assert!(render(&mut app, width, 40).0.contains("All projects"));
        press(&mut app, KeyCode::Esc);
    }
}

#[test]
fn project_text_filter_dims_context_and_x_clears_both_task_pages() {
    let mut app = ready();
    app.project(PROJECT.to_owned());
    let root = json!({"project":PROJECT,"id":"BCN-T-3","title":"Release the harbour beacon","status":"in-progress"});
    let match_row = json!({"project":PROJECT,"parent":"BCN-T-3","id":"BCN-D-7","title":"Lantern rotation drifts","status":"blocked"});
    respond(&mut app, json!({"items":[root]}));
    press(&mut app, KeyCode::Char('f'));
    paste(&mut app, "lantern");
    control(&mut app, 's');
    let (request, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["text"], "lantern");
    let mut context = root;
    context["context"] = true.into();
    let other_match = json!({"project":PROJECT,"parent":"BCN-T-3","id":"BCN-T-8","title":"Order spare lantern parts","status":"planned"});
    app.accept(
        request,
        Ok(tasks_reply(
            json!({"items":[context,match_row,other_match]}),
        )),
    );
    assert_eq!(app.rows[0]["context"], true);
    assert_eq!(app.rows[1]["parent"], app.rows[0]["id"]);
    assert_ne!(app.rows[1]["context"], true);
    assert_eq!(app.selected()["id"], "BCN-D-7");
    press(&mut app, KeyCode::End);
    assert_eq!(app.selected()["id"], "BCN-T-8");
    let (buf, _) = render_buffer(&mut app, 80, 24, jiff::Timestamp::UNIX_EPOCH);
    let screen = render(&mut app, 80, 24).0;
    let footer = footer_row(&screen);
    assert!(
        footer.contains("Enter open")
            && footer.contains("ancestors dimmed")
            && footer.contains("/ search")
            && footer.contains("? keys"),
        "{screen}"
    );
    for (title, dimmed) in [
        ("Release the harbour beacon", true),
        ("Lantern rotation drifts", false),
    ] {
        let cells = buf
            .content
            .chunks(80)
            .find_map(|row| {
                let line: String = row.iter().map(|cell| cell.symbol()).collect();
                let start = line[..line.find(title)?].chars().count();
                Some(&row[start..start + title.len()])
            })
            .unwrap();
        assert!(
            cells
                .iter()
                .all(|cell| cell.modifier.contains(ratatui::style::Modifier::DIM) == dimmed),
            "{title}"
        );
    }
    press(&mut app, KeyCode::Char('X'));
    assert!(!app.filters_active());
    let unchanged = app.requests.len();
    press(&mut app, KeyCode::Char('x'));
    assert_eq!(app.requests.len(), unchanged + 1);
    assert!(matches!(
        app.requests.last().expect("archive preflight").1,
        Query::TaskWriteDetails {
            write: TaskWriteRequest::Form(form::TaskWrite::Archive),
            ..
        }
    ));

    press(&mut app, KeyCode::Char('f'));
    paste(&mut app, "no matching text");
    control(&mut app, 's');
    respond(&mut app, json!({"items":[]}));
    assert!(
        render(&mut app, 80, 24)
            .0
            .contains("No tasks match this filter.")
    );
    press(&mut app, KeyCode::Char('X'));

    workspace_task_filter(&mut app);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);
    for _ in 0..3 {
        press(&mut app, KeyCode::Right);
    }
    press(&mut app, KeyCode::Tab);
    for _ in 0..3 {
        press(&mut app, KeyCode::Right);
    }
    control(&mut app, 's');
    let (_, query) = app.requests.last().unwrap();
    assert!(
        matches!(query, Query::Operation{args,..} if args["type"] == "defect"
        && args["status"] == "blocked" && args["tree_context"] == true)
    );
    respond(&mut app, json!({"items":[context, match_row]}));
    let screen = render(&mut app, 80, 24).0;
    assert!(footer_row(&screen).contains("Enter open"), "{screen}");
    assert!(screen.contains("Defect, Blocked"), "{screen}");
    press(&mut app, KeyCode::Char('X'));
    assert!(!app.filters_active());
    assert!(
        matches!(&app.requests.last().unwrap().1, Query::Operation{args,..} if args.get("type").is_none())
    );
    let unchanged = app.requests.len();
    press(&mut app, KeyCode::Char('X'));
    assert_eq!(app.requests.len(), unchanged);
}

#[test]
fn the_project_task_filters_form_has_text_tags_and_four_choices() {
    let mut app = ready();
    app.project(PROJECT.to_owned());
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('f'));
    let screen = render(&mut app, 100, 30).0;
    for label in ["Text", "Tags", "Type", "Status", "Flow", "Level"] {
        assert!(screen.contains(label), "{label}\n{screen}");
    }
    assert!(
        screen.contains("Top-level only") || screen.contains("Any"),
        "{screen}"
    );
    paste(&mut app, "lamp");
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Right);
    control(&mut app, 's');
    let (_, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["project"], PROJECT);
    assert_eq!(
        (args["text"].as_str(), args["type"].as_str()),
        (Some("lamp"), Some("task"))
    );
    assert_eq!(args["tree_context"], true);
    assert!(app.filters_active());
    let screen = render(&mut app, 100, 30).0;
    assert!(screen.contains("lamp, Task"), "{screen}");
    press(&mut app, KeyCode::Char('X'));
    assert!(!app.filters_active());
}

#[test]
fn workspace_groups_duplicate_task_ids_and_links_them_to_their_project() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('4'));
    let rows = [("/work/ATL", "Chart the approach channel"), ("/work/ATL2", "Rebuild the outer breakwater")]
        .map(|(project, title)| json!({"project":project,"id":"ATL-T-1","title":title,"status":"planned"}));
    respond(&mut app, json!({"items":rows}));
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let screen = render(&mut app, width, height).0;
        assert_eq!(
            screen
                .lines()
                .filter(|l| l.contains("ATL-T-1") && l.contains("Planned") && !l.contains("○"))
                .count(),
            2,
            "{screen}"
        );
        assert!(
            screen.contains("ATL2    1 shown") && screen.contains("ATL    1 shown"),
            "{screen}"
        );
        assert_eq!(screen.matches(theme::SELECTION_BAR).count(), 1);
    }
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Enter);
    assert!(
        matches!(&app.requests.last().unwrap().1, Query::Task {project, id, ..}
        if project == "/work/ATL2" && id == "ATL-T-1")
    );
}

#[test]
fn review_tree_draw_preserves_status() {
    let mut app = ready();
    app.status = "Preserve filtered task status".into();
    let status = app.status.clone();
    render(&mut app, 120, 40);
    assert_eq!(app.status, status);
}
#[test]
fn four_without_project_opens_all_tasks() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(&mut app, json!({"projects":[]}), vec![]);
    let input = Event::Key(KeyEvent::new(KeyCode::Char('4'), KeyModifiers::NONE));
    if let Err(err) = event(&mut app, input, &vec![]) {
        app.error(format!("{err:#}"));
    }
    assert!(matches!(app.loc.view, View::AllTasks(_)));
    assert!(app.view_error().is_none());
}

#[test]
fn recheck_loaded_project() {
    let mut app = App::new(Start::Project(PROJECT.into()), jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":11}],"counts":{"attention":11,"open_decisions":11,"blocked":0}}),
        vec![],
    );
    respond(
        &mut app,
        json!({"items":[{"id":"BCN-T-3","title":"Release the harbour beacon","has_children":true,"needs_input":true,"status":"in-progress"}]}),
    );
    respond(
        &mut app,
        json!({"items":[{"id":"BCN-M-4","parent":"BCN-T-3","title":"Commission the lantern"}]}),
    );
    app.request_page_details();
    let id = app
        .requests
        .iter()
        .find(|(_, q)| matches!(q, Query::RowPreview { .. }))
        .unwrap()
        .0;
    app.accept(
        id,
        Ok(Reply::Data(
            json!({"next":"Verify the light sequence.","decisions":11}),
        )),
    );
    let screen = render(&mut app, 80, 24).0;
    assert!(
        screen.contains("Verify the light sequence.")
            && screen.contains("1/2")
            && screen.contains("Commission the lantern"),
        "{screen}"
    );
}
#[test]
fn tree_left_during_refresh_follows_current_parent() {
    let (mut app, id, mut roots, children) = start_tree_refresh(false);
    app.move_by(1);
    assert_tree_selection(&mut app, "D", "Sibling");
    press(&mut app, KeyCode::Left);
    assert_tree_selection(&mut app, "A", "Child");
    roots["items"]
        .as_array_mut()
        .unwrap()
        .insert(0, json!({"id":"X"}));
    app.accept(id, Ok(tasks_reply(roots)));
    respond(&mut app, children);
    assert_tree_selection(&mut app, "A", "Child");
}
#[test]
fn tree_collapse_during_refresh_preserves_parent() {
    let (mut app, id, mut roots, _) = start_tree_refresh(false);
    app.move_by(-1);
    press(&mut app, KeyCode::Left);
    assert_tree_selection(&mut app, "A", "Parent");
    assert!(!render(&mut app, 120, 40).0.contains("Sibling"));
    roots["items"]
        .as_array_mut()
        .unwrap()
        .insert(0, json!({"id":"X"}));
    app.accept(id, Ok(tasks_reply(roots)));
    assert_tree_selection(&mut app, "A", "Parent");
    assert!(!render(&mut app, 120, 40).0.contains("Sibling"));
}
#[test]
fn tree_tab_return_shows_previous_children_during_refresh() {
    let (mut app, id, roots, children) = start_tree_refresh(false);
    press(&mut app, KeyCode::Tab);
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::BackTab);
    assert_tree_selection(&mut app, "C", "Child");
    app.accept(id, Ok(tasks_reply(roots.clone())));
    respond(&mut app, roots);
    respond(&mut app, children);
    assert_tree_selection(&mut app, "C", "Child");
}
#[test]
fn tree_load_more_during_refresh_replays_requested_page() {
    for key in [KeyCode::Enter, KeyCode::Right] {
        let (mut app, id, roots, children) = start_tree_refresh(true);
        app.move_by(30);
        assert!(render(&mut app, 80, 24).0.contains("Load more"));
        press(&mut app, key);
        assert!(render(&mut app, 80, 24).0.contains("Loading"));
        app.accept(id, Ok(tasks_reply(roots)));
        finish_pages(&mut app, children);
        assert_tree_selection(&mut app, "E31", "Extra");
        assert_eq!(
            app.rows.iter().filter(|row| row["parent"] == "A").count(),
            35
        );
    }
}
#[test]
fn tree_expansion_during_refresh_loads_visible_children() {
    let (mut app, id, roots, children) = start_tree_refresh(false);
    app.move_by(2);
    press(&mut app, KeyCode::Right);
    let extra = json!({"unavailable":[],"items":[{"id":"E","title":"Extra","parent":"B"}]});
    assert_tree_selection(&mut app, "B", "Closed");
    app.accept(id, Ok(tasks_reply(roots)));
    respond(&mut app, children);
    let (request, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["parent"], "B");
    app.accept(request, Ok(tasks_reply(extra)));

    assert_tree_selection(&mut app, "B", "Extra");
}
#[test]
fn band2_shows_segments_and_only_active_task_filters() {
    let mut app = ready();
    let screen = render(&mut app, 80, 24).0;
    let bar = screen.lines().nth(1).unwrap();
    assert!(
        bar.contains("Open  All  Archived") && !bar.contains("f filter"),
        "{screen}"
    );
    app.loc.owner = json!({"text":"beacon"});
    let screen = render(&mut app, 80, 24).0;
    assert!(
        screen.lines().nth(1).unwrap().contains("beacon"),
        "{screen}"
    );
}
#[test]
fn initial_expanded_branches_appear_together() {
    let mut app = App::new(Start::Project(PROJECT.into()), jiff::tz::TimeZone::UTC);
    empty_project_overview(&mut app);
    respond(
        &mut app,
        json!({"items":[{"id":"A","has_children":true},{"id":"B","has_children":true}]}),
    );
    respond(
        &mut app,
        json!({"items":[{"id":"C","parent":"A","title":"Child"}]}),
    );
    assert!(
        !render(&mut app, 120, 40).0.contains("Child"),
        "first expanded branch drawn alone"
    );
    respond(
        &mut app,
        json!({"items":[{"id":"D","parent":"B","title":"Sibling"}]}),
    );
    assert_tree_selection(&mut app, "A", "Child");
    assert_tree_selection(&mut app, "A", "Sibling");
}
#[test]
fn regression_enter_during_build() {
    during_build(KeyCode::Enter)
}
#[test]
fn regression_right_during_build() {
    during_build(KeyCode::Right)
}
#[test]
fn tree_resume_after_inspector() {
    interrupted_tree(false, inspect_parent);
}

#[test]
fn tree_resume_after_search() {
    interrupted_tree(false, |app| {
        press(app, KeyCode::Char('/'));
        assert!(app.search.is_some());
        press(app, KeyCode::Esc);
    });
}

#[test]
fn tree_resume_after_form() {
    interrupted_tree(false, |app| {
        press(app, KeyCode::Char('N'));
        assert!(matches!(app.mode, Mode::Form(_)));
        press(app, KeyCode::Esc);
    });
}

#[test]
fn tree_resume_after_edit_preflight() {
    interrupted_tree(false, |app| {
        press(app, KeyCode::Enter);
        app.write_on_task(form::TaskWrite::Edit).unwrap();
        respond_to_edit(
            app,
            json!({"id":"A","type":"task","title":"Parent","revision":2}),
        );
        assert!(matches!(app.mode, Mode::Form(_)));
        press(app, KeyCode::Esc);
        press(app, KeyCode::Esc);
    });
}

#[test]
fn tree_resume_after_search_result() {
    interrupted_tree(false, |app| {
        find(app, "Parent");
        respond(
            app,
            json!({"items":[{"project":PROJECT,"task_id":"A","task_title":"Parent","task_type":"task","field":"title"}]}),
        );
        press(app, KeyCode::Enter);
        assert!(app.inspector.is_some());
        press(app, KeyCode::Esc);
        assert!(app.search.is_some());
        press(app, KeyCode::Esc);
    });
}

#[test]
fn tree_resume_after_clearing_filter() {
    interrupted_tree(true, inspect_parent);
}

#[test]
fn tree_resume_after_idle_refusal() {
    let (mut app, roots, children) = idle_pages();
    refuse_page(&mut app);
    respond(&mut app, roots.clone());
    app.loc.index = 0;
    interrupt_branch(&mut app, inspect_parent, roots, children);
    let (id, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], "cursor");
    app.accept(
        id,
        Ok(tasks_reply(
            json!({"unavailable":[],"items":[{"id":"E31","parent":"A"}],"next_cursor":"next"}),
        )),
    );
    assert_eq!(app.rows[31]["id"], "E31");
    check_tree_controls(&mut app, "next");
}

#[test]
fn loading_tree_ignores_enter_until_archived_reply() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('V'));
    let (read, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["view"], "archived");
    assert_tree_loading(&mut app, "Inspect source");
    press(&mut app, KeyCode::Enter);
    assert_no_tree_action(&app);

    let archived = json!({"id":"Z","title":"Old record","archived":true});
    app.accept(
        read,
        Ok(tasks_reply(json!({"unavailable":[],"items":[archived]}))),
    );
    assert_tree_selection(&mut app, "Z", "Old record");
    assert!(app.requests.is_empty());
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.top_layer(), Layer::Task);
    assert!(matches!(app.requests.as_slice(), [(_, Query::Task { id, .. })] if id == "Z"));
}

#[test]
fn loading_tree_ignores_actions() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('V'));
    take_tool(&mut app, "task_list");
    press(&mut app, KeyCode::Char('a'));
    assert_no_tree_action(&app);
}

#[test]
fn loading_tree_ignores_click_on_previous_row() {
    let mut app = ready();
    let row = render(&mut app, 120, 40)
        .1
        .into_iter()
        .find(|(_, hit)| matches!(hit, Hit::Open(0)))
        .unwrap()
        .0;
    press(&mut app, KeyCode::Char('V'));
    take_tool(&mut app, "task_list");
    let (_, hits) = render(&mut app, 120, 40);
    mouse(
        &mut app,
        &hits,
        row,
        MouseEventKind::Down(MouseButton::Left),
    );
    assert_no_tree_action(&app);
}

#[test]
fn loading_tree_ignores_enter_after_filter_change() {
    let mut app = ready();
    app.filter_tree(json!({"text":"other"}));
    let (read, _) = take_tool(&mut app, "task_list");
    press(&mut app, KeyCode::Enter);
    assert_no_tree_action(&app);
    app.accept(read, Ok(tasks_reply(json!({"items":[{"id":"B"}]}))));

    press(&mut app, KeyCode::Char('V'));
    respond(
        &mut app,
        json!({"items":[{"id":"Z","archived":true,"title":"Archived pier"}]}),
    );
    assert_eq!(app.selected()["title"], "Archived pier");
    app.filter_tree(json!({}));
    take_tool(&mut app, "task_list");
    assert_tree_loading(&mut app, "Inspect source");
    assert_tree_loading(&mut app, "Archived pier");
    press(&mut app, KeyCode::Enter);
    assert_no_tree_action(&app);
}

#[test]
fn tree_resume_open_to_archived() {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::Tasks(
        app::TaskFilter::Archived,
    )))
    .unwrap();
    assert_tree_loading(&mut app, "Inspect source");
}

#[test]
fn tree_resume_archived_to_open() {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::Tasks(
        app::TaskFilter::Archived,
    )))
    .unwrap();
    respond(
        &mut app,
        json!({"items":[{"id":"Z","title":"Old record","archived":true}]}),
    );
    assert_tree_selection(&mut app, "Z", "Old record");
    app.activate(Command::Navigate(Navigation::Tasks(
        app::TaskFilter::Current,
    )))
    .unwrap();
    assert_tree_loading(&mut app, "Old record");
}

#[test]
fn tree_resume_unexpected_reply() {
    let mut app = ready();
    app.refresh_tree();
    let (id, _) = take_tool(&mut app, "task_list");
    app.accept(id, Ok(Reply::TaskWriteDetails(TaskWriteDetails::default())));
    assert!(app.view_error().is_some() && app.tree.dirty);
}

#[test]
fn tree_resume_text_change() {
    let mut app = ready();
    app.filter_tree(json!({"text":"other"}));
    assert_tree_loading(&mut app, "Inspect source");
    respond(
        &mut app,
        json!({"items":[{"id":"B","title":"Another match"}]}),
    );
    assert!(render(&mut app, 120, 40).0.contains("Another match"));
    app.activate(Command::Navigate(Navigation::Tasks(
        app::TaskFilter::Archived,
    )))
    .unwrap();
    assert_tree_loading(&mut app, "Another match");
    respond(
        &mut app,
        json!({"items":[{"id":"C","title":"Another archive"}]}),
    );
    assert!(render(&mut app, 120, 40).0.contains("Another archive"));
    app.filter_tree(json!({"text":"next"}));
    assert_tree_loading(&mut app, "Another archive");
}

#[test]
fn regression_idle_stale() {
    let (mut app, roots, children) = idle_pages();
    refuse_page(&mut app);
    assert!(app.view_error().is_none(), "{:?}", app.view_error());
    respond(&mut app, roots);
    finish_pages(&mut app, children);
    assert_tree_selection(&mut app, "E31", "Extra");
}
#[test]
fn regression_change_after_more() {
    let (mut app, roots, children) = idle_pages();
    let (id, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], "cursor");
    page_change(&mut app, 4);
    app.accept(id, Err(service_failure("cursor_stale", "project changed")));
    app.refresh_if_changed();
    assert!(app.view_error().is_none(), "{:?}", app.view_error());
    assert!(
        matches!(app.requests.last(), Some((_, Query::Operation { .. }))),
        "missing rebuild"
    );
    respond(&mut app, roots.clone());
    finish_pages(&mut app, children.clone());
    app.refresh_if_changed();
    empty_project_overview(&mut app);
    respond(&mut app, roots);
    finish_pages(&mut app, children);
    assert_tree_selection(&mut app, "E31", "Extra");
    assert!(app.requests.is_empty());
}
#[test]
fn regression_continuous_changes() {
    let (mut app, mut roots, children) = idle_pages();
    respond(&mut app, json!({"items":[{"parent":"A","id":"E31"}]}));
    let visible = app.rows.clone();
    for generation in 4..9 {
        page_change(&mut app, generation);
        burst_overview(&mut app, generation);
        roots["items"][0]["title"] = json!(format!("version {generation}"));
        respond(&mut app, roots.clone());
        respond(&mut app, children.clone());
        refuse_page(&mut app);
        app.refresh_if_changed();
        assert!(app.requests.is_empty());
        assert!(app.view_error().is_none());
        assert_eq!(app.rows, visible);
        assert_eq!(app.selected()["id"], "E31");
    }
    app.idle_tick();
    app.refresh_if_changed();
    respond(&mut app, roots.clone());
    finish_pages(&mut app, children);
    assert_eq!(app.rows[0]["title"], roots["items"][0]["title"]);
    assert_eq!(app.selected()["id"], "E31");
    assert!(app.requests.is_empty());
}
#[test]
fn regression_clear_filter() {
    let (mut app, id, mut roots, children) = start_tree_refresh(false);
    app.accept(id, Ok(tasks_reply(roots.clone())));
    respond(&mut app, children.clone());
    app.filter_tree(json!({"text":"Parent"}));
    respond(&mut app, roots.clone());
    page_change(&mut app, 4);
    empty_project_overview(&mut app);
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('X'));
    assert!(!app.requests.is_empty(), "no request after X");
    roots["items"][0]["title"] = json!("Renamed");
    respond(&mut app, roots);
    respond(&mut app, children);
    assert!(render(&mut app, 120, 40).0.contains("Renamed"));
}

#[test]
fn regression_page_identity_without_press() {
    let (mut app, id, roots, mut children) = start_tree_refresh(true);
    app.move_by(30);
    app.accept(id, Ok(tasks_reply(roots)));
    children["items"]
        .as_array_mut()
        .unwrap()
        .insert(0, json!({"id":"New","parent":"A"}));
    respond(&mut app, children);
    assert_eq!(app.selected()["page_owner"], "A", "{}", app.selected());
}
#[test]
fn regression_segment_swap() {
    let (mut app, id, roots, children) = start_tree_refresh(false);
    app.accept(id, Ok(tasks_reply(roots.clone())));
    respond(&mut app, children.clone());
    app.activate(Command::Navigate(Navigation::Tasks(app::TaskFilter::All)))
        .unwrap();
    assert!(app.rows.is_empty() && app.selected().is_null());
    let (read, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["view"], "all");
    app.accept(read, Ok(tasks_reply(roots)));
    assert!(app.rows.is_empty() && app.selected().is_null());
    respond(&mut app, children);
    assert_tree_selection(&mut app, "C", "Child");
}
#[test]
fn regression_changes_during_every_reply() {
    let (mut app, id, mut roots, children) = start_tree_refresh(true);
    app.move_by(30);
    press(&mut app, KeyCode::Enter);
    app.move_by(-1);
    app.accept(id, Ok(tasks_reply(roots.clone())));
    finish_pages(&mut app, children.clone());
    for step in 0..20 {
        for second in 0..2 {
            page_change(&mut app, 4 + step * 2 + second);
        }
        assert_eq!(app.requests.len(), 1);
        match step % 4 {
            0 => overview_reply(
                &mut app,
                json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
                vec![],
            ),
            1 => {
                roots["items"][0]["title"] = json!(format!("version {step}"));
                respond(&mut app, roots.clone());
            }
            2 => respond(&mut app, children.clone()),
            _ => {
                let (read, args) = take_tool(&mut app, "task_list");
                assert_eq!(args["cursor"], "cursor");
                app.accept(
                    read,
                    Ok(tasks_reply(
                        json!({"unavailable":[],"items":[{"parent":"A","id":"E31"}]}),
                    )),
                );
                assert_eq!(app.rows[0]["title"], roots["items"][0]["title"]);
            }
        }
        assert_eq!(app.selected()["id"], "C30");
    }
    empty_project_overview(&mut app);
    respond(&mut app, roots);
    finish_pages(&mut app, children);
    assert!(app.requests.is_empty());
}

#[test]
fn regression_expansion_identity_on_status_change() {
    let (mut app, id, mut roots, children) = start_tree_refresh(false);
    roots["items"][0]["status"] = json!("closed");
    app.accept(id, Ok(tasks_reply(roots)));
    assert_eq!(app.selected()["id"], "C", "expansion changed with status");
    respond(&mut app, children);
    assert_tree_selection(&mut app, "C", "Child");
}

#[test]
fn all_tasks_aligns_status_chips() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('4'));
    respond(
        &mut app,
        json!({"items":[
            {"project":PROJECT,"id":"T1","title":"First","status":"in-progress"},
            {"project":PROJECT,"id":"T2","title":"Second","status":"blocked"}
        ],"next_cursor":"c"}),
    );
    for (width, end) in [(120, 79), (80, 80), (160, 106)] {
        let screen = render(&mut app, width, 40).0;
        let (buffer, _) = render_buffer(&mut app, width, 40, jiff::Timestamp::UNIX_EPOCH);
        let selected = screen.lines().position(|line| line.contains("▌")).unwrap() as u16;
        for x in end - 2..end {
            assert!(
                buffer[(x, selected)]
                    .modifier
                    .contains(ratatui::style::Modifier::REVERSED),
                "selection at {x}"
            );
        }
        for chip in ["In progress", "■ Blocked"] {
            let row = screen
                .lines()
                .map(|l| l.split('│').next().unwrap())
                .find(|line| line.contains(chip))
                .unwrap_or_else(|| panic!("{screen}"));
            let (before, _) = row.split_once(chip).unwrap();
            assert_eq!(
                before.chars().count(),
                usize::from(end) - if width == 80 { 13 } else { 12 },
                "{row}"
            );
            assert!(row.ends_with(' '), "{row}");
        }
    }

    let selection = |app: &mut App, label: &str| {
        let buffer = render_buffer(app, 140, 40, jiff::Timestamp::UNIX_EPOCH).0;
        let row = buffer
            .content
            .chunks_exact(usize::from(buffer.area.width))
            .find(|row| row.iter().any(|c| c.symbol() == "▌"))
            .unwrap();
        let text = row.iter().map(|c| c.symbol()).collect::<String>();
        assert!(text.contains(label), "{text}");
        (
            row.iter().position(|c| c.symbol() == "▌").unwrap(),
            row.iter()
                .position(|c| c.modifier.contains(ratatui::style::Modifier::REVERSED))
                .unwrap(),
        )
    };
    press(&mut app, KeyCode::Down);
    let columns = selection(&mut app, "Second");
    press(&mut app, KeyCode::Down);
    assert_eq!(selection(&mut app, "Load more"), columns);
    press(&mut app, KeyCode::Enter);
    assert_eq!(selection(&mut app, "Loading…"), columns);
}

#[test]
fn rejected_closure_has_its_own_status_chip() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('4'));
    respond(
        &mut app,
        json!({"items":[
            {"project":PROJECT,"id":"T1","title":"First","status":"planned"},
            {"project":PROJECT,"id":"T2","title":"Second","status":"closed","disposition":"completed"},
            {"project":PROJECT,"id":"T3","title":"Third","status":"closed","disposition":"rejected"}
        ]}),
    );
    let screen = render(&mut app, 120, 40).0;
    let (buffer, _) = render_buffer(&mut app, 120, 40, jiff::Timestamp::UNIX_EPOCH);
    let colour = |chip: &str| {
        let (y, row) = screen
            .lines()
            .enumerate()
            .find(|(_, line)| line.contains(chip))
            .unwrap_or_else(|| panic!("{chip} missing: {screen}"));
        let x = row.split_once(chip).unwrap().0.chars().count();
        buffer[(x as u16, y as u16)].fg
    };
    assert_ne!(colour("Rejected"), colour("Closed"));
    assert!(!screen.contains('✕'), "{screen}");
    assert!(
        screen.contains("T2 ◌ Second") && screen.contains("T3 ◌ Third"),
        "{screen}"
    );
}

#[test]
fn all_tasks_hit_margin() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('4'));
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"T1","title":"First","status":"blocked"}]}),
    );
    let (_, hits) = render(&mut app, 120, 40);
    assert_eq!(
        hits.iter()
            .find(|(_, h)| matches!(h, Hit::Open(0)))
            .unwrap()
            .0
            .right(),
        78
    );
}

#[test]
fn tree_only_marks_ancestors() {
    let mut app = ready();
    app.rows = vec![
        json!({"id":"T1","type":"task","status":"planned","title":"Parent","needs_input":true}),
        json!({"id":"Q1","title":"Which light?","type":"decision","status":"planned","resolution":"open","needs_input":true}),
    ];
    for w in [80, 120, 160] {
        let screen = render(&mut app, w, 24).0;
        assert!(
            screen
                .lines()
                .any(|l| l.contains("Parent") && l.contains("Planned"))
                && screen.lines().any(|l| l.contains("Which light?")
                    && l.contains("?")
                    && l.contains("Open")
                    && !l.contains("Needs input")),
            "{screen}"
        );
    }
}

#[test]
fn live_tree_totals() {
    let mut app = ready();
    app.project(PROJECT.into());
    respond(
        &mut app,
        json!({"items":(1..=46).map(|i|json!({"id":format!("T{i}"),"title":"Item","status":"planned"})).collect::<Vec<_>>()}),
    );
    for (w, h) in [(80, 24), (120, 40)] {
        let s = render(&mut app, w, h).0;
        assert!(footer_row(&s).contains("1/46"), "{s}");
    }
}

#[test]
fn deep_indent_yields_to_eight_title_cells() {
    let mut app = ready();
    app.rows[0] =
        json!({"id":"ORI-T-1","type":"task","title":"ABCDEFGH","status":"blocked","depth":7});
    for width in 48..=65 {
        for depth in 0..=20 {
            app.rows[0]["depth"] = json!(depth);
            let screen = render(&mut app, width, 20).0;
            assert!(
                screen
                    .lines()
                    .any(|line| line.contains("ORI-T-1") && line.contains("ABCDEFGH")),
                "{width} {depth}\n{screen}"
            );
        }
    }
}

#[test]
fn work_and_edit_share_visible_severity_without_changing_the_value() {
    for (value, label) in [
        ("low", "Low"),
        ("medium", "Medium"),
        ("high", "High"),
        ("critical", "Critical"),
    ] {
        let mut app = ready();
        let record = json!({"id":"T1","title":"Root","type":"defect","revision":1,"finding":{"severity":value},"severity":value});
        app.open().unwrap();
        respond(&mut app, json!({"record":record,"page":{"items":[]}}));
        let screen = render(&mut app, 120, 40).0;
        assert!(
            screen
                .lines()
                .any(|line| line.contains("Severity") && line.contains(label)),
            "{screen}"
        );
        press(&mut app, KeyCode::Char('e'));
        respond_to_task_write(
            &mut app,
            form::TaskWrite::Edit,
            TaskWriteDetails {
                record,
                ..Default::default()
            },
        );
        let Mode::Form(form) = &app.mode else {
            panic!()
        };
        let field = form
            .fields
            .iter()
            .find(|field| field.key == "severity")
            .unwrap();
        assert_eq!(form.field_display(field), label);
        assert_eq!(field.input.value, value);
    }
}

#[test]
fn all_finding_severities_remain_visible_in_the_tree() {
    let mut app = ready();
    for (value, label) in [
        ("low", "Low"),
        ("medium", "Medium"),
        ("high", "High"),
        ("critical", "Critical"),
    ] {
        app.rows[0]["severity"] = json!(value);
        app.rows[0]["type"] = json!("defect");
        let screen = render(&mut app, 120, 36).0;
        assert!(
            screen.lines().any(|l| l.contains("▌") && l.contains(label)),
            "{value}"
        );
    }
}

mod tree_progress {
    use super::*;

    #[test]
    fn finished_children_count_is_success_bold_and_the_rest_muted() {
        let palette = theme::Theme::Dark.palette();
        let mut app = ready();
        app.project(PROJECT.into());
        respond(&mut app, json!({"items":[]}));
        app.rows = vec![
            json!({"id":"BCN-T-1","title":"Selected","depth":0,"status":"planned"}),
            json!({"id":"BCN-T-2","title":"Partial","type":"task","depth":0,"status":"planned","child_done":1,"child_total":3}),
            json!({"id":"BCN-T-3","title":"Complete","type":"task","depth":0,"status":"planned","child_done":2,"child_total":2}),
            json!({"id":"BCN-T-4","title":"Untouched","type":"task","depth":0,"status":"planned","child_done":0,"child_total":2}),
        ];
        app.loc.index = 0;
        let (buffer, _) = render_buffer_with_theme(
            &mut app,
            120,
            36,
            jiff::Timestamp::UNIX_EPOCH,
            theme::Theme::Dark,
        );
        let find = |text: &str| {
            (0..36u16)
                .find_map(|y| {
                    let line: String = (0..120u16).map(|x| buffer[(x, y)].symbol()).collect();
                    line.find(text)
                        .map(|x| (line[..x].chars().count() as u16, y))
                })
                .unwrap_or_else(|| panic!("{text}"))
        };
        let fg = |role| palette.style(role).fg.unwrap();
        let bold = ratatui::style::Modifier::BOLD;
        let (x, y) = find("[1/3]");
        assert_eq!(buffer[(x, y)].fg, fg(theme::Role::Muted));
        assert_eq!(buffer[(x + 1, y)].fg, fg(theme::Role::Success));
        assert!(buffer[(x + 1, y)].modifier.contains(bold));
        assert_eq!(buffer[(x + 2, y)].fg, fg(theme::Role::Muted));
        assert_eq!(buffer[(x + 3, y)].fg, fg(theme::Role::Muted));
        assert_eq!(buffer[(x + 4, y)].fg, fg(theme::Role::Muted));
        let (x, y) = find("[2/2]");
        for offset in 0..5 {
            assert_eq!(buffer[(x + offset, y)].fg, fg(theme::Role::Success));
        }
        let (x, y) = find("[0/2]");
        for offset in 0..5 {
            assert_eq!(buffer[(x + offset, y)].fg, fg(theme::Role::Muted));
        }
    }
}

#[test]
fn tree_excludes_decision_tasks() {
    let mut app = ready();
    app.requests.clear();
    app.refresh_tree();
    let (_, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["exclude_decisions"], true, "project tree page");

    app.requests.clear();
    app.filter_tree(json!({"text":"lamp"}));
    let (_, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["exclude_decisions"], true, "project tree filter");

    let mut workspace = ready();
    press(&mut workspace, KeyCode::Char('p'));
    workspace
        .activate(Command::Navigate(Navigation::WorkspaceTasks))
        .unwrap();
    let (_, query) = workspace.requests.last().unwrap();
    assert!(
        matches!(query, Query::Operation{args,..} if args["exclude_decisions"] == true),
        "workspace tree"
    );
}

#[test]
fn leaf_row_footer_omits_fold() {
    let mut leaf = arrow_navigation_tree(false);
    let footer = |app: &mut App| footer_row(&render(app, 120, 36).0).to_owned();
    assert!(
        !footer(&mut leaf).contains("←→ fold"),
        "{}",
        footer(&mut leaf)
    );
    leaf.rows[0]["parent"] = json!("T0");
    let parent = render(&mut leaf, 120, 24).0;
    assert!(
        footer_row(&parent).contains("← parent") && !footer_row(&parent).contains("←→ fold"),
        "{parent}"
    );
    let mut branch = arrow_navigation_tree(true);
    assert!(
        footer(&mut branch).contains("←→ fold"),
        "{}",
        footer(&mut branch)
    );
}

mod all_tasks_project_order {
    use super::*;

    #[test]
    fn projects_follow_the_tab_order_under_their_headings() {
        let mut app = ready();
        app.loc.project = None;
        app.projects = vec!["/work/Beta".into(), "/work/Alpha".into()];
        app.set_view(app::View::AllTasks(app::TaskFilter::Current));
        app.load(false);
        respond(
            &mut app,
            json!({"items":[
                {"id":"B-T-1","title":"Beta work","project":"/work/Beta","status":"planned"},
                {"id":"A-T-1","title":"Alpha work","project":"/work/Alpha","status":"planned"}
            ]}),
        );
        let screen = render(&mut app, 120, 36).0;
        let row = |needle: &str| {
            screen
                .lines()
                .position(|line| line.contains(needle))
                .unwrap_or_else(|| panic!("{needle}\n{screen}"))
        };
        assert!(row("Beta work") < row("Alpha work"), "{screen}");
        let heading = |name: &str| {
            screen
                .lines()
                .position(|line| line.trim_start().starts_with(name) && line.contains("shown"))
                .unwrap_or_else(|| panic!("{name}\n{screen}"))
        };
        assert!(heading("Beta") < row("Beta work"), "{screen}");
        assert!(row("Beta work") < heading("Alpha"), "{screen}");
        assert!(heading("Alpha") < row("Alpha work"), "{screen}");
    }

    #[test]
    fn flow_segment_counts_shorten_at_eighty_columns() {
        for (width, counted) in [(80, false), (100, true)] {
            let mut app = ready();
            app.loc.project = None;
            app.set_view(app::View::AllFlows(app::FlowSegment::Active));
            let flow = json!({"task_id":"A","title":"One","project":PROJECT,"state":"running"});
            app.overview.as_mut().unwrap().status["flow_states"] = json!({"running":1});
            app.rows = vec![flow];
            let screen = render(&mut app, width, 30).0;
            let bar = screen.lines().nth(1).unwrap();
            let count = bar
                .split("Running ")
                .nth(1)
                .and_then(|rest| rest.chars().next())
                .filter(char::is_ascii_digit);
            assert_eq!(count, counted.then_some('1'), "{width}: {screen}");
        }
    }
}

mod archived_root {
    use super::*;
    use crate::tui::form::TaskWrite;

    #[test]
    fn restore_is_offered_and_bound_on_an_archived_root() {
        let mut app = ready();
        app.project(PROJECT.into());
        let record = json!({"parent":null,"id":"A","archived":true,"status":"blocked","title":"Archive","revision":3,"project":PROJECT});
        respond(&mut app, json!({"items":[record]}));
        let screen = render(&mut app, 120, 36).0;
        let footer = footer_row(&screen);
        assert!(
            footer.contains("R restore") && !footer.contains("x archive"),
            "{screen}"
        );
        press(&mut app, KeyCode::Char('R'));
        respond_to_task_write(
            &mut app,
            TaskWrite::Restore,
            TaskWriteDetails {
                next_cursor: Value::Null,
                record: {
                    let mut record = record;
                    record["archive"] = json!({"disposition":"cancelled","previous_status":"in-progress","author":{"kind":"owner"}});
                    record["branch_counts"] = json!({"tasks":1});
                    record
                },
                branch: vec![],
                passes: Vec::new(),
                unlisted_passes: 0,
                links: Vec::new(),
            },
        );
        let screen = render(&mut app, 120, 36).0;
        assert!(
            screen.contains("It returns as In progress.") && !screen.contains("Register project"),
            "{screen}"
        );
    }
}

#[test]
fn archived_tree_row_does_not_duplicate_or_show_actions_hint() {
    let mut app = ready();
    let action_count = |app: &App| {
        bindings::hints(app)
            .into_iter()
            .filter(|b| b.binding.action == bindings::Action::Actions)
            .count()
    };
    assert_eq!(action_count(&app), 1);
    app.rows[0]["archived"] = json!(true);
    assert_eq!(action_count(&app), 0);
}

#[test]
fn tree_guides_terminate_branches_and_respect_project_boundaries() {
    let mut app = ready();
    let row =
        |id, depth| json!({"id":id,"depth":depth,"title":id,"project":PROJECT,"status":"planned"});
    app.rows = vec![
        row("Root", 0),
        row("Branch", 1),
        row("Leaf1", 2),
        row("Leaf2", 2),
        row("Last", 1),
        row("Child", 2),
    ];
    let text = render(&mut app, 100, 30).0;
    for pattern in [
        "├ · Branch",
        "│ ├ · Leaf1",
        "│ └ · Leaf2",
        "└ · Last",
        "  └ · Child",
    ] {
        assert!(text.contains(pattern), "{pattern}: {text}");
    }
    app.rows
        .push(json!({"depth":2,"title":"Load more","project":PROJECT}));
    assert!(render(&mut app, 100, 30).0.contains("  ├ · Child"));
    app.loc.project = None;
    app.set_view(View::AllTasks(app::TaskFilter::Current));
    app.rows[6]["project"] = json!("/work/Beta");
    assert!(render(&mut app, 100, 30).0.contains("  └ · Child"));
}

#[test]
fn tree_depth_caps_at_ten_with_connector_depth_tag() {
    let mut app = ready();
    let row = |id, depth, has_children| json!({"id":id,"depth":depth,"title":id,"status":"planned","has_children":has_children,"expanded":has_children});
    app.rows = vec![
        row("T17", 17, false),
        row("T11", 11, true),
        row("T10", 10, true),
        row("T12a", 12, false),
        row("T12b", 12, false),
        row("T100", 100, false),
    ];
    let text = render(&mut app, 99, 30).0;
    for pattern in [
        "└ ▾ T10",
        "└11 ▾ T11",
        "└17 · T17",
        "├12 · T12a",
        "└100 · T100",
    ] {
        assert!(text.contains(pattern), "{pattern}: {text}");
    }
    let column = |s: &str| {
        let line = text.lines().find(|line| line.contains(s)).unwrap();
        line[..line.find(s).unwrap()].chars().count()
    };
    assert_eq!(column("· T17"), 4 + 24);
    assert_eq!(column("· T100"), 4 + 25);
    let narrow = render(&mut app, 55, 30).0;
    assert!(narrow.contains("T100"), "{narrow}");
}

#[test]
fn disclosure_hit_covers_three_cells_without_overlapping_id_or_selection_bar() {
    let mut app = arrow_navigation_tree(true);
    let (buffer, hits) = render_buffer(&mut app, 120, 30, jiff::Timestamp::UNIX_EPOCH);
    let toggle = hits
        .iter()
        .find(|(_, h)| matches!(h, Hit::TreeToggle(0)))
        .unwrap()
        .0;
    assert_eq!(toggle.width, 3);
    assert_eq!(buffer[(toggle.x + 1, toggle.y)].symbol(), "▸");
    assert_eq!(buffer[(toggle.right(), toggle.y)].symbol(), "T");
    assert!(toggle.x > 1);
}

#[test]
fn rebound_filtered_archive_and_clear() {
    for key in ['x', 'X'] {
        let mut app = ready();
        app.filter_tree(json!({"text":"Inspect"}));
        respond(
            &mut app,
            json!({"items":[{"id":"T1","title":"Inspect source","status":"planned","parent":null}]}),
        );
        press(&mut app, KeyCode::Char(key));
        assert_eq!(app.filters_active(), key == 'x', "filter after {key}");
        assert_eq!(
            matches!(
                app.requests.last().unwrap().1,
                Query::TaskWriteDetails {
                    write: TaskWriteRequest::Form(form::TaskWrite::Archive),
                    ..
                }
            ),
            key == 'x'
        );
    }
}
#[test]
fn rebound_registration_scope() {
    let mut app = ready();
    app.rows[0]["type"] = json!("decision");
    app.rows[0]["resolution"] = json!("open");
    press(&mut app, KeyCode::Char('R'));
    assert_eq!(app.top_layer(), Layer::Browse);
    let mut app = ready();
    app.loc.project = Some("/elsewhere".into());
    press(&mut app, KeyCode::Char('R'));
    assert_eq!(app.top_layer(), Layer::Form);
    let app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    assert_eq!(
        bindings::resolve(&app, KeyEvent::new(KeyCode::Char('R'), KeyModifiers::NONE)),
        None
    );
}
#[test]
fn rebound_logs_and_retired_keys() {
    let mut app = ready();
    let action =
        |app: &App, c| bindings::resolve(app, KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    assert_eq!(
        action(&app, 'L'),
        Some(bindings::Action::Run(Command::AppendLog))
    );
    press(&mut app, KeyCode::Char('3'));
    assert_eq!(
        action(&app, 'L'),
        Some(bindings::Action::Run(Command::ToggleLogs))
    );
    for c in ['t', 'A', 'F'] {
        assert_eq!(action(&app, c), None);
    }
}

#[test]
fn returning_to_branch_more_cancels_activation() {
    let mut app = ready();
    app.refresh_tree();
    respond(&mut app, json!({"items":[{"id":"A","has_children":true}]}));
    respond(
        &mut app,
        json!({"items":[{"id":"B","parent":"A"}],"next_cursor":"next"}),
    );
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Left);
    assert_eq!(app.selected()["id"], "A");
    press(&mut app, KeyCode::End);
    respond(
        &mut app,
        json!({"items":[{"id":"C","parent":"A"}],"next_cursor":"more"}),
    );
    assert!(app.load_more_selected(), "{}", app.selected());
}

#[test]
fn decoded_root_pages_roots_before_expanded_children() {
    let mut app = App::new(Start::Project(PROJECT.into()), jiff::tz::TimeZone::UTC);
    empty_project_overview(&mut app);
    let roots = (1..=51)
        .map(|i| json!({"id":format!("R{i}"),"has_children":i==1}))
        .collect::<Vec<_>>();
    let children = (1..=51)
        .map(|i| json!({"id":format!("C{i}"),"parent":"R1"}))
        .collect::<Vec<_>>();
    respond(&mut app, json!({"items":roots[..50],"next_cursor":"R51"}));
    respond(
        &mut app,
        json!({"items":children[..50],"next_cursor":"C51"}),
    );
    assert_eq!(app.selected()["id"], "R1");
    assert!(app.selected().get("parent").is_none());
    press(&mut app, KeyCode::Char(']'));
    let (id, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], "R51");
    assert_eq!(args["root"], true);
    app.accept(
        id,
        Ok(tasks_reply(json!({"unavailable":[],"items":roots[50..]}))),
    );
    assert_eq!(app.selected()["id"], "R1");
    assert!(app.rows.iter().any(|row| row["id"] == "R51"));
    assert!(!app.rows.iter().any(|row| row["id"] == "C51"));
}

#[derive(Clone)]
struct FilterClient(std::sync::Arc<std::sync::Mutex<Vec<Value>>>);

impl crate::client_transfer::OperationClient for FilterClient {
    async fn operation(
        &self,
        name: &str,
        args: serde_json::Map<String, Value>,
    ) -> anyhow::Result<Value> {
        self.0.lock().unwrap().push(json!([name, args]));
        let parent = json!({"project":PROJECT,"id":"T1","title":"Harbour","has_children":true,"context":true});
        match name {
            "task_list"
                if args.get("project") == Some(&json!(PROJECT))
                    || args.get("all") == Some(&json!(true)) =>
            {
                Ok(list_fixture(
                    json!({"items":[parent,{"id":"T2","project":PROJECT,"parent":"T1","title":"Lantern","context":false}],"unavailable":[]}),
                    service::TaskList::Children,
                    PROJECT,
                ))
            }
            "task_list" => Ok(json!({"items":[],"unavailable":[]})),
            "task_show" => Ok(parent),
            _ => panic!("{name}"),
        }
    }
}

fn lantern_filter(all: bool) -> App {
    let mut app = ready();
    if all {
        app.loc.project = None;
        press(&mut app, KeyCode::Char('4'));
        respond(&mut app, json!({"items":[]}));
    }
    press(&mut app, KeyCode::Char('f'));
    paste(&mut app, "lantern");
    control(&mut app, 's');
    app
}

#[tokio::test]
async fn worker_uses_served_project_text_context() {
    let mut app = lantern_filter(false);
    let client = FilterClient(Default::default());
    worker_reply(&mut app, client.clone()).await;
    assert_eq!(
        *client.0.lock().unwrap(),
        [
            json!(["task_list",{"project":PROJECT,"text":"lantern","exclude_decisions":true,"tree_context":true,"limit":50,"view":"current"}])
        ]
    );
    assert_eq!(app.rows[0]["context"], true);
    assert_ne!(app.rows[1]["context"], true);
}

#[tokio::test]
async fn worker_uses_served_all_tasks_text_context() {
    let mut app = lantern_filter(true);
    let client = FilterClient(Default::default());
    worker_reply(&mut app, client.clone()).await;
    assert_eq!(
        *client.0.lock().unwrap(),
        [
            json!(["task_list",{"all":true,"project_order":[PROJECT,"/work/Beta"],"text":"lantern","exclude_decisions":true,"tree_context":true,"limit":50,"view":"current"}])
        ]
    );
    assert_eq!(app.rows[0]["context"], true);
    assert_ne!(app.rows[1]["context"], true);
}

#[test]
fn filtered_project_heading_counts_only_direct_matches() {
    let mut app = lantern_filter(true);
    respond(
        &mut app,
        json!({"items":[{"id":"T1","project":PROJECT,"title":"Harbour","context":true},{"id":"T2","project":PROJECT,"parent":"T1","title":"Lantern"}]}),
    );
    let screen = render(&mut app, 100, 24).0;
    assert!(screen.contains("1 shown"), "{screen}");
}

fn failed_root_extension() -> App {
    let mut app = ready();
    app.refresh_tree();
    respond(
        &mut app,
        json!({"items":[{"id":"A","has_children":true}],"next_cursor":"roots"}),
    );
    respond(
        &mut app,
        json!({"items":[{"parent":"A","id":"B"}],"next_cursor":"children"}),
    );
    press(&mut app, KeyCode::Char(']'));
    let (id, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], "roots");
    app.accept(id, Err(anyhow::anyhow!("root failed")));
    assert!(app.view_error().is_some());
    app
}

fn failed_root_then_child(retry: bool) {
    let mut app = failed_root_extension();
    if retry {
        page_change(&mut app, 1);
        press(&mut app, KeyCode::Char(']'));
        burst_overview(&mut app, 1);
        respond(
            &mut app,
            json!({"items":[{"id":"A","has_children":true}],"next_cursor":"fresh"}),
        );
        let (id, args) = take_tool(&mut app, "task_list");
        assert_eq!(args["cursor"], "fresh");
        app.accept(id, Err(anyhow::anyhow!("retry failed")));
        assert!(app.view_error().is_some());
    }
    app.select_row(1);
    press(&mut app, KeyCode::Char(']'));
    let (id, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], "children");
    app.accept(
        id,
        Ok(tasks_reply(
            json!({"unavailable":[],"items":[{"parent":"A","id":"C"}]}),
        )),
    );
    assert!(app.rows.iter().any(|r| r["id"] == "C"));
    assert!(app.requests.is_empty(), "unexpected root retry");
}

#[test]
fn failed_root_demand_does_not_follow_a_child_extension() {
    failed_root_then_child(false);
}

#[test]
fn failed_root_retry_does_not_follow_a_child_extension() {
    failed_root_then_child(true);
}

#[test]
fn all_tasks_disclosure_selects_branch_from_unavailable_summary() {
    let mut app = workspace_with_unreadable_projects(2);
    press(&mut app, KeyCode::Char('4'));
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"A","has_children":true},{"project":PROJECT,"id":"B","parent":"A"}]}),
    );
    press(&mut app, KeyCode::Home);
    assert!(app.unavailable_line_selected());
    assert_eq!(app.rows.len(), 2);
    let (_, hit) = render(&mut app, 100, 24)
        .1
        .into_iter()
        .find(|(_, hit)| matches!(hit, Hit::TreeToggle(0)))
        .expect("branch disclosure");
    handle_hit(&mut app, hit).unwrap();
    assert_eq!(app.selected()["id"], "A");
    assert_eq!(app.rows.len(), 1);
}

#[test]
fn failed_root_stays_committed_during_live_replacement() {
    for extend_child in [true, false] {
        let mut app = failed_root_extension();
        page_change(&mut app, 1);
        app.select_row(1);
        if extend_child {
            press(&mut app, KeyCode::Char(']'));
        }
        burst_overview(&mut app, 1);
        respond(
            &mut app,
            json!({"items":[{"id":"A","has_children":true}],"next_cursor":"fresh-roots"}),
        );
        let (id, args) = take_tool(&mut app, "task_list");
        assert_eq!(args["parent"], "A", "unexpected root retry: {args}");
        app.accept(
            id,
            Ok(tasks_reply(
                json!({"unavailable":[],"items":[{"parent":"A","id":"B"}],"next_cursor":"fresh-children"}),
            )),
        );
        if extend_child {
            let (id, args) = take_tool(&mut app, "task_list");
            assert_eq!(args["cursor"], "fresh-children");
            app.accept(
                id,
                Ok(tasks_reply(
                    json!({"unavailable":[],"items":[{"parent":"A","id":"C"}]}),
                )),
            );
            assert!(app.rows.iter().any(|r| r["id"] == "C"));
        }
        assert!(app.requests.is_empty());
    }
}

#[test]
fn retry_includes_both_failed_branches() {
    let mut app = failed_root_extension();
    app.select_row(1);
    press(&mut app, KeyCode::Char(']'));
    let (id, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], "children");
    app.accept(id, Err(anyhow::anyhow!("child failed")));
    assert!(
        app.view_error().unwrap_or_default().contains("root failed")
            && app
                .view_error()
                .unwrap_or_default()
                .contains("child failed")
    );
    check_read_retry(&mut app);
    burst_overview(&mut app, 1);
    respond(
        &mut app,
        json!({"items":[{"id":"A","has_children":true}],"next_cursor":"fresh-roots"}),
    );
    let (id, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], "fresh-roots");
    app.accept(
        id,
        Ok(tasks_reply(json!({"unavailable":[],"items":[{"id":"D"}]}))),
    );
    respond(
        &mut app,
        json!({"items":[{"parent":"A","id":"B"}],"next_cursor":"fresh-children"}),
    );
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Operation{args,..})] if args["cursor"] == "fresh-children")
    );
}

#[test]
fn text_alone_requests_tree_context() {
    let mut app = lantern_filter(false);
    let (_, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["tree_context"], true);
}

#[tokio::test]
async fn ordered_workspace_pages_use_one_rpc_and_opaque_cursors() {
    use std::sync::{Arc, Mutex};
    #[derive(Clone, Default)]
    struct Pages(Arc<Mutex<Vec<Value>>>);
    impl crate::client_transfer::OperationClient for Pages {
        async fn operation(
            &self,
            name: &str,
            args: serde_json::Map<String, Value>,
        ) -> anyhow::Result<Value> {
            let mut requests = self.0.lock().unwrap();
            assert!(matches!(name, "task_list" | "task_decisions"), "{name}");
            let second = args.contains_key("cursor");
            requests.push(json!([name, args]));
            if let Some(project) = args.get("project") {
                return Ok(
                    json!({"items":[{"id":"scoped","project":project,"context":false}],"unavailable":[]}),
                );
            }
            let mut page = json!({"items":[{"id":if second {"A"} else {"B"},"project":if second {PROJECT} else {"/work/Beta"},"context":false,"option_previews":[],"desc_truncated":false,"options_total":0}],"unavailable":[]});
            if !second {
                page["next_cursor"] = json!("opaque");
                page["next_project"] = json!(PROJECT);
                page["unavailable"] =
                    json!([{"project":"/other","error":{"message":"offline","fix":"restore"}}]);
            }
            let list = if name == "task_list" {
                service::TaskList::Children
            } else {
                service::TaskList::Decisions
            };
            Ok(list_fixture(page, list, PROJECT))
        }
    }
    for (key, name) in [('4', "task_list"), ('2', "task_decisions")] {
        let mut app = ready();
        app.loc.project = None;
        app.projects.reverse();
        app.projects.push("/unregistered".into());
        press(&mut app, KeyCode::Char(key));
        let client = Pages::default();
        worker_reply(&mut app, client.clone()).await;
        let calls = client.0.lock().unwrap().clone();
        assert_eq!(calls.len(), 1, "{calls:?}");
        assert_eq!(calls[0][0], name);
        assert_eq!(calls[0][1]["all"], true);
        assert_eq!(calls[0][1]["project_order"], json!(["/work/Beta", PROJECT]));
        assert_eq!(app.next, "opaque");
        assert_eq!(app.unavailable_projects(), 1);
        press(&mut app, KeyCode::End);
        press(&mut app, KeyCode::Enter);
        worker_reply(&mut app, client.clone()).await;
        let calls = client.0.lock().unwrap();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[1][0], name);
        let mut expected = calls[0][1].clone();
        assert!(expected.get("cursor").is_none() && expected.get("project").is_none());
        expected["cursor"] = json!("opaque");
        assert_eq!(calls[1][1], expected);
        assert_eq!(calls[1][1]["cursor"], "opaque");
        assert_eq!(calls[1][1]["project_order"], calls[0][1]["project_order"]);
        assert_eq!(app.selected()["id"], "A");
    }
}

#[test]
fn ordered_lists_require_availability_and_string_cursors() {
    for name in ["task_list", "task_decisions"] {
        assert!(service::validate_operation(name, &json!({"items":[]})).is_err());
        let mut page = json!({"items":[],"unavailable":[],"next_cursor":"opaque"});
        service::validate_operation(name, &page).unwrap();
        page["next_cursor"] = json!({"project":PROJECT});
        assert!(service::validate_operation(name, &page).is_err(), "{name}");
    }
}

#[test]
fn list_rejects_client_side_cursor_objects() {
    let mut app = ready();
    app.refresh_tree();
    respond(
        &mut app,
        json!({"items":[],"unavailable":[],"next_cursor":{"project":PROJECT}}),
    );
    assert!(app.view_error().is_some());
}

fn retry_failed_branches() -> App {
    let mut app = failed_root_extension();
    app.select_row(1);
    press(&mut app, KeyCode::Char(']'));
    let (id, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], "children");
    app.accept(id, Err(anyhow::anyhow!("child failed")));
    check_read_retry(&mut app);
    app
}

#[test]
fn retry_marks_every_failed_branch_loading() {
    let mut app = retry_failed_branches();
    let screen = render(&mut app, 100, 24).0;
    assert_eq!(screen.matches("Loading…").count(), 2, "{screen}");
    assert!(!screen.contains("Load more"));
}

#[test]
fn failed_retry_shows_message_once() {
    let mut app = retry_failed_branches();
    burst_overview(&mut app, 1);
    let (id, _) = take_tool(&mut app, "task_list");
    app.accept(id, Err(anyhow::anyhow!("retry failed")));
    let screen = render(&mut app, 100, 24).0;
    assert_eq!(screen.matches("retry failed").count(), 1, "{screen}");
    assert_eq!(screen.matches("Load more").count(), 2, "{screen}");
    check_read_retry(&mut app);
    assert_eq!(render(&mut app, 100, 24).0.matches("Loading…").count(), 2);
}
