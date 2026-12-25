use super::*;

fn project_unavailable() -> service::ServiceError {
    serde_json::from_value(json!({
        "code":"project_unavailable",
        "message":"Cannot read the project ledger at /work/Alpha: Permission denied.",
        "fix":"Check the project folder, restore access and refresh."
    }))
    .unwrap()
}

const REGISTER_ROW: &str = "Register project…";

fn register_form_open(app: &App) -> bool {
    app.top_layer() == Layer::Form
}

#[test]
fn a_write_into_an_unavailable_project_shows_the_unavailable_wording() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('N'));
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Task");
    control(&mut app, 's');
    let (id, _) = take_tool(&mut app, "task_add");
    app.accept(id, Err(project_unavailable().into()));
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("Cannot read the project ledger")
            && screen.contains("Fix: Check the project folder, restore access and refresh.")
            && !screen.contains("internal")
            && !screen.contains("unregistered"),
        "{screen}"
    );
}

#[test]
fn a_read_of_an_unavailable_project_shows_the_unavailable_wording_and_retry() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('t'));
    let (id, _) = take_tool(&mut app, "task_list");
    app.accept(id, Err(project_unavailable().into()));
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("Cannot read the project ledger")
            && footer_row(&screen).contains("r retry"),
        "{screen}"
    );
}
#[test]
fn shared_project_names_remain_distinct_in_the_workspace_project_picker() {
    let paths = ["/work/qa/shared".into(), "/work/prod/shared".into()];
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":paths.iter().map(|p:&String|json!({"project":p,"attention":0})).collect::<Vec<_>>(), "counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
    press(&mut app, KeyCode::Char('p'));

    let (picker, _) = render(&mut app, 48, 16);
    assert!(picker.contains("qa/shared") && picker.contains("prod/shared"));
    app.open().unwrap();
    respond(
        &mut app,
        json!({"items":[{"title":"Duplicate","parent":null,"id":"T1"}]}),
    );
    assert!(render(&mut app, 48, 16).0.contains("qa/shared"));
}

#[test]
fn a_readable_project_row_without_numeric_counts_is_rejected() {
    for field in ["open_decisions", "blocked", "attention"] {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        let mut row = json!({"project":PROJECT,"open_decisions":0,"blocked":0,"attention":0});
        row[field] = json!("many");
        overview_reply(
            &mut app,
            json!({"projects":[row],"counts":{"open_decisions":0,"blocked":0,"attention":0}}),
            vec![],
        );
        render(&mut app, 120, 30);
        let message = format!("{field} in a workspace project");
        assert!(
            app.status.contains(&message)
                || app
                    .overview_error
                    .as_ref()
                    .is_some_and(|text| text.contains(&message)),
            "{field}: {}",
            app.status
        );
    }
}

#[test]
fn files_refresh_second_page() {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::ProjectFiles))
        .unwrap();
    check_second_page_refresh(app);
}

#[test]
fn unavailable_projects_keep_workspace_coverage_visible_through_refresh() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let available = json!([{"project":"/one","attention":0},{"project":"/two","attention":0}]);
    let partial = json!([{"project":"/one","attention":0},{"project":"/two","error":{"code":"not_found","message":"offline","fix":"Check the folder."}}]);
    let offline = json!([{"project":"/one","error":{"code":"not_found","message":"offline","fix":"Check the folder."}},{"project":"/two","error":{"code":"not_found","message":"offline","fix":"Check the folder."}}]);
    let item =
        json!({"id":"ONE-T-1","title":"Compare revisions","project":"/one","status":"blocked"});
    for (projects, items, notice, stale, work) in [
        (
            &offline,
            vec![],
            Some("2 of 2 projects unavailable"),
            false,
            false,
        ),
        (
            &partial,
            vec![],
            Some("1 of 2 projects unavailable"),
            false,
            false,
        ),
        (
            &partial,
            vec![item.clone()],
            Some("1 of 2 projects unavailable"),
            false,
            true,
        ),
        (
            &offline,
            vec![],
            Some("2 of 2 projects unavailable"),
            true,
            true,
        ),
        (&available, vec![], None, false, false),
    ] {
        press(&mut app, KeyCode::Char('r'));
        app.refresh_if_changed();
        overview_reply(
            &mut app,
            json!({"projects":projects,"counts":{"attention":items.len(),"open_decisions":0,"blocked":items.len()},"blocked":items}),
            vec![],
        );
        app.refresh_if_changed();
        let (screen, _) = render(&mut app, 80, 24);
        if let Some(notice) = notice {
            assert!(render(&mut app, 120, 30).0.contains("two"));
            assert!(
                app.loc.owner["unavailable_notice"]
                    .as_str()
                    .unwrap()
                    .contains(notice)
                    && (screen.contains("r retry") || screen.contains("✓ one is readable again."))
                    && screen.contains("two"),
                "{screen}"
            );
            assert_eq!(
                screen.contains("Check the folder."),
                notice.starts_with("1 of"),
                "{screen}"
            );
            assert!(!screen.contains("Nothing needs"), "{screen}");
        } else {
            assert!(screen.contains("Nothing needs you right now"), "{screen}");
        }
        assert_eq!(screen.contains("previously loaded work"), stale, "{screen}");
        assert_eq!(screen.contains("Compare revisions"), work, "{screen}");
    }
}

#[test]
fn register_resolves_relative_directory_and_keeps_a_refused_draft() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('R'));
    control(&mut app, 'u');
    paste(&mut app, "new-folder");
    control(&mut app, 's');
    let (id, args) = take_tool(&mut app, "project_add");
    assert_eq!(
        args["project"],
        std::env::current_dir()
            .unwrap()
            .join("new-folder")
            .to_str()
            .unwrap()
    );
    control(&mut app, 's');
    assert!(app.requests.is_empty(), "Duplicate submit during the write");
    let error = serde_json::from_value::<service::ServiceError>(json!({
        "code":"invalid_argument","message":"Directory could not be read",
        "fix":"Give the absolute path of an existing directory."
    }))
    .unwrap();
    app.accept(id, Err(error.into()));
    let screen = render(&mut app, 80, 24).0;
    assert!(
        screen.contains("new-folder")
            && screen.contains("Give the absolute path of an existing directory."),
        "{screen}"
    );
}

#[test]
fn project_tabs_keep_the_project_scope() {
    let mut app = ready();
    app.project(PROJECT.into());
    respond(&mut app, json!({"items":[]}));
    for (view, operation, expected_footer) in [
        (
            View::Inbox(crate::tui::app::DecisionFilter::Open),
            "task_decisions",
            "→/enter answer or open · tab next project · v next segment",
        ),
        (
            View::Timeline,
            "timeline",
            "→/enter open task · tab next project · i details",
        ),
        (
            View::ProjectFiles,
            "artifact_list",
            "→/enter details · tab next project",
        ),
    ] {
        press(
            &mut app,
            KeyCode::Char(match view {
                View::Inbox(_) => '2',
                View::Timeline => '3',
                _ => '6',
            }),
        );
        assert!(app.loc.view == view);
        let (id, args) = take_tool(&mut app, operation);
        assert_eq!(args["project"], PROJECT);
        let items = if view == View::Timeline {
            assert!(args.get("all").is_none());
            json!([{"project":PROJECT,"task_id":"T1","type":"note","task_title":"Inspect lamp",
                "text":"Project timeline note.","recorded_at":"2026-12-17T13:45:00Z",
                "event_id":"project-note","revision":4,"author":{"kind":"owner"}}])
        } else {
            json!([])
        };
        app.accept(id, Ok(Reply::Data(json!({"items":items}))));
        let (screen, _) = render(&mut app, 120, 40);
        let footer = footer_row(&screen).trim_start();
        assert!(footer.starts_with(expected_footer), "{screen}");

        if view == View::Timeline {
            assert!(screen.contains("ALPHA / TIMELINE"), "{screen}");
            assert!(screen.contains("logs off"), "{screen}");
            assert!(screen.contains("Project timeline note."), "{screen}");
            assert!(!screen.contains("project-note"), "{screen}");
            press(&mut app, KeyCode::Char('i'));
            assert!(
                render(&mut app, 120, 40)
                    .0
                    .contains("Event project-note · r4")
            );

            press(&mut app, KeyCode::Char('F'));
            for _ in 0..7 {
                press(&mut app, KeyCode::Tab);
            }
            press(&mut app, KeyCode::Char('T'));
            press(&mut app, KeyCode::Char('1'));
            app.submit().unwrap();
            let (id, args) = take_tool(&mut app, "timeline");
            assert_eq!(args["project"], PROJECT);
            assert_eq!(args["task"], "T1");
            app.accept(id, Ok(Reply::Data(json!({"items":items}))));
            let (screen, _) = render(&mut app, 120, 40);
            assert!(screen.contains("F filter · T1"), "{screen}");
            assert!(footer_row(&screen).contains("tab next project"), "{screen}");
        }
    }
    press(&mut app, KeyCode::Char('3'));
    assert!(app.loc.view == View::Timeline);
}

#[test]
fn an_unreadable_project_shows_the_served_cause_in_the_banner_and_the_project_list() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let mut reply = json!({
        "projects":[{"project":PROJECT,"attention":0},{"project":"/work/Harbor","key":"HRB","attention":0}],
        "counts":{"attention":0,"open_decisions":0,"blocked":0}
    });
    reply["projects"][1]["error"] = json!({
        "code":"project_unavailable","message":"Cannot read the project folder: Permission denied (os error 13) (/work/Harbor)",
        "cause":"Permission denied (os error 13)","fix":"Check the project folder."
    });
    overview_reply(&mut app, reply, vec![]);
    let banner = render(&mut app, 160, 30).0;
    assert!(
        banner.contains("HRB  Harbor could not be read: Permission denied (os error 13)."),
        "{banner}"
    );
    press(&mut app, KeyCode::Char('6'));
    let list = render(&mut app, 160, 30).0;
    assert!(list.contains("Permission denied"), "{list}");
}

#[test]
fn retrying_a_project_read_error_toasts_recovery() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let bad = json!({"project": PROJECT, "key": null, "default_key": "ALPHA", "error": {
        "code": "project_unavailable", "message": "Cannot read Alpha.", "fix": "Restore access."
    }});
    overview_reply(
        &mut app,
        json!({"projects":[bad],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
    let (screen, _) = render(&mut app, 120, 24);
    assert!(
        screen.contains("! Alpha could not be read: Cannot read Alpha.")
            && screen.contains("Restore access.")
    );
    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"key":"ALP","attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
    let screen = render(&mut app, 120, 24).0;
    assert!(
        screen
            .lines()
            .last()
            .unwrap()
            .contains("✓ Alpha is readable again.")
    );
    assert_eq!(
        app.project_keys.get(PROJECT).map(String::as_str),
        Some("ALP")
    );
}

#[test]
fn empty_workspace_keeps_the_register_shortcut_in_the_footer() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
    for width in [80, 120, 160] {
        let (screen, _) = render(&mut app, width, 24);
        assert!(
            !screen.lines().next().unwrap().contains("Needs you 0"),
            "{screen}"
        );
        assert!(
            !screen
                .lines()
                .skip(3)
                .any(|line| line.contains("Needs you")),
            "{screen}"
        );
        assert!(
            screen.contains("Register a directory to start tracking its work."),
            "{screen}"
        );
        assert!(
            screen.contains("R registers this directory, or run ori project add in it."),
            "{screen}"
        );
        assert!(
            screen
                .lines()
                .last()
                .unwrap()
                .contains("R register this directory"),
            "{screen}"
        );
        assert_eq!(screen.matches("R register ").count(), 1, "{screen}");
    }
}

#[test]
fn refusing_registration_renders_hints_and_the_refusal_after_the_fields() {
    let mut app = refused_register_form();
    let (screen, _) = render(&mut app, 120, 40);
    let lines = screen.lines().collect::<Vec<_>>();
    let key = lines
        .iter()
        .position(|line| line.contains("optional; letters for task IDs"))
        .unwrap();
    assert!(
        lines[..key]
            .iter()
            .any(|line| line.contains("Directory") && line.contains("required"))
    );
    assert!(
        lines
            .iter()
            .skip(key + 1)
            .any(|line| line.contains("Ori did not register ")),
        "{screen}"
    );
}

#[test]
fn project_popup_keeps_selection_out_of_needs_you() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":1}],"counts":{"attention":1,"open_decisions":1,"blocked":0},
            "decisions_open":[{"project":PROJECT,"id":"Q1","type":"decision",
                "title":"Which lamp supplier should we use?"}]}),
        vec![],
    );
    let now = jiff::Timestamp::UNIX_EPOCH;
    let (before, _) = render_buffer(&mut app, 80, 24, now);
    let selected = before
        .content
        .chunks(80)
        .find(|line| {
            line.iter()
                .any(|cell| cell.symbol() == theme::SELECTION_BAR)
        })
        .unwrap();
    assert!(
        selected[32]
            .modifier
            .contains(ratatui::style::Modifier::REVERSED)
    );

    key(&mut app, KeyEvent::from(KeyCode::Char('P'))).unwrap();
    assert!(app.project_popup());
    let (with_popup, _) = render_buffer(&mut app, 80, 24, now);
    assert_selection_is_inside_overlay(&with_popup, Rect::new(0, 1, 32, 22));
}

#[test]
fn project_picker_leaves_only_the_selected_project_highlighted() {
    let now = jiff::Timestamp::UNIX_EPOCH;
    let mut positions = Vec::new();
    for (view, mut app) in selection_views()
        .into_iter()
        .filter(|(view, _)| matches!(*view, "2" | "t"))
    {
        app.rows.truncate(1);
        press(&mut app, KeyCode::Char('P'));
        assert_eq!(app.top_layer(), Layer::Projects);
        assert!(app.project_popup(), "{view} at 120 columns");
        let (buffer, _) = render_buffer(&mut app, 120, 40, now);
        let bars = buffer
            .content()
            .iter()
            .enumerate()
            .filter(|(_, cell)| cell.symbol() == theme::SELECTION_BAR)
            .map(|(i, _)| (i % 120, i / 120))
            .collect::<Vec<_>>();
        positions.push((view, bars));
    }
    assert_eq!(positions, [("2", vec![(1, 8)]), ("t", vec![(1, 8)])]);
}

#[test]
fn project_popup_preserves_page_cells_outside_the_panel() {
    let mut app = ready();
    app.project(PROJECT.into());
    respond(
        &mut app,
        json!({"items":[{"parent":null,"id":"T1","title":"Inspect source before releasing the harbour beacon","status":"planned"}]}),
    );
    let now = jiff::Timestamp::UNIX_EPOCH;
    let height = 24;
    let panel_width = 32;
    for width in [80, 109, 149, 150, 160] {
        let (before, _) = render_buffer(&mut app, width, height, now);
        key(&mut app, KeyEvent::from(KeyCode::Char('P'))).unwrap();
        assert!(app.project_popup());
        let (with_popup, hits) = render_buffer(&mut app, width, height, now);

        assert_eq!(with_popup[(2, 3)].symbol(), "4");
        assert!(
            hits.iter().all(|(rect, hit)| {
                matches!(hit, Hit::Binding(_)) || rect.right() <= panel_width
            })
        );
        let mut scrimmed = before.clone();
        theme::Theme::Terminal
            .palette()
            .scrim(&mut scrimmed, Rect::new(0, 0, width, height - 1));
        for y in 0..height - 1 {
            let first_visible = if y < 3 { 0 } else { panel_width };
            for x in first_visible..width {
                assert_overlay_preserves_cell(&scrimmed, &with_popup, x, y);
            }
        }
        press(&mut app, KeyCode::Esc);
        assert_eq!(render_buffer(&mut app, width, height, now).0, before);
    }
}

#[test]
fn project_files_show_frame_12_names_and_details_at_80_and_120_columns() {
    let mut app = ready();
    app.project(PROJECT.to_owned());
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('6'));
    let name = "Light characteristic chart";
    let location = "example.test/charts/beacon";
    respond(
        &mut app,
        json!({"items":[
            {"name":name,"url":format!("https://{location}"),"task_id":"BCN-T-3",
             "recorded_at":"1970-01-01T00:00:00Z","author":{"kind":"owner"}},
            {"name":"beacon-report.txt","source":"stored","size":25,"task_id":"BCN-T-3",
             "recorded_at":"1970-01-01T00:00:00Z","author":{"agent":"Harbour review agent"}},
            {"name":"Lantern drawings","path":"/work/beacon/drawings/lantern.pdf","task_id":"BCN-M-4",
             "recorded_at":"1970-01-01T00:00:00Z","author":{"agent":"tide-planner"}},
            {"name":"harbour-plan.md","source":"stored","size":1229,
             "recorded_at":"1969-12-31T00:00:00Z","author":{"kind":"owner"}}
        ]}),
    );
    let (screen, hits) = render(&mut app, 80, 24);
    let lines: Vec<_> = screen.lines().collect();
    let rows: Vec<_> = hits
        .iter()
        .filter_map(|(rect, hit)| matches!(hit, Hit::Open(_)).then_some(lines[usize::from(rect.y)]))
        .collect();
    assert_eq!(rows.len(), 4, "{screen}");
    for (row, (name, kind, size)) in rows.iter().zip([
        (name, "link", ""),
        ("beacon-report.txt", "stored", "25 B"),
        ("Lantern drawings", "linked", ""),
        ("harbour-plan.md", "stored", "1.2 KB"),
    ]) {
        assert!(
            row.contains(name) && row.contains(kind) && row.contains(size),
            "{row}"
        );
    }
    let wide = render(&mut app, 160, 40).0;
    assert!(
        wide.contains("FILE · Light characteristic chart")
            && wide.contains("BCN-T-3")
            && wide.contains("example.test/chart"),
        "{wide}"
    );
}

#[test]
fn all_projects_keeps_two_cells_between_the_path_and_decisions() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('6'));
    let mut row = project_row(&format!("/{}/Alpha", "projects/".repeat(20)));
    row["open_decisions"] = 3.into();
    app.rows = vec![row];
    let screen = render(&mut app, 120, 40).0;
    let row = screen.lines().find(|line| line.contains("3 dec")).unwrap();
    assert!(
        row.contains("…")
            && row.contains("/Alpha")
            && row.contains("3 dec")
            && row.find("/Alpha").unwrap() + 6 < row.find("3 dec").unwrap(),
        "{row}"
    );
}

#[test]
fn project_file_requests_versions_for_details() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('6'));
    respond(
        &mut app,
        json!({"items":[{"name":"log.txt","revision":7,"source":"stored"}]}),
    );
    press(&mut app, KeyCode::Enter);
    assert!(
        matches!(app.requests.last(),Some((_,Query::FileDetails(args))) if args["versions"]==true)
    );
}

#[tokio::test]
async fn project_overview_skips_workspace_tasks() {
    service::overview(&ReviewClient, false).await.unwrap();
}
#[test]
fn review_projects_default() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('6'));
    assert!(app.loc.view == View::ProjectFiles);
    press(&mut app, KeyCode::Char('p'));
    assert!(
        app.loc.view == View::Projects(ProjectSegment::Registered) && app.loc.project.is_none()
    );
}
#[test]
fn review_projects_status() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('6'));
    press(&mut app, KeyCode::Char('1'));
    let screen = render(&mut app, 120, 40).0;
    let footer = footer_row(&screen);
    assert!(
        !footer.contains("registered") && !footer.contains("with open work"),
        "{footer}"
    );
}
#[test]
fn project_file_save() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('A'));
    respond(
        &mut app,
        json!({"items":[{"name":"lamp.pdf","source":"stored","revision":2,"version_count":2}]}),
    );
    let text = render(&mut app, 120, 40).0;
    assert!(text.contains("2 revisions") && text.contains("s save a copy"));
    press(&mut app, KeyCode::Char('s'));
    assert!(matches!(app.mode, Mode::Form(_)));
}

#[test]
fn review_project_prompt() {
    let mut app = ready();
    app.error("Choose a project first");
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen
            .lines()
            .last()
            .unwrap()
            .contains("Choose a project first")
    );
    press(&mut app, KeyCode::Char('?'));
    assert!(
        !render(&mut app, 120, 40)
            .0
            .contains("Choose a project first")
    );
}
#[test]
fn selected_project_file_shows_size_once() {
    let mut app = ready();
    app.set_view(View::ProjectFiles);
    app.rows = vec![json!({"name":"notes","task_id":"T1","size":2048,"source":"stored"})];
    let screen = render(&mut app, 120, 40).0;
    assert_eq!(
        screen
            .lines()
            .filter(|l| l.contains("2 KB") && l.contains("stored"))
            .count(),
        1,
        "{screen}"
    );
    assert!(!screen.contains("rnull"));
}
#[test]
fn a_long_preview_value_starts_on_its_label_row() {
    let path = "/work/Alpha/drawings/harbour-lights/north-pier-lantern-assembly-notes.pdf";
    let mut app = ready();
    app.set_view(View::ProjectFiles);
    app.rows =
        vec![json!({"name":"notes","task_id":"T1","size":2048,"source":"linked","path":path})];
    let screen = render(&mut app, 120, 40).0;
    let row = screen
        .lines()
        .find(|line| line.contains("│ source") || line.contains("│source"))
        .unwrap_or_else(|| panic!("{screen}"));
    assert!(row.contains("/work/"), "{row}");
}

#[test]
fn regression_project_layer_retry() {
    for width in [80, 160] {
        let mut app = ready();
        app.overview.as_mut().unwrap().status["projects"][0] = json!({"project":PROJECT,"error":{"code":"project_unavailable","message":"Cannot read Alpha.","fix":"Restore access."}});
        app.toggle_projects();
        let screen = render(&mut app, width, 24).0;
        assert!(
            footer_row(&screen).contains("r retry"),
            "missing project retry"
        );
        press(&mut app, KeyCode::Char('r'));
        app.refresh_if_changed();
        assert!(matches!(
            app.requests.pop(),
            Some((_, Query::Overview { .. }))
        ));
    }
}

#[test]
fn projects_overview_error_offers_retry() {
    let mut app = ready();
    app.overview_error = Some("Cannot read overview".into());
    app.toggle_projects();
    check_read_retry(&mut app);
}

#[test]
fn project_columns_share_the_same_right_edge() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('6'));
    let counted = |project: &str, decisions: u64| {
        let mut row = project_row(project);
        row["open_decisions"] = decisions.into();
        row
    };
    let mut alpha = counted("/work/Alpha", 2);
    alpha["last_activity_at"] = "1970-01-01T00:00:00Z".into();
    app.rows = vec![alpha, counted("/work/Beta", 0), counted("/work/Gamma", 3)];
    for w in [80, 120, 160] {
        let screen = render(&mut app, w, 24).0;
        let rows = screen
            .lines()
            .map(|l| l.split('│').next().unwrap())
            .filter(|l| l.contains("/work/") && l.contains(" open · "))
            .collect::<Vec<_>>();
        let column = |row: &str, s: &str| row[..row.find(s).unwrap()].chars().count();
        assert_eq!(rows.len(), 3, "{screen}");
        assert_eq!(column(rows[0], "2 dec"), column(rows[2], "3 dec"));
        assert_eq!(column(rows[0], "0 open"), column(rows[1], "0 open"));
        assert_eq!(column(rows[0], "/work/"), column(rows[1], "/work/"));
    }
}
#[test]
fn picker_number_keys_match_navigation() {
    let mut app = ready();
    key(&mut app, KeyEvent::from(KeyCode::Char('p'))).unwrap();
    press(&mut app, KeyCode::Char('5'));
    assert!(matches!(app.loc.view, View::AllFlows(_)));
    assert!(!app.project_popup());
}

#[test]
fn compact_picker_reports_hidden_projects() {
    let mut app = ready();
    app.projects.extend((1..=8).map(|n| format!("/work/P{n}")));
    key(&mut app, KeyEvent::from(KeyCode::Char('P'))).unwrap();
    let screen = render(&mut app, 40, 12).0;
    assert!(
        screen
            .lines()
            .any(|line| line.contains("Projects") && line.contains("more")),
        "{screen}"
    );
}

#[test]
fn removed_scope_is_dropped_when_a_layer_closes() {
    for covered in [false, true] {
        let mut app = ready();
        if covered {
            press(&mut app, KeyCode::Char('?'));
        }
        app.retry();
        app.refresh_if_changed();
        overview_reply(
            &mut app,
            json!({"projects":[{"project":"/work/Beta","attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
            vec![],
        );
        app.refresh_if_changed();
        if covered {
            assert!(app.top_layer() == Layer::Keys);
            press(&mut app, KeyCode::Esc);
            app.refresh_if_changed();
        }
        assert!(app.loc.project.is_none(), "covered={covered}");
        assert!(matches!(app.loc.view, View::AllTasks(_)));
        app.back();
        assert!(app.loc.project.is_none());
    }
}

mod start_directory {
    use super::*;
    use std::path::PathBuf;

    const ATL: &str = "/w/ATL";
    const ATL2: &str = "/w/ATL2";
    const BCN: &str = "/w/BCN";

    fn registry(projects: &[&str]) -> Value {
        json!({
            "projects": projects.iter().map(|path| json!({"project": path,"attention":0})).collect::<Vec<_>>(),
            "counts": {"attention":0,"open_decisions": 0, "blocked": 0},
        })
    }

    fn from_directory(directory: &str, projects: &[&str]) -> App {
        let mut app = App::new(
            Start::Directory(PathBuf::from(directory)),
            jiff::tz::TimeZone::UTC,
        );
        assert!(matches!(
            app.requests.as_slice(),
            [(_, Query::Overview { needs_you: true })]
        ));
        overview_reply(&mut app, registry(projects), vec![]);
        app
    }

    fn asks_for_project_page(app: &mut App, project: &str) -> bool {
        app.request_page_details();
        app.requests
            .iter()
            .any(|(_, query)| matches!(query, Query::ProjectPage(path) if path == project))
    }

    fn scope_bar(app: &mut App, width: u16) -> String {
        render(app, width, 36).0.lines().next().unwrap().to_owned()
    }

    #[test]
    fn starting_in_a_project_subdirectory_opens_its_needs_tab() {
        let mut app = from_directory("/w/ATL2/src", &[ATL, ATL2, BCN]);
        assert_eq!(app.loc.project.as_deref(), Some(ATL2));
        assert!(matches!(app.loc.view, View::Workspace));
        assert!(app.trail_is_empty());
        assert!(asks_for_project_page(&mut app, ATL2));
        let bar = scope_bar(&mut app, 120);
        assert!(
            bar.contains("[ATL2") && !bar.contains("[All Projects]"),
            "{bar}"
        );
        assert!(render(&mut app, 120, 36).0.contains("ATL2 / NEEDS YOU"));
    }

    #[test]
    fn scope_tabs_list_the_working_project_directly_after_all_projects() {
        let mut app = from_directory("/w/ATL2/src", &[ATL, ATL2, BCN, "/w/HRB"]);
        let bar = scope_bar(&mut app, 120);
        let at = |label: &str| {
            bar.find(label)
                .unwrap_or_else(|| panic!("{label} in {bar}"))
        };
        assert!(
            at("All Projects") < at("ATL2") && at("ATL2") < at("ATL ") && at("ATL ") < at("BCN"),
            "{bar}"
        );
        press(&mut app, KeyCode::Tab);
        assert_eq!(app.loc.project.as_deref(), Some(ATL));
        press(&mut app, KeyCode::BackTab);
        press(&mut app, KeyCode::BackTab);
        assert!(app.loc.project.is_none());
        press(&mut app, KeyCode::Tab);
        assert_eq!(app.loc.project.as_deref(), Some(ATL2));
        app.select_scope(2);
        assert_eq!(app.loc.project.as_deref(), Some(ATL));
    }

    #[test]
    fn starting_outside_registered_projects_opens_all_projects() {
        for directory in ["/w", "/elsewhere", "/w/ATL2x"] {
            let mut app = from_directory(directory, &[ATL, ATL2, BCN]);
            assert!(app.loc.project.is_none(), "{directory}");
            assert!(matches!(app.loc.view, View::Workspace));
            assert!(scope_bar(&mut app, 120).contains("[All Projects]"));
            assert!(!asks_for_project_page(&mut app, ATL2), "{directory}");
        }
    }

    #[test]
    fn start_directory_does_not_override_navigation_before_the_first_overview() {
        let mut app = App::new(
            Start::Directory(PathBuf::from("/w/ATL2/src")),
            jiff::tz::TimeZone::UTC,
        );
        press(&mut app, KeyCode::Char('4'));
        overview_reply(&mut app, registry(&[ATL, ATL2, BCN]), vec![]);
        assert!(matches!(app.loc.view, View::AllTasks(_)));
        assert!(app.loc.project.is_none());

        let mut app = App::new(
            Start::Directory(PathBuf::from("/w/ATL2/src")),
            jiff::tz::TimeZone::UTC,
        );
        press(&mut app, KeyCode::Char('P'));
        overview_reply(&mut app, registry(&[ATL, ATL2, BCN]), vec![]);
        assert!(app.loc.project.is_none());
    }

    #[test]
    fn start_directory_resolves_once() {
        let mut app = from_directory("/w/ATL2/src", &[ATL, ATL2, BCN]);
        press(&mut app, KeyCode::Char('p'));
        assert!(app.loc.project.is_none());
        overview_reply_again(&mut app, &[ATL, ATL2, BCN, "/w/ATL2/src"]);
        assert!(app.loc.project.is_none());
    }

    #[test]
    fn a_project_registered_below_the_start_is_not_picked_up_later() {
        let mut app = from_directory("/w/ATL2/src", &[ATL, BCN]);
        assert!(app.loc.project.is_none());
        overview_reply_again(&mut app, &[ATL, ATL2, BCN]);
        assert!(app.loc.project.is_none());
    }

    fn overview_reply_again(app: &mut App, projects: &[&str]) {
        app.retry();
        app.refresh_if_changed();
        overview_reply(app, registry(projects), vec![]);
    }

    #[test]
    fn escape_at_start_keeps_the_resolved_scope() {
        let mut app = from_directory("/w/ATL2/src", &[ATL, ATL2, BCN]);
        press(&mut app, KeyCode::Esc);
        assert_eq!(app.loc.project.as_deref(), Some(ATL2));
        assert!(app.trail_is_empty());
    }

    #[test]
    fn starting_in_an_unreadable_project_scopes_it_like_the_tab_reached_screen() {
        let unreadable = json!({
            "projects": [
                {"project": ATL,"attention":0},
                {"project": ATL2, "error": {"code": "unreadable", "message": "Cannot read the ledger.", "fix": "Check the file permissions."}},
            ],
            "counts": {"attention":0,"open_decisions": 0, "blocked": 0},
        });
        let mut started = App::new(
            Start::Directory(PathBuf::from("/w/ATL2/src")),
            jiff::tz::TimeZone::UTC,
        );
        overview_reply(&mut started, unreadable.clone(), vec![]);
        assert_eq!(started.loc.project.as_deref(), Some(ATL2));
        assert!(!asks_for_project_page(&mut started, ATL2));

        let mut tabbed = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        overview_reply(&mut tabbed, unreadable, vec![]);
        press(&mut tabbed, KeyCode::Tab);
        press(&mut tabbed, KeyCode::Tab);
        assert_eq!(tabbed.loc.project.as_deref(), Some(ATL2));

        let body = |app: &mut App| {
            render(app, 120, 36)
                .0
                .lines()
                .skip(1)
                .collect::<Vec<_>>()
                .join("\n")
        };
        assert_eq!(body(&mut started), body(&mut tabbed));
    }

    #[test]
    fn explicit_unregistered_path_keeps_the_register_prompt() {
        let mut app = App::new(Start::Project("/elsewhere".into()), jiff::tz::TimeZone::UTC);
        assert!(matches!(
            app.requests.as_slice(),
            [(_, Query::Overview { .. })]
        ));
        overview_reply(&mut app, registry(&[ATL, ATL2]), vec![]);
        assert!(app.unregistered);
        app.request_page_details();
        let bar = scope_bar(&mut app, 120);
        assert!(
            !bar.contains("[All Projects]") && !bar.contains('['),
            "{bar}"
        );
        assert!(
            app.requests.is_empty(),
            "no daemon call carries an unregistered path"
        );
        assert!(
            render(&mut app, 120, 36)
                .0
                .contains("This folder is not registered. Press R to register it.")
        );
        press(&mut app, KeyCode::Char('R'));
        let Mode::Form(form) = &app.mode else {
            panic!("register form")
        };
        assert!(
            form.fields
                .iter()
                .any(|field| field.input.value == "/elsewhere")
        );
    }

    #[test]
    fn explicit_path_that_cannot_be_probed_keeps_the_path_and_reports_the_error() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let locked = root.path().canonicalize().unwrap().join("locked");
        std::fs::create_dir_all(locked.join("inner")).unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
        let path = locked.join("inner").to_str().unwrap().to_owned();
        let mut app = App::new(Start::Project(path.clone()), jiff::tz::TimeZone::UTC);
        overview_reply(&mut app, registry(&[ATL]), vec![]);
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(app.loc.project.as_deref(), Some(path.as_str()));
        assert!(
            app.error && app.status.starts_with("resolve project: "),
            "{}",
            app.status
        );
    }

    #[test]
    fn unprobeable_working_directory_reports_the_error_and_opens_all_projects() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let locked = root.path().canonicalize().unwrap().join("locked");
        std::fs::create_dir_all(locked.join("inner")).unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
        let mut app = App::new(
            Start::Directory(locked.join("inner")),
            jiff::tz::TimeZone::UTC,
        );
        overview_reply(&mut app, registry(&[ATL]), vec![]);
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert!(app.loc.project.is_none());
        assert!(
            app.error && app.status.starts_with("resolve working directory: "),
            "{}",
            app.status
        );
    }

    #[test]
    fn explicit_path_inside_a_project_resolves_to_the_registered_project() {
        let mut app = App::new(
            Start::Project("/w/ATL2/src".into()),
            jiff::tz::TimeZone::UTC,
        );
        assert!(matches!(
            app.requests.as_slice(),
            [(_, Query::Overview { .. })]
        ));
        overview_reply(&mut app, registry(&[ATL, ATL2, BCN]), vec![]);
        assert_eq!(app.loc.project.as_deref(), Some(ATL2));
        assert!(matches!(app.loc.view, View::Tree(_)));
        assert!(!app.tree_states.contains_key("/w/ATL2/src"));
        let (_, args) = take_tool(&mut app, "task_list");
        assert_eq!(args["project"], ATL2);
    }

    #[test]
    fn an_orphaned_ledger_in_the_working_directory_keeps_the_register_prompt() {
        let root = tempfile::tempdir().unwrap();
        let orphan = root.path().canonicalize().unwrap().join("inner");
        std::fs::create_dir_all(orphan.join("x")).unwrap();
        std::fs::create_dir_all(orphan.join(".ori")).unwrap();
        std::fs::write(orphan.join(".ori/ledger.db"), b"").unwrap();
        for ancestor in root.path().canonicalize().unwrap().ancestors() {
            assert!(
                !ancestor.join(".ori/ledger.db").exists(),
                "{} sits below an unregistered ledger",
                ancestor.display()
            );
        }
        let mut app = App::new(Start::Directory(orphan.join("x")), jiff::tz::TimeZone::UTC);
        overview_reply(&mut app, registry(&[ATL]), vec![]);
        let expected = orphan.to_str().unwrap();
        assert_eq!(app.loc.project.as_deref(), Some(expected));
        assert!(app.unregistered);
        let bar = scope_bar(&mut app, 120);
        assert!(
            !bar.contains("[All Projects]") && !bar.contains('['),
            "{bar}"
        );
        press(&mut app, KeyCode::Char('R'));
        let Mode::Form(form) = &app.mode else {
            panic!("register form")
        };
        assert!(
            form.fields
                .iter()
                .any(|field| field.input.value == expected)
        );
    }

    #[test]
    fn start_canonicalizes_the_working_directory_through_symlinks() {
        let root = tempfile::tempdir().unwrap();
        let real = root.path().join("real");
        std::fs::create_dir(&real).unwrap();
        let link = root.path().join("link");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let Start::Directory(resolved) = start(None, &link).unwrap() else {
            panic!("directory start")
        };
        assert_eq!(resolved, real.canonicalize().unwrap());
    }

    #[test]
    fn explicit_path_takes_precedence_over_the_working_directory() {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        std::fs::create_dir(&project).unwrap();
        let Start::Project(path) = start(Some(project.clone()), root.path()).unwrap() else {
            panic!("project start")
        };
        assert_eq!(path, project.canonicalize().unwrap().to_str().unwrap());
    }

    #[test]
    fn start_fails_with_context_when_a_path_cannot_be_resolved() {
        let root = tempfile::tempdir().unwrap();
        let missing = root.path().join("missing");
        let error = start(Some(missing.clone()), root.path()).err().unwrap();
        assert!(
            format!("{error:#}").contains(&format!("resolve {}", missing.display())),
            "{error:#}"
        );
        let error = start(None, &missing).err().unwrap();
        assert!(
            format!("{error:#}").contains("resolve working directory"),
            "{error:#}"
        );
    }
}

#[test]
fn project_picker_offers_register() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('1'));
    press(&mut app, KeyCode::Char('P'));
    assert_eq!(app.top_layer(), Layer::Projects);
    for _ in 0..4 {
        press(&mut app, KeyCode::Down);
    }
    let screen = render(&mut app, 120, 36).0;
    assert!(screen.contains(REGISTER_ROW), "{screen}");
    assert_eq!(app.focused_project(), Some(app.projects.len()));
    press(&mut app, KeyCode::Enter);
    assert!(register_form_open(&app));
    assert_eq!(app.loc.project.as_deref(), Some(PROJECT));
}

#[test]
fn projects_view_offers_register() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    let rows = app.rows.len();
    for _ in 0..rows + 3 {
        press(&mut app, KeyCode::Down);
    }
    let screen = render(&mut app, 120, 36).0;
    assert!(screen.contains(REGISTER_ROW), "{screen}");
    press(&mut app, KeyCode::Enter);
    assert!(register_form_open(&app));
}

mod file_rows {
    use super::*;

    const DIGEST: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    const ADDRESS: &str = "https://example.org/very/long/path/to/the/specification/document/that/overflows/every/line/of/the/widest/terminal/anyone/would/reasonably/use/today/and/then/some";

    fn files() -> Vec<Value> {
        vec![
            json!({"name":"report.txt","task_id":"T1","source":"stored","revision":12,"size":2_300_000,
                "sha256":DIGEST,"author":{"kind":"owner"},"recorded_at":"1970-01-01T00:00:00Z","version_count":2}),
            json!({"name":"datasheet","url":ADDRESS,"revision":2,
                "author":{"agent":"harbour-reviewer","session":"s-1"},"recorded_at":"1970-01-01T00:00:00Z"}),
        ]
    }

    fn now() -> jiff::Timestamp {
        "1970-01-04T00:00:00Z".parse().unwrap()
    }

    fn project_files() -> App {
        let mut app = ready();
        app.set_view(View::ProjectFiles);
        app.rows = files();
        app
    }

    fn inspector_files() -> App {
        let mut app = ready();
        let task = json!({"id":"T1","title":"Inspect source","project":PROJECT});
        files_tab(&mut app, json!({"record":task,"page":{"items":[]}}));
        respond(&mut app, json!({"record":task,"page":{"items":files()}}));
        app
    }

    fn check(mut app: App, width: u16, height: u16) {
        let screen = render_at(&mut app, width, height, now()).0;
        let lines: Vec<&str> = screen.lines().collect();
        let first = lines
            .iter()
            .position(|line| line.contains("report.txt") && line.contains("r12"))
            .unwrap_or_else(|| panic!("{screen}"));
        let facts = |line: &str| {
            ["T1", "stored", "r12", "3 d ago", "2.3 MB"]
                .iter()
                .all(|fact| line.contains(fact))
        };
        assert!(
            facts(lines[first]) || facts(lines[first + 1]),
            "{width}: {screen}"
        );
        assert!(
            lines[first].contains("T1"),
            "{width}: owner stays on the first line\n{screen}"
        );
        let detail = lines[first + 1];
        assert!(
            detail.contains("You · sha256:01234567") && !detail.contains("012345678"),
            "{width}: {screen}"
        );
        let link = lines
            .iter()
            .position(|line| line.contains("datasheet"))
            .unwrap();
        assert!(lines[link].contains("Project"), "{width}: {screen}");
        assert!(
            lines[link].contains("linked") || lines[link + 1].contains("linked"),
            "{width}: {screen}"
        );
        let address = lines[link + 1];
        assert!(
            address.contains("harbour-reviewer · https://example.org")
                && address.contains('…')
                && !address.contains("session"),
            "{width}: {screen}"
        );
    }

    #[test]
    fn project_files_rows_follow_the_book() {
        for (width, height) in [(80, 24), (120, 36)] {
            check(project_files(), width, height);
        }
    }

    #[test]
    fn kind_revision_and_age_align_when_a_size_is_missing() {
        for mut app in [project_files(), inspector_files()] {
            let screen = render_at(&mut app, 120, 36, now()).0;
            let column = |needle: &str, line_with: &str| {
                let line = screen
                    .lines()
                    .find(|line| line.contains(line_with) && line.contains(needle))
                    .unwrap_or_else(|| panic!("{needle}\n{screen}"));
                line[..line.find(needle).unwrap()].chars().count()
            };
            assert_eq!(
                column("stored", "T1"),
                column("linked", "Project"),
                "{screen}"
            );
            assert_eq!(column("r12", "T1"), column("r2 ", "Project"), "{screen}");
            assert_eq!(
                column("3 d ago", "T1"),
                column("3 d ago", "Project"),
                "{screen}"
            );
        }
    }

    #[test]
    fn linked_local_paths_read_linked_and_project_files_read_project() {
        let mut app = project_files();
        app.rows = vec![
            json!({"name":"drawing.pdf","source":"linked","path":"/work/Alpha/drawing.pdf","revision":3,
                "author":{"kind":"owner"},"recorded_at":"1970-01-01T00:00:00Z"}),
        ];
        let screen = render_at(&mut app, 120, 36, now()).0;
        let row = screen
            .lines()
            .find(|line| line.contains("drawing.pdf") && line.contains("r3"))
            .unwrap_or_else(|| panic!("{screen}"));
        assert!(row.contains("linked") && !row.contains("path"), "{screen}");
        let preview = screen
            .lines()
            .filter_map(|line| line.split('│').nth(2))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            preview.contains("task        Project") && !preview.contains("project-level"),
            "{screen}"
        );
        assert!(preview.contains("storage     linked"), "{screen}");
        assert!(
            preview.contains("size        —") && !preview.contains("linked reference"),
            "{screen}"
        );
    }

    #[test]
    fn task_files_rows_follow_the_book() {
        for (width, height) in [(80, 24), (120, 36)] {
            check(inspector_files(), width, height);
        }
    }

    #[test]
    fn file_detail_names_actors_and_shortens_revision_digests() {
        let mut app = inspector_files();
        press(&mut app, KeyCode::Enter);
        respond(
            &mut app,
            json!({"versions":[
                {"revision":12,"sha256":DIGEST,"author":{"kind":"owner"},"recorded_at":"1970-01-01T00:00:00Z"},
                {"revision":11,"sha256":DIGEST,"author":{"agent":"harbour-reviewer","session":"s-1"},"recorded_at":"1970-01-01T00:00:00Z"}]}),
        );
        press(&mut app, KeyCode::Char('i'));
        let screen = render_at(&mut app, 120, 40, now()).0;
        assert!(
            screen.contains(&format!("SHA-256     {DIGEST}")),
            "{screen}"
        );
        let revisions: Vec<&str> = screen
            .lines()
            .filter(|line| line.contains("sha256:01234567"))
            .collect();
        assert_eq!(revisions.len(), 2, "{screen}");
        assert!(
            revisions[0].ends_with("You") || revisions[0].contains("· You"),
            "{screen}"
        );
        assert!(
            revisions[1].contains("harbour-reviewer") && !revisions[1].contains("session"),
            "{screen}"
        );
        assert!(!screen.contains("sha256 0123"), "{screen}");
    }
}

mod projects_view_order {
    use super::*;

    #[test]
    fn projects_follow_the_tab_order_with_the_pinned_project_first() {
        let mut app = ready();
        app.projects = vec!["/work/Beta".into(), "/work/Alpha".into()];
        press(&mut app, KeyCode::Char('p'));
        let screen = render(&mut app, 120, 36).0;
        let row = |name: &str| {
            screen
                .lines()
                .position(|line| line.split('│').next().unwrap().contains(name))
                .unwrap_or_else(|| panic!("{name}\n{screen}"))
        };
        assert!(row("/work/Beta") < row("/work/Alpha"), "{screen}");
    }
}

mod unreadable_project_tab {
    use super::*;

    fn tab_screen(width: u16, height: u16) -> String {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({
                "projects":[{"project":PROJECT,"key":"ALP","error":{
                    "code":"project_unavailable","message":"Cannot read Alpha.","fix":"Restore access."}},
                    {"project":"/work/Beta","attention":0}],
                "counts":{"attention":0,"open_decisions":0,"blocked":0},
            }),
            vec![],
        );
        press(&mut app, KeyCode::Tab);
        assert_eq!(app.loc.project.as_deref(), Some(PROJECT));
        render(&mut app, width, height).0
    }

    #[test]
    fn starting_in_an_unreadable_project_names_it() {
        let mut app = App::new(Start::Project(PROJECT.into()), jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({
                "projects":[{"project":PROJECT,"key":"ALP","error":{
                    "code":"project_unavailable","message":"Cannot read Alpha.","fix":"Restore access."}}],
                "counts":{"attention":0,"open_decisions":0,"blocked":0},
            }),
            vec![],
        );
        press(&mut app, KeyCode::Char('1'));
        let screen = render(&mut app, 80, 24).0;
        assert!(!screen.contains("Nothing needs you right now"), "{screen}");
        assert!(
            screen.contains("Cannot read Alpha") && screen.contains("r retry"),
            "{screen}"
        );
    }

    #[test]
    fn a_project_tab_names_the_unreadable_project_instead_of_the_calm_text() {
        for (width, height) in [(80, 24), (120, 36)] {
            let screen = tab_screen(width, height);
            assert!(!screen.contains("Nothing needs you right now"), "{screen}");
            assert!(
                screen.contains("Cannot read Alpha")
                    && screen.contains("Restore access.")
                    && screen.contains("r retry"),
                "{width}: {screen}"
            );
        }
    }
}

mod unreadable_project_in_the_list {
    use super::*;

    #[test]
    fn the_row_uses_the_error_message_and_no_empty_key_brackets() {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT,"key":"ALP","open_tasks":1,"attention":0},
                {"project":"/work/legacy-sync","error":{"code":"project_unavailable",
                    "message":"Cannot read legacy-sync.","fix":"Restore access."}}],
                "counts":{"attention":0,"open_decisions":0,"blocked":0}}),
            vec![],
        );
        press(&mut app, KeyCode::Char('6'));
        let screen = render(&mut app, 120, 36).0;
        let row = screen
            .lines()
            .find(|line| line.contains("legacy-sync") && line.contains("/work"))
            .unwrap_or_else(|| panic!("{screen}"));
        let left = row.split('│').next().unwrap();
        assert!(left.contains("Cannot read legacy-sync"), "{screen}");
        assert!(!left.contains("[]") && !left.contains("ERROR"), "{screen}");
    }

    #[test]
    fn the_picker_keeps_every_project_name_whole_at_the_capture_size() {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        let row = |name: &str, key: &str| {
            json!({"project":format!("/private/tmp/ori-demo/projects/{name}"),"key":key,
                "open_tasks":4,"open_decisions":5})
        };
        overview_reply(
            &mut app,
            json!({"projects":[
                {"project":"/private/tmp/ori-demo/projects/dormant-archive","error":{
                    "code":"project_unavailable",
                    "message":"Project ledger is missing at /private/tmp/ori-demo/projects/dormant-archive/.ori",
                    "fix":"Restore the .ori folder and its ledger from a consistent backup and retry."}},
                row("field-notes", "FLD"), row("harbor-planner", "HBR"), row("kiln-works", "KLN")],
                "counts":{"open_decisions":10,"blocked":0,"attention":10}}),
            vec![],
        );
        press(&mut app, KeyCode::Char('6'));
        let screen = render(&mut app, 120, 40).0;
        let list_row = |name: &str| {
            screen
                .lines()
                .find(|line| line.contains(name))
                .and_then(|line| line.split('│').next())
                .unwrap_or_else(|| panic!("{name}: {screen}"))
        };
        assert!(
            list_row("[HBR]").contains("[HBR] harbor-planner"),
            "{screen}"
        );
        let dormant = list_row("dormant-archive");
        assert!(
            !dormant.contains("[]") && !dormant.contains("ERROR"),
            "{screen}"
        );
    }

    #[test]
    fn the_selected_unreadable_row_has_a_clean_preview_and_offers_retry() {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT,"key":"ALP","open_tasks":1,"attention":0},
                {"project":"/work/legacy-sync","error":{"code":"project_unavailable",
                    "message":"Cannot read legacy-sync.","fix":"Restore access."}}],
                "counts":{"attention":0,"open_decisions":0,"blocked":0}}),
            vec![],
        );
        press(&mut app, KeyCode::Char('6'));
        press(&mut app, KeyCode::Down);
        app.toast = None;
        let screen = render(&mut app, 120, 36).0;
        assert!(!screen.contains("[]"), "{screen}");
        assert!(footer_row(&screen).contains("r retry"), "{screen}");
    }
}

mod unavailable_projects_beside_totals {
    use super::*;

    #[test]
    fn project_picker_reports_unreadable_projects_below_the_totals() {
        for count in [0, 1, app::UNAVAILABLE_LINE_FROM, UNREADABLE.len()] {
            let mut app = workspace_with_unreadable_projects(count);
            press(&mut app, KeyCode::Char('P'));
            let screen = render(&mut app, 120, 36).0;
            let mut rows = screen.lines();
            rows.find(|row| row.trim_start().starts_with("6 All projects"))
                .unwrap_or_else(|| panic!("{screen}"));
            let note = rows.next().unwrap().split('│').next().unwrap().trim();
            if count == 0 {
                assert!(note.is_empty(), "{screen}");
            } else {
                assert_eq!(note, format!("Unavailable projects: {count}"), "{screen}");
            }
        }
    }

    #[test]
    fn the_view_totals_carry_the_unavailable_count_in_the_workspace_scope() {
        for (key, heading) in [
            ('2', "WORKSPACE / DECISIONS"),
            ('4', "WORKSPACE / ALL TASKS"),
            ('5', "WORKSPACE / ALL FLOWS"),
        ] {
            let mut app = workspace_with_unreadable_projects(1);
            press(&mut app, KeyCode::Char(key));
            let screen = render(&mut app, 160, 40).0;
            let title = screen
                .lines()
                .find(|line| line.contains(heading))
                .unwrap_or_else(|| panic!("{heading}: {screen}"));
            assert!(title.contains("Unavailable projects: 1"), "{screen}");
        }
    }

    #[test]
    fn a_project_scope_total_does_not_carry_the_workspace_count() {
        let mut app = workspace_with_unreadable_projects(1);
        app.project(PROJECT.into());
        press(&mut app, KeyCode::Char('5'));
        let screen = render(&mut app, 160, 40).0;
        assert!(!screen.contains("Unavailable projects"), "{screen}");
    }

    #[test]
    fn the_workspace_status_rail_states_the_unavailable_count() {
        let mut app = workspace_with_unreadable_projects(1);
        press(&mut app, KeyCode::Char('5'));
        let screen = render(&mut app, 160, 40).0;
        let rail = screen
            .lines()
            .filter_map(|line| line.split_once('│').map(|(_, rail)| rail))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(rail.contains(" ! Unavailable projects: 1"), "{screen}");
    }

    #[test]
    fn the_decisions_view_names_the_unreadable_projects() {
        let mut app = workspace_with_unreadable_projects(1);
        press(&mut app, KeyCode::Char('2'));
        respond(&mut app, json!({"items":[]}));
        let screen = render(&mut app, 160, 40).0;
        assert!(
            screen.contains("garbage") && screen.contains("file is not a database"),
            "{screen}"
        );
    }
}

#[test]
fn preview_names_the_stored_file() {
    let mut app = timeline_reply(
        json!({"event_id":"E","type":"artifact_add","project":PROJECT,
        "task_id":"T1","author":{"kind":"owner"},"artifact_change":{"name":"report.md"}}),
    );
    let screen = render(&mut app, 160, 40).0;
    assert_eq!(screen.matches("stored report.md").count(), 2, "{screen}");
    assert_eq!(screen.matches("stored report.md on").count(), 1, "{screen}");
}

#[test]
fn unreadable_project_has_no_navigation_badge() {
    let mut app = ready();
    let overview = app.overview.as_mut().unwrap();
    overview.status["projects"][0] =
        json!({"project":PROJECT,"error":{"message":"Unavailable","fix":"Retry."}});
    overview
        .flows
        .push(json!({"state":"waiting","project":PROJECT}));
    let screen = render(&mut app, 120, 40).0;
    assert!(!screen.contains("Needs you 1"), "{screen}");
}

mod several_unreadable_projects {
    use super::*;

    fn selected_line(screen: &str) -> Option<&str> {
        screen
            .lines()
            .map(|line| line.split('│').next().unwrap())
            .find(|line| line.contains('▌'))
    }

    #[test]
    fn the_selected_row_stays_on_screen_at_80_by_24() {
        let mut app = workspace_with_unreadable_projects(3);
        press(&mut app, KeyCode::Down);
        let screen = render(&mut app, 80, 24).0;
        let line = selected_line(&screen).unwrap_or_else(|| panic!("{screen}"));
        assert!(line.contains("ALP-T-1"), "{screen}");
    }

    #[test]
    fn the_banners_collapse_to_one_line_with_the_names() {
        let mut app = workspace_with_unreadable_projects(3);
        let screen = render(&mut app, 80, 24).0;
        assert!(
            screen.contains("! Unavailable projects: 3 · garbage, locked, moved"),
            "{screen}"
        );
        assert!(!screen.contains("restore access"), "{screen}");
    }

    #[test]
    fn the_names_are_cut_with_an_ellipsis_to_the_width() {
        let mut app = workspace_with_unreadable_projects(3);
        let screen = render(&mut app, 40, 24).0;
        let line = screen
            .lines()
            .find(|line| line.contains("Unavailable projects: 3"))
            .unwrap_or_else(|| panic!("{screen}"));
        assert!(line.trim_end().ends_with('…'), "{screen}");
    }

    #[test]
    fn enter_on_the_line_lists_each_project_with_cause_fix_and_retry() {
        let mut app = workspace_with_unreadable_projects(3);
        let screen = render(&mut app, 80, 24).0;
        let line = screen
            .lines()
            .find(|line| line.contains("Unavailable projects: 3"))
            .unwrap_or_else(|| panic!("{screen}"));
        assert!(line.contains('▌'), "{screen}");
        press(&mut app, KeyCode::Enter);
        let screen = render(&mut app, 80, 24).0;
        for (name, cause) in UNREADABLE {
            assert!(
                screen.contains(name)
                    && screen.contains(cause)
                    && screen.contains(&format!("/work/{name}")),
                "{name}: {screen}"
            );
        }
        assert_eq!(
            screen.matches("restore access").count(),
            UNREADABLE.len(),
            "{screen}"
        );
        assert!(
            screen.contains("↑↓ select · r retry · esc or backspace back"),
            "{screen}"
        );
        assert!(
            screen.contains("┤") || screen.contains(" Unavailable projects: 3 "),
            "{screen}"
        );
    }

    #[test]
    fn escape_and_backspace_return_to_the_view_with_its_selection() {
        for close in [KeyCode::Esc, KeyCode::Backspace] {
            let mut app = workspace_with_unreadable_projects(3);
            press(&mut app, KeyCode::Down);
            press(&mut app, KeyCode::Up);
            press(&mut app, KeyCode::Enter);
            press(&mut app, close);
            let screen = render(&mut app, 80, 24).0;
            assert!(!screen.contains("restore access"), "{close:?}: {screen}");
            let line = screen
                .lines()
                .find(|line| line.contains("Unavailable projects: 3"))
                .unwrap_or_else(|| panic!("{screen}"));
            assert!(line.contains('▌'), "{close:?}: {screen}");
            press(&mut app, KeyCode::Down);
            let screen = render(&mut app, 80, 24).0;
            let line = selected_line(&screen).unwrap_or_else(|| panic!("{screen}"));
            assert!(line.contains("ALP-T-1"), "{close:?}: {screen}");
        }
    }

    #[test]
    fn a_click_on_the_line_opens_the_layer() {
        let mut app = workspace_with_unreadable_projects(3);
        let (_, hits) = render(&mut app, 80, 24);
        let rect = hits
            .iter()
            .find(|(_, hit)| {
                matches!(
                    hit,
                    Hit::Cmd(Command::Navigate(Navigation::UnavailableProjects))
                )
            })
            .map(|(rect, _)| *rect)
            .expect("hit on the line");
        mouse(
            &mut app,
            &hits,
            rect,
            MouseEventKind::Down(MouseButton::Left),
        );
        assert!(app.has_layer(app::Layer::Unavailable));
    }

    #[test]
    fn enter_opens_the_layer_offline_and_a_does_not() {
        let mut app = workspace_with_unreadable_projects(3);
        app.changed(changes::Update::Offline("socket closed".into()));
        press(&mut app, KeyCode::Char('a'));
        assert!(!app.has_layer(app::Layer::Unavailable));
        press(&mut app, KeyCode::Enter);
        assert!(app.has_layer(app::Layer::Unavailable));
    }

    #[test]
    fn the_tree_footer_status_is_absent_while_the_line_shows() {
        let mut app = workspace_with_unreadable_projects(3);
        press(&mut app, KeyCode::Char('4'));
        let unavailable = UNREADABLE
            .iter()
            .map(|(name, _)| json!({"project":format!("/work/{name}"),"error":"read failed"}))
            .collect::<Vec<_>>();
        respond(
            &mut app,
            json!({"items":[],"next_cursor":null,"unavailable":unavailable}),
        );
        assert!(
            !app.status.contains("Unavailable projects"),
            "{}",
            app.status
        );
    }

    #[test]
    fn the_header_drops_the_count_while_the_line_shows() {
        let mut app = workspace_with_unreadable_projects(3);
        let screen = render(&mut app, 160, 40).0;
        let header = screen
            .lines()
            .find(|line| line.contains("WORKSPACE / NEEDS YOU"))
            .unwrap_or_else(|| panic!("{screen}"));
        assert!(!header.contains("Unavailable projects"), "{screen}");
    }

    #[test]
    fn the_layer_selects_a_project_and_closes_when_fewer_than_two_remain() {
        let mut app = workspace_with_unreadable_projects(3);
        press(&mut app, KeyCode::Enter);
        press(&mut app, KeyCode::Down);
        assert_eq!(app.unavailable_cursor, 1);
        press(&mut app, KeyCode::Char('r'));
        app.refresh_if_changed();
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT,"key":"ALP","attention":0},{"project":"/work/moved",
                "error":crate::error::OriError::project_missing("/work/moved", "gone")}],
                "counts":{"attention":0,"open_decisions":0,"blocked":0}}),
            vec![],
        );
        app.refresh_if_changed();
        let screen = render(&mut app, 80, 24).0;
        assert!(!app.has_layer(app::Layer::Unavailable), "{screen}");
        assert!(screen.contains("moved could not be read: gone"), "{screen}");
    }

    #[test]
    fn the_keys_list_names_the_layer() {
        let mut app = workspace_with_unreadable_projects(3);
        press(&mut app, KeyCode::Char('?'));
        let screen = render(&mut app, 120, 50).0;
        assert!(screen.contains("Unavailable: retry one / back"), "{screen}");
    }

    #[test]
    fn one_unreadable_project_keeps_its_banner() {
        let mut app = workspace_with_unreadable_projects(1);
        let screen = render(&mut app, 80, 24).0;
        assert!(
            screen.contains("garbage could not be read: file is not a database"),
            "{screen}"
        );
        assert!(screen.contains("restore access"), "{screen}");
        assert!(!screen.contains("! Unavailable projects"), "{screen}");
    }

    #[test]
    fn the_decisions_view_collapses_too() {
        let mut app = workspace_with_unreadable_projects(3);
        press(&mut app, KeyCode::Char('2'));
        respond(&mut app, json!({"items":[]}));
        let screen = render(&mut app, 80, 24).0;
        assert!(
            screen.contains("! Unavailable projects: 3 · garbage, locked, moved"),
            "{screen}"
        );
        assert!(!screen.contains("restore access"), "{screen}");
    }
}

#[test]
fn projects_segments_cycle_and_entry_points() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"open_tasks":1},project_row("/work/Beta")],
               "counts":{"attention":0,"open_decisions":0,"blocked":0,"open_tasks":1}}),
        vec![],
    );
    press(&mut app, KeyCode::Char('P'));
    let (screen, hits) = render(&mut app, 160, 40);
    let rect = hits
        .iter()
        .find(|(_, hit)| {
            matches!(
                hit,
                Hit::Cmd(Command::Navigate(Navigation::Projects(
                    ProjectSegment::Active
                )))
            )
        })
        .unwrap()
        .0;
    assert!(
        screen
            .lines()
            .nth(rect.y as usize)
            .unwrap()
            .contains("6 All projects")
    );
    mouse(
        &mut app,
        &hits,
        rect,
        MouseEventKind::Down(MouseButton::Left),
    );

    let check = |app: &App, registered: bool| {
        assert_eq!(
            app.status,
            if registered {
                "2 registered"
            } else {
                "1 with open work"
            }
        );
        assert_eq!(app.rows.len(), if registered { 3 } else { 1 });
        assert_eq!(
            app.rows.last().unwrap()[app::REGISTER_ROW_FIELD] == true,
            registered
        );
    };
    check(&app, false);
    for key in ['v', 'V', '6', 'p'] {
        press(&mut app, KeyCode::Char(key));
        check(&app, true);
        press(&mut app, KeyCode::Char(if key == 'V' { 'V' } else { 'v' }));
        check(&app, false);
    }
}

#[test]
fn rail_all_projects_opens_with_open_work() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[project_row(PROJECT)],"counts":{"attention":0,"open_decisions":0,"blocked":0,"open_tasks":3}}),
        vec![],
    );
    press(&mut app, KeyCode::Char('P'));
    let (screen, hits) = render(&mut app, 160, 40);

    let rect = hits
        .iter()
        .find(|(_, hit)| {
            matches!(
                hit,
                Hit::Cmd(Command::Navigate(Navigation::Projects(
                    ProjectSegment::Active
                )))
            )
        })
        .unwrap_or_else(|| panic!("{screen}"))
        .0;
    let rows = screen
        .lines()
        .skip(rect.y as usize - 2)
        .take(3)
        .map(|line| line.split_once('│').unwrap().0.trim())
        .collect::<Vec<_>>();
    assert_eq!(
        rows,
        [
            "4 All tasks          3 open",
            "5 All flows               0",
            "6 All projects            1",
        ]
    );
    mouse(
        &mut app,
        &hits,
        rect,
        MouseEventKind::Down(MouseButton::Left),
    );
    assert!(app.loc.view == View::Projects(ProjectSegment::Active));
}

#[test]
fn project_and_flow_segments_at_regular_and_short_heights() {
    let mut app = ready();
    app.loc.project = None;
    app.overview
        .as_mut()
        .unwrap()
        .flows
        .push(json!({"project":PROJECT,"state":"waiting","id":"T1","title":"Inspect source"}));
    for width in [99, 100, 120] {
        for height in [15, 36] {
            app.set_view(View::Projects(ProjectSegment::Registered));
            app.load(false);
            let screen = render(&mut app, width, height).0;
            assert!(
                screen.contains("With open work") && screen.contains("All registered"),
                "{screen}"
            );
            app.set_view(View::AllFlows(app::FlowSegment::All));
            app.load(false);
            let screen = render(&mut app, width, height).0;
            assert!(screen.contains("Waiting"), "{screen}");
            assert_eq!(
                screen.contains("Waiting 1"),
                height == 15 || width >= 100,
                "{screen}"
            );
        }
    }
}
