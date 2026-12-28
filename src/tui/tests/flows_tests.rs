use super::*;

#[test]
fn all_flows_keeps_distinct_project_suffixes() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let projects = [
        "/work/harbour-port-east/beacon",
        "/work/harbour-port-west/beacon",
        "/work/Quay",
    ];
    overview_reply(
        &mut app,
        json!({"projects":projects.map(project_row),"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
    press(&mut app, KeyCode::Char('5'));
    let items = projects
        .map(|project| json!({"project":project,"task_id":"T1","state":"paused","title":"Beacon"}));
    respond(&mut app, json!({"items":items}));
    let screen = render(&mut app, 120, 36).0;
    for suffix in ["harbour-port-east/beacon", "harbour-port-west/beacon"] {
        assert!(
            screen.lines().any(|line| line.contains("T1")
                && line.contains(suffix)
                && line.contains("Paused")),
            "{screen}"
        );
    }
    let narrow = render(&mut app, 48, 24).0;
    assert!(
        narrow
            .lines()
            .any(|line| line.contains("T1") && line.contains("Quay") && line.contains("Paused")),
        "{narrow}"
    );
    assert!(
        !list_part(&narrow, "T1").contains("harbour-por…"),
        "{narrow}"
    );
}

#[test]
fn all_flows_segments_order_by_state_and_newest_first() {
    let mut app = ready();
    let row = |id: &str, state: &str, since: &str| {
        json!({"project":PROJECT,"task_id":id,"title":id,"state":state,"since":since,
            "ancestors_omitted":2,
            "ancestors":(0..16).map(|_| json!({"title":"x".repeat(200)})).collect::<Vec<_>>(),
            "budget_root":"BCN-T-1"})
    };
    let old = "2026-12-17T00:00:00Z";
    let new = "2026-12-17T01:00:00Z";
    app.overview.as_mut().unwrap().status["projects"][0]["flow_states"] =
        json!({"waiting":2,"running":1,"paused":1,"closed":1});
    let rows = [
        row("Newer waiting", "waiting", new),
        row("Older waiting", "waiting", old),
        row("Running", "running", new),
        row("Paused", "paused", new),
        row("Closed", "closed", new),
    ];
    press(&mut app, KeyCode::Char('5'));
    respond(&mut app, json!({"items":&rows[..4]}));
    let screen = render(&mut app, 160, 48).0;
    for segment in [
        "Active 4",
        "Waiting 2",
        "Running 1",
        "Paused 1",
        "Closed 1",
        "All 5",
    ] {
        assert!(screen.contains(segment), "{segment}: {screen}");
    }
    for state in [
        Some("waiting"),
        Some("running"),
        Some("paused"),
        Some("closed"),
        None,
    ] {
        press(&mut app, KeyCode::Char('v'));
        let (id, args) = take_tool(&mut app, "flow_list");
        assert_eq!(args["state"].as_str(), state);
        assert_eq!(args.get("state").is_some(), state.is_some());
        assert_eq!(args["limit"], 50);
        app.accept(id,Ok(Reply::Data(flow_page(json!({"items":rows.iter().filter(|row|state.is_none_or(|s|row["state"]==s)).collect::<Vec<_>>()})))));
    }
    assert_eq!(
        app.rows
            .iter()
            .map(|r| r["task_id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "Newer waiting",
            "Older waiting",
            "Running",
            "Paused",
            "Closed"
        ]
    );
    for (key, expected) in [(KeyCode::Home, "Newer waiting"), (KeyCode::End, "Closed")] {
        press(&mut app, key);
        assert_eq!(app.selected()["task_id"], expected);
        for (width, height) in [(80, 24), (120, 40), (160, 40)] {
            let screen = render(&mut app, width, height).0;
            let selected = screen
                .lines()
                .find(|line| line.contains(theme::SELECTION_BAR))
                .expect("selection");
            assert!(
                selected.contains(expected) || selected.contains("waiting"),
                "{screen}"
            );
            assert!(
                selected
                    .split_once("│")
                    .map_or(selected, |(list, _)| list)
                    .contains(expected),
                "{selected}"
            );
            assert!(selected.contains("→BCN-T-1"), "{screen}");
            if width >= 100 {
                assert!(screen.contains("shared with BCN-T-1"), "{screen}");
            }
            assert!(
                !screen
                    .lines()
                    .any(|line| line.contains("…") && line.contains('('))
            );
            assert_eq!(screen.matches(theme::SELECTION_BAR).count(), 1);
        }
    }
    press(&mut app, KeyCode::Enter);
    assert!(matches!(
        app.requests.last(),
        Some((_, Query::Task { project, id, tab: app::TaskTab::Flow, .. }))
            if project == PROJECT && id == "Closed"
    ));
}

#[test]
fn scoped_flows_request_the_project_page_and_ignore_other_projects() {
    let mut app = ready();
    app.project(PROJECT.to_owned());
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('5'));
    assert!(matches!(app.loc.view, View::AllFlows(_)));
    app.requests.clear();
    app.request_page_details();
    let read = app
        .requests
        .iter()
        .find(|(_, query)| matches!(query, Query::ProjectPage(project) if project == PROJECT))
        .expect("scoped Flows issues a ProjectPage request")
        .0;
    app.accept(
        read,
        Ok(Reply::Data(
            json!({"project":"/work/Other","counts":{"all_tasks":0,"archived_tasks":0}}),
        )),
    );
    assert!(app.project_status().is_none());
    app.accept(
        read,
        Ok(Reply::Data(
            json!({"project":PROJECT,"counts":{"all_tasks":3,"archived_tasks":0}}),
        )),
    );
    assert!(app.project_status().is_some());
}

#[test]
fn budget_counts_finished_rounds_in_project_and_all_flows() {
    let mut app = ready();
    app.rows[0]["flow_state"] = json!("running");
    let items = json!([
        json!({"project":PROJECT,"task_id":"T1","title":"Inspect source","state":"running","budget":{"used":4,"open":1,"cap":8}}),
    ]);
    let flow = items[0].clone();
    preview_flow(&mut app, flow);
    let project = render(&mut app, 160, 40).0;
    press(&mut app, KeyCode::Char('5'));
    respond(&mut app, json!({"items":items}));
    let flows = render(&mut app, 120, 40).0;
    assert!(
        project.contains("Running 4/8r") && flows.contains("4/8r") && flows.contains("budget"),
        "{project}{flows}"
    );
}

mod budget_text {
    use super::*;
    use ratatui::style::Modifier;
    use theme::Role;

    const WIDE: u16 = 160;
    const NARROW: u16 = 42;
    const METER_WIDTH: usize = 10;

    fn cases(check: impl Fn(&mut App, Value, &str, &str, bool)) {
        for (used, short, long, capped) in [
            (0, "0r", "0 rounds", "0/8r"),
            (1, "1r", "1 round", "1/8r"),
            (2, "2r", "2 rounds", "2/8r"),
            (3, "3r", "3 rounds", "3/8r"),
        ] {
            for cap in [None, Some(8), Some(0)] {
                let mut budget = json!({"used":used,"open":0});
                if let Some(cap) = cap {
                    budget["cap"] = json!(cap);
                }
                let mut app = ready();
                app.rows[0]["flow_state"] = json!("running");
                let flow = json!({"project":PROJECT,"task_id":"T1","title":"Inspect source","state":"running","budget":budget,"open_passes":[]});
                preview_flow(&mut app, flow.clone());
                if cap == Some(8) {
                    check(&mut app, flow, capped, &format!("{used}/8 rounds"), true);
                } else if cap == Some(0) {
                    check(
                        &mut app,
                        flow,
                        &format!("{used}/0r"),
                        &format!("{used}/0 rounds"),
                        false,
                    );
                } else {
                    check(&mut app, flow, short, long, false);
                }
            }
        }
    }

    fn assert_budget(app: &mut App, width: u16, anchor: &str, expected: &str, meter: bool) {
        let theme = theme::Theme::Dark;
        let palette = theme.palette();
        let (buffer, _) =
            render_buffer_with_theme(app, width, 40, jiff::Timestamp::UNIX_EPOCH, theme);
        for cells in buffer.content().chunks(buffer.area.width.into()) {
            let line: String = cells.iter().map(|cell| cell.symbol()).collect();
            let Some((_, tail)) = line.split_once(anchor) else {
                continue;
            };
            assert!(
                tail.contains(&format!(" {expected} ")),
                "expected {expected} after {anchor} in {line}"
            );
            let start = line[..line.rfind(expected).unwrap()].chars().count();
            let cells_in_meter = tail.matches(['█', '▒', '░']).count();
            assert_eq!(
                cells_in_meter,
                if meter { METER_WIDTH } else { 0 },
                "{line}"
            );
            let digits = expected.chars().take_while(char::is_ascii_digit).count();
            for (offset, _) in expected.chars().enumerate() {
                let cell = &cells[start + offset];
                let bold = offset < digits;
                let role = if bold { Role::Text } else { Role::Muted };
                assert_eq!(Some(cell.fg), palette.style(role).fg, "{line}");
                assert_eq!(cell.modifier.contains(Modifier::BOLD), bold, "{line}");
            }
            return;
        }
        panic!("missing {anchor}");
    }

    fn narrow_row(row: Value, expected: &str) {
        let mut app = ready();
        app.loc.project = None;
        app.set_view(View::AllFlows(app::FlowSegment::All));
        app.rows = vec![
            json!({"task_id":"T1","project":PROJECT,"state":"running","budget_root":"LONG-ROOT-ID"}),
            row,
        ];
        assert_budget(&mut app, NARROW, "T2", expected, false);
    }

    #[test]
    fn narrow_root_is_muted() {
        narrow_row(
            json!({"task_id":"T2","project":PROJECT,"state":"running","budget_root":"ROOT"}),
            "→ROOT",
        );
    }

    #[test]
    fn narrow_dash_is_muted() {
        narrow_row(
            json!({"task_id":"T2","project":PROJECT,"state":"running"}),
            "—",
        );
    }

    #[test]
    fn narrow_budget() {
        narrow_row(
            json!({"task_id":"T2","project":PROJECT,"state":"running","budget":{"used":3}}),
            "3r",
        );
    }

    #[test]
    fn flow_row() {
        cases(|app, mut flow, short, _, _| {
            press(app, KeyCode::Char('5'));
            respond(app, json!({"items":[flow]}));
            flow["task_id"] = json!("T2");
            app.rows.push(flow);
            assert_budget(app, WIDE, "T2", short, false);
        });
    }

    #[test]
    fn flow_preview() {
        cases(|app, flow, short, _, meter| {
            press(app, KeyCode::Char('5'));
            respond(app, json!({"items":[flow]}));
            assert_budget(app, WIDE, "budget", short, meter);
        });
    }

    #[test]
    fn task_preview() {
        cases(|app, _, short, _, _| assert_budget(app, WIDE, "Running", short, false));
    }

    #[test]
    fn flow_tab() {
        cases(|app, flow, _, long, meter| {
            let reply = json!({"record":app.selected(),"flow":flow,"page":{"items":[]}});
            app.open().unwrap();
            respond(app, reply.clone());
            app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Flow))
                .unwrap();
            respond(app, reply);
            assert_budget(app, WIDE, "STATE:", long, meter);
        });
    }
}

mod all_flows_badge {
    use super::*;

    #[test]
    fn rows_show_the_flow_badge_not_the_raw_state() {
        for (width, height) in [(80, 24), (120, 36), (160, 48)] {
            let mut app = ready();
            app.loc.project = None;
            app.set_view(app::View::AllFlows(app::FlowSegment::All));
            app.rows = ["waiting", "running", "paused", "closed"]
                .iter()
                .enumerate()
                .map(|(i, state)| {
                    json!({"task_id":format!("T-{i}"),"title":"Flow","project":PROJECT,"state":state})
                })
                .collect();
            let screen = render(&mut app, width, height).0;
            for (id, badge, raw) in [
                ("T-0", "◐ Waiting", "waiting"),
                ("T-1", "● Running", "running"),
                ("T-2", "◇ Paused", "paused"),
                ("T-3", "✓ Closed", "closed"),
            ] {
                let row = list_part(&screen, id);
                assert!(
                    row.contains(badge) && !row.split_whitespace().any(|w| w == raw),
                    "{row}"
                );
            }
            for badge in ["◐ Waiting", "● Running", "◇ Paused", "✓ Closed"] {
                assert!(screen.contains(badge), "{width}: {badge}\n{screen}");
            }
            for raw in [" waiting ", " running ", " paused ", " closed "] {
                assert!(
                    !screen
                        .lines()
                        .filter(|line| line.contains("T-"))
                        .any(|line| line.split('│').next().unwrap().contains(raw)),
                    "{width}: {raw}\n{screen}"
                );
            }
        }
    }
}

#[test]
fn owner_key_on_a_flows_row_opens_the_shared_budget_root() {
    let mut app = project_flows(json!([
        json!({"project":PROJECT,"task_id":"T2","title":"Shared","state":"running",
            "since":"2026-12-17T00:00:00Z","budget":null,"budget_root":"T1"}),
    ]));
    let footer = footer_row(&render(&mut app, 120, 24).0).to_owned();
    assert!(footer.contains("o open T1"), "{footer}");
    press(&mut app, KeyCode::Char('o'));
    let task = app.inspector.as_ref().expect("budget root opened");
    assert_eq!(task.record["id"], "T1");
    assert!(task.tab == app::TaskTab::Flow);
}

#[test]
fn the_flow_preview_names_keys_as_the_footer_does() {
    let mut app = project_flows(json!([
        json!({"project":PROJECT,"task_id":"T2","title":"Shared","state":"running",
            "since":"2026-12-17T00:00:00Z","budget":null}),
    ]));
    let (screen, hits) = render(&mut app, 160, 48);
    assert!(
        preview_caption(&screen, &hits).contains("Enter open · a actions"),
        "{screen}"
    );
    for hint in ["Enter open", "a actions"] {
        assert!(footer_row(&screen).contains(hint), "{screen}");
    }
    assert!(screen.contains("Enter open · a actions"), "{screen}");
    assert!(!screen.contains("open flow tab"), "{screen}");
}

#[test]
fn a_row_preview_compares_the_revision_of_the_record_that_the_row_lists() {
    let flow_row = json!({"project":PROJECT,"task_id":"T1","state":"waiting","revision":12,"title":"Inspect source"});
    let task_row = json!({"project":PROJECT,"id":"T1","flow_state":"waiting","revision":4,"title":"Inspect source"});
    for (row, flow_revision, changed) in [
        (flow_row.clone(), 12, false),
        (flow_row, 13, true),
        (task_row, 12, false),
    ] {
        let mut app = ready();
        app.set_view(View::AllFlows(app::FlowSegment::Active));
        app.rows = vec![row];
        preview_flow_reply(
            &mut app,
            json!({"id":"T1","revision":4,"flow":{"revision":flow_revision}}),
        );
        assert_eq!(app.preview_failed(), changed, "{}", app.selected_preview());
    }
}

#[test]
fn waiting_rows_omit_absent_keys() {
    for key in [json!(""), Value::Null, json!("pilot")] {
        let flow = json!({"project":PROJECT,"task_id":"T1","title":"Beacon","state":"waiting","wait":{"key":key,"reason":"Reply"}});
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({"projects":[project_row(PROJECT)],"counts":{"attention":1,"open_decisions":0,"blocked":0}}),
            vec![flow.clone()],
        );
        for view in ['1', '5'] {
            if view == '5' {
                press(&mut app, KeyCode::Char(view));
                respond(&mut app, json!({"items":[flow]}));
            }
            for width in [80, 160] {
                let (frame, hits) = render(&mut app, width, 36);
                let rect = hits
                    .iter()
                    .find(|(_, hit)| matches!(hit, Hit::Open(0)))
                    .unwrap()
                    .0;
                let row = hit_text(&frame, rect);
                assert!(row.contains("Waiting") && row.contains("Alpha"), "{row}");
                if key == "pilot" {
                    assert!(row.contains("await: pilot"), "{row}");
                } else {
                    assert!(!row.contains("await:"), "{row}");
                }
                if view == '1' && key != "pilot" {
                    assert!(row.contains("Waiting · Alpha"), "{row}");
                }
            }
        }
    }
}

#[test]
fn flow_preview_shows_reason_without_key() {
    let mut app = project_flows(
        json!([{"project":PROJECT,"task_id":"T1","state":"waiting","wait":{"reason":"Reply"}}]),
    );
    for width in [80, 160] {
        let (frame, hits) = render(&mut app, width, 36);
        let preview = hit_text(&frame, preview_rect(&hits));
        assert!(
            preview.contains("FLOW · T1")
                && preview
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .contains("wait Reply"),
            "{preview}"
        );
        assert!(
            frame.contains("Reply") && !frame.contains("await:"),
            "{frame}"
        );
    }
}

#[test]
fn flow_inspector_omits_empty_brackets() {
    let mut app = ready();
    let reply = json!({"record":app.selected(),"flow":{"state":"waiting","wait":{"reason":"Reply"}},"page":{"items":[]}});
    app.open().unwrap();
    respond(&mut app, reply.clone());
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Flow))
        .unwrap();
    respond(&mut app, reply);
    let frame = render(&mut app, 160, 36).0;
    let wait = frame.lines().find(|line| line.contains("WAIT:")).unwrap();
    assert_eq!(
        wait.split('│')
            .find(|s| s.contains("WAIT:"))
            .unwrap()
            .trim(),
        "WAIT: Reply"
    );
    assert!(frame.contains("WAIT: Reply"), "{frame}");
}

#[test]
fn narrow_flows_keep_the_state_word_and_wait_key() {
    let mut app = project_flows(json!([
        {"project":PROJECT,"task_id":"BCN-S-6","title":"Check beacon visibility","state":"waiting","wait":{"key":"zone-approval"}},
        {"project":PROJECT,"task_id":"BCN-T-106","title":"Inspect beacon visibility","state":"running"}
    ]));
    for width in 28..=40 {
        let screen = render(&mut app, width, 9).0;
        let waiting = screen
            .lines()
            .find(|line| line.contains("BCN-S-6"))
            .unwrap();
        let running = screen
            .lines()
            .find(|line| line.contains("BCN-T-106"))
            .unwrap();
        let key = waiting
            .split_once(" ◐ Waiting")
            .unwrap()
            .0
            .split_whitespace()
            .last()
            .unwrap();
        let prefix = key.strip_suffix('…').unwrap();
        assert!(
            !prefix.is_empty() && "zone-approval".starts_with(prefix),
            "{waiting}"
        );
        assert!(waiting.contains("◐ BCN-S-6"), "{screen}");
        assert!(
            waiting.contains("◐ Waiting") && waiting.contains("z") && waiting.contains('…'),
            "{screen}"
        );
        assert!(
            running.contains("Running") && running.contains('…'),
            "{screen}"
        );
    }
}
