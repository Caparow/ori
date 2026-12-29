use super::*;

fn select_timeline_groups(app: &mut App, logs: bool) {
    for toggle in [true, false, logs, true, true, true, true] {
        if toggle {
            press(app, KeyCode::Char(' '));
        }
        press(app, KeyCode::Tab);
    }
}

#[test]
fn link_rows_start_with_event_task() {
    for kind in ["task_link", "task_unlink"] {
        for (relation, forward, reverse) in [
            ("block", "blocks", "blocked by"),
            ("duplicate", "duplicates", "duplicated by"),
            ("relate", "relates to", "relates to"),
        ] {
            for (id, label, peer) in [("B", reverse, "A"), ("A", forward, "B")] {
                let event = json!({"type":kind,"task_id":id,
                    "link":{"source":"A","target":"B","relation":relation}});
                let target = format!("{id} {label} {peer}");
                assert_eq!(app::event_target(&event, id), target);
                let row = app::history_row(&event, &json!({"id":"A"}), jiff::Timestamp::UNIX_EPOCH);
                assert_eq!(row.suffix.trim(), target);
            }
        }
    }
}

#[test]
fn narrow_timeline_keeps_actors_readable() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[
            {"task_id":"BCN-T-1","type":"status","previous_status":"planned","new_status":"blocked","event_id":"1","author":{"kind":"owner"}},
            {"task_id":"BCN-T-2","type":"created","event_id":"2","author":{"kind":"agent","agent":"reviewer"}}
        ]}),
    );
    let screen = render(&mut app, 40, 24).0;
    assert!(
        screen
            .lines()
            .any(|line| line.contains("BCN-T-1") && line.contains("■")),
        "{screen}"
    );
    assert!(
        screen
            .lines()
            .any(|line| line.contains("BCN-T-2") && line.contains("rev")),
        "{screen}"
    );
}

#[test]
fn timeline_rows_and_details_fit_with_one_focused_selection() {
    let mut app = ready();
    app.time =
        time::LocalTime::new(jiff::tz::TimeZone::posix("EET-2EEST,M3.5.0/3,M10.5.0/4").unwrap());
    let now = "2026-12-17T22:30:00Z".parse().unwrap();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[
            {"project":PROJECT,"task_id":"T1","type":"status","task_title":"Inspect the light",
             "previous_status":"planned","new_status":"blocked","reason":"The lamp failed.",
             "event_id":"0123456789ab0123456789ab01234567","revision":339,
             "recorded_at":"2026-12-17T22:23:40.045Z",
             "author":{"kind":"agent","agent":"harbour-reviewer","session":"harbour-session-a"}},
            {"event_id":"second","project":PROJECT,"task_id":"Q2","type":"created","task_type":"decision",
             "title":"Which lamp?","recorded_at":"2026-12-17T21:21:00Z","author":{"kind":"owner"}},
            {"event_id":"third","project":PROJECT,"task_id":"T1","type":"log","task_title":"Inspect the light",
             "recorded_date":"2026-12-07","text":"Imported log.","author":{"kind":"owner"}}
        ]}),
    );

    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let (screen, hits) = render_at(&mut app, width, height, now);
        let rect = |index| {
            hits.iter()
                .find_map(|(row, hit)| matches!(hit, Hit::Open(i) if *i == index).then_some(*row))
                .unwrap()
        };
        let first = rect(0);
        assert_eq!(first.x, 0);

        let lines = screen.lines().collect::<Vec<_>>();
        let mut verbs = Vec::new();
        for (index, header, actor, action) in [
            (
                0,
                "Today",
                "▌00:23  harbour-reviewer",
                "changed status from ○ Planned to ■ Blocked",
            ),
            (1, "Yesterday", " 23:21  You", "asked Q2 Which lamp?"),
            (
                2,
                "Monday 7 December",
                " —      You",
                "logged progress on T1 Inspect the light",
            ),
        ] {
            let row = rect(index);
            assert!(row.right() <= width && row.bottom() < height - 1, "{row:?}");
            let main = |y: u16| {
                lines[usize::from(y)]
                    .chars()
                    .skip(usize::from(row.x))
                    .collect::<String>()
            };
            assert!(main(row.y - 1).contains(header), "{screen}");
            let line = main(row.y);
            let (prefix, _) = line.split_once(action).unwrap_or_else(|| panic!("{line}"));
            assert_eq!(prefix.trim_end(), actor);
            verbs.push(unicode_width::UnicodeWidthStr::width(prefix));
            assert!(main(row.y).contains("Alpha"), "{screen}");
        }
        assert_eq!(verbs, [verbs[0]; 3], "{screen}");
        assert!(
            !lines[usize::from(first.y)].contains("The lamp failed."),
            "{screen}"
        );
        let technical = [
            "0123456789ab0123456789ab01234567",
            "· r339",
            "2026-12-17T22:23:40.045Z",
            "harbour-session-a",
        ];
        assert!(
            technical.iter().all(|text| !screen.contains(text)),
            "{screen}"
        );

        press(&mut app, KeyCode::Char('i'));
        let (expanded, _) = render_at(&mut app, width, height, now);
        assert!(
            technical.iter().all(|text| expanded.contains(text)),
            "{expanded}"
        );
        assert!(expanded.contains("Event 0123456789ab0123456789ab01234567 · r339"));
        assert!(expanded.contains("2026-12-17T22:23:40.045Z"));

        for theme in THEMES {
            for project_focus in [false, true] {
                app.set_focused_project(project_focus.then_some(0), project_focus);
                let palette = theme.palette();
                let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                terminal
                    .draw(|frame| {
                        let (_, outcome) =
                            screen::draw(frame, &app, &palette, now, std::time::Instant::now());
                        app.apply_frame(outcome);
                    })
                    .unwrap();
                let buffer = terminal.backend().buffer();
                let bars: Vec<_> = (0..height)
                    .flat_map(|y| (0..width).map(move |x| (x, y)))
                    .filter(|&cell| buffer[cell].symbol() == "▌")
                    .collect();
                let (x, y) = bars[0];
                if project_focus {
                    assert_eq!(bars.len(), 1, "{theme:?} {width} {project_focus}");
                    let label = (x..width)
                        .map(|x| buffer[(x, y)].symbol())
                        .collect::<String>();
                    assert!(label.contains("Alpha"), "{theme:?} {width}: {label}");
                } else {
                    assert_eq!(x, first.x);
                    assert!(y < height - 1);
                    let end = expanded
                        .lines()
                        .position(|s| s.contains("new_status blocked"))
                        .unwrap() as u16;
                    let record = Rect {
                        height: end + 1 - first.y,
                        ..first
                    };
                    assert_eq!(bars.len(), usize::from(record.height));
                    assert_record_selection(buffer, theme, record);
                }
            }
            app.set_focused_project(None, false);
        }
        press(&mut app, KeyCode::Char('i'));
        assert!(!render_at(&mut app, width, height, now).0.contains("· r339"));
    }

    press(&mut app, KeyCode::Enter);
    let (read, query) = app.requests.pop().unwrap();
    assert!(
        matches!(query, Query::Task { project, tab: app::TaskTab::Timeline, id, .. }
        if project == PROJECT && id == "T1")
    );
    app.accept(
        read,
        Ok(Reply::Data(
            json!({"record":task_detail(json!({"id":"T1","type":"decision"}),PROJECT),"page":{"items":[],"unavailable":[]}}),
        )),
    );
    assert!(app.inspector.is_none());
    assert!(app.loc.view == View::Decision);
    assert_eq!(app.loc.owner["id"], "T1");

    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[
            {"event_id":"a","task_id":"T1","type":"log","recorded_at":"2026-12-17T21:21:00Z","author":{"kind":"owner"}},
            {"event_id":"b","task_id":"T2","type":"log","recorded_at":"2026-12-17T21:20:00Z","author":{"kind":"agent","agent":"seeder"}}
        ]}),
    );
    let screen = render_at(&mut app, 140, 40, now).0;
    let offsets = screen
        .lines()
        .filter_map(|line| {
            line.split('│')
                .next()?
                .split_once("logged progress")
                .map(|(before, _)| unicode_width::UnicodeWidthStr::width(before))
        })
        .collect::<Vec<_>>();
    assert_eq!(offsets.len(), 2, "{screen}");
    assert_eq!(offsets[0], offsets[1], "{screen}");

    app.rows[0]["author"] = json!({"kind":"agent","agent":"海".repeat(40)});
    app.rows[1]["type"] = json!("status");
    app.rows[1]["previous_status"] = json!("planned");
    app.rows[1]["new_status"] = json!("blocked");
    let screen = render_at(&mut app, 60, 24, now).0;
    let line = screen.lines().find(|row| row.contains("T2")).unwrap();
    assert!(line.contains("○ Planned → ■ Blocked"), "{line}");
}

#[test]
fn timeline_period_error_wraps_at_eighty_columns() {
    let mut app = empty_timeline();
    press(&mut app, KeyCode::Char('f'));
    press(&mut app, KeyCode::BackTab);
    press(&mut app, KeyCode::BackTab);
    paste(&mut app, "not-a-date");
    control(&mut app, 's');

    let (screen, _) = render(&mut app, 80, 24);
    let text = screen
        .replace("│", "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        text.contains(
            "Period from: Enter a date (YYYY-MM-DD) or a local date and time (YYYY-MM-DD HH:MM)"
        ),
        "{screen}"
    );
    let mut wrapped = screen.lines().skip_while(|l| !l.contains("Period from:"));
    assert!(
        wrapped
            .next()
            .unwrap()
            .trim_end_matches('│')
            .trim_end()
            .ends_with("local date and time")
    );
    assert!(wrapped.next().unwrap().starts_with("│  (YYYY-MM-DD HH:MM)"));
    assert!(screen.lines().all(|line| line.chars().count() <= 80));
    assert!(!screen.contains('…'), "{screen}");
    assert!(app.requests.is_empty());
}

#[test]
fn timeline_pagination_keeps_filters_and_reloads_after_a_stale_cursor() {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::Timeline))
        .unwrap();
    let (initial, args) = take_tool(&mut app, "timeline");
    assert_eq!(args, json!({"project":PROJECT,"limit":25}));
    assert_eq!(args["project"], PROJECT);
    assert!(
        args.get("event").is_none(),
        "daemon excludes logs by default"
    );
    app.accept(
        initial,
        Ok(Reply::Data(json!({"unavailable":[],"items":[]}))),
    );
    app.time = time::LocalTime::new(jiff::tz::TimeZone::get("Europe/Kyiv").unwrap());
    press(&mut app, KeyCode::Char('f'));
    select_timeline_groups(&mut app, true);
    paste(&mut app, "T1");
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "2026-12-01");
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "2026-12-03 08:15");
    control(&mut app, 's');
    let (first, scope) = take_tool(&mut app, "timeline");
    assert_eq!(
        scope,
        json!({
            "project":PROJECT,"limit":25,"task":"T1","groups":["notes","logs"],
            "since":"2026-11-30T22:00:00Z","until":"2026-12-03T06:15:00Z",
        })
    );
    let cursor = json!("after1");
    let latest = json!({"event_id":"latest","task_id":"T1","type":"note","text":"Newest note"});
    let oldest = json!({"event_id":"oldest","task_id":"T1","type":"log","text":"First log"});
    app.accept(
        first,
        Ok(Reply::Data(
            json!({"unavailable":[],"items":[latest],"next_cursor":cursor}),
        )),
    );
    press(&mut app, KeyCode::Char(']'));
    let (older, mut args) = take_tool(&mut app, "timeline");
    assert_eq!(
        args.as_object_mut().unwrap().remove("cursor"),
        Some(cursor.clone())
    );
    assert_eq!(args, scope);
    app.accept(
        older,
        Err(service_failure("cursor_stale", "History changed")),
    );
    let (reload, args) = take_tool(&mut app, "timeline");
    assert_eq!(args, scope);
    app.accept(
        reload,
        Ok(Reply::Data(
            json!({"unavailable":[],"items":[latest],"next_cursor":cursor}),
        )),
    );
    assert_eq!(app.requests.len(), 1);
    respond(&mut app, json!({"items":[oldest]}));
    assert!(
        render(&mut app, 80, 24)
            .0
            .contains("Timeline changed. Reloaded from the newest events.")
    );
    press(&mut app, KeyCode::End);
    let screen = render(&mut app, 80, 24).0;
    assert!(
        screen.contains("First log") && !screen.contains("] load more"),
        "{screen}"
    );
    assert_eq!(app.rows, vec![latest, oldest]);
    assert_eq!(app.loc.index, 1);
    press(&mut app, KeyCode::Char(']'));
    assert!(app.requests.is_empty());
}

#[test]
fn workspace_timeline_filter_omits_task_ids() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('3'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('f'));
    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        screen.find("[ ] Logs").unwrap() < screen.find("[x] Decisions").unwrap(),
        "{screen}"
    );
    for text in [
        "Filters",
        "Status",
        "Notes",
        "Decisions",
        "Files",
        "Flows",
        "Lifecycle",
        "Logs",
        "[x] Status",
        "[ ] Logs",
        "Period from (UTC)",
        "Period to (UTC, exclusive)",
        "Ctrl+S apply",
    ] {
        assert!(screen.contains(text), "{screen}");
    }
    for _ in 0..7 {
        press(&mut app, KeyCode::Tab);
    }
    assert!(!screen.contains("Task ID"));
    assert!(!render(&mut app, 80, 24).0.contains("Task ID"));
    paste(&mut app, "2026-01-01");
    let screen = render(&mut app, 80, 24).0;
    let mut rows = screen
        .lines()
        .skip_while(|row| !row.contains("Period from (UTC)"));
    rows.next().unwrap();
    assert!(rows.next().unwrap().contains("▌ 2026-01-01▏"), "{screen}");
    assert!(screen.contains("2026-01-01▏"));
    assert!(app.requests.is_empty());
}

#[test]
fn workspace_timeline_applies_only_the_accepted_project_and_task() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('3'));
    let row =
        |project: &str| json!({"event_id":"note","task_id":"T1","type":"note","project":project});
    respond(
        &mut app,
        json!({"items":[row(PROJECT),row("/work/Beta")],"next_cursor":"old"}),
    );
    press(&mut app, KeyCode::Char('f'));
    for _ in 0..7 {
        press(&mut app, KeyCode::Tab);
    }
    paste(&mut app, "2026-01-01");
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);
    let frame = render(&mut app, 80, 24).0;
    assert!(
        frame.contains("‹ All Projects ›") && !frame.contains("Task ID"),
        "{frame}"
    );
    press(&mut app, KeyCode::Right);
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "T9");
    press(&mut app, KeyCode::BackTab);
    press(&mut app, KeyCode::Right);
    press(&mut app, KeyCode::Tab);
    let frame = render(&mut app, 80, 24).0;
    assert!(
        frame.contains("‹ Beta ›") && frame.contains("Task ID") && !frame.contains("T9"),
        "{frame}"
    );
    paste(&mut app, "T1");
    control(&mut app, 's');
    let (id, args) = take_tool(&mut app, "timeline");
    assert_eq!(
        args,
        json!({"project":"/work/Beta","task":"T1","since":"2026-01-01T00:00:00Z","limit":25})
    );
    assert!(app.loc.project.is_none());
    app.accept(id, Err(service_failure("not_found", "No such task")));
    assert!(matches!(app.mode, Mode::Form(_)));
    assert!(app.loc.project.is_none());
    assert_eq!(app.rows.len(), 2);
    assert_eq!(app.next, "old");
    control(&mut app, 's');
    let (id, again) = take_tool(&mut app, "timeline");
    assert_eq!(again, args);
    app.accept(
        id,
        Ok(Reply::Data(
            json!({"items":[row("/work/Beta")],"unavailable":[],"next_cursor":"new"}),
        )),
    );
    assert_eq!(app.loc.project.as_deref(), Some("/work/Beta"));
    assert_eq!(app.rows.len(), 1);
    press(&mut app, KeyCode::Char(']'));
    let (_, mut page) = take_tool(&mut app, "timeline");
    assert_eq!(
        page.as_object_mut().unwrap().remove("cursor"),
        Some(json!("new"))
    );
    assert_eq!(page, args);
}

#[test]
fn timeline_counts_loaded_events_below_the_viewport() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let events = (1..=25)
        .map(|i| {
            json!({"event_id":i.to_string(),"project":PROJECT,"task_id":format!("T{i:02}"),
                        "type":"created","recorded_at":"2026-12-17T12:00:00Z"})
        })
        .collect::<Vec<_>>();
    respond(&mut app, json!({"items":events}));
    let (screen, _) = render(&mut app, 80, 24);
    let visible = screen
        .lines()
        .filter(|line| line.contains("created T"))
        .count();
    assert!(
        visible > 0 && visible < 25 && screen.contains(&format!("↓ {} more events", 25 - visible)),
        "{screen}"
    );

    press(&mut app, KeyCode::End);
    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        screen.contains("T25") && !screen.contains("more events"),
        "{screen}"
    );
}

#[test]
fn timeline_filter_uses_space_on_event_groups() {
    let mut app = empty_timeline();
    press(&mut app, KeyCode::Char('f'));
    let (screen, _) = render(&mut app, 80, 24);
    assert!(screen.contains("Space toggle"), "{screen}");
    assert!(
        screen.contains("Status") && screen.contains("▌[x] Status") && screen.contains("Task ID"),
        "{screen}"
    );
    press(&mut app, KeyCode::Char(' '));
    let (screen, _) = render(&mut app, 80, 24);
    assert!(screen.contains("▌[ ] Status"), "{screen}");
    press(&mut app, KeyCode::Char(' '));
    control(&mut app, 's');
    let (id, args) = take_tool(&mut app, "timeline");
    assert_eq!(args, json!({"project":PROJECT,"limit":25}));
    assert!(matches!(app.mode, Mode::Form(_)));
    app.accept(id, Ok(Reply::Data(json!({"unavailable":[],"items":[]}))));
    assert!(matches!(app.mode, Mode::Browse));
}

#[test]
fn clearing_timeline_keeps_a_filter_form_opened_while_waiting() {
    let mut app = empty_timeline();
    press(&mut app, KeyCode::Char('f'));
    press(&mut app, KeyCode::Char(' '));
    control(&mut app, 's');
    respond(&mut app, json!({"items":[]}));

    press(&mut app, KeyCode::Char('X'));
    press(&mut app, KeyCode::Char('f'));
    assert!(matches!(app.mode, Mode::Form(_)));
    respond(&mut app, json!({"items":[]}));
    assert!(matches!(app.mode, Mode::Form(_)));
    assert_eq!(app.loc.owner, json!({}));
}

#[test]
fn rejected_timeline_filter_keeps_the_applied_filter_and_rows() {
    let mut app = empty_timeline();
    press(&mut app, KeyCode::Char('f'));
    select_timeline_groups(&mut app, false);
    control(&mut app, 's');
    respond(
        &mut app,
        json!({"items":[
            {"event_id":"note","task_id":"T1","type":"note","text":"Keep this note."}
        ]}),
    );

    press(&mut app, KeyCode::Char('f'));
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Char(' '));
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Char(' '));
    for _ in 0..5 {
        press(&mut app, KeyCode::Tab);
    }
    paste(&mut app, "T999");
    control(&mut app, 's');
    let (id, args) = take_tool(&mut app, "timeline");
    assert_eq!(args["groups"], json!(["logs"]));
    assert_eq!(args["task"], "T999");
    control(&mut app, 's');
    assert!(app.requests.is_empty());

    let mut id = id;
    for (failure, message) in [
        (
            service_failure("not_found", "Unknown task T999"),
            "Unknown task T999",
        ),
        (anyhow::anyhow!("Connection closed"), "Connection closed"),
    ] {
        app.accept(id, Err(failure));
        let (screen, _) = render(&mut app, 80, 24);
        assert!(
            screen.contains("Filters") && screen.contains("T999"),
            "{screen}"
        );
        assert!(screen.contains(message), "{screen}");
        assert_eq!(app.loc.owner, json!({"groups":["notes"]}));
        assert_eq!(app.rows[0]["text"], "Keep this note.");
        control(&mut app, 's');
        let (retry, request) = take_tool(&mut app, "timeline");
        assert_eq!(request, args);
        id = retry;
    }
    app.accept(id, Ok(Reply::Data(json!({"unavailable":[],"items":[]}))));
    assert!(matches!(app.mode, Mode::Browse));
    assert_eq!(app.loc.owner, json!({"groups":["logs"],"task":"T999"}));
}

#[test]
fn timeline_uses_decision_resolution_and_work_status_labels_across_views() {
    for (event, expected) in [
        (
            json!({"task_type":"decision","type":"created","event_id":"1","status":"planned","text":"planned"}),
            "Decision created   Open",
        ),
        (
            json!({"task_type":"decision","type":"task_answer","event_id":"2","previous_status":"planned","new_status":"closed","question":"Which?","answer":"First"}),
            "Open → Answered",
        ),
        (
            json!({"task_type":"decision","type":"task_reopen","event_id":"3","previous_status":"closed","new_status":"in-progress","question":"Which?"}),
            "Answered → Open",
        ),
        (
            json!({"task_type":"sub_task","type":"status","event_id":"4","previous_status":"blocked","new_status":"in-progress"}),
            "Blocked → In progress",
        ),
    ] {
        for (index, text) in [
            app::event_summary(&event),
            app::row_title(&event, Some(jiff::Timestamp::UNIX_EPOCH)),
            app::event_detail(&event, None),
        ]
        .into_iter()
        .enumerate()
        {
            let expected = if index == 2 && event["type"] == "created" {
                "asked   Open"
            } else {
                expected
            };
            assert!(text.contains(expected), "{text}");
            assert!(
                !text.contains("Awaiting answer")
                    && !text.contains("in-progress")
                    && !text.contains("planned"),
                "{text}"
            );
        }
    }
}

#[test]
fn timeline_project_file_hides_technical_fields() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[{"event_id":"stored-event-id","type":"artifact_add","project":PROJECT,"revision":7,"artifact_change":{"name":"log.txt"}}]}),
    );
    let (frame, hits) = render(&mut app, 120, 40);
    assert!(!frame.contains("stored-event-id"), "{frame}");
    let list = list_part(&frame, "log.txt");
    assert!(!list.contains("r7"), "{list}");
    assert!(
        hit_text(&frame, preview_rect(&hits)).contains("revision    r7"),
        "{frame}"
    );
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"project":PROJECT,"name":"log.txt","revision":7,"source":"stored","size":25,"sha256":"123456789abcdef"}),
    );
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("Kind        Stored file")
            && screen.contains("Revision    r7")
            && screen.contains("SHA-256     123456789abcdef"),
        "{screen}"
    );
}
#[test]
fn review_timeline_verbs() {
    let crate::operations::Kind::EnumList(kinds) = crate::operations::lookup("timeline")
        .unwrap()
        .field("event")
        .unwrap()
        .kind
    else {
        panic!("timeline types")
    };
    assert_eq!(kinds.len(), 28);

    let expected = [
        ("created", "created"),
        ("updated", "edited"),
        ("import", "imported"),
        ("status", "changed status from ○ Planned to ■ Blocked on"),
        ("note", "added a note to"),
        ("log", "logged progress on"),
        ("task_answer", "answered"),
        ("task_reopen", "reopened the decision"),
        ("archive", "archived"),
        ("reopen", "restored"),
        ("branch_archive", "archived"),
        ("branch_reopen", "restored"),
        ("move", "moved"),
        ("artifact_add", "stored harbour-notes on"),
        ("artifact_link", "linked harbour-notes on"),
        ("artifact_remove", "removed harbour-notes from"),
        ("artifact_replace", "replaced harbour-notes on"),
        ("task_link", "linked"),
        ("task_unlink", "unlinked"),
        ("flow_start", "started a flow on"),
        ("flow_pause", "paused the flow on"),
        ("flow_resume", "resumed the flow on"),
        ("flow_close", "closed the flow on"),
        ("flow_retired", "retired the flow on"),
        ("flow_budget_adopt", "set a budget on"),
        ("flow_pass_reserve", "started pass beacon on"),
        ("flow_pass_finish", "finished pass beacon on"),
        ("flow_await", "are waiting for a reply on"),
    ];
    assert_eq!(expected.len(), kinds.len());
    let mut app = ready();
    app.set_view(View::Timeline);
    let mut failures = vec![];
    for (kind, verb) in expected
        .into_iter()
        .chain([("future_event", "future event")])
    {
        assert!(kinds.contains(&kind) || kind == "future_event");
        let mut e = json!({"type":kind,"task_id":"T1","title":"Source","author":{"kind":"owner"},"recorded_at":"1970-01-01T00:00:00Z","event_id":"E","project":PROJECT});
        let target = match kind {
            "task_link" | "task_unlink" => {
                e["link"] = json!({"source":"T1","target":"T2","relation":"block"});
                "T1 blocks T2"
            }
            "status" => {
                e["previous_status"] = json!("planned");
                e["new_status"] = json!("blocked");
                "T1 Source"
            }
            "flow_await" => {
                e["wait_key"] = json!("light");
                e["reason"] = json!("Check tide");
                "T1 Source"
            }
            _ => {
                e["key"] = json!("beacon");
                if kind.starts_with("artifact_") {
                    e["artifact_change"] = json!({"name":"harbour-notes"});
                }
                "T1 Source"
            }
        };
        app.rows = vec![e];
        let frame = render(&mut app, 160, 40).0;
        let row = frame
            .lines()
            .find(|l| l.contains("You ") && l.contains("T1"))
            .unwrap_or("");
        if !row.contains(&format!("You {verb} {target}"))
            || row.contains("T2 Source")
            || kind == "flow_await" && !frame.contains("light: Check tide")
        {
            failures.push((kind, row.to_string()));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
    assert_eq!(
        app::event_summary(&json!({"type":"artifact_add"})),
        "File added"
    );
}

#[test]
fn timeline_missing_type_shows_error() {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::Timeline))
        .unwrap();
    respond(&mut app, json!({"items":[{"event_id":"E","task_id":"T1"}]}));
    let frame = render(&mut app, 120, 40).0;
    assert!(
        app.view_error().is_some() && frame.contains("timeline event type"),
        "{frame}"
    );
}
#[test]
fn timeline_logs_keep_category_names() {
    let mut app = ready();
    app.set_view(View::Timeline);
    app.rows.clear();
    app.loc.owner = json!({});
    form::toggle_logs(&mut app.loc.owner);
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.lines().nth(1).unwrap().contains("· logs on")
            && !screen.lines().nth(1).unwrap().contains("f filter"),
        "{screen}"
    );
}
#[test]
fn decision_creation_is_named_in_the_timeline_and_preview() {
    let mut app = timeline_reply(json!({
        "type":"created","task_type":"decision","project":PROJECT,"task_id":"Q1",
        "event_id":"E1","recorded_at":"2026-12-17T04:11:00Z","author":{"kind":"owner"}
    }));
    let screen = render(&mut app, 120, 36).0;
    assert!(
        !screen.contains("revision") && !screen.contains("r—"),
        "{screen}"
    );
    assert!(
        list_part(&screen, "04:11").ends_with("Decision created"),
        "{screen}"
    );
    assert!(
        screen
            .lines()
            .any(|line| line.contains("category") && line.contains("Decision created")),
        "{screen}"
    );
}

#[test]
fn timeline_category_column_fits_the_longest_label_at_the_capture_size() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[{
            "type":"flow_await","project":PROJECT,"task_id":"S-9","task_title":"Implement overlays",
            "event_id":"E1","recorded_at":"2026-12-17T04:11:00Z","author":{"kind":"agent","agent":"planner-agent"}
        }]}),
    );
    let screen = render(&mut app, 120, 40).0;
    let row = screen
        .lines()
        .find(|line| line.contains("04:11"))
        .and_then(|line| line.split('│').next())
        .unwrap_or_else(|| panic!("{screen}"));
    assert!(row.trim_end().ends_with("Flow awaiting input"), "{screen}");
}

#[test]
fn recent_changes_use_timeline_actions_and_targets() {
    let mut app = recent_workspace(json!([
    {"type":"artifact_add","artifact_change":{"name":"harbour-notes"},"author":{"kind":"owner"}},
    {"type":"status","task_id":"T1","previous_status":"planned","new_status":"blocked","author":{"kind":"owner"}},
    {"type":"task_link","task_id":"T2","title":"Peer","link":{"source":"T1","target":"T2","relation":"block"},"author":{"kind":"owner"}}
    ]));
    let screen = render(&mut app, 160, 40).0;
    assert!(
        screen
            .lines()
            .any(|line| line.trim_end().ends_with("You stored harbour-notes"))
            && !screen.contains("harbour-notes on")
            && screen
                .lines()
                .any(|line| line.contains("│") && line.trim_end().ends_with("Project"))
            && !screen.contains("Project artifact")
            && screen.contains("You ○ Planned → ■ Blocked")
            && screen.contains("T2 blocked by T1")
            && !screen.contains("T2 Peer"),
        "{screen}"
    );
}

#[test]
fn recent_actor_precedes_clipped_artifact() {
    let mut app = recent_workspace(json!([
        {"type":"artifact_add","artifact_change":{"name":"tide-tables.csv"},"author":{"kind":"agent","agent":"harbour-reviewer"},"task_id":"T1","title":"Transfer the tide tables"}
    ]));
    let frame = render(&mut app, 160, 40).0;
    assert!(
        frame.contains("harbour-reviewer stored tide")
            && frame.contains("T1 Transfer the tide tables"),
        "{frame}"
    );
}

#[test]
fn timeline_transition_styles_both_statuses() {
    let mut app = ready();
    app.set_view(View::Timeline);
    let event = json!({"type":"status","task_id":"T1","author":{"kind":"owner"},"recorded_at":"1970-01-01T00:00:00Z","event_id":"E","project":PROJECT,"previous_status":"paused","new_status":"closed"});
    app.rows = vec![event.clone(), event];
    app.rows[1]["event_id"] = json!("F");
    let frame = render(&mut app, 120, 40).0;
    let (y, line) = frame
        .lines()
        .enumerate()
        .filter(|(_, line)| line.contains("Paused"))
        .last()
        .unwrap();
    let theme = THEMES[1];
    let (buffer, _) =
        render_buffer_with_theme(&mut app, 120, 40, jiff::Timestamp::UNIX_EPOCH, theme);
    for (label, role) in [
        ("Closed", theme::Role::Success),
        ("Paused", theme::Role::Attention),
    ] {
        let start = line[..line.find(label).unwrap()].chars().count();
        for x in start - 2..start + label.len() {
            assert_eq!(
                Some(buffer[(x as u16, y as u16)].fg),
                theme.palette().style(role).fg,
                "{label} at {x}"
            );
        }
    }
}

#[test]
fn recent_long_actor_keeps_both_statuses() {
    let mut app = recent_workspace(json!([
        {"type":"status","previous_status":"planned","new_status":"closed","author":{"kind":"agent","agent":"harbour-reviewer"},"task_id":"T1","title":"Transfer the tide tables"}
    ]));
    let frame = render(&mut app, 160, 40).0;
    assert!(
        frame.contains("harb") && frame.contains("○ Planned → ✓ Closed") && frame.contains("T1"),
        "{frame}"
    );
}
#[test]
fn a_project_file_event_preview_names_its_owner_and_does_not_end_on_a_preposition() {
    let mut app = timeline_reply(
        json!({"event_id":"E","type":"artifact_link","project":PROJECT,
        "revision":2,"artifact_change":{"name":"Pier map"},"author":{"kind":"owner"},
        "recorded_at":"2026-12-17T00:00:00Z"}),
    );
    let screen = render(&mut app, 100, 30).0;
    let heading = screen
        .lines()
        .find(|line| line.contains("EVENT · "))
        .unwrap_or_else(|| panic!("{screen}"));
    assert!(heading.contains("EVENT · Project"), "{heading}");
    let title = screen
        .lines()
        .find(|line| line.contains("You linked Pier map"))
        .unwrap_or_else(|| panic!("{screen}"));
    let sentence = screen
        .lines()
        .skip_while(|row| !row.contains("EVENT · Project"))
        .skip(1)
        .find_map(|row| row.split('│').nth(2))
        .unwrap();
    assert_eq!(sentence.trim(), "You linked Pier map");
    assert!(!title.trim_end().ends_with(" on"), "{title}");
}
#[test]
fn down_reaches_timeline_continuation_after_unavailable_projects() {
    let mut app = workspace_with_unreadable_projects(2);
    press(&mut app, KeyCode::Char('3'));
    empty_pages_until_manual_read(&mut app, "timeline", json!({"items":[]}));
    assert!(app.rows.is_empty() && app.unavailable_line_selected());
    assert!(render(&mut app, 120, 30).0.contains("Load more"));
    press(&mut app, KeyCode::Down);
    assert!(app.load_more_selected());
    press(&mut app, KeyCode::Enter);
    let (_, args) = take_tool(&mut app, "timeline");
    assert!(args["cursor"].is_string());
    assert_eq!(args["cursor"], "15");
}

#[test]
fn timeline_enter_loads_when_only_the_continuation_remains() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    for _ in 0..15 {
        respond(&mut app, json!({"items":[], "next_cursor":"next"}));
    }
    let screen = render(&mut app, 100, 24).0;
    assert!(screen.contains("Load more"), "{screen}");
    assert!(app.requests.is_empty());
    press(&mut app, KeyCode::Enter);
    let (_, args) = take_tool(&mut app, "timeline");
    assert_eq!(args["cursor"], "next");
}

#[test]
fn timeline_load_more_appends_and_selects_the_first_new_event() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let event = |i| json!({"event_id":format!("E{i}"),"project":PROJECT,"type":"created","recorded_at":"2026-01-01T12:30:00Z","task_id":format!("T{i}")});
    respond(
        &mut app,
        json!({"items":(1..=25).map(event).collect::<Vec<_>>(),"next_cursor":"next"}),
    );
    press(&mut app, KeyCode::End);
    assert_eq!(app.loc.index, 25);
    assert!(app.requests.is_empty());
    let screen = render(&mut app, 100, 24).0;
    assert!(
        screen
            .lines()
            .any(|l| l.contains("▌") && l.contains("Load more"))
            && footer_row(&screen).contains("] load more"),
        "{screen}"
    );
    press(&mut app, KeyCode::Enter);
    respond(&mut app, json!({"items":[event(26)]}));
    assert_eq!(app.rows.len(), 26);
    assert_eq!(app.selected()["event_id"], "E26");
    assert!(!render(&mut app, 100, 24).0.contains("Load more"));
}

#[test]
fn timeline_details_and_filters() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[{"type":"created","event_id":"E1","project":PROJECT,"recorded_at":"2026-01-01T12:30:00Z","task_id":"T1"}],"next_cursor":"older"}),
    );
    press(&mut app, KeyCode::Char('i'));
    let frame = render(&mut app, 120, 40).0;
    assert!(
        frame.contains("2026-01-01 12:30:00")
            && frame.contains("2026-01-01T12:30:00Z")
            && frame.contains("Alpha"),
        "{frame}"
    );
    assert!(frame.contains("] load more"));
    press(&mut app, KeyCode::Char('f'));
    let frame = render(&mut app, 80, 24).0;
    assert!(frame.contains("Filters") && frame.contains("Status"));
    press(&mut app, KeyCode::Char(' '));
    control(&mut app, 's');
    respond(&mut app, json!({"items":[]}));
    let frame = render(&mut app, 120, 40).0;
    assert!(
        frame.contains("X clear filters") && frame.lines().nth(1).unwrap().contains("notes"),
        "{frame}"
    );
}
#[test]
fn regression_missing_event_id() {
    let mut app = timeline_reply(json!({"type":"created","task_id":"T1"}));
    press(&mut app, KeyCode::Char('i'));
    let frame = render(&mut app, 80, 24).0;
    assert!(
        app.view_error().is_some() && frame.contains("timeline event ID"),
        "{frame}"
    );
}
#[test]
fn regression_invalid_event_fields() {
    for bad in [
        json!({"revision":"x"}),
        json!({"recorded_at":3}),
        json!({"author":{"session":1}}),
        json!({"type":"task_link","link":{"source":"T"}}),
    ] {
        let mut row = json!({"type":"created","event_id":"E"});
        row.as_object_mut()
            .unwrap()
            .extend(bad.as_object().unwrap().clone());
        let mut app = timeline_reply(row);
        assert!(app.view_error().is_some(), "{}", render(&mut app, 80, 24).0);
    }
}
#[test]
fn regression_long_key() {
    let mut app = timeline_reply(
        json!({"event_id":"E","type":"flow_pass_finish","author":{"agent":"reviewer"},"key":"harbour-lantern-".repeat(6),"task_id":"BCN-T-3","title":"Hidden"}),
    );
    let frame = render(&mut app, 80, 24).0;
    assert!(
        frame
            .lines()
            .any(|l| l.contains("reviewer finished pass harbour")
                && l.contains("… on BCN-T-3")
                && !l.contains("Hidden")),
        "{frame}"
    );
}

#[test]
fn regression_invalid_dates() {
    for field in ["recorded_at", "recorded_date", "deadline"] {
        let mut app =
            timeline_reply(json!({"event_id":"E","type":"flow_budget_adopt",field:"invalid"}));
        let frame = render(&mut app, 80, 24).0;
        assert!(
            app.view_error().is_some() && frame.contains(field),
            "{field}: {frame}"
        );
    }
}

#[test]
fn timeline_evicted_details() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    burst_list(&mut app, 0);
    app.toggle_timeline_details();
    page_change(&mut app, 30);
    burst_overview(&mut app, 30);
    respond(&mut app, json!({"items":&burst_events(30)[..25]}));
    assert_eq!(app.selected()["event_id"], "30");
    page_change(&mut app, 31);
    burst_overview(&mut app, 31);
    respond(&mut app, json!({"items":&burst_events(31)[..25]}));
    assert_eq!(app.selected()["event_id"], "31");
}

#[test]
fn timeline_clicked_details() {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::Timeline))
        .unwrap();
    burst_list(&mut app, 0);
    press(&mut app, KeyCode::Down);
    app.toggle_timeline_details();
    handle_hit(&mut app, Hit::Open(0)).unwrap();
    assert!(app.inspector.is_none() && app.loc.index == 0);
    handle_hit(&mut app, Hit::Open(0)).unwrap();
    burst_inspector(&mut app, 0);
    press(&mut app, KeyCode::Esc);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    burst_list(&mut app, 1);
    assert_eq!(app.selected()["event_id"], "1");
}

#[test]
fn status_event_details_show_the_stored_status_keys() {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::Timeline))
        .unwrap();
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"event_id":"e1","revision":60,"type":"status","task_id":"T1",
            "title":"Fog horn study","previous_status":"closed","previous_disposition":"rejected",
            "new_status":"planned","recorded_at":"2026-12-17T01:00:00Z","author":{"kind":"owner"}}],
            "next_cursor":null}),
    );
    app.toggle_timeline_details();
    let screen = render(&mut app, 160, 40).0;
    assert!(
        screen.contains("previous_status closed")
            && screen.contains("previous_disposition rejected")
            && screen.contains("new_status planned"),
        "{screen}"
    );
}

#[test]
fn moved_link_directions() {
    for kind in ["task_link", "task_unlink"] {
        for (owner, expected) in [("A", "A blocks B"), ("B", "B blocked by A")] {
            let event = json!({"type":kind,"task_id":"C","original_owner":owner,"link":{"source":"A","target":"B","relation":"block"}});
            assert_eq!(app::event_target(&event, "C"), expected);
        }
    }
}

#[test]
fn timeline_second_page_navigation() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let page = |n| json!({"items":&burst_events(n)[..10],"next_cursor":"after10"});
    respond(&mut app, page(0));
    press(&mut app, KeyCode::Char(']'));
    respond(&mut app, json!({"items":&burst_events(0)[10..]}));
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(&mut app, page(1));
    press(&mut app, KeyCode::Down);
    let selected = app.selected();
    respond(&mut app, json!({"items":&burst_events(1)[10..]}));
    assert_eq!(app.selected()["event_id"], selected["event_id"]);
}

fn inspector_timeline(event: Value) -> App {
    let mut app = timeline_reply(event.clone());
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"record":{"id":"T1","title":"Inspect source","project":PROJECT},
        "page":{"items":[event],"next_cursor":"older"}}),
    );
    app
}

#[test]
fn timeline_selection_includes_indented_quotes_and_scrolling_details() {
    let event = json!({"type":"note","task_id":"T1","project":PROJECT,"event_id":"E1",
        "text":"春の灯", "payload":{"body":"detail ".repeat(240)}});
    for mut app in [timeline_reply(event.clone()), inspector_timeline(event)] {
        let inspector = app.inspector.is_some();
        press(&mut app, KeyCode::Char('i'));
        for width in [47, 48, 51, 52, 80] {
            for theme in THEMES {
                let (buffer, hits) = render_buffer_with_theme(
                    &mut app,
                    width,
                    24,
                    jiff::Timestamp::UNIX_EPOCH,
                    theme,
                );
                let record = hits
                    .iter()
                    .find_map(|(rect, hit)| match hit {
                        Hit::InspectorIndex(0) if inspector => Some(*rect),
                        Hit::Open(0) if !inspector => Some(*rect),
                        _ => None,
                    })
                    .unwrap();
                let indent = if record.width < 48 { 2 } else { 3 };
                let x = record.x + indent;
                assert_eq!(buffer[(x, record.y + 1)].symbol(), "“", "{record:?}");
                assert_eq!(buffer[(x, record.y + 2)].symbol(), "↑");
                assert_eq!(buffer[(x, record.y + 3)].symbol(), "E");
                assert!(record.height > 5);
                assert_record_selection(&buffer, theme, record);
                if inspector {
                    let more = hits
                        .iter()
                        .find(|(_, h)| matches!(h, Hit::InspectorIndex(1)))
                        .unwrap()
                        .0;
                    assert_eq!(record.bottom(), more.y);
                }
            }
        }
    }
}

#[test]
fn inspector_timeline_keeps_ellipsis_visible_after_wide_graphemes() {
    let event = json!({"type":"note","task_id":"T1","project":PROJECT,"event_id":"E1",
        "text":"海".repeat(200)});
    let mut app = inspector_timeline(event);
    for width in [79, 80] {
        let (frame, _) = render(&mut app, width, 24);
        let quote = frame
            .lines()
            .filter(|l| l.contains('海'))
            .collect::<Vec<_>>();
        assert_eq!(quote.len(), 2, "{frame}");
        assert!(quote[1].trim_end().ends_with('…'), "{frame}");
    }
}

#[test]
fn regression_timeline_margin() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[{"event_id":"E","type":"created","task_id":"T1","title":"X".repeat(100),"recorded_at":"2026-12-17T13:45:00Z","text":"Y".repeat(100)}]}),
    );
    press(&mut app, KeyCode::Char('i'));
    let screen = render(&mut app, 80, 24).0;
    assert!(
        screen.contains("XXX")
            && screen.contains("YYY")
            && screen.lines().all(|l| l.chars().count() <= 80),
        "{screen}"
    );
    let detail = screen
        .lines()
        .skip_while(|line| !line.contains("Recorded "))
        .skip(1)
        .take_while(|line| !line.trim().is_empty())
        .map(|line| line.trim_start_matches('▌'))
        .map(str::trim)
        .collect::<String>();
    assert_eq!(detail, format!("“{}”", "Y".repeat(100)));
}

#[tokio::test]
async fn workspace_timeline_first_load_accepts_daemon_pages() -> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    let ledger = crate::ledger::Ledger::open(tmp.path().join("home"))?;
    let dir = tmp.path().join("project");
    std::fs::create_dir(&dir)?;
    let project = ledger.register(dir.to_str().unwrap())?;
    let task = ledger.native_call(
        &project,
        "task_add",
        &json!({"type":"task","title":"Root","author":{"kind":"owner"}}),
    )?["id"]
        .take();
    let op = operations::lookup("timeline")?;
    let operations::Kind::EnumList(events) = op.field("event").unwrap().kind else {
        panic!("expected timeline actions");
    };
    ledger.write_native(&project, |db| {
        let owner: i64 = db.query_row(
            "SELECT owner FROM task_ids WHERE public_id=?",
            [task.as_str().unwrap()],
            |row| row.get(0),
        )?;
        for (i, &action) in events.iter().enumerate() {
            let mut event = json!({"type":action,"timeline_id":format!("event-{i}"),
                "recorded_at":format!("2020-01-01T00:{i:02}:00.000Z"),"author":{"kind":"owner"}});
            match action {
                "note" => event["note"] = json!({"text":"Note"}),
                "status" => {
                    event["type"] = json!("updated");
                    event["previous_status"] = json!("planned");
                    event["new_status"] = json!("paused");
                }
                "task_link" | "task_unlink" => {
                    event["link"] = json!({"source":task,"target":"T2","relation":"blocks"})
                }
                _ => {}
            }
            if action.starts_with("artifact_") {
                db.execute(
                    "INSERT INTO project_events(event) VALUES(?)",
                    [event.to_string()],
                )?;
            } else {
                db.execute(
                    "INSERT INTO work_events(owner,address,event) VALUES(?,?,?)",
                    rusqlite::params![owner, task.to_string(), event.to_string()],
                )?;
            }
        }
        Ok(())
    })?;
    let store = crate::store::Store::with_search(ledger, |source, _| {
        std::sync::Arc::new(crate::search::memory_tests::Memory::new(source, project))
    });
    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('3'));
    let (id, args) = take_tool(&mut app, op.name);
    assert_eq!(args, json!({"all":true,"limit":25}));
    let page = store
        .call_operation(op, operations::into_arguments(args))
        .await?;
    assert!(page["next_cursor"].is_string());
    let next = page["next_cursor"].clone();
    service::validate_operation(op.name, &page)?;
    let mut expected = page["items"].as_array().unwrap().clone();
    app.accept(id, Ok(Reply::Data(page)));
    assert_eq!(app.rows.len(), 25);
    press(&mut app, KeyCode::Char(']'));
    let (id, args) = take_tool(&mut app, op.name);
    assert_eq!(args, json!({"all":true,"limit":25,"cursor":next}));
    let last = store
        .call_operation(op, operations::into_arguments(args))
        .await?;
    assert_eq!(last.get("next_cursor"), Some(&Value::Null));
    service::validate_operation(op.name, &last)?;
    let tail = last["items"].as_array().unwrap();
    assert!(!tail.is_empty());
    expected.extend(tail.iter().cloned());
    app.accept(id, Ok(Reply::Data(last)));
    assert_eq!(app.rows, expected);
    assert!(app.view_error().is_none() && app.next.is_null());
    for (filter, empty) in [
        (json!({"all":true,"event":events,"limit":100}), false),
        (json!({"all":true,"until":"1990-01-01T00:00:00Z"}), true),
    ] {
        let mut page = store
            .call_operation(op, operations::into_arguments(filter))
            .await?;
        assert_eq!(page["items"].as_array().unwrap().is_empty(), empty);
        if !empty {
            for action in events {
                assert!(
                    page["items"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|row| row["type"] == *action)
                );
            }
        }
        for omit in [false, true] {
            if omit {
                page.as_object_mut().unwrap().remove("next_cursor");
            }
            service::validate_operation(op.name, &page)?;
            let mut app = ready();
            press(&mut app, KeyCode::Char('p'));
            press(&mut app, KeyCode::Char('3'));
            respond(&mut app, page.clone());
            assert!(app.view_error().is_none());
            assert_eq!(app.rows.is_empty(), empty);
        }
    }
    Ok(())
}

#[test]
fn exact_time_crosses_local_midnight() {
    let time = time::LocalTime::new(jiff::tz::TimeZone::fixed(jiff::tz::offset(2)));
    assert_eq!(
        time.exact_with_utc("2026-12-17T22:23:40.045Z"),
        "2026-12-18 00:23:40 · 2026-12-17T22:23:40.045Z"
    );
}

#[test]
fn filtered_timeline_aligns_controls_and_separates_rows() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('f'));
    select_timeline_groups(&mut app, false);
    control(&mut app, 's');
    respond(
        &mut app,
        json!({"items":[{"event_id":"note","task_id":"T1","type":"note","text":"Keep this note."},{"event_id":"second","task_id":"T2","type":"note","text":"Following."}]}),
    );
    let (screen, hits) = render(&mut app, 120, 40);
    let lines: Vec<_> = screen.lines().collect();
    assert!(
        !lines[1].contains("logs off")
            && !lines[1].contains("f filter")
            && lines[1].contains("· notes"),
        "{screen}"
    );
    assert!(screen.contains("X clear"), "{screen}");
    let event = |index| {
        hits.iter()
            .find(|(_, h)| matches!(h,Hit::Open(i) if *i==index))
            .unwrap()
            .0
    };
    let (first, second) = (event(0), event(1));
    let controls = lines
        .iter()
        .position(|row| row.contains("L logs · f change · X clear"))
        .unwrap();
    assert!(controls < usize::from(first.y) && first.bottom() <= second.y);
    assert!(hit_text(&screen, first).contains("T1"));
    assert!(hit_text(&screen, second).contains("T2"));
}

#[test]
fn live_asked_event() {
    let mut app = ready();
    app.set_view(View::History);
    app.loc.owner = json!({"id":"Q1","type":"decision","title":"Which?"});
    app.rows = vec![json!({"type":"created","author":{"kind":"owner"}})];
    let s = render(&mut app, 120, 40).0;
    press(&mut app, KeyCode::Enter);
    assert!(app.loc.view == View::HistoryEvent);
    assert!(s.contains("Enter open"), "{s}");
}

#[test]
fn live_filter_grid() {
    let mut app = empty_timeline();
    press(&mut app, KeyCode::Char('f'));
    press(&mut app, KeyCode::Tab);
    for (key, label) in [
        (KeyCode::Down, "Decisions"),
        (KeyCode::Left, "Logs"),
        (KeyCode::Up, "Status"),
        (KeyCode::Right, "Notes"),
    ] {
        press(&mut app, key);
        let s = render(&mut app, 120, 40).0;
        let mark = if label == "Logs" { " " } else { "x" };
        assert!(s.contains(&format!("▌[{mark}] {label}")), "{s}");
    }
}

#[test]
fn timeline_names_file_events_with_the_file_words() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[{"event_id":"E","type":"artifact_replace","project":PROJECT,"task_id":"T1","recorded_at":"2026-12-17T00:00:00Z","revision":7,"artifact_change":{"name":"log.txt"}}]}),
    );
    let screen = render(&mut app, 160, 40).0;
    assert!(screen.matches("File replaced").count() >= 2, "{screen}");
    assert!(!screen.contains("Artifact replace"), "{screen}");
}

mod status_sentence {
    use super::*;

    #[test]
    fn preview_and_list_read_with_status_words() {
        for (disposition, new, glyphs, words) in [
            (
                json!(null),
                "blocked",
                "◐ In progress to ■ Blocked",
                "changed status from In progress to Blocked on",
            ),
            (
                json!("rejected"),
                "closed",
                "◐ In progress to ✕ Rejected",
                "changed status from In progress to Rejected on",
            ),
        ] {
            let event = json!({"type":"status","task_id":"T1","title":"Source","author":{"kind":"owner"},
                "recorded_at":"1970-01-01T00:00:00Z","event_id":"E","project":PROJECT,
                "previous_status":"in-progress","new_status":new,
                "patch":{"status":new,"disposition":disposition}});
            assert_eq!(app::timeline_action(&event), words);
            let mut app = ready();
            app.set_view(View::Timeline);
            app.rows = vec![event];
            let screen = render(&mut app, 160, 40).0;
            let list = format!("You changed status from {glyphs} on T1 Source");
            assert!(screen.contains(&list), "{screen}");
            let flat = screen
                .lines()
                .filter_map(|line| line.split('│').nth(2))
                .collect::<Vec<_>>()
                .join(" ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            assert!(
                flat.contains(&format!("You {words}"))
                    || flat.contains(&format!("You {}", words.trim_end_matches(" on"))),
                "{flat}\n{screen}"
            );
        }
    }
}

#[test]
fn reopen_from_rejected_reads_from_rejected() {
    let event = |previous_disposition: Value| {
        json!({"type":"status","previous_status":"closed","new_status":"planned",
            "previous_disposition":previous_disposition})
    };
    assert_eq!(
        app::timeline_action(&event(json!("rejected"))),
        "changed status from Rejected to Planned on"
    );
    assert_eq!(
        app::timeline_action(&event(Value::Null)),
        "changed status from Closed to Planned on"
    );
}

#[test]
fn status_without_a_target_uses_the_event_verb() {
    assert_eq!(
        app::timeline_action(&json!({"type":"status"})),
        "changed status of"
    );
}

#[test]
fn decisions_only_hides_task_creation_and_keeps_lifecycle_off() {
    let mut app = timeline_reply(json!({"event_id":"E","type":"created","task_id":"T1"}));
    press(&mut app, KeyCode::Char('f'));
    for group in crate::presentation::TIMELINE_GROUPS {
        if group.default && group.key != "decisions" {
            press(&mut app, KeyCode::Char(' '));
        }
        press(&mut app, KeyCode::Tab);
    }
    control(&mut app, 's');
    let (id, args) = take_tool(&mut app, "timeline");
    app.accept(
        id,
        Ok(Reply::Data(json!({"unavailable":[],"items":[
            {"event_id":"E1","type":"created","task_type":"decision","task_id":"Q1"}
        ]}))),
    );
    let screen = render(&mut app, 160, 40).0;
    assert!(
        screen.contains("asked Q1") && !screen.contains("created T1"),
        "{screen}"
    );
    assert_eq!(args["groups"], json!(["decisions"]));
    press(&mut app, KeyCode::Char('f'));
    let sheet = render(&mut app, 120, 32).0;
    assert!(
        sheet.contains("[ ] Lifecycle") && sheet.contains("[x] Decisions"),
        "{sheet}"
    );
}

#[test]
fn compact_timeline_omits_idle_filter_summary() {
    let mut app = timeline_reply(json!({"event_id":"E","type":"created","task_id":"T1"}));
    let screen = render(&mut app, 120, 15).0;
    assert!(
        screen.lines().next().unwrap().contains("Times in UTC"),
        "{screen}"
    );
    assert!(!screen.contains("logs off"), "{screen}");
}

const WITH_LOGS: [&str; 7] = [
    "status",
    "notes",
    "decisions",
    "files",
    "flows",
    "lifecycle",
    "logs",
];

#[test]
fn turning_logs_on_does_not_list_every_category() {
    let mut app = timeline_reply(json!({"event_id":"E","type":"created","task_id":"T1"}));
    press(&mut app, KeyCode::Char('L'));
    let (id, args) = take_tool(&mut app, "timeline");
    assert_eq!(args["groups"], json!(WITH_LOGS));
    let groups = args["groups"].as_array().unwrap();
    assert_eq!(groups.iter().filter(|key| *key == "logs").count(), 1);
    app.accept(id, Ok(Reply::Data(json!({"unavailable":[],"items":[]}))));
    let screen = render(&mut app, 160, 40).0;
    assert!(
        screen.contains("logs on") && !screen.contains("status, notes"),
        "{screen}"
    );
    press(&mut app, KeyCode::Char('L'));
    let (_, args) = take_tool(&mut app, "timeline");
    assert_eq!(args, json!({"project":PROJECT,"limit":25}));
}

#[test]
fn rejected_fixture_reads_as_rejected() {
    let fixture: Value =
        serde_json::from_str(include_str!("../../../tests/fixtures/rejected-task.json")).unwrap();
    let mut app = ready();
    app.rows = vec![fixture["task"].clone()];
    let screen = render(&mut app, 160, 40).0;
    let id = fixture["task"]["id"].as_str().unwrap();
    let row = screen
        .lines()
        .find(|line| line.contains('▌') && line.contains(id))
        .unwrap();
    assert!(
        row.contains(fixture["expected"]["task"].as_str().unwrap()),
        "{screen}"
    );
    for key in ["status_event", "reopen_event"] {
        assert_eq!(
            app::timeline_action(&fixture[key]),
            fixture["expected"][key]
        );
    }
}

#[test]
fn tags_timeline_sentences_are_capped_but_details_are_complete() {
    let mut event = json!({"type":"updated", "task_id":"T1", "event_id":"e", "project":PROJECT,
        "tags_added":["api","auth","web"],"tags_removed":["old"],"patch":{}});
    let mut app = timeline_reply(event.clone());
    app.toggle_timeline_details();
    let screen = render(&mut app, 160, 36).0;
    for expected in [
        "updated tags (+#api, +#auth +1 more, -#old) on T1",
        "Tags added",
        "#web",
        "Tags removed",
    ] {
        assert!(screen.contains(expected), "{expected}: {screen}");
    }
    assert!(app::event_detail(&event, None).contains("#api #auth #web"));
    event["patch"]["title"] = json!("New title");
    assert!(
        render(&mut timeline_reply(event), 160, 36)
            .0
            .contains("edited T1")
    );
}

#[test]
fn tags_timeline_replacement_scrolls_both_complete_lists_at_eighty_columns() {
    assert_tag_replacement_scrolls(timeline_reply);
}

#[test]
fn inspector_timeline_replacement_scrolls_both_complete_tag_lists_at_eighty_columns() {
    assert_tag_replacement_scrolls(|event| {
        let mut app = timeline_reply(event.clone());
        press(&mut app, KeyCode::Enter);
        respond(
            &mut app,
            json!({"record":{"id":"T1","title":"Inspect source","project":PROJECT},"page":{"items":[event]}}),
        );
        assert_eq!(app.inspector.as_ref().unwrap().tab, app::TaskTab::Timeline);
        app
    });
}

fn assert_tag_replacement_scrolls(open: impl FnOnce(Value) -> App) {
    let labels = |suffix: &str| {
        (0..16)
            .map(|i| format!("{i:02}{}", suffix.repeat(46)))
            .collect::<Vec<_>>()
    };
    let added = labels("a");
    let removed = labels("b");
    let mut app = open(
        json!({"type":"updated", "task_id":"T1", "event_id":"e", "project":PROJECT,
        "tags_added":added,"tags_removed":removed,"patch":{}}),
    );
    press(&mut app, KeyCode::Char('i'));
    let first = render(&mut app, 80, 24).0;
    assert!(first.contains("Tags added"), "{first}");
    let mut seen = first.clone();
    for _ in 0..4 {
        press(&mut app, KeyCode::PageDown);
        seen.push_str(&render(&mut app, 80, 24).0);
    }
    assert!(seen.contains("Tags removed"));
    for tag in added.iter().chain(&removed) {
        assert!(seen.contains(tag), "missing {tag}");
    }
    press(&mut app, KeyCode::Home);
    assert_eq!(render(&mut app, 80, 24).0, first);
    press(&mut app, KeyCode::Esc);
    assert!(!render(&mut app, 80, 24).0.contains("Tags added"));
}

#[test]
fn timeline_reload_preserves_unavailable_line_and_filter_hint() {
    for filtered in [true, false] {
        let mut app = workspace_with_unreadable_projects(2);
        press(&mut app, KeyCode::Char('3'));
        respond(
            &mut app,
            json!({"items":[{"project":PROJECT,"event_id":"E","task_id":"T1","type":"created"}]}),
        );
        if filtered {
            app.loc.owner = json!({"task":"T1"});
        }
        app.timeline_restarted = true;
        let frame = render(&mut app, 120, 36).0;
        assert!(frame.contains("Timeline changed."), "{frame}");
        assert!(
            frame.contains("Unavailable projects: 2 · garbage, locked"),
            "{frame}"
        );
        assert_eq!(
            frame.contains(" L logs · f change · X clear"),
            filtered,
            "{frame}"
        );
    }
}

#[test]
fn timeline_selected_metadata_uses_last_line() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(&mut app, json!({"items":burst_events(11)}));
    app.move_by(11);
    press(&mut app, KeyCode::Char('i'));
    let screen = render(&mut app, 80, 21).0;
    assert_eq!(app.viewport.first, 0, "{screen}");
    assert!(
        screen.lines().nth(19).unwrap().contains("Recorded"),
        "{screen}"
    );
}

#[test]
fn inspector_timeline_selected_extra_uses_last_line() {
    let mut app = ready();
    let record = app.selected();
    let mut items = burst_events(11);
    for item in &mut items {
        item["text"] = Value::Null;
    }
    items[13]["text"] = "Selected note".into();
    app.open().unwrap();
    respond(&mut app, json!({"record":record,"page":{"items":[]}}));
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Timeline))
        .unwrap();
    respond(&mut app, json!({"record":record,"page":{"items":items}}));
    app.move_inspector(|task| task.step(13));
    let screen = render(&mut app, 80, 29).0;
    assert_eq!(
        app.inspector.as_ref().unwrap().viewport.first,
        0,
        "{screen}"
    );
    assert!(
        screen.lines().nth(27).unwrap().contains("Selected note"),
        "{screen}"
    );
}

#[test]
fn shorter_timeline_refresh_fills_from_earlier_events() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let events = burst_events(11);
    respond(&mut app, json!({"items":events}));
    press(&mut app, KeyCode::End);
    render(&mut app, 80, 19);
    assert_eq!(app.viewport.first, 12);
    app.select_row(14);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(&mut app, json!({"items":&events[..15]}));
    let screen = render(&mut app, 80, 19).0;
    assert_eq!(app.loc.index, 14);
    assert_eq!(app.viewport.first, 2, "{screen}");
}

#[test]
fn taller_timeline_window_counts_day_headings_and_gap() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let mut events = burst_events(11);
    for event in &mut events[20..] {
        event["recorded_at"] = "2026-12-16T04:11:00Z".into();
    }
    respond(&mut app, json!({"items":events}));
    press(&mut app, KeyCode::End);
    render(&mut app, 80, 11);
    assert_eq!(app.viewport.first, 20);
    event(&mut app, Event::Resize(80, 21), &vec![]).unwrap();
    let screen = render(&mut app, 80, 21).0;
    assert_eq!(app.viewport.first, 12, "{screen}");
    assert_eq!(screen.matches("December").count(), 2, "{screen}");
    assert!(screen.lines().nth(19).unwrap().contains('▌'), "{screen}");
}

#[test]
fn timeline_filter_hint_clicks_run_the_displayed_commands() {
    for width in [28, 80] {
        for hint in ["L logs", "f change", "X clear"] {
            let mut app = timeline_reply(json!({"event_id":"E","type":"created","task_id":"T1"}));
            app.loc.owner = json!({"task":"T1"});
            click_hint(&mut app, width, 12, hint);
            match hint {
                "f change" => assert!(
                    matches!(&app.mode, Mode::Form(form) if form.kind == FormKind::TimelineFilter)
                ),
                "L logs" => {
                    let (_, args) = take_tool(&mut app, "timeline");
                    assert_eq!(args["task"], "T1");
                    assert_eq!(args["groups"], json!(WITH_LOGS));
                    assert!(args["groups"].is_array());
                }
                _ => assert!(take_tool(&mut app, "timeline").1["task"].is_null()),
            }
        }
    }
}

#[test]
fn offline_timeline_keeps_the_error_day_and_selected_load_more() {
    let mut missing = Vec::new();
    for mut app in [ready(), workspace_with_unreadable_projects(2)] {
        paged_timeline(&mut app);
        app.loc.owner = json!({"task":"T1"});
        app.timeline_restarted = true;
        press(&mut app, KeyCode::End);
        assert!(app.load_more_selected());
        app.overview_error = Some("Could not refresh the workspace.".into());
        let (screen, _) = render(&mut app, 80, 14);
        if !screen.contains("Could not refresh the workspace.")
            || screen.contains("Timeline changed.")
        {
            missing.push(screen);
        }
        app.overview_error = None;
        app.changed(changes::Update::Offline("offline".into()));
        for width in [28, 40, 80] {
            let (screen, _) = render(&mut app, width, 9);
            if !screen.contains("Ori daemon is not reachable")
                || !screen.contains("17 December")
                || !screen.contains("▌Load more")
                || screen.contains("Timeline changed.")
            {
                missing.push(screen);
            }
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

#[test]
fn timeline_sends_selected_groups_including_none() {
    for selected in [vec!["decisions"], vec![]] {
        let mut app = timeline_reply(json!({"event_id":"E","type":"created","task_id":"T1"}));
        press(&mut app, KeyCode::Char('f'));
        for group in crate::presentation::TIMELINE_GROUPS {
            if group.default != selected.contains(&group.key) {
                press(&mut app, KeyCode::Char(' '));
            }
            press(&mut app, KeyCode::Tab);
        }
        control(&mut app, 's');
        let (_, args) = take_tool(&mut app, "timeline");
        assert_eq!(args["groups"], json!(selected), "{args}");
        assert!(args.get("event").is_none());
    }
}
