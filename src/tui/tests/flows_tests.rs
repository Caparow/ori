use super::*;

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
    app.overview.as_mut().unwrap().flows = vec![
        row("Closed", "closed", new),
        row("Older waiting", "waiting", old),
        row("Paused", "paused", new),
        row("Running", "running", new),
        row("Newer waiting", "waiting", new),
    ];
    press(&mut app, KeyCode::Char('5'));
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
    for _ in 0..5 {
        press(&mut app, KeyCode::Char('v'));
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
            assert!(selected.contains("→BCN-T-1"), "{screen}");
            if width >= 110 {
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
    app.overview.as_mut().unwrap().flows = vec![
        json!({"project":PROJECT,"task_id":"T1","title":"Inspect source","state":"running","budget":{"used":4,"open":1,"cap":8}}),
    ];
    let project = render(&mut app, 160, 40).0;
    press(&mut app, KeyCode::Char('5'));
    let flows = render(&mut app, 120, 40).0;
    assert!(
        project.contains("Running 4/8r") && flows.contains("4/8r") && flows.contains("budget"),
        "{project}{flows}"
    );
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
