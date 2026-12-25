use super::*;

fn needs_you_all_projects() -> App {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({
            "projects":[{"project":PROJECT,"attention":0},{"project":"/work/Beta","attention":0}],
            "counts":{"attention":2,"open_decisions":0,"blocked":2},
            "blocked":[
                {"project":PROJECT,"id":"T1","title":"Blocked lamp","severity":"high","status":"blocked"},
                {"project":"/work/Beta","id":"T1","title":"Blocked sail","severity":"low","status":"blocked"}],
            "in_progress_roots":[{"project":PROJECT,"id":"T3","title":"Working","status":"in-progress","flow_state":"running"}],
        }),
        vec![
            json!({"project":PROJECT,"task_id":"T2","title":"Waiting flow","state":"waiting",
            "wait":{"key":"pilot-review-key-long"}}),
        ],
    );
    app
}

#[test]
fn the_blocked_word_of_a_needs_you_row_stays_static() {
    let theme = theme::Theme::Dark;
    let word_fg = |frame: u64| {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({
                "projects":[{"project":PROJECT,"attention":1}],
                "counts":{"attention":1,"open_decisions":0,"blocked":1},
                "blocked":[
                    {"project":PROJECT,"id":"T-1","title":"Selected lamp","status":"blocked"},
                    {"project":PROJECT,"id":"T-2","title":"Blocked lamp","status":"blocked"}
                ],
            }),
            vec![],
        );
        app.animation = Animation::at_frame(frame);
        let (buffer, _) =
            render_buffer_with_theme(&mut app, 100, 30, jiff::Timestamp::UNIX_EPOCH, theme);
        for y in 0..30 {
            let line = (0..100)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>();
            if line.contains("Blocked lamp")
                && let Some(at) = line.find("Blocked ·")
            {
                return buffer[(line[..at].chars().count() as u16, y)].style().fg;
            }
        }
        panic!("no blocked row");
    };
    assert_eq!(word_fg(0), word_fg(2));
    assert_eq!(word_fg(2), theme.palette().style(theme::Role::Failure).fg);
}

#[test]
fn overview_drives_badge_and_projects_counts() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":16}],"counts":{"open_tasks":3,"states":{"planned":4,"blocked":1},"attention":16,"open_decisions":15,"blocked":0},
          "decisions_open":[{"project":PROJECT,"id":"Q1","type":"decision","title":"Choose now"}]}),
        vec![json!({"project":PROJECT,"task_id":"T1","state":"waiting","title":"Await delivery"})],
    );
    let (screen, _) = render(&mut app, 120, 32);
    assert!(screen.contains("Needs you 16"), "{screen}");
    assert!(
        screen.contains("4 All tasks")
            && screen.contains("5 All flows")
            && screen.contains("Open decisions   15")
            && screen.contains("Flows waiting    1")
            && screen.contains("Active flows     1"),
        "{screen}"
    );
}

#[test]
fn the_needs_you_badge_does_not_depend_on_the_terminal_height() {
    let decisions = (1..=10)
        .map(|n| json!({"project":PROJECT,"id":format!("Q{n}"),"type":"decision","title":format!("Decide {n}")}))
        .collect::<Vec<_>>();
    let mut titles = Vec::new();
    for (width, height) in [(80, 24), (160, 45)] {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT,"attention":10}],
              "counts":{"attention":10,"open_decisions":10,"blocked":0},
              "decisions_open":decisions}),
            vec![],
        );
        let screen = render(&mut app, width, height).0;
        titles.push(
            screen
                .lines()
                .nth(1)
                .unwrap_or_else(|| panic!("{screen}"))
                .to_owned(),
        );
    }
    assert!(
        titles.iter().all(|title| title.contains("1 Needs you 10")),
        "{titles:?}"
    );
}

#[test]
fn narrow_needs_you_rows_move_their_right_hand_fields_to_a_second_line() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":1}],
          "counts":{"attention":1,"open_decisions":0,"blocked":0}}),
        vec![
            json!({"project":PROJECT,"task_id":"T4","state":"waiting","title":"Measure fog frequency","wait":{"key":"coastguard-fog-data"}}),
        ],
    );
    let screen = render(&mut app, 80, 24).0;
    assert!(
        screen.contains("await: coastguard-fog-data · Alpha"),
        "{screen}"
    );
    let title = screen.lines().position(|l| l.contains("T4")).unwrap();
    let fields = screen
        .lines()
        .position(|l| l.contains("await: coastguard-fog-data"))
        .unwrap();
    assert_eq!(fields, title + 1, "{screen}");
}

#[test]
fn the_preview_under_a_short_list_is_followed_by_the_scope_totals() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":1}],
          "counts":{"attention":1,"open_decisions":2,"blocked":0}}),
        vec![
            json!({"project":PROJECT,"task_id":"T4","state":"waiting","title":"Measure fog","wait":{"key":"data"}}),
        ],
    );
    press(&mut app, KeyCode::Char('5'));
    let screen = render(&mut app, 100, 30).0;
    assert!(
        screen.contains("WORKSPACE STATUS") && screen.contains("Open decisions   2"),
        "{screen}"
    );
}

#[test]
fn a_waiting_flow_row_names_its_wait_key() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":1}],
          "counts":{"attention":1,"open_decisions":0,"blocked":0}}),
        vec![
            json!({"project":PROJECT,"task_id":"T4","state":"waiting","title":"Battery swap","wait":{"key":"supplier-eta","reason":"Waiting on supplier."}}),
            json!({"project":PROJECT,"task_id":"T5","state":"running","title":"Paint the mast"}),
        ],
    );
    press(&mut app, KeyCode::Char('5'));
    let screen = render(&mut app, 160, 30).0;
    let row = |id: &str| {
        screen
            .lines()
            .find(|line| line.contains(id) && line.split('│').next().unwrap().contains(id))
            .unwrap_or_else(|| panic!("{id}: {screen}"))
            .split('│')
            .next()
            .unwrap()
    };
    assert!(row("T4").contains("await: supplier-eta"), "{screen}");
    assert!(!row("T5").contains("await:"), "{screen}");
}

#[test]
fn needs_you_lists_a_blocked_task_with_a_waiting_flow_once() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":1}],
          "counts":{"attention":1,"open_decisions":0,"blocked":1},
          "blocked":[{"project":PROJECT,"id":"T4","title":"Check bracket","status":"blocked","reason":"Needs size"}]}),
        vec![
            json!({"project":PROJECT,"task_id":"T4","state":"waiting","title":"Check bracket","wait":{"key":"size"}}),
        ],
    );
    let screen = render(&mut app, 140, 32).0;
    let listed = screen
        .lines()
        .filter(|line| line.split('│').next().unwrap().contains("T4 "))
        .count();
    assert_eq!(listed, 1, "{screen}");
    assert!(screen.contains("Needs you 1"), "{screen}");
}

#[test]
fn needs_you_caps_decisions_and_excludes_tasks_by_project_and_id() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let decisions = (1..=12)
        .map(|n| {
            json!({
                "project": PROJECT, "id": format!("ALPHA-Q-{n}"), "type":"decision",
                "title":format!("Question {n}"), "asker":{"agent":"reviewer","session":"hidden"},
                "created_at":"2026-12-16T23:59:00Z", "options_total":2
            })
        })
        .collect::<Vec<_>>();
    let blocked = json!({"project":PROJECT,"id":"SHARED-T-1","title":"Replace the motor",
        "status":"blocked","reason":"Waiting for the replacement motor.","recorded_at":"2026-12-16T23:59:00Z"});
    let available = json!({"project":"/work/Beta","id":"SHARED-T-1","title":"Chart the harbour"});
    let waiting = json!({"project":PROJECT,"task_id":"ALPHA-S-2","title":"Confirm the order",
        "state":"waiting","wait":{"key":"order-confirmed","reason":"Await the supplier."}});
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":0},{"project":"/work/Beta","attention":0}],
            "counts":{"attention":17,"open_decisions":15,"blocked":1},
            "decisions_open":decisions,"blocked":[blocked, blocked],
            "in_progress_roots":[blocked,available,{"project":PROJECT,"id":"ALPHA-S-2"}]}),
        vec![waiting],
    );
    let group_names = app
        .rows
        .iter()
        .filter_map(|row| row["section"].as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        group_names,
        ["Decisions", "Blocked", "Waiting on a reply", "In progress"]
    );
    assert_eq!(
        app.rows
            .iter()
            .filter(|row| row["type"] == "decision")
            .count(),
        12
    );
    assert_eq!(
        app.rows
            .iter()
            .filter(|row| row["id"] == "SHARED-T-1")
            .count(),
        2
    );
    let now = "2026-12-17T00:00:00Z".parse().unwrap();
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        app.loc.index = 0;
        let (text, _) = render_at(&mut app, width, height, now);
        assert!(
            text.contains(if height == 24 {
                "9 more in Decisions"
            } else {
                "3 more in Decisions"
            }),
            "{text}"
        );
        let row = text
            .lines()
            .map(|l| l.split('│').next().unwrap())
            .find(|line| line.contains("ALPHA-Q-1 "))
            .unwrap();
        assert!(row.trim_end().ends_with("Alpha"), "{text}");
        assert!(!text.contains("hidden"), "{text}");
        assert!(text.contains("Needs you 17"));
        app.loc.index = if height == 24 { 7 } else { 13 };
        let (text, hits) = render_at(&mut app, width, height, now);
        assert!(text.contains("replacement motor"), "{text}");
        assert_eq!(text.matches('▌').count(), 1, "{text}");
        assert!(
            hits.iter()
                .all(|(rect, _)| rect.right() <= width && rect.bottom() <= height)
        );
    }
}

#[test]
fn needs_you_places_project_names_after_titles() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({
            "projects":[{"project":PROJECT,"attention":0},{"project":"/work/Beta","attention":0}],
            "counts":{"attention":2,"open_decisions":1,"blocked":1},
            "decisions_open":[{"project":PROJECT,"id":"ALP-Q-1","title":"Which lamp supplier for berth 1?",
                "type":"decision","asker":{"agent":"reviewer"},"created_at":"2026-12-16T23:59:00Z"}],
            "blocked":[{"project":"/work/Beta","id":"BET-T-100000","title":"Replace the motor",
                "recorded_at":"2026-12-16T23:59:00Z"}],
            "in_progress_roots":[{"project":PROJECT,"id":"ALP-T-1","title":"Import the harbour specification"}],
        }),
        vec![
            json!({"project":PROJECT,"task_id":"ALP-S-6","title":"Confirm the light characteristic",
            "state":"waiting","wait":{"key":"harbour-master-reply"}}),
        ],
    );
    let now = "2026-12-17T00:00:00Z".parse().unwrap();
    for width in [90, 120, 160] {
        let (text, _) = render_at(&mut app, width, 40, now);
        if width == 160 {
            assert!(
                [
                    "Which lamp supplier for berth 1?",
                    "Confirm the light characteristic",
                    "Import the harbour specification",
                ]
                .into_iter()
                .all(|title| text.contains(title)),
                "{text}"
            );
        }
        let decision = text
            .lines()
            .find(|line| line.contains("▌") && line.contains("ALP-Q-1"))
            .unwrap();
        let blocked = text
            .lines()
            .find(|line| line.contains("BET-T-100000"))
            .unwrap();
        assert!(
            decision.contains("berth 1?")
                && decision
                    .split('│')
                    .next()
                    .unwrap()
                    .trim_end()
                    .ends_with("Alpha")
                && blocked.contains("motor")
                && blocked
                    .split('│')
                    .next()
                    .unwrap()
                    .trim_end()
                    .ends_with("Blocked · Beta"),
            "{text}"
        );
    }
}

#[test]
fn needs_you_reports_missing_daemon_counts() {
    for (counts, missing) in [
        (json!({"blocked":1,"attention":2}), "open_decisions"),
        (json!({"blocked":1,"open_decisions":1}), "attention"),
        (json!({"open_decisions":1,"attention":2}), "blocked"),
    ] {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT,"attention":0}],"counts":counts,
                "decisions_open":[{"project":PROJECT,"id":"Q1","type":"decision"}],
                "blocked":[{"project":PROJECT,"id":"T1","status":"blocked"}]}),
            vec![],
        );
        assert!(
            (app.error && app.status.contains(&format!("counts.{missing}")))
                || app
                    .overview_error
                    .as_ref()
                    .is_some_and(|message| message.contains(&format!("counts.{missing}"))),
            "{}",
            app.status
        );
    }
}

#[test]
fn calm_workspace_explains_when_agents_will_ask() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('1'));
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"blocked":0,"attention":0,"open_decisions":0}}),
        vec![],
    );
    let (screen, _) = render(&mut app, 120, 40);
    assert!(
        screen.contains("Agents ask here when they need you."),
        "{screen}"
    );
}

#[test]
fn dashboard_keeps_each_visible_row_with_its_section_heading() {
    let mut app = ready();
    app.set_view(View::Workspace);
    app.rows = (0..12)
        .map(|i| {
            json!({"id":format!("TEST-T-{i}"), "title":format!("Task {i:02}"),
        "section":format!("Group {i:02}"), "status":"blocked"})
        })
        .collect();
    for height in 20..28 {
        let (screen, _) = render(&mut app, 80, height);
        assert!(screen.contains("Task 00"));
        for i in 0..12 {
            if screen.contains(&format!("Task {i:02}")) {
                assert!(
                    screen.contains(&format!("Group {i:02}")),
                    "row without its heading at height {height}\n{screen}"
                );
            }
        }
    }
}

#[test]
fn needs_you_waits_for_in_progress_roots_after_project_navigation() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('1'));
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::Overview { needs_you: true })]
    ));
    let screen = render(&mut app, 120, 40).0;
    assert!(!screen.contains("Nothing needs you"), "{screen}");
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"blocked":0,"attention":0,"open_decisions":0},
        "in_progress_roots":[{"id":"T1","title":"Check roots","project":PROJECT}]}),
        vec![],
    );
    assert!(render(&mut app, 120, 40).0.contains("Check roots"));
}

#[test]
fn empty_workspace_and_calm_headings_at_column_two() {
    for projects in [json!([]), json!([{"project":PROJECT,"attention":0}])] {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({"projects":projects,"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
            vec![],
        );
        let screen = render(&mut app, 80, 24).0;
        assert!(
            screen.lines().any(|l| l.starts_with("  No projects yet")
                || l.starts_with("  │Nothing needs you right now")),
            "{screen}"
        );
    }
}

#[test]
fn overview_resize_keeps_waiting_selection() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let questions = (0..15)
        .map(|n| json!({"id":format!("Q{n}"),"project":PROJECT,"type":"decision","title":"Which?"}))
        .collect::<Vec<_>>();
    let blocked=(0..3).map(|n|json!({"id":format!("T{n}"),"project":PROJECT,"status":"blocked","title":"Blocked work"})).collect::<Vec<_>>();
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":19}],"counts":{"attention":19,"open_decisions":15,"blocked":3},"decisions_open":questions,"blocked":blocked}),
        vec![json!({"project":PROJECT,"task_id":"W1","state":"waiting","title":"Waiting task"})],
    );
    let frame = render(&mut app, 80, 24).0;
    assert!(frame.contains("Needs you 19"), "{frame}");
    press(&mut app, KeyCode::End);
    for (w, h) in [(120, 40), (80, 24), (160, 40)] {
        let frame = render(&mut app, w, h).0;
        assert_eq!(app.selected()["task_id"], "W1", "{frame}");
        assert!(
            frame
                .lines()
                .any(|l| l.contains("▌◐ W1") && l.contains("Waiting task")),
            "{frame}"
        );
    }
}

#[test]
fn long_wait_keeps_the_row_identity_and_does_not_repeat_in_progress() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let key = "x".repeat(76);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"open_tasks":1,"attention":0,"open_decisions":0,"blocked":0},
        "in_progress_roots":[{"project":PROJECT,"id":"T1","title":"Inspect the dock"}]}),
        vec![
            json!({"project":PROJECT,"task_id":"T1","title":"Inspect the dock","state":"waiting","wait":{"key":key,"reason":"Inspect quay"}}),
        ],
    );
    for (w, h) in [(80, 24), (120, 36), (160, 48)] {
        let screen = render(&mut app, w, h).0;
        assert!(
            screen
                .lines()
                .any(|l| l.contains("▌") && l.contains("T1") && l.contains("Inspect")),
            "{screen}"
        );
        assert_eq!(app.rows.len(), 1);
    }
}

#[test]
fn needs_you_titles_share_one_column_and_a_glyphless_row_starts_at_the_glyph_column() {
    for width in [80, 120, 160] {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({
                "projects":[{"project":PROJECT,"attention":0}],
                "counts":{"attention":3,"open_decisions":1,"blocked":1},
                "decisions_open":[{"project":PROJECT,"id":"T-Q-1","title":"Which supplier",
                    "type":"decision","created_at":"2026-12-16T23:59:00Z"}],
                "blocked":[{"project":PROJECT,"id":"T-1","title":"Blocked lamp","status":"blocked"}],
                "in_progress_roots":[{"project":PROJECT,"id":"T-3","title":"Working","status":"in-progress"}],
            }),
            vec![
                json!({"project":PROJECT,"task_id":"T-2","title":"Waiting flow","state":"waiting"}),
            ],
        );
        let screen = render(&mut app, width, 36).0;
        let at = |needle: &str, anchor: &str| {
            let line = screen
                .lines()
                .find(|line| line.contains(needle))
                .unwrap_or_else(|| panic!("{needle}\n{screen}"));
            let byte = line
                .find(anchor)
                .unwrap_or_else(|| panic!("{anchor}\n{screen}"));
            line[..byte].chars().count()
        };
        let titles = [
            at("Which supplier", "Which supplier"),
            at("Blocked lamp", "Blocked lamp"),
            at("Waiting flow", "Waiting flow"),
            at("Working", "Working"),
        ];
        assert!(
            titles.iter().all(|column| *column == titles[0]),
            "{width}: {titles:?}\n{screen}"
        );
        assert!(
            screen.contains("? T-Q-1 Which supplier"),
            "{width}\n{screen}"
        );
        assert_eq!(
            at("Blocked lamp", "T-1"),
            at("Which supplier", "?"),
            "{width}\n{screen}"
        );
    }
}

#[test]
fn needs_you_task_rows_carry_the_flow_mark_between_the_id_and_the_title() {
    let mut app = needs_you_all_projects();
    let screen = render(&mut app, 120, 36).0;
    let row = |needle: &str| {
        screen
            .lines()
            .find(|line| line.contains(needle))
            .unwrap_or_else(|| panic!("{needle} {screen}"))
            .to_owned()
    };
    assert!(
        row("Blocked lamp").contains("T1 ◌ Blocked lamp"),
        "{screen}"
    );
    assert!(!row("Blocked lamp").contains('■'), "{screen}");
    assert!(
        row("Working").contains("T3 ● Working") && !row("Working").contains('◐'),
        "{screen}"
    );
    assert!(row("Waiting flow").contains("◐"), "{screen}");
}

#[test]
fn needs_you_rows_use_book_words_and_name_the_project() {
    let mut app = needs_you_all_projects();
    let screen = render(&mut app, 120, 36).0;
    let row = |needle: &str| {
        screen
            .lines()
            .find(|line| line.contains(needle))
            .unwrap_or_else(|| panic!("{needle} {screen}"))
            .to_owned()
    };
    let lamp = row("Blocked lamp");
    assert!(lamp.contains("High") && lamp.contains("Alpha"), "{lamp}");
    let sail = row("Blocked sail");
    assert!(sail.contains("Low") && sail.contains("Beta"), "{sail}");
    let flow = row("Waiting flow");
    assert!(
        flow.contains("◐ Waiting · await: pilot-review-key-long") && flow.contains("Alpha"),
        "{flow}"
    );
    for heading in ["BLOCKED", "WAITING ON A REPLY", "IN PROGRESS"] {
        assert!(
            screen.contains(&format!(" ── {heading} ")),
            "{heading} {screen}"
        );
    }
    assert!(
        !screen.contains("FLOWS AWAITING INPUT") && !screen.contains("(ROOTS)"),
        "{screen}"
    );
}

mod unreadable_project_in_needs_you {
    use super::*;

    const HARBOR: &str = "/work/Harbor";

    fn app(blocked: bool) -> App {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        let mut status = json!({
            "projects":[{"project":PROJECT,"attention":0},{"project":HARBOR,"key":"HRB","error":{
                "code":"project_unavailable","message":"Cannot read Harbor.","fix":"Restore access."}}],
            "counts":{"attention":usize::from(blocked),"open_decisions":0,"blocked":usize::from(blocked)},
        });
        if blocked {
            status["blocked"] = json!([{"id":"ALP-T-1","project":PROJECT,"title":"Inspect source","status":"blocked"}]);
        }
        overview_reply(&mut app, status, vec![]);
        app
    }

    #[test]
    fn the_calm_text_gives_way_to_the_unreadable_project() {
        for (width, height) in [(80, 24), (120, 36)] {
            let mut app = app(false);
            let screen = render(&mut app, width, height).0;
            assert!(!screen.contains("Nothing needs you right now"), "{screen}");
            assert!(
                screen.contains("Harbor") && screen.contains("r retry"),
                "{width}: {screen}"
            );
        }
    }

    #[test]
    fn rows_follow_the_line_naming_the_unreadable_project() {
        for (width, height) in [(80, 24), (120, 36)] {
            let mut app = app(true);
            let screen = render(&mut app, width, height).0;
            let line = |needle: &str| {
                screen
                    .lines()
                    .position(|line| line.split('│').next().unwrap().contains(needle))
                    .unwrap_or_else(|| panic!("{needle}\n{screen}"))
            };
            assert!(line("Cannot read Harbor") < line("ALP-T-1"), "{screen}");
            assert!(screen.contains("r retry"), "{width}: {screen}");
        }
    }
}

mod in_progress_assignee {
    use super::*;

    fn scoped_screen(roots: Value) -> String {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({
                "projects":[{"project":PROJECT,"attention":0},{"project":"/work/Beta","attention":0}],
                "counts":{"attention":0,"open_decisions":0,"blocked":0},
                "in_progress_roots":roots,
            }),
            vec![],
        );
        app.loc.project = Some(PROJECT.into());
        render(&mut app, 120, 36).0
    }

    fn row(screen: &str, id: &str) -> String {
        screen
            .lines()
            .find(|line| line.contains(id))
            .unwrap_or_else(|| panic!("{id} {screen}"))
            .to_owned()
    }

    #[test]
    fn an_absent_or_null_assignee_reads_unassigned() {
        let screen = scoped_screen(json!([
            {"project":PROJECT,"id":"T1","title":"No field","status":"in-progress"},
            {"project":PROJECT,"id":"T2","title":"Null field","status":"in-progress","assignee":null},
            {"project":PROJECT,"id":"T3","title":"Named","status":"in-progress","assignee":"Harbour engineer"},
        ]));
        assert!(row(&screen, "No field").contains("unassigned"), "{screen}");
        assert!(
            row(&screen, "Null field").contains("unassigned"),
            "{screen}"
        );
        assert!(
            row(&screen, "Named").contains("Harbour engineer"),
            "{screen}"
        );
    }
}

#[test]
fn in_progress_rows_name_the_assignee_in_both_scopes() {
    let roots = json!([
        {"project":PROJECT,"id":"ALP-T-1","title":"Import the specification","assignee":"ada"},
        {"project":PROJECT,"id":"ALP-T-2","title":"Repaint the buoys","assignee":null},
    ]);
    let status = json!({
        "projects":[{"project":PROJECT,"attention":0},{"project":"/work/Beta","attention":0}],
        "counts":{"attention":0,"open_decisions":0,"blocked":0},
        "in_progress_roots":roots,
    });
    let mut all = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(&mut all, status.clone(), vec![]);
    let screen = render(&mut all, 80, 24).0;
    assert!(
        screen.contains("ada · Alpha") && screen.contains("unassigned · Alpha"),
        "{screen}"
    );
    all.project(PROJECT.to_owned());
    all.requests.clear();
    all.request_page_details();
    let read = all
        .requests
        .iter()
        .find(|(_, query)| matches!(query, Query::ProjectPage(path) if path == PROJECT))
        .expect("project page request")
        .0;
    all.accept(
        read,
        Ok(Reply::Data(
            json!({"project":PROJECT,"projects":[{"project":PROJECT,"attention":0}],
                "counts":{"all_tasks":2,"archived_tasks":0,"attention":0,"open_decisions":0,"blocked":0}}),
        )),
    );
    press(&mut all, KeyCode::Char('1'));
    let screen = render(&mut all, 80, 24).0;
    assert!(
        screen.contains("ada") && screen.contains("unassigned") && !screen.contains("· Alpha"),
        "{screen}"
    );
}

#[test]
fn badge_reads_the_server_attention_count() {
    let mut app = ready();
    let overview = app.overview.as_mut().unwrap();
    overview.status["counts"]["attention"] = json!(9);
    overview.status["projects"][0]["attention"] = json!(7);
    assert_eq!((overview.badge(), app.project_badge(PROJECT)), (9, 7));
}

mod wait_key_fits_the_width {
    use super::*;

    const KEY: &str = "coastguard-fog-data";

    #[test]
    fn a_flows_row_at_48_columns_keeps_a_prefix_of_the_key() {
        let mut app = ready();
        app.overview.as_mut().unwrap().flows.push(
            json!({"project":PROJECT,"task_id":"BCN-S-10","state":"waiting","title":"Measure fog frequency","wait":{"key":KEY}}),
        );
        press(&mut app, KeyCode::Char('5'));
        let screen = render(&mut app, 48, 24).0;
        let row = screen
            .lines()
            .find(|line| line.contains("BCN-S-10"))
            .unwrap_or_else(|| panic!("{screen}"));
        assert!(row.contains("coas"), "{screen}");
    }

    #[test]
    fn a_needs_you_right_hand_field_is_cut_with_an_ellipsis_inside_its_width() {
        let project = "/work/harbor-planner-with-a-name-longer-than-the-right-column";
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({"projects":[{"project":project,"attention":1}],
              "counts":{"attention":1,"open_decisions":0,"blocked":0}}),
            vec![
                json!({"project":project,"task_id":"T4","state":"waiting","title":"Port authority","wait":{"key":"reply"}}),
            ],
        );
        let screen = render(&mut app, 100, 30).0;
        let row = screen
            .lines()
            .find(|line| line.contains("await:"))
            .unwrap_or_else(|| panic!("{screen}"))
            .split('│')
            .next()
            .unwrap()
            .trim_end();
        let field = &row[row.find("await:").unwrap()..];
        assert!(field.ends_with('…'), "{screen}");
        assert_eq!(ratatui::text::Span::raw(field).width(), 64, "{screen}");
    }
}

#[test]
fn workspace_count_labels() {
    for (n, height, notice, footer) in [
        (
            1,
            27,
            "1 of 1 project unavailable",
            "↓ 1 more row: Group 11",
        ),
        (
            2,
            25,
            "2 of 2 projects unavailable",
            "↓ 2 more rows: Group 10, Group 11",
        ),
    ] {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        let projects = (0..n).map(|i|json!({"project":format!("/work/{i}"),"error":{"code":"not_found","message":"offline","fix":"Retry"}})).collect::<Vec<_>>();
        overview_reply(
            &mut app,
            json!({"projects":projects,"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
            vec![],
        );
        assert!(
            app.loc.owner["unavailable_notice"]
                .as_str()
                .unwrap()
                .starts_with(notice)
        );
        let mut app = ready();
        app.set_view(View::Workspace);
        app.rows = (0..12).map(|i|json!({"id":format!("T{i}"),"title":"Task","section":format!("Group {i:02}"),"status":"blocked"})).collect();
        assert!(render(&mut app, 160, height).0.contains(footer));
    }
}

#[test]
fn needs_you_wait_key_uses_remaining_width_and_stacks_without_hard_clipping() {
    let mut app = needs_you_all_projects();
    let long_id = format!("T-{}", "1".repeat(45));
    let key = "coastal-review-super-long-waiting-key";
    app.rows = vec![
        json!({"id":"T0","project":PROJECT,"title":"Selected lamp","queue":"blocked","status":"blocked"}),
        json!({
            "project":PROJECT,"id":long_id,"title":"Review the new harbour gates","queue":"waiting","state":"waiting","wait":{"key":key}
        }),
    ];
    let palette = theme::Theme::Dark.palette();
    for (width, prefix) in [(140, true), (100, false), (80, true)] {
        app.rows[1]["id"] = if width == 140 {
            json!("T1")
        } else {
            json!(long_id)
        };
        let (buffer, _) = render_buffer_with_theme(
            &mut app,
            width,
            36,
            jiff::Timestamp::UNIX_EPOCH,
            theme::Theme::Dark,
        );
        let text = buffer
            .content()
            .chunks(width.into())
            .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
            .collect::<Vec<_>>();
        let divider = if width >= 110 { 41 } else { 0 };
        let title_y = text
            .iter()
            .position(|row| row.contains("Review the new harbour"))
            .expect("waiting title");
        let y = if width < 100 { title_y + 1 } else { title_y };
        let row = &text[y][..text[y]
            .char_indices()
            .nth(usize::from(width) - divider)
            .map_or(text[y].len(), |(x, _)| x)];
        assert_eq!(row.contains("◐ Waiting · await:"), prefix, "{row}");
        let key_x = row[..row.find("await:").unwrap()].chars().count() as u16;
        assert_eq!(
            Some(buffer[(key_x, y as u16)].fg),
            palette.style(theme::Role::Needs).fg
        );
        if width == 140 {
            assert!(row.contains(key), "{row}");
        } else {
            assert!(row.trim_end().ends_with('…'), "{row}");
        }
    }
}
