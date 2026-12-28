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
        && matches!(&app.mode, Mode::Form(f) if f.kind==FormKind::Register && f.fields[0].key=="project")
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
    press(&mut app, KeyCode::Char('4'));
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
            app.view_error().unwrap_or_default().contains(&message)
                || app
                    .overview_error
                    .as_ref()
                    .is_some_and(|text| text.contains(&message)),
            "{field}: {:?}",
            (app.view_error(), &app.overview_error)
        );
    }
}

#[test]
fn files_refresh_second_page() {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::FilesOrProjects))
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
            Some("Unavailable projects: 2 · one, two"),
            false,
            false,
        ),
        (
            &partial,
            vec![],
            Some("two could not be read: offline"),
            false,
            false,
        ),
        (
            &partial,
            vec![item.clone()],
            Some("two could not be read: offline"),
            false,
            true,
        ),
        (
            &offline,
            vec![],
            Some("Unavailable projects: 2 · one, two"),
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
                screen.contains(notice)
                    && (screen.contains("r retry") || screen.contains("✓ one is readable again."))
                    && screen.contains("two"),
                "{screen}"
            );
            assert_eq!(
                screen.contains("Check the folder."),
                projects == &partial,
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
    press(&mut app, KeyCode::Char('p'));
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
            "p projects",
        ),
        (
            View::Timeline,
            "timeline",
            "→/Enter open · f filter · L logs",
        ),
        (View::ProjectFiles, "artifact_list", "p projects"),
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
        app.accept(id, Ok(Reply::Data(json!({"unavailable":[],"items":items}))));
        let (screen, _) = render(&mut app, 120, 40);
        let footer = footer_row(&screen).trim_start();
        assert!(footer.starts_with(expected_footer), "{screen}");

        if view == View::Timeline {
            assert!(
                screen.lines().nth(1).unwrap().contains("Times in UTC"),
                "{screen}"
            );
            assert!(
                !screen.lines().nth(1).unwrap().contains("logs off"),
                "{screen}"
            );
            assert!(screen.contains("Project timeline note."), "{screen}");
            assert!(!screen.contains("project-note"), "{screen}");
            press(&mut app, KeyCode::Char('i'));
            assert!(
                render(&mut app, 120, 40)
                    .0
                    .contains("Event project-note · r4")
            );

            press(&mut app, KeyCode::Char('f'));
            for _ in 0..7 {
                press(&mut app, KeyCode::Tab);
            }
            press(&mut app, KeyCode::Char('T'));
            press(&mut app, KeyCode::Char('1'));
            app.submit().unwrap();
            let (id, args) = take_tool(&mut app, "timeline");
            assert_eq!(args["project"], PROJECT);
            assert_eq!(args["task"], "T1");
            app.accept(id, Ok(Reply::Data(json!({"items":items,"unavailable":[]}))));
            let (screen, _) = render(&mut app, 120, 40);
            assert!(screen.lines().nth(1).unwrap().contains("· T1"), "{screen}");
            assert!(
                !footer_row(&screen).contains("Tab next project"),
                "{screen}"
            );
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
    assert!(list_part(&list, "/work/Harbor").contains("Permission denied (os error…"));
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
            screen
                .lines()
                .nth(1)
                .is_some_and(|bar| bar.contains("1 Needs you") && !bar.contains('(')),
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
fn project_picker_hides_selection_after_the_unavailable_line() {
    for unavailable in 0..=2 {
        let mut app = workspace_with_unreadable_projects(unavailable);
        press(&mut app, KeyCode::Down);
        assert!(app.selected_record().is_some());
        press(&mut app, KeyCode::Char('P'));
        let (buffer, _) = render_buffer(&mut app, 80, 24, jiff::Timestamp::UNIX_EPOCH);
        assert_selection_is_inside_overlay(&buffer, Rect::new(0, 1, 32, 22));
    }
}

#[test]
fn project_popup_keeps_selection_out_of_needs_you() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":1}],"counts":{"attention":1,"open_decisions":1,"blocked":0},
            "decisions_open":[{"project":PROJECT,"id":"Q1","option_previews":[],"desc_truncated":false,"options_total":0,"type":"decision",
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
    assert_eq!(positions, [("2", vec![(1, 7)]), ("t", vec![(1, 7)])]);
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
    for width in [80, 99, 149, 150, 160] {
        let (before, _) = render_buffer(&mut app, width, height, now);
        key(&mut app, KeyEvent::from(KeyCode::Char('P'))).unwrap();
        assert!(app.project_popup());
        let (with_popup, hits) = render_buffer(&mut app, width, height, now);

        assert_eq!(with_popup[(2, 2)].symbol(), "4");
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
            let first_visible = if y < 2 { 0 } else { panel_width };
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
        (name, "linked", ""),
        ("beacon-report.txt", "stored", "25 B"),
        ("Lantern drawings", "linked", ""),
        ("harbour-plan.md", "stored", "1.2 KB"),
    ]) {
        assert!(
            row.contains(name) && row.split_whitespace().any(|word| word == kind),
            "{row}"
        );
        if size.is_empty() {
            assert!(row.trim_end().ends_with("just now"), "{row}");
        } else {
            assert!(row.trim_end().ends_with(size), "{row}");
        }
    }
    let (medium, hits) = render(&mut app, 120, 40);
    for (i, expected) in [
        name,
        "beacon-report.txt",
        "Lantern drawings",
        "harbour-plan.md",
    ]
    .iter()
    .enumerate()
    {
        let row = hits
            .iter()
            .find(|(_, h)| matches!(h,Hit::Open(index) if *index==i))
            .unwrap()
            .0;
        let text = hit_text(&medium, row);
        assert!(text.contains(expected), "{text}");
        if i == 0 || i == 2 {
            assert!(text.contains("linked") && !text.contains(" B "), "{text}");
        }
    }
    let preview = hit_text(&medium, preview_rect(&hits));
    for fact in [
        "FILE · Light characteristic chart",
        "BCN-T-3",
        "example.test/chart",
    ] {
        assert!(preview.contains(fact), "{preview}");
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
    let tail = row.split_once("/Alpha").unwrap().1;
    assert!(tail.starts_with("  ") && tail.contains("  3 dec"), "{row}");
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
        matches!(app.requests.last(),Some((_,Query::FileDetails(args))) if args["versions"]==true && args["limit"]==20)
    );
    respond(
        &mut app,
        json!({"versions":[{"revision":7}],"next_cursor":"next"}),
    );
    press(&mut app, KeyCode::Char('i'));
    press(&mut app, KeyCode::End);
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("Load more") && footer_row(&screen).contains("] load more"),
        "{screen}"
    );
    press(&mut app, KeyCode::Enter);
    assert!(render(&mut app, 120, 40).0.contains("Loading…"));
    respond(&mut app, json!({"versions":[{"revision":6}]}));
    assert_eq!(app.loc.owner["versions"].as_array().unwrap().len(), 2);
    assert!(!render(&mut app, 120, 40).0.contains("Load more"));
}

#[tokio::test]
async fn project_overview_skips_workspace_tasks() {
    service::overview(&ReviewClient, None).await.unwrap();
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
    press(&mut app, KeyCode::Char('6'));
    respond(
        &mut app,
        json!({"items":[{"name":"lamp.pdf","source":"stored","revision":2,"version_count":2}]}),
    );
    let text = render(&mut app, 120, 40).0;
    assert!(text.contains("2 revisions") && text.contains("s save copy"));
    press(&mut app, KeyCode::Char('s'));
    assert!(matches!(app.mode, Mode::Form(_)));
    let Mode::Form(form) = &mut app.mode else {
        panic!()
    };
    assert!(form.kind == FormKind::SaveCopy);
    assert_eq!(form.fields[0].key, "file");
    form.fields[0].input.value = "copy.pdf".into();
    let args = form.arguments().unwrap();
    assert_eq!(args["name"], "lamp.pdf");
    assert_eq!(args["revision"], 2);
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
    let row = list_part(&screen, "notes");
    assert!(row.contains("▌") && row.contains("stored"), "{row}");
    assert_eq!(row.matches("2 KB").count(), 1);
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
        let mut delta = counted("/work/Delta", 13);
        delta["open_tasks"] = json!(12);
        app.rows.push(delta);
        let expanded = render(&mut app, w, 24).0;
        let delta = list_part(&expanded, "/work/Delta");
        let alpha = list_part(&expanded, "/work/Alpha");
        assert!(delta.contains("12 open · 13 dec"), "{delta}");
        assert_eq!(
            column(&alpha, " open"),
            column(&delta, " open"),
            "{expanded}"
        );
        assert_eq!(column(&alpha, " dec"), column(&delta, " dec"), "{expanded}");
        app.rows.pop();
    }
}

#[test]
fn project_counts_use_the_widest_readable_rows_even_after_scrolling() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let counts = |project, open, decisions, flows| json!({"project":project,"open_tasks":open,"open_decisions":decisions,"flow_states":{"running":flows}});
    let mut projects = vec![
        counts("/a", 101, 2, 0),
        counts("/b", 1, 13, 1),
        counts("/c", 1, 123, 2),
        counts("/d", 1, 2, 123),
        json!({"project":"/missing","error":{"code":"project_unavailable","message":"Cannot read ledger.","fix":"Restore access."}}),
    ];
    projects.extend((0..30).map(|i| project_row(&format!("/p{i:02}"))));
    overview_reply(
        &mut app,
        json!({"projects":projects,
        "counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
    press(&mut app, KeyCode::Char('6'));
    for width in [80, 100, 120, 160] {
        press(&mut app, KeyCode::Home);
        let (screen, hits) = render(&mut app, width, 40);
        let row = |index| {
            let rect = hits
                .iter()
                .find(|(_, hit)| matches!(hit, Hit::Open(i) if *i == index))
                .unwrap()
                .0;
            if width == 100 {
                assert_eq!(rect.width, 61);
            }
            hit_text(&screen, rect)
        };
        for (index, (path, columns)) in [
            ("/a", "101 open ·   2 dec ·   0 flows"),
            ("/b", "  1 open ·  13 dec ·    1 flow"),
            ("/c", "  1 open · 123 dec ·   2 flows"),
            ("/d", "  1 open ·   2 dec · 123 flows"),
        ]
        .into_iter()
        .enumerate()
        {
            let line = row(index);
            let prefix = line
                .trim_end()
                .strip_suffix(columns)
                .unwrap_or_else(|| panic!("{width} {line}"));
            assert!(prefix.contains(path) && prefix.ends_with(' '), "{line}");
            assert_eq!(line.contains('▌'), index == 0, "{line}");
        }
        let failed = row(4);
        assert!(
            failed.contains("missing") && failed.contains("Cannot read"),
            "{failed}"
        );
        press(&mut app, KeyCode::End);
        let (screen, hits) = render(&mut app, width, 24);
        assert!(hits.iter().all(|(_, hit)| !matches!(hit, Hit::Open(0..=3))));
        let last = list_part(&screen, "/p29");
        assert!(last.ends_with("  0 open ·   0 dec ·   0 flows"), "{last}");
        assert!(list_part(&screen, REGISTER_ROW).contains('▌'), "{screen}");
    }
}

#[test]
fn picker_number_keys_match_navigation() {
    let mut app = ready();
    key(&mut app, KeyEvent::from(KeyCode::Char('p'))).unwrap();
    press(&mut app, KeyCode::Char('5'));
    assert!(matches!(app.loc.view, View::AllFlows(_)));
    assert!(!app.project_popup());
    let mut app = ready();
    press(&mut app, KeyCode::Char('P'));
    assert_eq!(app.top_layer(), Layer::Projects);
    press(&mut app, KeyCode::Char('5'));
    assert!(matches!(app.loc.view, View::AllFlows(_)));
    assert!(app.loc.project.is_none() && !app.project_popup());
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

    fn resolved(app: &mut App, status: Value, root: Option<&str>, registered: bool) {
        launch_reply(
            app,
            status,
            vec![],
            Ok(service::Resolution {
                root: root.map(str::to_owned),
                registered,
            }),
        );
    }

    fn from_directory(directory: &str, projects: &[&str]) -> App {
        let mut app = App::new(
            Start::Directory(PathBuf::from(directory)),
            jiff::tz::TimeZone::UTC,
        );
        assert!(matches!(
            app.requests.as_slice(),
            [(
                _,
                Query::Overview {
                    needs_you: Some(_),directory:Some(path)
                }
            )] if path==Path::new(directory)
        ));
        let root = (directory == "/w/ATL2/src" && projects.contains(&ATL2)).then_some(ATL2);
        resolved(&mut app, registry(projects), root, root.is_some());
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
        assert!(render(&mut app, 120, 36).0.contains("1 Needs you"));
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
        resolved(&mut app, registry(&[ATL, ATL2, BCN]), Some(ATL2), true);
        assert!(matches!(app.loc.view, View::AllTasks(_)));
        assert!(app.loc.project.is_none());

        let mut app = App::new(
            Start::Directory(PathBuf::from("/w/ATL2/src")),
            jiff::tz::TimeZone::UTC,
        );
        press(&mut app, KeyCode::Char('P'));
        resolved(&mut app, registry(&[ATL, ATL2, BCN]), Some(ATL2), true);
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
        assert!(matches!(
            app.requests.last(),
            Some((
                _,
                Query::Overview {
                    directory: None,
                    ..
                }
            ))
        ));
        overview_reply(app, registry(projects), vec![]);
        assert!(!app.requests.iter().any(|(_, q)| matches!(
            q,
            Query::Overview {
                directory: Some(_),
                ..
            }
        )));
    }

    #[test]
    fn picker_keeps_register_through_removal_and_refill() {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        overview_reply(&mut app, registry(&[ATL, BCN]), vec![]);
        press(&mut app, KeyCode::Char('P'));
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Down);
        assert_eq!(app.focused_project(), Some(2));
        for projects in [&[ATL, BCN][..], &[], &[BCN]] {
            overview_reply_again(&mut app, projects);
            assert_eq!(app.focused_project(), Some(projects.len()));
        }
        press(&mut app, KeyCode::Up);
        assert_eq!(app.focused_project(), Some(0));
        overview_reply_again(&mut app, &[ATL, BCN]);
        assert_eq!(app.focused_project(), Some(1));
        overview_reply_again(&mut app, &[ATL]);
        assert_eq!(app.focused_project(), Some(0));
    }

    #[test]
    fn empty_picker_starts_on_register() {
        for key in [KeyCode::Enter, KeyCode::Right, KeyCode::Char('R')] {
            let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
            overview_reply(&mut app, registry(&[]), vec![]);
            press(&mut app, KeyCode::Char('P'));
            assert_eq!(app.focused_project(), Some(0));
            press(&mut app, key);
            assert!(register_form_open(&app));
        }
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
        resolved(&mut started, unreadable.clone(), Some(ATL2), true);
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
        assert!(app.register_prompt);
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
        assert!(register_form_open(&app));
        let Mode::Form(form) = &app.mode else {
            panic!("register form")
        };
        assert_eq!(form.fields[0].input.value, "/elsewhere");
        assert!(
            form.fields
                .iter()
                .any(|field| field.input.value == "/elsewhere")
        );
    }

    #[test]
    fn explicit_path_that_cannot_be_probed_keeps_the_path_and_reports_the_error() {
        let path = String::from("/locked/inner");
        let mut app = App::new(Start::Project(path.clone()), jiff::tz::TimeZone::UTC);
        launch_reply(
            &mut app,
            registry(&[ATL]),
            vec![],
            Err(anyhow::anyhow!("permission denied")),
        );
        assert_eq!(app.loc.project.as_deref(), Some(path.as_str()));
        assert!(
            app.view_error()
                .is_some_and(|text| text.starts_with("resolve project: ")),
            "{:?}",
            app.view_error()
        );
    }

    #[test]
    fn unprobeable_working_directory_reports_the_error_and_opens_all_projects() {
        let mut app = App::new(
            Start::Directory("/locked/inner".into()),
            jiff::tz::TimeZone::UTC,
        );
        launch_reply(
            &mut app,
            registry(&[ATL]),
            vec![],
            Err(anyhow::anyhow!("permission denied")),
        );
        assert!(app.loc.project.is_none());
        assert!(
            app.view_error()
                .is_some_and(|text| text.starts_with("resolve working directory: ")),
            "{:?}",
            app.view_error()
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
        resolved(&mut app, registry(&[ATL, ATL2, BCN]), Some(ATL2), true);
        assert_eq!(app.loc.project.as_deref(), Some(ATL2));
        assert!(matches!(app.loc.view, View::Tree(_)));
        assert!(!app.tree_states.contains_key("/w/ATL2/src"));
        let (_, args) = take_tool(&mut app, "task_list");
        assert_eq!(args["project"], ATL2);
    }

    #[test]
    fn an_orphaned_ledger_in_the_working_directory_keeps_the_register_prompt() {
        let expected = "/w/inner";
        let mut app = App::new(
            Start::Directory(Path::new(expected).join("x")),
            jiff::tz::TimeZone::UTC,
        );
        resolved(&mut app, registry(&[ATL]), Some(expected), false);
        assert_eq!(app.loc.project.as_deref(), Some(expected));
        assert!(app.register_prompt);
        let bar = scope_bar(&mut app, 120);
        assert!(
            !bar.contains("[All Projects]") && !bar.contains('['),
            "{bar}"
        );
        press(&mut app, KeyCode::Char('R'));
        assert!(register_form_open(&app));
        let Mode::Form(form) = &app.mode else {
            panic!("register form")
        };
        assert_eq!(form.fields[0].input.value, expected);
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

    #[test]
    fn register_key_stays_bound_after_a_view_key_in_an_unregistered_folder() {
        let mut app = App::new(Start::Project("/elsewhere".into()), jiff::tz::TimeZone::UTC);
        overview_reply(&mut app, registry(&[ATL, ATL2]), vec![]);
        press(&mut app, KeyCode::Char('1'));
        let screen = render(&mut app, 160, 40).0;
        let footer = footer_row(&screen);
        assert!(footer.contains("R register this directory"), "{footer}");
        press(&mut app, KeyCode::Char('R'));
        assert!(register_form_open(&app));
        let Mode::Form(form) = &app.mode else {
            panic!("register form")
        };
        assert_eq!(form.fields[0].input.value, "/elsewhere");
        assert!(
            form.fields
                .iter()
                .any(|field| field.input.value == "/elsewhere")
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
fn non_record_rows_have_no_preview() {
    let mut projects = ready();
    press(&mut projects, KeyCode::Char('p'));
    press(&mut projects, KeyCode::End);
    let mut decisions = workspace_with_unreadable_projects(2);
    press(&mut decisions, KeyCode::Char('2'));
    respond(
        &mut decisions,
        json!({"items":[{"project":PROJECT,"id":"Q1","type":"decision","title":"Which?"}]}),
    );
    press(&mut decisions, KeyCode::Home);
    assert!(decisions.unavailable_line_selected());
    let mut more = ready();
    press(&mut more, KeyCode::Char('2'));
    respond(
        &mut more,
        json!({"items":[{"id":"Q1","type":"decision","title":"First?"}],"next_cursor":"old"}),
    );
    press(&mut more, KeyCode::End);
    assert!(more.load_more_selected());
    for app in [&mut projects, &mut decisions, &mut more] {
        for width in [120, 80] {
            let screen = render(app, width, 36).0;
            assert!(!screen.contains("PREVIEW"), "{screen}");
        }
    }
    press(&mut more, KeyCode::Enter);
    let screen = render(&mut more, 120, 36).0;
    assert!(
        screen.contains("Loading…") && !screen.contains("PREVIEW"),
        "{screen}"
    );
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

    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('6'));
    press(&mut app, KeyCode::Char(':'));
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"T1","title":"Example"}],"next_cursor":"c"}),
    );
    let screen = render(&mut app, 140, 40).0;
    assert!(
        screen
            .lines()
            .any(|line| line.trim_start().starts_with(REGISTER_ROW)),
        "{screen}"
    );
    assert!(
        !screen.lines().any(|line| line.starts_with("  Load more")),
        "{screen}"
    );
    let count = app.commands.as_ref().unwrap().labels().len();
    for _ in 0..count.div_ceil(10) {
        press(&mut app, KeyCode::PageDown);
    }
    press(&mut app, KeyCode::Enter);
    assert!(matches!(
        app.requests.last(),
        Some((
            _,
            Query::Continue {
                name: "task_list",
                ..
            }
        ))
    ));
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
        load_files(&mut app, task, json!({"items":files()}));
        app
    }

    fn check_selection(make_app: fn() -> App) {
        use theme::Role;
        for theme in THEMES {
            let palette = theme.palette();
            let mut fill = ratatui::buffer::Cell::default();
            fill.set_style(
                palette
                    .style(Role::Selection)
                    .patch(palette.style(Role::SelectionText)),
            );
            let mut app = make_app();
            let inspector = app.inspector.is_some();
            for (selected, key) in [(0, KeyCode::Home), (1, KeyCode::Down), (0, KeyCode::Up)] {
                press(&mut app, key);
                let (buffer, hits) = render_buffer_with_theme(&mut app, 80, 24, now(), theme);
                let mut records = 0;
                for (rect, hit) in hits {
                    let index = match hit {
                        Hit::Open(i) if !inspector => i,
                        Hit::InspectorIndex(i) if inspector => i,
                        _ => continue,
                    };
                    records += 1;
                    let hint = inspector && index == 0 && selected == 0;
                    assert_eq!(rect.height, 2 + u16::from(hint));
                    for y in rect.top()..rect.bottom() {
                        let marked = index == selected && y < rect.top() + 2;
                        assert_eq!(
                            buffer[(rect.x, y)].symbol() == theme::SELECTION_BAR,
                            marked,
                            "{theme:?} row {y}"
                        );
                        for x in rect.left() + 1..rect.right() {
                            assert_eq!(
                                buffer[(x, y)].style() == fill.style(),
                                marked,
                                "{theme:?} cell {x},{y}"
                            );
                        }
                    }
                }
                assert_eq!(records, 2);
            }
        }
    }

    #[test]
    fn project_file_selection_covers_both_lines() {
        check_selection(project_files);
    }

    #[test]
    fn inspector_file_selection_excludes_the_save_hint() {
        check_selection(inspector_files);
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
        assert!(!address.contains("s-1"), "{address}");
        assert!(
            address.contains("harbour-reviewer · https://example.org")
                && address.contains('…')
                && !address.contains("session"),
            "{width}: {screen}"
        );
    }

    #[test]
    fn narrow_files_keep_the_author_ahead_of_a_clipped_source() {
        for mut app in [project_files(), inspector_files()] {
            let rows = if let Some(task) = &mut app.inspector {
                &mut task.questions
            } else {
                &mut app.rows
            };
            rows[0]["size"] = json!(1500);
            rows[0]["task_id"] = json!("ORI-T-1");
            for row in rows {
                row["author"] = json!({"agent":"long-author-abcdef"});
            }
            for width in [52, 48, 60, 80] {
                let screen = render(&mut app, width, 36).0;
                let lines: Vec<_> = screen.lines().collect();
                for name in ["report.txt", "datasheet"] {
                    let index = lines
                        .iter()
                        .position(|line| line.contains(name))
                        .unwrap_or_else(|| panic!("{screen}"));
                    let detail = lines[index + 1];
                    assert!(detail.contains("long-author-abcdef"), "{width}\n{screen}");
                    if name == "datasheet" || !detail.contains("01234567") {
                        assert!(
                            detail
                                .split_once("long-author-abcdef")
                                .unwrap()
                                .1
                                .contains('…'),
                            "{width}\n{screen}"
                        );
                    }
                }
            }
        }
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
        for (line, revision) in revisions.iter().zip(["r12", "r11"]) {
            assert!(line.contains(revision) && !line.contains("s-1"), "{line}");
            assert!(
                line.split_whitespace()
                    .any(|token| token == "sha256:01234567"),
                "{line}"
            );
        }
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
        press(&mut app, KeyCode::Char('P'));
        assert_eq!(app.top_layer(), Layer::Projects);
        let picker = render(&mut app, 120, 40).0;
        for name in [
            "! dormant-archive",
            "FLD field-notes",
            "HBR harbor-planner",
            "KLN kiln-works",
        ] {
            assert!(
                picker.lines().any(|line| line
                    .split_once('│')
                    .is_some_and(|(left, _)| left.contains(name))),
                "{name}\n{picker}"
            );
        }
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
        let (screen, hits) = render(&mut app, 120, 36);
        let preview = hit_text(&screen, preview_rect(&hits));
        for fact in [
            "PROJECT · legacy-sync",
            "Cannot read legacy-sync.",
            "Restore access.",
            "/work/legacy-sync",
        ] {
            assert!(preview.contains(fact), "{preview}");
        }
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
        for key in ['2', '4', '5'] {
            let mut app = workspace_with_unreadable_projects(1);
            press(&mut app, KeyCode::Char(key));
            for width in [60, 80, 160] {
                let screen = render(&mut app, width, 40).0;
                assert!(
                    footer_row(&screen).contains("Unavailable projects: 1"),
                    "{screen}"
                );
            }
        }
    }

    #[test]
    fn a_project_scope_total_does_not_carry_the_workspace_count() {
        let mut app = workspace_with_unreadable_projects(1);
        app.project(PROJECT.into());
        press(&mut app, KeyCode::Char('5'));
        let screen = render(&mut app, 160, 40).0;
        assert!(!screen.contains("Unavailable projects"), "{screen}");
        assert!(
            !screen.contains("could not be read") && !bindings::can_retry(&app),
            "{screen}"
        );
    }

    #[test]
    fn collapsed_unavailable_count_appears_once() {
        let mut app = workspace_with_unreadable_projects(2);
        let screen = render(&mut app, 120, 36).0;
        assert_eq!(
            screen.matches("Unavailable projects: 2").count(),
            1,
            "{screen}"
        );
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

    let screen = render(&mut app, 120, 40).0;
    let mut lines = screen.lines();
    let (scope, views) = (lines.next().unwrap(), lines.next().unwrap());
    assert!(scope.contains("[Alpha (!)]"), "{screen}");
    assert!(
        views.contains("1 Needs you") && views.contains("2 Decisions") && !views.contains('('),
        "{screen}"
    );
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
            let mut rows = screen
                .lines()
                .skip_while(|row| !row.contains(&format!("/work/{name}")));
            assert!(
                rows.next()
                    .unwrap()
                    .contains(&format!("{name}  {cause} (/work/{name})."))
            );
            assert!(rows.next().unwrap().contains("restore access"));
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
        assert_eq!(screen.matches("r retry").count(), 1, "{screen}");
        assert!(
            footer_row(&screen).contains("r retry · ↑↓ move · Esc back"),
            "{screen}"
        );
        assert!(
            screen.contains("┤") || screen.contains(" Unavailable projects: 3 "),
            "{screen}"
        );
    }

    #[test]
    fn unavailable_overlay_keeps_each_selected_project_visible() {
        for (width, height) in [(28, 9), (80, 24)] {
            let mut app = workspace_with_unreadable_projects(2);
            press(&mut app, KeyCode::Enter);
            for (name, cause) in UNREADABLE.iter().take(2) {
                let (screen, _) = render(&mut app, width, height);
                assert!(
                    screen
                        .lines()
                        .any(|line| line.contains('▌') && line.contains(name)),
                    "{screen}"
                );
                let text = screen
                    .replace(['│', '▌'], " ")
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ");
                assert!(
                    text.contains(cause) && text.contains("restore access"),
                    "{screen}"
                );
                assert!(footer_row(&screen).contains("r retry"), "{screen}");
                press(&mut app, KeyCode::Down);
            }
            press(&mut app, KeyCode::Char('r'));
            app.refresh_if_changed();
            assert!(matches!(
                app.requests.as_slice(),
                [(_, Query::Overview { .. })]
            ));
            press(&mut app, KeyCode::Esc);
            assert!(app.unavailable_line_selected());
            assert_eq!(app.top_layer(), Layer::Browse);
        }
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

    fn assert_availability_line(screen: &str) {
        assert_eq!(
            screen.matches("Unavailable projects").count(),
            1,
            "{screen}"
        );
        assert!(
            screen
                .lines()
                .any(|line| line.contains("▌! Unavailable projects: 3 · garbage, locked, moved")),
            "{screen}"
        );
        assert!(!footer_row(screen).contains("Unavailable projects"));
        assert!(
            !screen
                .lines()
                .nth(1)
                .unwrap()
                .contains("Unavailable projects")
        );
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
        let screen = render(&mut app, 160, 40).0;
        assert_availability_line(&screen);
    }

    #[test]
    fn the_header_drops_the_count_while_the_line_shows() {
        let mut app = workspace_with_unreadable_projects(3);
        let screen = render(&mut app, 160, 40).0;
        assert_availability_line(&screen);
        assert!(
            !screen
                .lines()
                .nth(1)
                .unwrap()
                .contains("Unavailable projects"),
            "{screen}"
        );
        assert!(
            !footer_row(&screen).contains("Unavailable projects"),
            "{screen}"
        );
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
    fn the_keys_list_explains_retry() {
        let mut app = workspace_with_unreadable_projects(3);
        press(&mut app, KeyCode::Char('?'));
        let screen = render(&mut app, 120, 50).0;
        assert!(screen.contains("retry a failed read"), "{screen}");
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
fn picker_workspace_rows_and_digits_leave_project_scope() {
    for key in ['4', '5', '6'] {
        for pointer in [false, true] {
            let mut app = ready();
            assert_eq!(app.loc.project.as_deref(), Some(PROJECT));
            press(&mut app, KeyCode::Char('P'));
            if pointer {
                let (screen, hits) = render(&mut app, 120, 36);
                let row = hits
                    .iter()
                    .find(|(rect, _)| {
                        screen
                            .lines()
                            .nth(rect.y.into())
                            .unwrap()
                            .contains(&format!("{key} All "))
                    })
                    .unwrap()
                    .0;
                mouse(
                    &mut app,
                    &hits,
                    row,
                    MouseEventKind::Down(MouseButton::Left),
                );
            } else {
                press(&mut app, KeyCode::Char(key));
            }
            assert!(app.loc.project.is_none(), "{key}, pointer {pointer}");
            assert!(matches!(
                (key, &app.loc.view),
                ('4', View::AllTasks(_))
                    | ('5', View::AllFlows(_))
                    | ('6', View::Projects(ProjectSegment::Active))
            ));
        }
    }
}

#[test]
fn file_backdrop_keeps_scroll_behind_each_modal() {
    for details in [false, true] {
        for key in ['?', ':', '/'] {
            let mut app = ready();
            press(&mut app, KeyCode::Char('6'));
            respond(
                &mut app,
                json!({"items":[{"name":"report.txt","revision":1,"source":"stored"}]}),
            );
            press(&mut app, KeyCode::Enter);
            respond(
                &mut app,
                json!({"name":"report.txt","revision":1,"task_id":"T1","task_title":"Long owner title ".repeat(200),"versions":[{"revision":1}]}),
            );
            app.loc.owner["show_details"] = json!(details);
            app.scroll = 7;
            let screen = render(&mut app, 120, 24).0;
            let scroll = app.scroll;
            assert!(scroll > 0, "{screen}");
            press(&mut app, KeyCode::Char(key));
            render(&mut app, 120, 24);
            assert!(matches!(
                app.top_layer(),
                Layer::Commands | Layer::Keys | Layer::Search
            ));
            press(&mut app, KeyCode::Esc);
            let restored = render(&mut app, 120, 24).0;
            assert_eq!(app.scroll, scroll, "{key} {details}\n{restored}");
            assert_eq!(screen, restored, "{key} {details}");
        }
    }
}

#[test]
fn scope_change_from_file_returns_to_browse_and_restores_open_detail() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('6'));
    respond(
        &mut app,
        json!({"items":[{"name":"log.txt","revision":7,"source":"stored"}]}),
    );
    press(&mut app, KeyCode::Enter);
    respond(&mut app, json!({"versions":[{"revision":7}]}));
    assert!(app.loc.view == View::File);
    let file = app.rows.clone();
    let (_, hits) = render(&mut app, 120, 32);
    let scope = hits
        .iter()
        .find(|(_, hit)| matches!(hit, Hit::Scope(2)))
        .expect("Beta scope tab")
        .0;
    mouse(
        &mut app,
        &hits,
        scope,
        MouseEventKind::Down(MouseButton::Left),
    );
    assert!(app.loc.view == View::ProjectFiles);
    assert_eq!(app.loc.project.as_deref(), Some("/work/Beta"));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Esc);
    assert!(app.loc.view == View::File);
    assert_eq!(app.rows, file);
    press(&mut app, KeyCode::Tab);
    assert!(app.loc.view == View::ProjectFiles);
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Esc);
    assert!(app.loc.view == View::File);
    assert_eq!(app.rows, file);
}

#[test]
fn active_projects_count_open_roots_and_flows_but_not_unavailable_rows() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({
            "projects":[
                {"project":PROJECT,"open_tasks":1,"flow_states":{}},
                {"project":"/b","flow_states":{"running":1},"running_flows":1},
                {"project":"/c","flow_states":{"waiting":1},"waiting_flows":0},
                {"project":"/d","flow_states":{"paused":1}},
                {"project":"/e","flow_states":{"closed":1}},
                {"project":"/f","error":{"code":"project_unavailable","message":"Cannot read ledger.","fix":"Restore access."}}
            ],
            "flow_states":{"running":1,"waiting":1,"paused":1,"closed":1},
            "counts":{"projects":6,"active_projects":4,"attention":0,"open_decisions":0,"blocked":0,"open_tasks":1}
        }),
        vec![],
    );
    press(&mut app, KeyCode::Char('6'));
    press(&mut app, KeyCode::Char('v'));
    let ids = |app: &App| {
        app.rows
            .iter()
            .filter_map(|row| row["project"].as_str().map(str::to_owned))
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&app), ["/b", "/c", "/d", "/f", PROJECT]);
    assert_eq!(app.status, "4 with open work");
    let screen = render(&mut app, 160, 40).0;
    assert_eq!(screen.matches("1 flow").count(), 3, "{screen}");
    assert!(screen.contains("Cannot read"), "{screen}");
    press(&mut app, KeyCode::Char('v'));
    assert_eq!(ids(&app), ["/b", "/c", "/d", "/e", "/f", PROJECT]);
    assert_eq!(app.status, "6 registered");
}

#[test]
fn unavailable_flow_scope_never_inherits_workspace_totals_or_zero() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('5'));
    respond(&mut app, json!({"items":[]}));
    let status = &mut app.overview.as_mut().unwrap().status;
    status["flow_states"] = json!({"paused":4});
    status["projects"][0]["flow_states"] = json!({});
    let screen = render(&mut app, 160, 40).0;
    assert!(screen.contains("Active 0"), "{screen}");
    app.overview.as_mut().unwrap().status["projects"][0] = json!({"project":PROJECT,"error":{"code":"project_unavailable","message":"Cannot read ledger.","fix":"Restore access."}});
    for path in [PROJECT, "/gone"] {
        app.loc.project = Some(path.into());
        let screen = render(&mut app, 160, 40).0;
        assert!(
            screen.contains("Active")
                && !screen.contains("Active 0")
                && !screen.contains("Active 4"),
            "{screen}"
        );
    }
    app.loc.project = None;
    let screen = render(&mut app, 160, 40).0;
    assert!(screen.contains("Active 4"), "{screen}");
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

    for width in [99, 100, 120] {
        for height in [15, 36] {
            app.set_view(View::Projects(ProjectSegment::Registered));
            app.load(false);
            let screen = render(&mut app, width, height).0;
            assert!(
                screen.contains("With open work") && screen.contains("All registered"),
                "{screen}"
            );
            app.overview.as_mut().unwrap().status["flow_states"] = json!({"waiting":1});
            app.set_view(View::AllFlows(app::FlowSegment::All));
            app.load(false);
            respond(
                &mut app,
                json!({"items":[{"task_id":"T1","project":PROJECT,"state":"waiting"}]}),
            );
            let screen = render(&mut app, width, height).0;
            assert!(screen.contains("Waiting"), "{screen}");
            assert!(screen.contains("Waiting 1"), "{screen}");
        }
    }
}

#[test]
fn project_labels_survive_long_titles_in_workspace_rows() {
    let projects = [
        "/work/harbour-port-east/beacon",
        "/work/harbour-port-west/beacon",
    ];
    let title = "Inspect the harbour beacon before the next shift begins";
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let blocked = projects.map(|project| json!({"project":project,"id":"T1","title":title,"status":"blocked","severity":"critical"}));
    overview_reply(
        &mut app,
        json!({"projects":projects.map(project_row),
        "counts":{"attention":2,"blocked":2,"open_decisions":0},"blocked":blocked}),
        vec![],
    );
    for key in ['1', '2', '3', '/'] {
        match key {
            '1' => (),
            '2' => {
                press(&mut app, KeyCode::Char(key));
                let items = projects.map(|project| json!({"project":project,"id":"T1","option_previews":[],"desc_truncated":false,"options_total":0,"type":"decision","title":title,"status":"closed","resolution":"answered"}));
                respond(&mut app, json!({"items":items}));
            }
            '3' => {
                press(&mut app, KeyCode::Char(key));
                let items = projects.map(|project| json!({"project":project,"task_id":"T1","title":title,"event_id":project,"type":"created","recorded_at":"2026-12-17T04:11:00Z"}));
                respond(&mut app, json!({"items":items}));
            }
            '/' => {
                find(&mut app, "harbour");
                let items = projects.into_iter().flat_map(|project| [
                    json!({"project":project,"task_id":"T1","task_title":title,"field":"title","snippet":title,"status":"planned"}),
                    json!({"project":project,"task_id":"T1","source_kind":"file","artifact":"harbour-inspection-report-for-tomorrow.txt","field":"file","snippet":title})
                ]).collect::<Vec<_>>();
                respond(&mut app, json!({"items":items}));
            }
            _ => unreachable!(),
        }
        for width in [40, 62, 100, 160] {
            let (frame, hits) = render(&mut app, width, 40);
            let rows = hits
                .iter()
                .filter(|(_, hit)| {
                    if key == '/' {
                        matches!(hit, Hit::SearchResult(_))
                    } else {
                        matches!(hit, Hit::Open(_))
                    }
                })
                .map(|(rect, _)| hit_text(&frame, *rect))
                .filter(|row| row.contains("T1"))
                .collect::<Vec<_>>();
            let count = if key == '/' { 2 } else { 1 };
            assert_eq!(rows.len(), count * projects.len(), "{frame}");
            if width == 40 && key == '/' {
                assert!(
                    rows.iter().all(|line| !line.contains("harbour-po")),
                    "{rows:?}"
                );
                continue;
            }
            for project in projects {
                let label = project.strip_prefix("/work/").unwrap();
                assert_eq!(
                    rows.iter().filter(|line| line.contains(label)).count(),
                    count,
                    "{key} {width} {rows:?}"
                );
            }
        }
    }
}

#[test]
fn project_error_text_does_not_imply_stale_work() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[project_row(PROJECT),
        {"project":"/work/Beta","error":{"code":"not_found","message":"Cannot read previously loaded work","fix":"Retry"}}],
        "counts":{"attention":0,"blocked":0,"open_decisions":0}}),
        vec![],
    );
    let frame = render(&mut app, 120, 36).0;
    assert!(
        frame.contains("Cannot read previously loaded work"),
        "{frame}"
    );
    assert!(
        !frame.contains("Showing previously loaded work."),
        "{frame}"
    );
}

#[test]
fn single_unreadable_project_keeps_readable_rows_and_retry() {
    for key in ['1', '2', '3', '4', '5'] {
        let mut app = workspace_with_unreadable_projects(1);
        if key != '1' {
            press(&mut app, KeyCode::Char(key));
            let item = match key {
                '2' => {
                    json!({"project":PROJECT,"id":"ALP-Q-1","option_previews":[],"desc_truncated":false,"options_total":0,"type":"decision","title":"Review","status":"planned","resolution":"open"})
                }
                '3' => {
                    json!({"project":PROJECT,"event_id":"E","task_id":"ALP-T-1","type":"created"})
                }
                '4' => json!({"project":PROJECT,"id":"ALP-T-1","title":"Work","status":"planned"}),
                '5' => {
                    json!({"project":PROJECT,"task_id":"ALP-T-1","title":"Work","state":"running"})
                }
                _ => unreachable!(),
            };
            respond(&mut app, json!({"items":[item]}));
        }
        let (frame, hits) = render(&mut app, 160, 40);
        let expected = match key {
            '1' => "ALP-T-1 ◌ Blocked work 1",
            '2' => "ALP-Q-1 Review",
            '3' => "created ALP-T-1",
            '4' => "ALP-T-1 ◌ Work",
            '5' => "ALP-T-1 Work",
            _ => unreachable!(),
        };
        assert!(
            hits.iter()
                .any(|(r, h)| matches!(h, Hit::Open(0)) && hit_text(&frame, *r).contains(expected)),
            "{frame}"
        );
        assert_eq!(
            frame
                .matches("garbage could not be read: file is not a database")
                .count(),
            1,
            "{frame}"
        );
        assert!(
            frame.contains("restore access") && frame.contains("ALP-"),
            "{frame}"
        );
        assert!(footer_row(&frame).contains("r retry"), "{frame}");
    }
}

fn long_unavailable_banner() -> App {
    let mut app = workspace_with_unreadable_projects(1);
    let error = &mut app.overview.as_mut().unwrap().status["projects"][1]["error"];
    error["cause"] = "Permission denied ".repeat(50).into();
    error["fix"] = "Restore access ".repeat(50).into();
    app
}

#[test]
fn banner_reserves_selected_timeline_event_and_day() {
    let mut app = long_unavailable_banner();
    press(&mut app, KeyCode::Char('3'));
    let events = burst_events(36);
    respond(
        &mut app,
        json!({"items":&events[..25],"next_cursor":"next"}),
    );
    for count in [25, 50] {
        let (screen, hits) = render(&mut app, 80, 10);
        assert!(
            hits.iter().any(|(_, hit)| matches!(hit, Hit::Open(0))),
            "{screen}"
        );
        assert!(
            screen.contains("▌12:00") && screen.contains("17 December"),
            "{screen}"
        );
        assert!(
            screen.contains("! garbage could not be read: Permission denied")
                && screen.contains('…'),
            "{screen}"
        );
        assert!(
            footer_row(&screen).contains(&format!("1/{count}+")),
            "{screen}"
        );
        assert!(
            footer_row(&screen).contains("Unavailable projects: 1")
                && footer_row(&screen).contains("r retry"),
            "{screen}"
        );
        if count == 25 {
            press(&mut app, KeyCode::Char(']'));
            respond(
                &mut app,
                json!({"items":&events[25..],"next_cursor":"more"}),
            );
        }
    }
}

#[test]
fn banner_keeps_needs_you_selection_at_minimum_size() {
    let mut app = long_unavailable_banner();
    press(&mut app, KeyCode::Down);
    for width in [28, 80] {
        let (screen, hits) = render(&mut app, width, 9);
        assert!(
            selected_row_hit(&app, &screen, &hits)
                && hits.iter().any(|(_, hit)| matches!(hit, Hit::Open(1))),
            "{screen}"
        );
        assert!(
            screen.contains("BLOCKED") && screen.contains('▌'),
            "{screen}"
        );
    }
}

#[test]
fn banner_truncates_fix_after_cause_before_hiding_tasks() {
    let mut app = long_unavailable_banner();
    app.overview.as_mut().unwrap().status["projects"][1]["error"]["cause"] =
        "Permission denied".into();
    press(&mut app, KeyCode::Char('4'));
    respond(&mut app, json!({"items":[burst_task(1)]}));
    let (screen, hits) = render(&mut app, 80, 9);
    assert!(
        selected_row_hit(&app, &screen, &hits)
            && hits.iter().any(|(_, hit)| matches!(hit, Hit::Open(0))),
        "{screen}"
    );
    assert!(
        screen.contains("Permission denied.") && screen.contains("Restore access"),
        "{screen}"
    );
    assert!(screen.contains("Alpha") && screen.contains('▌'), "{screen}");
    let mut rows = screen.lines().skip(2).map(str::trim);
    assert_eq!(
        rows.next().unwrap(),
        "! garbage could not be read: Permission denied."
    );
    let visible = "Restore access ".repeat(5);
    for _ in 0..2 {
        assert_eq!(rows.next().unwrap(), visible.trim_end());
    }
    assert!(rows.next().unwrap().is_empty());
}

#[test]
fn files_visible_without_tasks() {
    let mut app = ready();
    app.project(PROJECT.to_owned());
    respond(&mut app, json!({"items":[]}));
    app.request_page_details();
    let (id, query) = app.requests.pop().unwrap();
    assert!(matches!(query, Query::ProjectPage(_)));
    app.accept(
        id,
        Ok(Reply::Data(
            json!({"project":PROJECT,"counts":{"all_tasks":0,"archived_tasks":0,"artifacts":1}}),
        )),
    );
    press(&mut app, KeyCode::Char('6'));
    respond(
        &mut app,
        json!({"items":[{"name":"report.txt","source":"stored","size":25,"revision":1}]}),
    );
    let (screen, hits) = render(&mut app, 80, 9);
    assert!(
        screen.contains("report.txt") && screen.contains("25 B"),
        "{screen}"
    );
    assert!(
        hits.iter()
            .any(|(rect, hit)| matches!(hit, Hit::Open(0)) && rect.height == 2),
        "{screen}"
    );
}

#[test]
fn banner_yields_to_timeline_details_when_no_room_remains() {
    let mut app = long_unavailable_banner();
    paged_timeline(&mut app);
    app.timeline_restarted = true;
    app.toggle_timeline_details();
    let (screen, hits) = render(&mut app, 80, 9);
    assert!(
        hits.iter().any(|(_, hit)| matches!(hit, Hit::Open(0))),
        "{screen}"
    );
    assert!(
        !screen.contains("could not be read") && screen.contains("tl 11"),
        "{screen}"
    );
    assert!(
        footer_row(&screen).contains("Unavailable projects: 1")
            && footer_row(&screen).contains("r retry"),
        "{screen}"
    );
}

fn check_unavailable_fit(mut app: App, heading: &str) {
    let mut missing = Vec::new();
    for (width, height) in [(28, 9), (29, 11), (30, 9), (44, 9), (53, 9), (80, 9)] {
        let (screen, hits) = render(&mut app, width, height);
        let footer = footer_row(&screen);
        let notice = footer.contains("Unavailable projects: 1");
        let retry = footer.contains("r retry");
        let banner = screen.lines().find(|line| line.contains("! garbage"));
        assert!(
            selected_row_hit(&app, &screen, &hits)
                && hits.iter().any(|(_, hit)| matches!(hit, Hit::Open(0))),
            "{screen}"
        );
        assert!(screen.contains('▌') && screen.contains(heading), "{screen}");
        if width == 80 {
            assert!(notice && retry, "{screen}");
        }
        if !notice && banner.is_none()
            || !retry && !banner.is_some_and(|line| line.contains("r retry"))
        {
            missing.push((width, height, notice, retry, banner.map(str::to_owned)));
        }
        if retry {
            assert_eq!(screen.matches("r retry").count(), 1, "{screen}");
        }
    }
    assert!(
        missing.is_empty(),
        "(width, height, footer notice, footer retry, banner) {missing:?}"
    );
}

#[test]
fn unavailable_fit_needs_you() {
    check_unavailable_fit(long_unavailable_banner(), "BLOCKED");
}

fn banner_decisions() -> App {
    let mut app = long_unavailable_banner();
    press(&mut app, KeyCode::Char('2'));
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"Q1","title":"Choose","resolution":"open"}]}),
    );
    app
}

#[test]
fn unavailable_fit_decisions() {
    let app = banner_decisions();
    check_unavailable_fit(app, "Alpha");
}

fn banner_tasks() -> App {
    let mut app = long_unavailable_banner();
    press(&mut app, KeyCode::Char('4'));
    respond(&mut app, json!({"items":[burst_task(1)]}));
    app
}

#[test]
fn unavailable_fit_tasks() {
    let app = banner_tasks();
    check_unavailable_fit(app, "Alpha");
}

#[test]
fn unavailable_fit_flows() {
    let mut app = long_unavailable_banner();
    press(&mut app, KeyCode::Char('5'));
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"task_id":"T1","title":"Beacon","state":"paused"}]}),
    );
    check_unavailable_fit(app, "T1");
}

fn timeline_with_unavailable_project() -> App {
    let mut app = long_unavailable_banner();
    paged_timeline(&mut app);
    app.timeline_restarted = true;
    app.loc.owner = json!({"task":"T1"});
    app.toggle_timeline_details();
    app
}

#[test]
fn unavailable_fit_timeline() {
    check_unavailable_fit(timeline_with_unavailable_project(), "17 December");
}

#[test]
fn unavailable_fit_during_toast() {
    let mut app = timeline_with_unavailable_project();
    app.toast("Registered Beta");
    let (screen, _) = render(&mut app, 80, 9);
    assert!(footer_row(&screen).contains("Registered Beta"), "{screen}");
    assert!(
        screen
            .lines()
            .any(|line| line.contains("! garbage") && line.contains("r retry")),
        "{screen}"
    );
    assert!(
        screen.contains("17 December") && screen.contains("▌12:00"),
        "{screen}"
    );
}

fn selected_row_hit(app: &App, screen: &str, hits: &Hits) -> bool {
    let more = app.load_more_selected();
    hits.iter().any(|(rect, hit)| {
        let selected = match hit {
            Hit::Cmd(Command::Navigate(Navigation::UnavailableProjects)) => {
                app.unavailable_line_selected()
            }
            Hit::Preview(i) => more && *i == app.rows.len(),
            Hit::Open(i) => !more && *i == app.loc.index,
            _ => false,
        };
        selected
            && rect.height > 0
            && screen
                .lines()
                .nth(usize::from(rect.y))
                .is_some_and(|line| line.contains('▌') && (!more || line.contains("Load more")))
    })
}

fn check_compact_unreadable(mut app: App, heading: &str) {
    let mut missing = Vec::new();
    for width in (28..=52).chain([80]) {
        if width == 80 {
            app.toast("Registered Beta");
        }
        let (screen, hits) = render(&mut app, width, 9);
        let selected = selected_row_hit(&app, &screen, &hits);
        let footer = footer_row(&screen).trim();
        let retry = hits.iter().any(|(rect, hit)| {
            rect.y == 8 && matches!(hit, Hit::Binding(binding) if binding.hint() == Some(bindings::HintId::Retry))
        });
        if !selected || !screen.contains(heading) || footer != "Unreadable · r retry" || !retry {
            missing.push((width, selected, screen.contains(heading), footer.to_owned()));
        }
        if app.view_error().is_some() {
            assert!(screen.contains("Read failed"), "{screen}");
        }
    }
    assert!(
        missing.is_empty(),
        "(width, selected, heading, footer) {missing:?}"
    );
}

#[test]
fn compact_unreadable_keeps_selected_timeline_more() {
    let mut app = timeline_with_unavailable_project();
    app.toggle_timeline_details();
    press(&mut app, KeyCode::End);
    assert!(app.load_more_selected());
    check_compact_unreadable(app, "17 December");
}

#[test]
fn compact_unreadable_keeps_needs_you_under_error() {
    let mut app = long_unavailable_banner();
    app.error("Read failed");
    check_compact_unreadable(app, "BLOCKED");
}

#[test]
fn compact_unreadable_keeps_decision_under_error() {
    let mut app = banner_decisions();
    app.error("Read failed");
    check_compact_unreadable(app, "Alpha");
}

#[test]
fn compact_unreadable_keeps_filtered_event_under_error() {
    let mut app = timeline_with_unavailable_project();
    app.error("Read failed");
    check_compact_unreadable(app, "17 December");
}

#[test]
fn unreadable_retry_follows_the_title_or_occupies_its_own_line() {
    let mut app = long_unavailable_banner();
    let truncated = render(&mut app, 28, 9).0;
    assert!(
        truncated
            .lines()
            .any(|line| line.starts_with("  ! garbage") && line.ends_with("… · r retry")),
        "{truncated}"
    );

    app.overview.as_mut().unwrap().status["projects"][1]["error"]["cause"] =
        "Permission denied".into();
    let wrapped = render(&mut app, 28, 14).0;
    let retry_row = wrapped
        .lines()
        .position(|line| line.trim() == "r retry")
        .expect("separate retry line");
    let theme = theme::Theme::Dark;
    let (buffer, _) =
        render_buffer_with_theme(&mut app, 28, 14, jiff::Timestamp::UNIX_EPOCH, theme);
    assert_eq!(
        Some(buffer[(4, retry_row as u16)].fg),
        theme.palette().style(theme::Role::Muted).fg
    );
    app.toast("Registered Beta");
    let short = render(&mut app, 80, 12).0;
    assert!(short.contains("Permission denied. · r retry"), "{short}");
}

#[test]
fn compact_unreadable_yields_to_actions() {
    let mut app = workspace_with_unreadable_projects(1);
    app.rows.truncate(1);
    app.error("Read failed");
    press(&mut app, KeyCode::Char('a'));
    assert_eq!(app.top_layer(), Layer::Actions);
    assert!(!bindings::can_retry(&app));
    let (screen, _) = render(&mut app, 80, 9);
    assert_eq!(
        footer_row(&screen).trim(),
        "→/Enter choose · ↑↓ move · ←/Esc close · ? keys"
    );

    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Browse);
    let (screen, _) = render(&mut app, 80, 9);
    assert!(
        screen.contains("Unavailable projects: 1") && screen.contains("r retry"),
        "{screen}"
    );
}

#[test]
fn compact_unreadable_yields_to_projects() {
    let mut timeline = timeline_with_unavailable_project();
    timeline.toggle_timeline_details();
    press(&mut timeline, KeyCode::End);
    assert!(timeline.load_more_selected());
    let mut workspace = workspace_with_unreadable_projects(1);
    workspace.error("Read failed");

    for mut app in [timeline, workspace] {
        press(&mut app, KeyCode::Char('P'));
        assert_eq!(app.top_layer(), Layer::Projects);
        let (screen, _) = render(&mut app, 40, 9);
        assert_eq!(
            footer_row(&screen).trim(),
            "Enter open · Esc close · ? keys"
        );
        for width in 28..=56 {
            let (screen, _) = render(&mut app, width, 9);
            assert!(
                footer_row(&screen).contains("Esc close"),
                "{width} {screen}"
            );
        }

        press(&mut app, KeyCode::Esc);
        assert_eq!(app.top_layer(), Layer::Browse);
        let (screen, _) = render(&mut app, 40, 9);
        assert_eq!(footer_row(&screen).trim(), "Unreadable · r retry");
    }
}

#[test]
fn wrapped_error_keeps_the_selected_row_and_heading() {
    let inbox = banner_decisions();
    let tasks = banner_tasks();
    let mut files = ready();
    files.set_view(View::ProjectFiles);
    files.rows = vec![json!({"task_id":"T1","name":"report","source":"stored","revision":1})];
    let mut more = timeline_with_unavailable_project();
    press(&mut more, KeyCode::End);
    assert!(more.load_more_selected());
    let mut multiple = workspace_with_unreadable_projects(2);
    press(&mut multiple, KeyCode::Char('3'));
    respond(
        &mut multiple,
        json!({"items":[burst_events(11)[0]],"next_cursor":"next"}),
    );
    multiple.loc.owner = json!({"task":"T1"});
    press(&mut multiple, KeyCode::End);
    assert!(multiple.load_more_selected());
    let mut missing = Vec::new();
    for (mut app, heading) in [
        (long_unavailable_banner(), "BLOCKED"),
        (inbox, "Alpha"),
        (tasks, "Alpha"),
        (ready(), "T1"),
        (files, "report"),
        (workspace_with_unreadable_projects(2), "BLOCKED"),
        (timeline_with_unavailable_project(), "17 December"),
        (more, "17 December"),
        (multiple, "17 December"),
    ] {
        app.error(wrapped_read_error());
        for width in 28..=40 {
            let (screen, hits) = render(&mut app, width, 9);
            assert!(screen.contains("Read failed"), "{screen}");
            assert!(selected_row_hit(&app, &screen, &hits), "{screen}");
            let selected = screen.lines().any(|line| {
                line.contains('▌') && (!app.load_more_selected() || line.contains("Load more"))
            });
            if !selected || !screen.contains(heading) {
                missing.push(format!("{} {width}x9\n{screen}", app.loc.view.title()));
                break;
            }
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

#[test]
fn unreadable_retry_hint_clicks_in_each_layout() {
    for (width, height) in [(28, 9), (28, 14), (80, 12), (40, 9)] {
        let mut app = workspace_with_unreadable_projects(1);
        if width == 80 {
            app.toast("Registered Beta");
        } else if width == 40 {
            app.error("Read failed");
        }
        click_hint(&mut app, width, height, "r retry");
        app.refresh_if_changed();
        assert!(matches!(
            app.requests.as_slice(),
            [(_, Query::Overview { .. })]
        ));
    }
}

#[test]
fn browse_coverage_merges_pages_in_overview_order_and_replaces_on_replay() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let lost = |path: &str| json!({"project":path,"error":{"message":"Missing folder","fix":"Restore it."}});
    let status = json!({"projects":[project_row("/z"),lost("/b"),project_row("/a"),project_row(PROJECT)],
        "counts":{"attention":0,"open_decisions":0,"blocked":0}});
    overview_reply(&mut app, status.clone(), vec![]);
    press(&mut app, KeyCode::Char('5'));
    let row = json!({"project":PROJECT,"task_id":"T1","title":"Run checks","state":"running"});
    respond(
        &mut app,
        json!({"items":[row],"next_cursor":"more","unavailable":[lost("/a"),lost("/b")]}),
    );
    assert_eq!(app.unavailable_projects(), 2);
    app.loc.past_unavailable_line = true;
    press(&mut app, KeyCode::Char(']'));
    respond(
        &mut app,
        json!({"items":[],"unavailable":[lost("/z"),lost("/a")]}),
    );
    let screen = render(&mut app, 120, 36).0;
    assert!(
        screen.contains("Unavailable projects: 3 · z, b, a") && screen.contains("Run checks"),
        "{screen}"
    );
    app.retry();
    app.refresh_if_changed();
    overview_reply(&mut app, status, vec![]);
    app.refresh_if_changed();
    respond(
        &mut app,
        json!({"items":[row],"next_cursor":"more","unavailable":[lost("/z")]}),
    );
    assert_eq!(app.unavailable_projects(), 3);
    respond(&mut app, json!({"items":[]}));
    assert_eq!(app.unavailable_projects(), 2);
    assert_eq!(app.unavailable_rows()[0]["project"], "/z");
}

#[test]
fn overview_cause_precedes_duplicate_page_report() {
    let mut app = workspace_with_unreadable_projects(1);
    press(&mut app, KeyCode::Char('5'));
    respond(
        &mut app,
        json!({"items":[],"unavailable":[{"project":"/work/garbage",
        "error":{"message":"Page failure","fix":"Page fix"}}]}),
    );
    let screen = render(&mut app, 120, 36).0;
    assert!(
        screen.contains(UNREADABLE[0].1) && !screen.contains("Page failure"),
        "{screen}"
    );
    assert_eq!(app.unavailable_projects(), 1);
}

#[test]
fn first_record_after_unavailable_projects_requests_preview() {
    let mut app = workspace_with_unreadable_projects(2);
    assert!(app.unavailable_line_selected());
    app.request_page_details();
    let sent = !app.requests.is_empty();
    press(&mut app, KeyCode::Down);
    app.request_page_details();
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::RowPreview { args, blocked: true, .. })] if args["task"] == "ALP-T-1")
    );
    assert!(!sent);
    respond(&mut app, json!({"reason":"Awaiting shipment"}));
    let screen = render(&mut app, 160, 40).0;
    assert!(screen.contains("Awaiting shipment"), "{screen}");
}

#[test]
fn page_unavailability_replaces_the_project_tab_count() {
    let mut app = workspace_with_unreadable_projects(0);
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[],"unavailable":[{"project":PROJECT,"error":{"message":"Lost","fix":"Restore."}}]}),
    );
    let screen = render(&mut app, 120, 30).0;
    assert!(screen.contains("could not be read"), "{screen}");
    assert!(
        screen.lines().next().unwrap().contains("Alpha (!)"),
        "{screen}"
    );
}

#[test]
fn single_project_read_error_shows_the_cause_and_fix_once() {
    let mut app = ready();
    app.overview.as_mut().unwrap().status["projects"][0]["error"] = json!({
        "message":"Cannot read the project ledger at /work/Alpha: Permission denied.",
        "fix":"Check the project folder, restore access and refresh."
    });
    press(&mut app, KeyCode::Char('5'));
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(project_unavailable().into()));
    let screen = render(&mut app, 120, 40).0;
    for text in ["Permission denied", "restore access"] {
        assert_eq!(screen.matches(text).count(), 1, "{screen}");
    }
    assert!(footer_row(&screen).contains("r retry"), "{screen}");
}

mod scoped_read_errors {
    use super::*;

    const PATH: &str = "/work/garbage";

    fn missing(path: &str, cause: &str) -> service::ServiceError {
        serde_json::from_value(json!(crate::error::OriError::project_missing(path, cause))).unwrap()
    }

    fn refusal() -> service::ServiceError {
        missing(PATH, UNREADABLE[0].1)
    }

    fn failed(app: &mut App, id: u64, error: service::ServiceError) {
        app.accept(id, Err(error.into()));
        app.refresh_if_changed();
    }

    fn select_project(readable: bool) -> App {
        let mut app = if readable {
            let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
            overview_reply(
                &mut app,
                json!({"projects":[project_row(PROJECT), project_row(PATH)],
                "counts":{"attention":0,"blocked":0,"open_decisions":0}}),
                vec![],
            );
            app
        } else {
            workspace_with_unreadable_projects(1)
        };
        press(&mut app, KeyCode::Tab);
        let status = app.overview.as_ref().unwrap().status.clone();
        overview_reply(&mut app, status, vec![]);
        press(&mut app, KeyCode::Tab);
        assert_eq!(app.loc.project.as_deref(), Some(PATH));
        app.refresh_if_changed();
        app
    }

    fn fail_overview(app: &mut App, error: service::ServiceError) {
        let (
            id,
            Query::Overview {
                needs_you: Some(need),
                ..
            },
        ) = app.requests.pop().unwrap()
        else {
            panic!("expected scoped Needs request");
        };
        assert_eq!(need.project.as_deref(), Some(PATH));
        failed(app, id, error);
    }

    fn fail_list(app: &mut App, operation: &str) {
        let (id, args) = take_tool(app, operation);
        assert_eq!(args["project"], PATH);
        failed(app, id, refusal());
    }

    fn diagnostic(app: &mut App) -> String {
        let screen = render(app, 160, 40).0;
        let text = screen
            .lines()
            .skip(3)
            .flat_map(|line| line.split('│').next().unwrap().split_whitespace())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            screen.lines().next().unwrap().contains("garbage"),
            "{screen}"
        );
        assert!(!screen.contains("Nothing needs you"), "{screen}");
        assert_eq!(screen.matches("r retry").count(), 1, "{screen}");
        text
    }

    fn occurrences(text: &str) -> [usize; 3] {
        [UNREADABLE[0].1, PATH, &refusal().fix].map(|part| text.matches(part).count())
    }

    #[test]
    fn matching_overview_and_project_reads() {
        let mut counts = vec![];
        for (key, operation) in [
            ('1', None),
            ('2', Some("task_decisions")),
            ('3', Some("timeline")),
            ('4', Some("task_list")),
            ('5', Some("flow_list")),
            ('6', Some("artifact_list")),
        ] {
            let mut app = select_project(false);
            fail_overview(&mut app, refusal());
            if let Some(operation) = operation {
                press(&mut app, KeyCode::Char(key));
                fail_list(&mut app, operation);
            }
            let text = diagnostic(&mut app);
            counts.push(occurrences(&text));
            check_read_retry(&mut app);
        }
        assert_eq!(counts, [[1; 3]; 6]);
    }

    fn failed_details(app: &mut App) {
        app.request_page_details();
        let (id, Query::ProjectPage(path)) = app.requests.pop().unwrap() else {
            panic!("expected project details")
        };
        assert_eq!(path, PATH);
        failed(app, id, refusal());
    }

    #[test]
    fn project_lost_after_a_healthy_overview() {
        let mut app = select_project(true);
        failed_details(&mut app);
        fail_overview(&mut app, refusal());
        let needs = diagnostic(&mut app);
        press(&mut app, KeyCode::Char('2'));
        fail_list(&mut app, "task_decisions");
        let decisions = diagnostic(&mut app);
        check_read_retry(&mut app);
        overview_reply(
            &mut app,
            json!({"projects":[project_row(PROJECT),{"project":PATH,"error":refusal()}],
            "counts":{"attention":0,"blocked":0,"open_decisions":0}}),
            vec![],
        );
        fail_list(&mut app, "task_decisions");
        let retried = diagnostic(&mut app);
        assert_eq!(app.browse_error(), Some(refusal().to_string()));
        assert!(app.overview_error.is_none());
        assert_eq!(
            [needs, decisions, retried].map(|text| occurrences(&text)),
            [[1; 3]; 3]
        );
    }

    #[test]
    fn distinct_project_refusals_stay_visible() {
        let mut repair = refusal();
        repair.fix = "Restore permissions.".into();
        for error in [
            repair,
            missing(PATH, "different cause"),
            missing("/other/garbage", UNREADABLE[0].1),
        ] {
            let mut app = select_project(false);
            let other = error.to_string();
            fail_overview(&mut app, error);
            let banner = diagnostic(&mut app);
            assert!(
                banner.contains(&other) && banner.contains("garbage could not be read"),
                "{banner}"
            );
            press(&mut app, KeyCode::Char('5'));
            fail_list(&mut app, "flow_list");
            let list = diagnostic(&mut app);
            assert!(
                list.contains(&other) && list.contains(&refusal().to_string()),
                "{list}"
            );
        }
    }

    #[test]
    fn list_recovery_keeps_the_workspace_refusal() {
        let mut app = select_project(false);
        fail_overview(&mut app, refusal());
        press(&mut app, KeyCode::Char('5'));
        fail_list(&mut app, "flow_list");
        app.error("Independent action failure.");
        let combined = diagnostic(&mut app);
        app.load(false);
        pending_operation(&app, "flow_list");
        respond(&mut app, json!({"items":[]}));
        let recovered = diagnostic(&mut app);
        assert_eq!(
            app.browse_error().as_deref(),
            Some("Independent action failure.")
        );
        assert!(recovered.contains("Could not refresh the workspace."));
        assert_eq!(occurrences(&recovered), [1; 3]);
        assert!(
            combined.contains("Independent action failure."),
            "{combined}"
        );
        assert_eq!(occurrences(&combined), [1; 3]);
    }

    #[test]
    fn foreground_read_leaves_project_details_visible_until_their_own_recovery() {
        let mut app = select_project(true);
        let status = app.overview.as_ref().unwrap().status.clone();
        failed_details(&mut app);
        fail_overview(&mut app, missing(PATH, "lost workspace"));
        let distinct = diagnostic(&mut app);
        assert!(
            distinct.contains("lost workspace") && distinct.contains("Could not read the project."),
            "{distinct}"
        );
        press(&mut app, KeyCode::Char('2'));
        fail_list(&mut app, "task_decisions");
        check_read_retry(&mut app);
        overview_reply(&mut app, status, vec![]);
        pending_operation(&app, "task_decisions");
        assert!(app.overview_error.is_none());
        assert!(
            app.browse_error()
                .unwrap()
                .starts_with("Could not read the project.")
        );
        respond(&mut app, json!({"items":[]}));
        let detail = diagnostic(&mut app);
        assert!(detail.contains("Could not read the project."), "{detail}");
        assert_eq!(occurrences(&detail), [1; 3]);
        app.request_page_details();
        assert!(matches!(app.requests.as_slice(), [(_, Query::ProjectPage(path))] if path == PATH));
        respond(&mut app, json!({"project":PATH}));
        assert!(app.view_error().is_none());
        assert_eq!(occurrences(&render(&mut app, 160, 40).0), [0; 3]);
    }
}

#[tokio::test]
async fn launch_uses_one_resolution_before_the_first_overview() {
    use std::sync::{Arc, Mutex};
    #[derive(Clone, Default)]
    struct Launch(Arc<Mutex<Vec<String>>>);
    impl crate::client_transfer::OperationClient for Launch {
        async fn operation(
            &self,
            name: &str,
            args: serde_json::Map<String, Value>,
        ) -> anyhow::Result<Value> {
            self.0.lock().unwrap().push(name.into());
            match name {
                "project_resolve" => {
                    assert_eq!(args["directory"], "/alias/nested");
                    Ok(json!({"root":"/served","registered":false}))
                }
                "project_status" => Ok(workspace_status(0)),
                _ => panic!("{name}"),
            }
        }
    }
    let mut app = App::new(
        Start::Project("/alias/nested".into()),
        jiff::tz::TimeZone::UTC,
    );
    let client = Launch::default();
    worker_reply(&mut app, client.clone()).await;
    app.retry();
    app.refresh_if_changed();
    worker_reply(&mut app, client.clone()).await;
    assert_eq!(
        *client.0.lock().unwrap(),
        ["project_resolve", "project_status", "project_status"]
    );
    assert_eq!(app.loc.project.as_deref(), Some("/served"));
    assert!(app.register_prompt);
}

#[cfg(unix)]
#[tokio::test]
async fn launch_rejects_non_utf8_directory_without_sending_a_lossy_path() {
    use std::os::unix::ffi::OsStringExt;
    #[derive(Clone)]
    struct Workspace;
    impl crate::client_transfer::OperationClient for Workspace {
        async fn operation(
            &self,
            name: &str,
            _: serde_json::Map<String, Value>,
        ) -> anyhow::Result<Value> {
            match name {
                "project_status" => Ok(workspace_status(0)),
                "task_list" | "task_decisions" | "flow_list" => {
                    Ok(json!({"items":[],"unavailable":[]}))
                }
                _ => panic!("unexpected request {name}"),
            }
        }
    }
    let path = std::ffi::OsString::from_vec(vec![b'/', 0xff]);
    let mut app = App::new(Start::Directory(path.into()), jiff::tz::TimeZone::UTC);
    worker_reply(&mut app, Workspace).await;
    assert!(app.loc.project.is_none());
    assert!(
        app.view_error().is_some_and(|text| text.contains("UTF-8")),
        "{}",
        app.view_error().unwrap_or_default()
    );
}

#[tokio::test]
async fn failed_resolution_ends_each_launch_attempt() {
    use std::sync::{Arc, Mutex};
    #[derive(Clone, Default)]
    struct Offline(Arc<Mutex<Vec<String>>>);
    impl crate::client_transfer::OperationClient for Offline {
        async fn operation(
            &self,
            name: &str,
            _: serde_json::Map<String, Value>,
        ) -> anyhow::Result<Value> {
            self.0.lock().unwrap().push(name.into());
            Err(service::Unreachable.into())
        }
    }
    let mut app = App::new(Start::Directory("/work".into()), jiff::tz::TimeZone::UTC);
    let client = Offline::default();
    for attempt in 1..=2 {
        if attempt > 1 {
            press(&mut app, KeyCode::Char('r'));
            app.refresh_if_changed();
        }
        worker_reply(&mut app, client.clone()).await;
        assert!(app.connection_notice().is_some());
        assert_eq!(*client.0.lock().unwrap(), vec!["project_resolve"; attempt]);
    }
}

#[tokio::test]
async fn denied_resolution_loads_the_workspace_and_reports_the_path_error() {
    #[derive(Clone)]
    struct Denied;
    impl crate::client_transfer::OperationClient for Denied {
        async fn operation(
            &self,
            name: &str,
            args: serde_json::Map<String, Value>,
        ) -> anyhow::Result<Value> {
            match name {
                "project_resolve" => anyhow::bail!("permission denied"),
                "project_status" => {
                    assert_eq!(args["all"], true);
                    Ok(workspace_status(0))
                }
                "task_list" | "flow_list" | "task_decisions" => {
                    Ok(json!({"items":[],"unavailable":[]}))
                }
                _ => panic!("{name}"),
            }
        }
    }
    for (start, project, context) in [
        (
            Start::Directory("/locked".into()),
            None,
            "resolve working directory",
        ),
        (
            Start::Project("/locked".into()),
            Some("/locked"),
            "resolve project",
        ),
    ] {
        let mut app = App::new(start, jiff::tz::TimeZone::UTC);
        worker_reply(&mut app, Denied).await;
        assert!(app.overview.is_some(), "{:?}", app.overview_error);
        assert_eq!(app.loc.project.as_deref(), project);
        assert_eq!(
            app.view_error(),
            Some(format!("{context}: permission denied"))
        );
    }
}
