use super::*;

fn start_tree_refresh(more: bool) -> (App, u64, Value, Value) {
    let mut app = App::new(Start::Project(PROJECT.into()), jiff::tz::TimeZone::UTC);
    let status = json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}});
    overview_reply(&mut app, status.clone(), vec![]);
    let roots = json!({"items":[{"id":"A","title":"Parent","has_children":true},{"id":"B","title":"Closed","has_children":true,"status":"closed"}]});
    let mut children = json!({"items":[{"id":"C","title":"Child","parent":"A"},{"id":"D","title":"Sibling","parent":"A"}],"next_cursor":more.then_some("cursor")});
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
    app.accept(id, Ok(Reply::Data(children)));
    let (id, args) = take_tool(app, "task_list");
    assert_eq!(args["cursor"], "fresh");
    app.accept(id,Ok(Reply::Data(json!({"items":(31..=35).map(|n|json!({"id":format!("E{n}"),"parent":"A","title":"Extra"})).collect::<Vec<_>>()}))));
    assert_eq!(app.rows.iter().filter(|r| r["parent"] == "A").count(), 35);
    assert!(!app.error && !render(app, 80, 24).0.contains("Refresh changed"));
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
    app.accept(id, Ok(Reply::Data(roots)));
    finish_pages(&mut app, children);
    assert_eq!(app.selected()["id"], "C30");
    assert!(app.requests.is_empty());
}

fn idle_pages() -> (App, Value, Value) {
    let (mut app, id, roots, children) = start_tree_refresh(true);
    app.accept(id, Ok(Reply::Data(roots.clone())));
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
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
    let roots = json!({"items":[{"id":"A","title":"Parent","has_children":true},
        {"id":"B","title":"Closed","has_children":true,"status":"closed"}]});
    respond(&mut app, roots.clone());
    let children = json!({"items":[{"id":"C","parent":"A","title":"Child"}],"next_cursor":"next"});
    if clear_filter {
        respond(&mut app, children.clone());
        app.filter_tree(json!({"text":"Parent"}));
        respond(&mut app, roots.clone());
        press(&mut app, KeyCode::Char('x'));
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
    app.accept(id, Ok(Reply::Data(children.clone())));
    if restarted {
        let (id, args) = take_tool(app, "task_list");
        assert_eq!(args["root"], true);
        app.accept(id, Ok(Reply::Data(roots)));
        let (id, args) = take_tool(app, "task_list");
        assert_eq!(args["parent"], "A");
        assert!(args["cursor"].is_null());
        app.accept(id, Ok(Reply::Data(children)));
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
    app.accept(id, Ok(Reply::Data(json!({"items":[]}))));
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
    for width in [80, 110, 160] {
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
        assert!(!app.animated_on_screen.get(), "{state}");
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
        let row = list_part(&render(&mut app, 160, 30).0, "Inspect source");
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
    app.accept(stale, Ok(Reply::Data(json!({"items":[]}))));
    respond(&mut app, json!({"items":[{"id":"T1","title":"New title"}]}));
    assert!(render(&mut app, 120, 40).0.contains("New title"));
}

#[test]
fn tree_paginates_each_parent_and_retries_stale_children_without_losing_roots() {
    let mut app = App::new(Start::Project(PROJECT.into()), jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
    let root = json!("A");
    let other = json!("B");
    let sub = json!("S");
    let third = json!("C");
    respond(
        &mut app,
        json!({"items":[{"id":root,"has_children":true},{"id":other}],"next_cursor":{"roots":1}}),
    );
    let (read, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["parent"], root);
    app.move_by(1);
    app.accept(
        read,
        Ok(Reply::Data(
            json!({"items":[{"id":sub,"parent":root}],"next_cursor":{"children":1}}),
        )),
    );
    assert_eq!(app.selected()["id"], other);
    app.move_by(-1);
    app.arrow(true).unwrap();
    let (read, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], json!({"children":1}));
    app.accept(
        read,
        Err(service_failure("cursor_stale", "project changed")),
    );
    assert_eq!(app.selected()["page_owner"], root);
    let (read, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["root"], true);
    assert!(args.get("cursor").is_none());
    app.accept(read,Ok(Reply::Data(json!({"items":[{"id":root,"has_children":true},{"id":other}],"next_cursor":{"roots":2}}))));
    let (read, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["parent"], root);
    assert!(args.get("cursor").is_none());
    app.accept(
        read,
        Ok(Reply::Data(json!({"items":[{"id":sub,"parent":root}]}))),
    );
    app.move_by(100);
    assert_eq!(app.selected()["page_owner"], Value::Null);
    app.open().unwrap();
    let (read, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], json!({"roots":2}));
    app.accept(read, Ok(Reply::Data(json!({"items":[{"id":third}]}))));
    assert_eq!(app.selected()["id"], third);
    assert_eq!(app.rows.len(), 4);
    assert!(!app.arrow_labels().0.1 && !app.arrow_labels().1.1);
}

#[test]
fn filtered_tree_refresh_replays_pages_and_restores_identity_or_position() {
    let mut app = ready();
    app.project(PROJECT.into());
    let row = |id: &str| json!({"parent":null,"id":id});
    respond(&mut app, json!({"items":[row("A")]}));
    app.filter_tree(json!({"text":"shared"}));
    respond(&mut app, json!({"items":[row("A")],"next_cursor":"old"}));
    app.move_by(1);
    app.arrow(true).unwrap();
    respond(&mut app, json!({"items":[row("B"),row("C")]}));
    app.move_by(1);
    assert_eq!(app.selected(), row("C"));
    // Keep C when its position changes in the refreshed pages.
    app.refresh_tree();
    respond(&mut app, json!({"items":[row("A")],"next_cursor":"fresh"}));
    let (read, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], "fresh");
    app.accept(read, Ok(Reply::Data(json!({"items":[row("C"),row("D")]}))));
    assert_eq!(app.selected(), row("C"));
    // C has left the filter. Prefer the surviving row in its former position.
    app.refresh_tree();
    respond(&mut app, json!({"items":[row("A")],"next_cursor":"new"}));
    respond(&mut app, json!({"items":[row("D")]}));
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
        Ok(Reply::Data(json!({"items":[{"title":"old project"}]}))),
    );
    assert!(app.rows.is_empty());
    app.accept(
        new,
        Ok(Reply::Data(
            json!({"items":[{"id":root,"has_children":true}]}),
        )),
    );
    respond(&mut app, json!({"items":[{"parent":"B","id":"S"}]}));
    assert!(app.status.contains("Different parent"));
    assert_eq!(app.selected()["id"], root);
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
            footer.contains(&format!("{total} shown")),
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
    for (width, height, list_width) in [(80, 24, 80), (120, 40, 79), (160, 40, 119)] {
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
            let line = |_rect: Rect, y| {
                lines[usize::from(y)]
                    .chars()
                    .skip(usize::from(list_x))
                    .take(usize::from(list_width))
                    .collect::<String>()
            };
            for (index, rect) in rows.iter().enumerate() {
                let next = rows.get(index + 1).map_or(rect.y + 1, |next| next.y);
                assert_eq!(
                    next - rect.y,
                    1,
                    "{width} columns, selection {selected}, row {index}\n{screen}"
                );
            }
            let last = *rows.last().unwrap();
            assert!(line(last, last.y + 1).trim().is_empty(), "{screen}");
            let rows = <[Rect; 5]>::try_from(rows).unwrap();
            let [defect, many, parent, needs, plain] = rows.map(|rect| line(rect, rect.y));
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
            if selected == 0 && width >= 110 {
                assert!(screen.contains("replacement motor"), "{screen}");
            }
            if width >= 110 {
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
    for width in [109, 110, 120] {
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
        Ok(Reply::Data(
            json!({"items":[context,match_row,other_match]}),
        )),
    );
    assert_eq!(app.selected()["id"], "BCN-D-7");
    press(&mut app, KeyCode::End);
    assert_eq!(app.selected()["id"], "BCN-T-8");
    let (buf, _) = render_buffer(&mut app, 80, 24, jiff::Timestamp::UNIX_EPOCH);
    let screen = render(&mut app, 80, 24).0;
    let footer = footer_row(&screen);
    assert!(
        footer.contains("→/enter open")
            && footer.contains("ancestors dimmed")
            && footer.contains("/ search")
            && footer.contains(": commands"),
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
    press(&mut app, KeyCode::Char('x'));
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
    press(&mut app, KeyCode::Char('x'));

    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('4'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('f'));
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
        matches!(query, Query::WorkspaceTasks(args) if args["type"] == "defect"
        && args["status"] == "blocked" && args["tree_context"] == true)
    );
    respond(&mut app, json!({"items":[context, match_row]}));
    let screen = render(&mut app, 80, 24).0;
    assert!(footer_row(&screen).contains("enter open"), "{screen}");
    assert!(screen.contains("Defect, Blocked"), "{screen}");
    press(&mut app, KeyCode::Char('x'));
    assert!(!app.filters_active());
    assert!(
        matches!(&app.requests.last().unwrap().1, Query::WorkspaceTasks(args) if args.get("type").is_none())
    );
    let unchanged = app.requests.len();
    press(&mut app, KeyCode::Char('x'));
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
    let (_, args) = {
        let (id, query) = app.requests.pop().unwrap();
        let Query::Operation { name, args, .. } = query else {
            panic!("task_list expected")
        };
        assert_eq!(name, "task_list");
        (id, args)
    };
    assert_eq!(args["project"], PROJECT);
    assert_eq!(
        (args["text"].as_str(), args["type"].as_str()),
        (Some("lamp"), Some("task"))
    );
    assert_eq!(args["tree_context"], true);
    assert!(app.filters_active());
    let screen = render(&mut app, 100, 30).0;
    assert!(screen.contains("lamp, Task"), "{screen}");
    press(&mut app, KeyCode::Char('x'));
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
    let status = app.status.clone();
    render(&mut app, 120, 40);
    assert_eq!(app.status, status);
}
#[test]
fn tree_without_project_prompts() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(&mut app, json!({"projects":[]}), vec![]);
    let input = Event::Key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE));
    if let Err(err) = event(&mut app, input, &vec![]) {
        app.error(format!("{err:#}"));
    }
    assert_eq!(app.prompt.as_deref(), Some("Choose a project first"));
    assert!(!app.error);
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
            && screen.contains("2 shown · open")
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
    app.accept(id, Ok(Reply::Data(roots)));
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
    app.accept(id, Ok(Reply::Data(roots)));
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
    app.accept(id, Ok(Reply::Data(roots.clone())));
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
        app.accept(id, Ok(Reply::Data(roots)));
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
    let extra = json!({"items":[{"id":"E","title":"Extra","parent":"B"}]});
    assert_tree_selection(&mut app, "B", "Closed");
    app.accept(id, Ok(Reply::Data(roots)));
    respond(&mut app, children);
    let (request, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["parent"], "B");
    app.accept(request, Ok(Reply::Data(extra)));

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
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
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
        Ok(Reply::Data(
            json!({"items":[{"id":"E31","parent":"A"}],"next_cursor":"next"}),
        )),
    );
    assert_eq!(app.rows[31]["id"], "E31");
    check_tree_controls(&mut app, "next");
}

#[test]
fn loading_tree_ignores_enter_until_archived_reply() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('X'));
    let (read, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["view"], "archived");
    assert_tree_loading(&mut app, "Inspect source");
    press(&mut app, KeyCode::Enter);
    assert_no_tree_action(&app);

    let archived = json!({"id":"Z","title":"Old record","archived":true});
    app.accept(read, Ok(Reply::Data(json!({"items":[archived]}))));
    assert_tree_selection(&mut app, "Z", "Old record");
    assert!(app.requests.is_empty());
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.top_layer(), Layer::Task);
    assert!(matches!(app.requests.as_slice(), [(_, Query::Task { id, .. })] if id == "Z"));
}

#[test]
fn loading_tree_ignores_actions() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('X'));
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
    press(&mut app, KeyCode::Char('X'));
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
    app.accept(read, Ok(Reply::Data(json!({"items":[{"id":"B"}]}))));

    press(&mut app, KeyCode::Char('X'));
    respond(&mut app, json!({"items":[{"id":"Z","archived":true}]}));
    app.filter_tree(json!({}));
    take_tool(&mut app, "task_list");
    assert_tree_loading(&mut app, "Inspect source");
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
    assert!(app.error && app.tree.dirty);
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
    assert!(!app.error, "{}", app.status);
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
    assert!(!app.error, "{}", app.status);
    assert!(
        matches!(app.requests.last(), Some((_, Query::Operation { .. }))),
        "missing rebuild"
    );
    respond(&mut app, roots.clone());
    finish_pages(&mut app, children.clone());
    app.refresh_if_changed();
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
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
        assert!(!app.error);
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
    app.accept(id, Ok(Reply::Data(roots.clone())));
    respond(&mut app, children.clone());
    app.filter_tree(json!({"text":"Parent"}));
    respond(&mut app, roots.clone());
    page_change(&mut app, 4);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('x'));
    assert!(!app.requests.is_empty(), "no request after x");
    roots["items"][0]["title"] = json!("Renamed");
    respond(&mut app, roots);
    respond(&mut app, children);
    assert!(render(&mut app, 120, 40).0.contains("Renamed"));
}

#[test]
fn regression_page_identity_without_press() {
    let (mut app, id, roots, mut children) = start_tree_refresh(true);
    app.move_by(30);
    app.accept(id, Ok(Reply::Data(roots)));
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
    app.accept(id, Ok(Reply::Data(roots.clone())));
    respond(&mut app, children.clone());
    app.activate(Command::Navigate(Navigation::Tasks(app::TaskFilter::All)))
        .unwrap();
    assert!(app.rows.is_empty() && app.selected().is_null());
    let (read, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["view"], "all");
    app.accept(read, Ok(Reply::Data(roots)));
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
    app.accept(id, Ok(Reply::Data(roots.clone())));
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
                    Ok(Reply::Data(json!({"items":[{"parent":"A","id":"E31"}]}))),
                );
                assert_eq!(app.rows[0]["title"], roots["items"][0]["title"]);
            }
        }
        assert_eq!(app.selected()["id"], "C30");
    }
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
    respond(&mut app, roots);
    finish_pages(&mut app, children);
    assert!(app.requests.is_empty());
}

#[test]
fn regression_expansion_identity_on_status_change() {
    let (mut app, id, mut roots, children) = start_tree_refresh(false);
    roots["items"][0]["status"] = json!("closed");
    app.accept(id, Ok(Reply::Data(roots)));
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
        ]}),
    );
    for width in [120, 80, 160] {
        let screen = render(&mut app, width, 40).0;
        let (buffer, _) = render_buffer(&mut app, width, 40, jiff::Timestamp::UNIX_EPOCH);
        let selected = screen.lines().position(|line| line.contains("▌")).unwrap() as u16;
        let end = if width >= 110 { width - 41 } else { width };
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
        assert!(footer_row(&s).contains("46 shown"), "{s}");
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
        matches!(query, Query::WorkspaceTasks(args) if args["exclude_decisions"] == true),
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
    let parent = render(&mut leaf, 80, 24).0;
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
                {"id":"A-T-1","title":"Alpha work","project":"/work/Alpha","status":"planned"},
                {"id":"B-T-1","title":"Beta work","project":"/work/Beta","status":"planned"}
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
        assert!(heading("Alpha") < row("Alpha work"), "{screen}");
    }

    #[test]
    fn flow_segment_counts_shorten_at_eighty_columns() {
        for (width, counted) in [(80, false), (100, true)] {
            let mut app = ready();
            app.loc.project = None;
            app.set_view(app::View::AllFlows(app::FlowSegment::Active));
            let flow = json!({"task_id":"A","title":"One","project":PROJECT,"state":"running"});
            app.overview.as_mut().unwrap().flows = vec![flow.clone()];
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
                record: record.clone(),
                branch: vec![record],
                passes: Vec::new(),
                unlisted_passes: 0,
                flows: Vec::new(),
                archive: Some(
                    json!({"type":"archive","disposition":"cancelled","previous_status":"in-progress","author":{"kind":"owner"}}),
                ),
                links: Vec::new(),
                candidates: Vec::new(),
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
            .filter(|b| b.action == bindings::Action::Actions)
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
    let text = render(&mut app, 100, 30).0;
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
