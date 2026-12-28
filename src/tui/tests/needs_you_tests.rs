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
          "decisions_open":[{"project":PROJECT,"id":"Q1","option_previews":[],"desc_truncated":false,"options_total":0,"type":"decision","title":"Choose now"}]}),
        vec![json!({"project":PROJECT,"task_id":"T1","state":"waiting","title":"Await delivery"})],
    );
    let (screen, _) = render(&mut app, 120, 32);
    assert!(screen.contains("Needs you (16)"), "{screen}");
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
        .map(|n| json!({"project":PROJECT,"id":format!("Q{n}"),"option_previews":[],"desc_truncated":false,"options_total":0,"type":"decision","title":format!("Decide {n}")}))
        .collect::<Vec<_>>();
    let mut titles = Vec::new();
    let mut visible = Vec::new();
    for (width, height) in [(80, 24), (160, 45), (80, 16), (80, 45)] {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT,"attention":10}],
              "counts":{"attention":10,"open_decisions":10,"blocked":0},
              "decisions_open":decisions}),
            vec![],
        );
        let screen = render(&mut app, width, height).0;
        visible.push(screen.lines().filter(|l| l.contains("Decide ")).count());
        titles.push(
            screen
                .lines()
                .nth(1)
                .unwrap_or_else(|| panic!("{screen}"))
                .to_owned(),
        );
    }
    assert!(
        titles
            .iter()
            .all(|title| title.contains("1 Needs you (10)")),
        "{titles:?}"
    );
    assert!(visible[2] < visible[3] && visible[2] > 0, "{visible:?}");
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
    let items = vec![
        json!({"project":PROJECT,"task_id":"T4","state":"waiting","title":"Measure fog","wait":{"key":"data"}}),
    ];
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":1}],
          "counts":{"attention":1,"open_decisions":2,"blocked":0}}),
        items.clone(),
    );
    press(&mut app, KeyCode::Char('5'));
    respond(&mut app, json!({"items":items}));
    let screen = render(&mut app, 100, 30).0;
    assert!(
        screen.contains("WORKSPACE STATUS") && screen.contains("Open decisions   2"),
        "{screen}"
    );
    let below = render(&mut app, 80, 40).0;
    let row = |needle: &str| {
        below
            .lines()
            .position(|line| line.contains(needle))
            .unwrap_or_else(|| panic!("{needle} missing\n{below}"))
    };
    assert!(
        row("Measure fog") < row("── FLOW · T4 ──")
            && row("── FLOW · T4 ──") < row("WORKSPACE STATUS"),
        "{below}"
    );
}

#[test]
fn a_waiting_flow_row_names_its_wait_key() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let items = vec![
        json!({"project":PROJECT,"task_id":"T4","state":"waiting","title":"Battery swap","wait":{"key":"supplier-eta","reason":"Waiting on supplier."}}),
        json!({"project":PROJECT,"task_id":"T5","state":"running","title":"Paint the mast"}),
    ];
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":1}],
          "counts":{"attention":1,"open_decisions":0,"blocked":0}}),
        items.clone(),
    );
    press(&mut app, KeyCode::Char('5'));
    respond(&mut app, json!({"items":items}));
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

#[tokio::test]
async fn needs_you_requests_section_membership_in_each_scope() {
    struct Client(Option<&'static str>);
    impl crate::client_transfer::OperationClient for Client {
        async fn operation(
            &self,
            name: &str,
            args: serde_json::Map<String, Value>,
        ) -> anyhow::Result<Value> {
            let (mut expected, row) = match name {
                "project_status" => {
                    return Ok(workspace_status(1));
                }
                "task_decisions" => (json!({"state":"open"}), json!({"id":"Q1"})),
                "task_list" if args.contains_key("root") => (
                    json!({"root":true,"attention":"in_progress_roots","exclude_decisions":true}),
                    json!({"id":"T3","flow_state":"waiting"}),
                ),
                "task_list" => (json!({"attention":"blocked"}), json!({"id":"T1"})),
                "flow_list" => (
                    json!({"attention":"waiting"}),
                    json!({"task_id":"T2","task_blocked":true,"state":"waiting"}),
                ),
                _ => panic!("unexpected operation {name}"),
            };
            if let Some(project) = self.0 {
                expected["project"] = json!(project);
            } else {
                expected["all"] = true.into();
                if name == "task_decisions" {
                    expected["interleave"] = true.into();
                }
            }
            expected["limit"] = 10.into();
            assert_eq!(Value::Object(args), expected, "{name}");
            let page = json!({"items":[row]});
            let project = self.0.unwrap_or(PROJECT);
            Ok(match name {
                "task_decisions" => list_fixture(page, service::TaskList::Decisions, project),
                "flow_list" => flow_page(page),
                _ => list_fixture(page, service::TaskList::Children, project),
            })
        }
    }
    for project in [None, Some(PROJECT)] {
        let request = service::NeedsRequest {
            project: project.map(str::to_owned),
            pages: [1; 4],
        };
        let page = service::overview(&Client(project), Some(request))
            .await
            .unwrap();
        assert_eq!(page.status["decisions_open"][0]["id"], "Q1");
        assert_eq!(page.status["blocked"][0]["id"], "T1");
        assert_eq!(page.status["waiting"][0]["task_id"], "T2");
        assert_eq!(page.status["in_progress_roots"][0]["id"], "T3");
    }
}

#[test]
fn overview_preserves_waiting_membership_and_flow_counts() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({
            "projects":[{"project":PROJECT,"attention":1,"flow_states":{"waiting":1}}],
            "counts":{"attention":1,"open_decisions":1,"blocked":0,"waiting_flows":0},
            "decisions_open":[{"project":PROJECT,"id":"Q1","option_previews":[],"desc_truncated":false,"options_total":0,"type":"decision","title":"Choose now"}],
            "waiting":[], "flow_states":{"waiting":1}
        }),
        vec![json!({"project":PROJECT,"task_id":"Q1","state":"waiting","title":"Choose now"})],
    );
    let overview = app.overview.as_ref().unwrap();
    let counts = [None, Some(PROJECT)].map(|scope| {
        overview
            .flow_count(scope, app::FlowSegment::Waiting)
            .unwrap()
    });
    assert_eq!((&overview.status["waiting"], counts), (&json!([]), [1, 1]));
    assert_eq!(overview.badge(), 1);
    assert_eq!(app.rows.len(), 1);
    assert_eq!(app.rows[0]["id"], "Q1");
}

#[test]
fn needs_you_draws_every_served_row() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":1}],
          "counts":{"attention":1,"open_decisions":0,"blocked":1},
          "blocked":[{"project":PROJECT,"id":"T4","title":"Check bracket","status":"blocked","reason":"Needs size"}],
          "in_progress_roots":[
              {"project":PROJECT,"id":"T5","title":"Check mast","flow_state":"waiting"},
              {"project":PROJECT,"id":"Q1","title":"Pick a size","option_previews":[],"desc_truncated":false,"options_total":0,"type":"decision"}]}),
        vec![
            json!({"project":PROJECT,"task_id":"T4","state":"waiting","title":"Check bracket","task_blocked":true,"wait":{"key":"size"}}),
        ],
    );
    let screen = render(&mut app, 140, 32).0;
    let listed = screen
        .lines()
        .filter(|line| line.split('│').next().unwrap().contains("T4 "))
        .count();
    assert_eq!(listed, 2, "{screen}");
    assert!(
        screen.contains("Check mast") && screen.contains("Pick a size"),
        "{screen}"
    );
    assert!(screen.contains("Needs you (1)"), "{screen}");
}

#[test]
fn needs_you_pages_decisions_and_keeps_repeated_ids() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let decisions = (1..=10)
        .map(|n| {
            json!({
                "project": PROJECT, "id": format!("ALPHA-Q-{n}"), "type":"decision",
                "title":format!("Question {n}"), "asker":{"agent":"reviewer","session":"hidden"},
                "created_at":"2026-12-16T23:59:00Z", "option_previews":[{"label":"First","truncated":false},{"label":"Second","truncated":false}],"desc_truncated":false,"options_total":2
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
            "needs_next":{"decisions_open":"more"},"decisions_open":decisions,"blocked":[blocked, blocked],
            "in_progress_roots":[blocked,available,{"project":PROJECT,"id":"ALPHA-S-2","title":"Confirm the order"}]}),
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
        10
    );
    assert_eq!(
        app.rows
            .iter()
            .filter(|row| row["id"] == "SHARED-T-1")
            .count(),
        4
    );
    let now = "2026-12-17T00:00:00Z".parse().unwrap();
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        app.loc.index = 0;
        let (text, _) = render_at(&mut app, width, height, now);
        assert_eq!(app.rows[10]["title"], "Load more");
        let row = text
            .lines()
            .map(|l| l.split('│').next().unwrap())
            .find(|line| line.contains("ALPHA-Q-1 "))
            .unwrap();
        assert!(row.trim_end().ends_with("Alpha"), "{text}");
        assert!(!text.contains("hidden"), "{text}");
        assert!(text.contains("Needs you (17)"));
        app.loc.index = 11;
        let (text, hits) = render_at(&mut app, width, height, now);
        assert!(text.contains("replacement motor"), "{text}");
        assert_eq!(text.matches('▌').count(), 1, "{text}");
        assert!(
            hits.iter()
                .all(|(rect, _)| rect.right() <= width && rect.bottom() <= height)
        );
    }
    let shared = |app: &App| {
        let ids = app
            .rows
            .iter()
            .filter(|row| row["id"] == "SHARED-T-1")
            .map(|row| (&row["queue"], &row["project"]))
            .collect::<Vec<_>>();
        assert_eq!(
            json!(ids),
            json!([
                ["blocked", PROJECT],
                ["blocked", PROJECT],
                ["in_progress", PROJECT],
                ["in_progress", "/work/Beta"]
            ])
        );
    };
    shared(&app);
    app.select_row(10);
    press(&mut app, KeyCode::Enter);
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Needs{section:model::NeedsQuery::Decisions,cursor,..})] if cursor=="more")
    );
    respond(
        &mut app,
        json!({"items":(11..=15).map(|n| json!({"project":PROJECT,"id":format!("ALPHA-Q-{n}"),"title":format!("Question {n}")})).collect::<Vec<_>>()}),
    );
    for n in 1..=15 {
        assert_eq!(app.rows[n - 1]["id"], format!("ALPHA-Q-{n}"));
    }
    assert_eq!(app.selected()["id"], "ALPHA-Q-11");
    shared(&app);
}

pub(super) async fn replay_section(
    app: &mut App,
    cursor: &'static str,
    rows: Vec<Value>,
    next: Value,
) {
    #[derive(Clone)]
    struct Client {
        status: Value,
        cursor: &'static str,
        rows: Vec<Value>,
        next: Value,
    }
    impl crate::client_transfer::OperationClient for Client {
        async fn operation(
            &self,
            name: &str,
            args: serde_json::Map<String, Value>,
        ) -> anyhow::Result<Value> {
            if name == "project_status" {
                return Ok(self.status.clone());
            }
            if args.get("cursor") == Some(&json!(self.cursor)) {
                return Err(service_failure("cursor_stale", "changed"));
            }
            if args.get("attention") == Some(&json!("blocked")) && !self.rows.is_empty() {
                let page = if args.get("cursor") == Some(&json!("split")) {
                    json!({"items":self.rows[1..],"next_cursor":self.next})
                } else {
                    json!({"items":[self.rows[0]],"next_cursor":"split"})
                };
                return Ok(list_fixture(page, service::TaskList::Children, PROJECT));
            }
            Ok(json!({"unavailable":[],"items":[]}))
        }
    }
    let status = status_fixture(app.overview.as_ref().unwrap().status.clone());
    worker_reply(
        app,
        Client {
            status,
            cursor,
            rows,
            next,
        },
    )
    .await;
    assert!(app.view_error().is_none(), "{:?}", app.view_error());
}

#[tokio::test]
async fn stale_needs_you_selects_by_identity() {
    for (key, expected) in [(KeyCode::Enter, "X"), (KeyCode::Char(']'), "A")] {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        let row = |id| json!({"id":id,"project":PROJECT,"status":"blocked","title":"Example"});
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT}],"counts":{"attention":2,"open_decisions":0,"blocked":2},"blocked":[row("A")],"needs_next":{"blocked":"c"}}),
            vec![],
        );
        if key == KeyCode::Enter {
            press(&mut app, KeyCode::End);
        }
        press(&mut app, key);
        replay_section(
            &mut app,
            "c",
            vec![row("X"), row("A"), row("B")],
            Value::Null,
        )
        .await;
        assert_eq!(app.selected()["id"], expected);
    }
}

#[test]
fn needs_you_count_is_independent_of_heading_text() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"attention":3,"open_decisions":0,"blocked":3},"blocked":[{"project":PROJECT,"id":"A","title":"Inspect"}]}),
        vec![],
    );
    app.rows[0]["section"] = "Blocked work".into();
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen
            .lines()
            .any(|line| line.contains("── 3") && line.contains("BLOCKED")),
        "{screen}"
    );
}

#[test]
fn needs_you_keeps_selection_when_loading_by_key() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"attention":2,"open_decisions":0,"blocked":2},"blocked":[{"id":"A","status":"blocked","project":PROJECT}],"needs_next":{"blocked":"more"}}),
        vec![],
    );
    press(&mut app, KeyCode::Char(']'));
    respond(
        &mut app,
        json!({"items":[{"id":"B","status":"blocked","project":PROJECT}]}),
    );
    assert_eq!(app.selected()["id"], "A");
    assert_eq!(
        app.rows.iter().map(|row| &row["id"]).collect::<Vec<_>>(),
        ["A", "B"]
    );
    assert!(app.overview.as_ref().unwrap().status["needs_next"]["blocked"].is_null());
}

#[test]
fn needs_you_footer_counts_across_sections() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({
            "projects":[{"project":PROJECT}],
            "counts":{"attention":4,"open_decisions":1,"blocked":3},
            "decisions_open":[{"project":PROJECT,"id":"Q1","option_previews":[],"desc_truncated":false,"options_total":0,"type":"decision","title":"Choose"}],
            "blocked":[{"project":PROJECT,"id":"T1","title":"First"},
                       {"project":PROJECT,"id":"T2","title":"Second"}],
            "needs_next":{"blocked":"next"}
        }),
        vec![],
    );
    for expected in ["1/3+", "2/3+", "3/3+", "3/3+"] {
        let screen = render(&mut app, 140, 40).0;
        let footer = footer_row(&screen);
        assert_eq!(footer.split_whitespace().last(), Some(expected), "{footer}");
        assert!(footer.contains("] load more"), "{footer}");
        press(&mut app, KeyCode::Down);
    }
    assert!(app.load_more_selected());
}

#[test]
fn each_section_pages_independently() {
    use app::NeedsQuery::*;
    for (key, query, heading, cursor, depth) in [
        (
            "decisions_open",
            Decisions,
            "── DECISIONS ── 2",
            "questions",
            2,
        ),
        ("blocked", Blocked, "── BLOCKED ── 3", "blocks", 3),
        ("waiting", Waiting, "── WAITING ON A REPLY ── 4", "flows", 4),
        (
            "in_progress_roots",
            InProgress,
            "── IN PROGRESS ──",
            "roots",
            5,
        ),
    ] {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        let row = |n| json!({"project":PROJECT,"id":format!("T{n}"),"title":"Example","state":"waiting","type":"task","status":"planned"});
        let mut status = json!({"projects":[{"project":PROJECT}],
            "counts":{"attention":9,"open_decisions":2,"blocked":3,"waiting_flows":4}});
        status["needs_next"][key] = json!(cursor);
        status[key] = json!([row(1)]);
        overview_reply(&mut app, status, vec![]);
        app.overview.as_mut().unwrap().needs.as_mut().unwrap().pages = [2, 3, 4, 5];
        assert_eq!(app.rows.len(), 2);
        let frame = render(&mut app, 120, 40).0;
        assert_eq!(list_part(&frame, heading).trim(), heading);
        press(&mut app, KeyCode::End);
        let screen = render(&mut app, 100, 24).0;
        assert!(
            screen.contains("Load more") && footer_row(&screen).contains("] load more"),
            "{screen}"
        );
        press(&mut app, KeyCode::Enter);
        let (
            _,
            Query::Needs {
                section,
                cursor: next,
                request,
                ..
            },
        ) = app.requests.last().unwrap()
        else {
            panic!("expected a section page")
        };
        assert!(*section == query);
        assert_eq!(next, cursor);
        assert_eq!(request.pages[section.index()], depth + 1, "{key}");
        respond(&mut app, json!({"items":[row(2)]}));
        assert_eq!(app.selected()["id"], "T2");
        assert_eq!(app.rows.len(), 2);
        assert!(!render(&mut app, 100, 24).0.contains("Load more"));
    }
}

#[test]
fn loading_a_section_preserves_sibling_rows_cursors_and_depths() {
    let keys = ["decisions_open", "blocked", "waiting", "in_progress_roots"];
    for (i, key) in keys.iter().copied().enumerate() {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        let mut status = json!({"projects":[project_row(PROJECT)],"counts":{"attention":3,"open_decisions":1,"blocked":1}});
        for section in keys {
            status[section] = json!([{"project":PROJECT,"id":section,"task_id":section,"state":"waiting","title":section}]);
            status["needs_next"][section] = section.into();
        }
        overview_reply(&mut app, status, vec![]);
        let old = app.overview.as_mut().unwrap();
        old.needs.as_mut().unwrap().pages = [2, 3, 4, 5];
        let before = old.status.clone();
        app.select_row(2 * i + 1);
        press(&mut app, KeyCode::Enter);
        let mut expected = [2, 3, 4, 5];
        expected[i] += 1;
        assert!(
            matches!(app.requests.as_slice(),[(_,Query::Needs{cursor,request,..})] if cursor == key && request.pages == expected)
        );
        respond(
            &mut app,
            json!({"items":[{"project":PROJECT,"id":"added","task_id":"added","title":"Added","state":"waiting"}]}),
        );
        let current = app.overview.as_ref().unwrap();
        assert_eq!(current.needs.as_ref().unwrap().pages, expected);
        assert_eq!(current.status[key][1]["id"], "added");
        for sibling in keys.into_iter().filter(|s| *s != key) {
            assert_eq!(current.status[sibling], before[sibling]);
            assert_eq!(current.status["needs_next"][sibling], sibling);
        }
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
                "option_previews":[],"desc_truncated":false,"options_total":0,"type":"decision","asker":{"agent":"reviewer"},"created_at":"2026-12-16T23:59:00Z"}],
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
                "decisions_open":[{"project":PROJECT,"id":"Q1","option_previews":[],"desc_truncated":false,"options_total":0,"type":"decision"}],
                "blocked":[{"project":PROJECT,"id":"T1","status":"blocked"}]}),
            vec![],
        );
        assert!(
            (app.view_error()
                .is_some_and(|text| text.contains(&format!("counts.{missing}"))))
                || app
                    .overview_error
                    .as_ref()
                    .is_some_and(|message| message.contains(&format!("counts.{missing}"))),
            "{:?}",
            (app.view_error(), &app.overview_error)
        );
    }
}

#[test]
fn calm_workspace_explains_when_agents_will_ask() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('1'));
    empty_project_overview(&mut app);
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
        [(
            _,
            Query::Overview {
                needs_you: Some(_),
                ..
            }
        )]
    ));
    let screen = render(&mut app, 120, 40).0;
    assert!(!screen.contains("Nothing needs you"), "{screen}");
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"blocked":0,"attention":0,"open_decisions":0},
        "in_progress_roots":[{"id":"T1","title":"Check roots","project":PROJECT}]}),
        vec![],
    );
    let screen = render(&mut app, 120, 40).0;
    let (above, below) = screen.split_once("── IN PROGRESS ──").unwrap();
    assert!(above.contains("Nothing needs you right now"), "{screen}");
    assert!(below.contains("Check roots"), "{screen}");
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
        assert_eq!(
            screen
                .lines()
                .any(|line| line.starts_with("  No projects yet")),
            projects.as_array().unwrap().is_empty()
        );
        assert_eq!(
            screen
                .lines()
                .any(|line| line.starts_with("  │Nothing needs you right now")),
            !projects.as_array().unwrap().is_empty()
        );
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
        .map(|n| json!({"id":format!("Q{n}"),"project":PROJECT,"option_previews":[],"desc_truncated":false,"options_total":0,"type":"decision","title":"Which?"}))
        .collect::<Vec<_>>();
    let blocked=(0..3).map(|n|json!({"id":format!("T{n}"),"project":PROJECT,"status":"blocked","title":"Blocked work"})).collect::<Vec<_>>();
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":19}],"counts":{"attention":19,"open_decisions":15,"blocked":3},"decisions_open":questions,"blocked":blocked}),
        vec![json!({"project":PROJECT,"task_id":"W1","state":"waiting","title":"Waiting task"})],
    );
    let frame = render(&mut app, 80, 24).0;
    assert!(frame.contains("Needs you (19)"), "{frame}");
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
fn long_wait_keeps_the_row_identity_in_both_served_sections() {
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
        assert_eq!(app.rows.len(), 2);
        assert_eq!(app.rows[1]["queue"], "in_progress");
        assert_eq!(app.rows[1]["id"], "T1");
        assert_eq!(app.rows[1]["title"], "Inspect the dock");
        app.select_row(1);
        let next = render(&mut app, w, h).0;
        let (_, progress) = next.split_once("── IN PROGRESS ──").unwrap();
        assert!(
            progress
                .lines()
                .any(|l| l.contains("▌") && l.contains("T1") && l.contains("Inspect")),
            "{next}"
        );
        app.select_row(0);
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
                    "option_previews":[],"desc_truncated":false,"options_total":0,"type":"decision","created_at":"2026-12-16T23:59:00Z"}],
                "blocked":[{"project":PROJECT,"id":"T-1","title":"Blocked lamp","status":"blocked"}],
                "in_progress_roots":[{"project":PROJECT,"id":"T-3","title":"Working","status":"in-progress"}],
            }),
            vec![
                json!({"project":PROJECT,"task_id":"T-2","title":"Waiting flow","state":"waiting"}),
            ],
        );
        let screen = render(&mut app, width, 36).0;
        let at = |needle: &str, anchor: &str| {
            let line = list_part(&screen, needle);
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
    let row = |needle: &str| list_part(&screen, needle);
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
    let row = |needle: &str| list_part(&screen, needle);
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
            app.rows
                .push(json!({"project":PROJECT,"id":"T1","title":"Check roots",
                "section":"In progress","queue":"in_progress"}));
            let screen = render(&mut app, width, height).0;
            assert!(
                screen.contains("Check roots") && !screen.contains("Nothing needs you"),
                "{screen}"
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
fn in_progress_keeps_the_project_after_a_long_assignee() {
    for (project, label) in [
        (PROJECT, "Alpha"),
        ("/work/harbour-maintenance-team", "harbour-maintenance-team"),
    ] {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({"projects":[project_row(project)], "counts":{"attention":0,"open_decisions":0,"blocked":0},
                "in_progress_roots":[{"project":project,"id":"T1","title":"Check roots","assignee":"Harbour engineer ".repeat(6)}]}),
            vec![],
        );
        for width in [80, 120] {
            let screen = render(&mut app, width, 36).0;
            let row = list_part(&screen, "Harbour");
            assert!(row.ends_with(&format!("… · {label}")), "{row}");
        }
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
    overview_reply(&mut all, status, vec![]);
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
        let items = json!([
            json!({"project":PROJECT,"task_id":"BCN-S-10","state":"waiting","title":"Measure fog frequency","wait":{"key":KEY}})
        ]);
        press(&mut app, KeyCode::Char('5'));
        respond(&mut app, json!({"items":items}));
        let screen = render(&mut app, 48, 24).0;
        let row = screen
            .lines()
            .find(|line| line.contains("BCN-S-10"))
            .unwrap_or_else(|| panic!("{screen}"));
        assert!(row.contains("coas"), "{screen}");
    }

    #[test]
    fn a_short_wait_key_leaves_room_for_a_long_project_label() {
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
        app.details_visible = false;
        let screen = render(&mut app, 100, 30).0;
        let row = list_part(&screen, "Port authority");
        assert!(
            row.ends_with(
                "◐ Waiting · reply · harbor-planner-with-a-name-longer-than-the-right-column"
            ),
            "{row}"
        );
    }
}

#[test]
fn workspace_count_labels() {
    for (n, height, notice, footer) in [
        (
            1,
            27,
            "0 could not be read: offline",
            "↓ 1 more row: Group 11",
        ),
        (
            2,
            25,
            "Unavailable projects: 2 · 0, 1",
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
        let screen = render(&mut app, 120, height).0;
        assert!(screen.contains(notice), "{screen}");
        let mut app = ready();
        app.set_view(View::Workspace);
        app.rows = (0..12).map(|i|json!({"id":format!("T{i}"),"title":"Task","section":format!("Group {i:02}"),"status":"blocked"})).collect();
        assert!(render(&mut app, 160, height).0.contains(footer));
    }
}

#[test]
fn waiting_keeps_the_project_after_a_long_key() {
    let project = "/work/BCN";
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":project,"attention":1}],
            "counts":{"attention":1,"open_decisions":0,"blocked":0,"waiting_flows":1}}),
        vec![
            json!({"project":project,"task_id":"BCN-S-6","title":"Confirm the light characteristic",
                "state":"waiting","wait":{"key":"harbour-master-reply"}}),
        ],
    );
    let screen = render(&mut app, 120, 36).0;
    let row = list_part(&screen, "BCN-S-6 Confirm");
    assert!(
        row.contains("◐ Waiting · await: harbour") && row.ends_with("… · BCN"),
        "{row}"
    );
}

#[test]
fn a_long_wait_key_leaves_room_for_the_title_beside_the_narrowest_rail() {
    let mut app = needs_you_all_projects();
    app.rows = vec![json!({
        "project":PROJECT,"id":"BCN-T-12","title":"Review the new harbour gates","queue":"waiting","state":"waiting",
        "wait":{"key":"coastal-review-super-long-waiting-key"}
    })];
    for width in [100, 109] {
        let screen = render(&mut app, width, 36).0;
        let row = list_part(&screen, "BCN-T-12 Review");
        assert!(row.contains("Review the new harbour"), "{screen}");
        assert!(row.contains("coast") && row.ends_with("… · Alpha"), "{row}");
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
    for (width, list, prefix, label) in [
        (140, 93, true, true),
        (100, 100, false, true),
        (80, 80, true, false),
    ] {
        app.details_visible = width != 100;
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
        let title_y = text
            .iter()
            .position(|row| row.contains("Review the new harbour"))
            .expect("waiting title");
        let y = if width < 100 { title_y + 1 } else { title_y };
        let row = &text[y][..text[y]
            .char_indices()
            .nth(list)
            .map_or(text[y].len(), |(x, _)| x)];
        assert_eq!(row.contains("◐ Waiting · "), prefix, "{row}");
        assert_eq!(row.contains("await: "), label, "{row}");
        assert!(row.trim_end().ends_with("… · Alpha"), "{row}");
        let key_x = row[..row.find("coast").unwrap()].chars().count() as u16;
        assert_eq!(
            Some(buffer[(key_x, y as u16)].fg),
            palette.style(theme::Role::Needs).fg
        );
    }
}

fn needs_you_after_a_scope_change() -> App {
    let mut app = needs_you_all_projects();
    press(&mut app, KeyCode::Tab);
    assert!(app.loc.project.is_some());
    assert_eq!(app.loc.project.as_deref(), Some(PROJECT));
    assert!(
        matches!(app.requests.as_slice(), [(_,Query::Overview { needs_you: Some(request), .. })] if request.project.as_deref()==Some(PROJECT))
    );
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
    app
}

#[test]
fn needs_you_reads_loading_until_the_first_page_of_a_new_scope_arrives() {
    let mut app = needs_you_after_a_scope_change();
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let screen = render(&mut app, width, height).0;
        assert!(
            screen.contains("Loading…") && !screen.contains("Nothing needs you"),
            "{screen}"
        );
        assert!(footer_row(&screen).contains("Loading…"), "{screen}");
        assert!(
            screen
                .lines()
                .rev()
                .skip(1)
                .any(|line| line.contains("Loading…")),
            "{screen}"
        );
    }
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":1},{"project":"/work/Beta","attention":0}],
            "counts":{"attention":2,"open_decisions":0,"blocked":2},
            "blocked":[{"project":PROJECT,"id":"T7","title":"Blocked lamp replacement","status":"blocked"}]}),
        vec![],
    );
    assert_eq!(app.selected()["id"], "T7");
    assert_eq!(app.selected()["project"], PROJECT);
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("Blocked lamp") && !screen.contains("Loading…"),
        "{screen}"
    );
}

#[test]
fn needs_you_of_the_start_directory_reads_loading_until_its_rows_arrive() {
    let mut app = App::new(Start::Directory(PROJECT.into()), jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":1},{"project":"/work/Beta","attention":0}],
            "counts":{"attention":1,"open_decisions":0,"blocked":1}}),
        vec![],
    );
    assert_eq!(app.loc.project.as_deref(), Some(PROJECT));
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("Loading…") && !screen.contains("Nothing needs you"),
        "{screen}"
    );
    assert!(
        matches!(app.requests.as_slice(), [(_,Query::Overview { needs_you: Some(request), .. })] if request.project.as_deref()==Some(PROJECT))
    );
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":1}],
        "counts":{"attention":1,"open_decisions":0,"blocked":1},
        "blocked":[{"project":PROJECT,"id":"T7","title":"Scoped result","status":"blocked"}]}),
        vec![],
    );
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("Scoped result") && !screen.contains("Loading…"),
        "{screen}"
    );
    assert_eq!(app.selected()["id"], "T7");
}

#[test]
fn needs_you_claims_nothing_when_the_first_page_of_a_new_scope_cannot_be_read() {
    let mut app = needs_you_after_a_scope_change();
    let (id, _) = app.requests.pop().expect("overview request");
    app.accept(id, Err(anyhow::anyhow!("no queues")));
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("no queues")
            && !screen.contains("Nothing needs you")
            && !screen.contains("Loading…"),
        "{screen}"
    );
}

#[test]
fn needs_you_of_an_unregistered_folder_reads_no_loading_row() {
    let mut app = needs_you_all_projects();
    app.loc.project = Some("/elsewhere".into());
    app.register_prompt = true;
    app.rows.clear();
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("This folder is not registered.") && !screen.contains("Loading…"),
        "{screen}"
    );
}

#[test]
fn offline_needs_you_keeps_the_in_progress_heading_and_selection() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({
            "projects":[{"project":PROJECT,"attention":0}],
            "counts":{"blocked":0,"attention":0,"open_decisions":0},
            "in_progress_roots":[{"id":"T1","title":"Check roots","project":PROJECT,"status":"in-progress"}]
        }),
        vec![],
    );
    app.changed(changes::Update::Offline("offline".into()));
    let mut missing = Vec::new();
    for width in [28, 40, 80] {
        let (screen, _) = render(&mut app, width, 9);
        if !screen.contains("Ori daemon is not")
            || !screen.contains("reachable")
            || !screen.contains("IN PROGRESS")
            || !screen
                .lines()
                .any(|row| row.contains('▌') && row.contains("T1"))
            || screen.contains("Nothing needs you")
        {
            missing.push(screen);
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
    let (taller, _) = render(&mut app, 80, 14);
    assert!(taller.contains("Nothing needs you right now"), "{taller}");
}

#[tokio::test]
async fn section_coverage_replaces_calm_and_recovers_on_retry() {
    for waiting_only in [false, true] {
        check_section_recovery(waiting_only).await;
    }
}

async fn check_section_recovery(waiting_only: bool) {
    struct Client {
        lost: bool,
        waiting_only: bool,
    }
    impl crate::client_transfer::OperationClient for Client {
        async fn operation(
            &self,
            name: &str,
            args: serde_json::Map<String, Value>,
        ) -> anyhow::Result<Value> {
            if name == "project_status" {
                let project = |path: &str| json!({"project":path,"attention":0,"open_tasks":0,"open_decisions":0,"answered_decisions":0,"all_decisions":0,"blocked":0});
                return Ok(status_fixture(
                    json!({"projects":[project(PROJECT),project("/work/Beta")],
                "counts":{"attention":0,"open_decisions":0,"blocked":0}}),
                ));
            }
            if self.lost
                && (!self.waiting_only || name == "flow_list")
                && !args.contains_key("cursor")
            {
                return Ok(
                    json!({"items":[],"next_cursor":"next","unavailable":[{"project":"/work/Beta","error":{"message":"Missing folder","fix":"Restore it."}}]}),
                );
            }
            Ok(json!({"unavailable":[],"items":[]}))
        }
    }
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    for lost in [true, false] {
        let (id, Query::Overview { needs_you, .. }) = app.requests.pop().unwrap() else {
            panic!()
        };
        let overview = service::overview(&Client { lost, waiting_only }, needs_you)
            .await
            .unwrap();
        app.accept(id, Ok(Reply::Overview(overview)));
        let screen = render(&mut app, 120, 36).0;
        assert_eq!(
            screen.contains("Nothing needs you right now"),
            !lost,
            "{screen}"
        );
        assert_eq!(app.unavailable_projects(), usize::from(lost));
        if lost {
            for text in [
                "Beta could not be read: Missing folder",
                "Restore it.",
                "r retry",
                "Unavailable projects: 1",
            ] {
                assert!(screen.contains(text), "{screen}");
            }
            press(&mut app, KeyCode::Char('r'));
            app.refresh_if_changed();
        }
    }
}

#[tokio::test]
async fn section_coverage_append_and_restart_are_independent() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[project_row(PROJECT),project_row("/work/Beta")],
        "counts":{"attention":1,"open_decisions":1,"blocked":0},
        "needs_next":{"decisions_open":"more"},"decisions_open":[]}),
        vec![],
    );
    for restarted in [false, true] {
        press(&mut app, KeyCode::Char(']'));
        if restarted {
            replay_section(&mut app, "next", vec![], Value::Null).await;
            assert_eq!(
                app.overview.as_ref().unwrap().needs.as_ref().unwrap().pages[0],
                1
            );
        } else {
            respond(
                &mut app,
                json!({"items":[],"pages":2,"next_cursor":"next",
                "unavailable":[{"project":PROJECT,"error":{"message":"Lost","fix":"Restore"}}]}),
            );
        }
        assert_eq!(app.unavailable_projects(), usize::from(!restarted));
    }
}

#[tokio::test]
async fn stale_blocked_extension_replays_all_queues_and_counts() {
    fn blocked(i: usize) -> Value {
        let mut row =
            json!({"id":format!("T{i}"),"project":PROJECT,"title":"Blocked","status":"blocked"});
        task_summary(&mut row, PROJECT);
        row
    }
    #[derive(Clone, Default)]
    struct Client(std::sync::Arc<std::sync::Mutex<Vec<String>>>);
    impl crate::client_transfer::OperationClient for Client {
        async fn operation(
            &self,
            name: &str,
            args: serde_json::Map<String, Value>,
        ) -> anyhow::Result<Value> {
            if name == "project_status" {
                return Ok(status_fixture(
                    json!({"projects":[{"project":PROJECT,"attention":12,"blocked":12,"open_decisions":0,"open_tasks":12,"answered_decisions":0,"all_decisions":0}],"counts":{"attention":12,"open_decisions":0,"blocked":12}}),
                ));
            }
            self.0.lock().unwrap().push(
                args.get("attention")
                    .and_then(Value::as_str)
                    .unwrap_or(name)
                    .to_owned(),
            );
            if args.get("attention") == Some(&json!("blocked")) {
                return match args.get("cursor").and_then(Value::as_str) {
                    Some("old") => Err(service_failure("cursor_stale", "changed")),
                    None => Ok(
                        json!({"unavailable":[],"items":(1..=10).map(blocked).collect::<Vec<_>>(),"next_cursor":"new"}),
                    ),
                    Some("new") => Ok(json!({"unavailable":[],"items":[blocked(11),blocked(12)]})),
                    _ => panic!(),
                };
            }
            Ok(json!({"unavailable":[],"items":[]}))
        }
    }
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":11,"blocked":11}],"counts":{"attention":11,"open_decisions":0,"blocked":11},"blocked":(1..=10).map(blocked).collect::<Vec<_>>(),"needs_next":{"blocked":"old"},"in_progress_roots":[{"project":PROJECT,"id":"T12","status":"in_progress","title":"Root"}]}),
        vec![],
    );
    app.select_row(10);
    assert!(app.load_more_selected());
    press(&mut app, KeyCode::Enter);
    let client = Client::default();
    worker_reply(&mut app, client.clone()).await;
    let mut reads = client.0.lock().unwrap().clone();
    reads.sort();
    assert_eq!(
        reads,
        [
            "blocked",
            "blocked",
            "blocked",
            "in_progress_roots",
            "task_decisions",
            "waiting"
        ]
    );
    assert_eq!(app.rows.iter().filter(|row| row["id"] == "T12").count(), 1);
    assert_eq!(app.rows.len(), 12);
    assert!(app.rows.iter().all(|row| row["queue"] == "blocked"));
    assert_eq!(app.overview.as_ref().unwrap().badge(), 12);
    assert_eq!(app.selected()["id"], "T11");
}

#[test]
fn below_preview_preserves_the_tail_after_a_two_line_row() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let blocked = ["B1", "B2"]
        .map(|id| json!({"project":PROJECT,"id":id,"status":"blocked","title":"Inspect"}));
    let waiting = (1..=8)
        .map(|i| {
            json!({
                "project": PROJECT, "task_id": format!("T{i}"), "state": "waiting",
                "title": "Measure fog", "wait": {"key": format!("fog-{i}")}
            })
        })
        .collect();
    overview_reply(
        &mut app,
        json!({
            "projects": [{"project": PROJECT, "attention": 10}],
            "counts": {"attention": 10, "open_decisions": 0, "blocked": 2},
            "blocked": blocked
        }),
        waiting,
    );
    let screen = render(&mut app, 80, 24).0;
    let mut rows = screen
        .lines()
        .skip_while(|line| !line.contains("await: fog-6"));
    assert!(rows.next().is_some(), "{screen}");
    assert!(rows.next().unwrap().contains("↓ 2 more rows"), "{screen}");
    assert!(rows.next().unwrap().contains("PREVIEW"), "{screen}");
}

mod boundary_replay {
    use super::*;
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };

    const B: &str = "/work/Beta";

    fn first_page() -> Vec<Value> {
        (1..=10)
            .map(|i| json!({"id":format!("A{i}"),"project":PROJECT,"status":"blocked"}))
            .collect()
    }

    #[derive(Clone)]
    struct Client {
        unblock: bool,
        unblocked: Arc<AtomicBool>,
    }

    impl crate::client_transfer::OperationClient for Client {
        async fn operation(
            &self,
            name: &str,
            args: serde_json::Map<String, Value>,
        ) -> anyhow::Result<Value> {
            let cursor = args.get("cursor").and_then(Value::as_str);
            let working = self.unblocked.load(Ordering::SeqCst);
            if name == "project_status" {
                let project = |path, count| {
                    json!({
                        "project":path, "open_decisions":0, "answered_decisions":0, "all_decisions":0,
                        "attention":count, "open_tasks":count, "blocked":count
                    })
                };
                let count = if working { 11 } else { 12 };
                return Ok(status_fixture(json!({
                    "projects":[project(PROJECT,10), project(B,count-10)],
                    "counts":{"attention":count,"blocked":count,"open_decisions":0}
                })));
            }
            let page = match (args.get("attention").and_then(Value::as_str), cursor) {
                (Some("blocked"), Some("boundary")) => {
                    Err(service_failure("cursor_stale", "B changed"))
                }
                (Some("blocked"), None) => {
                    Ok(json!({"unavailable":[],"items":first_page(),"next_cursor":"fresh"}))
                }
                (Some("blocked"), Some("fresh")) => {
                    let mut rows = vec![json!({"project":B,"id":"B1","status":"blocked"})];
                    if !working {
                        rows.push(json!({"project":B,"id":"X","status":"blocked"}));
                    }
                    Ok(json!({"unavailable":[],"items":rows}))
                }
                (Some("in_progress_roots"), None) => Ok(
                    json!({"unavailable":[],"items":[{"project":B,"id":"Y","status":"in_progress"}],"next_cursor":"progress"}),
                ),
                (Some("in_progress_roots"), Some("progress")) => {
                    if self.unblock && !self.unblocked.swap(true, Ordering::SeqCst) {
                        return Err(service_failure("cursor_stale", "X unblocked"));
                    }
                    let rows = if working {
                        json!([{"project":B,"id":"X","status":"in_progress"}])
                    } else {
                        json!([])
                    };
                    Ok(json!({"unavailable":[],"items":rows}))
                }
                (None | Some("waiting"), None) => Ok(json!({"unavailable":[],"items":[]})),
                _ => panic!("{name}: {args:?}"),
            }?;
            Ok(list_fixture(page, service::TaskList::Children, PROJECT))
        }
    }

    async fn extend(unblock: bool) -> App {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({
                "projects":[project_row(PROJECT),project_row(B)],"counts":{"attention":11,"blocked":11,"open_decisions":0},
                "blocked":first_page(),"needs_next":{"blocked":"boundary","in_progress_roots":"old"},
                "in_progress_roots":[{"project":B,"id":"Y","status":"in_progress"}]
            }),
            vec![],
        );
        press(&mut app, KeyCode::End);
        press(&mut app, KeyCode::Enter);
        respond(
            &mut app,
            json!({"items":[{"project":B,"id":"X","status":"in_progress"}],"pages":2}),
        );
        app.select_row(10);
        press(&mut app, KeyCode::Enter);
        assert!(
            matches!(app.requests.last(), Some((_, Query::Needs { cursor, request, .. }))
                if cursor == "boundary" && request.pages == [1, 2, 1, 2])
        );
        worker_reply(
            &mut app,
            Client {
                unblock,
                unblocked: Arc::default(),
            },
        )
        .await;
        assert_eq!(
            app.rows.iter().filter(|r| r["id"] == "X").count(),
            1,
            "X must occur in one queue"
        );
        app
    }

    #[tokio::test]
    async fn boundary_cursor_stale_replays_all_queues() {
        let app = extend(false).await;
        assert!(app.view_error().is_none(), "{:?}", app.view_error());
        let overview = app.overview.as_ref().unwrap();
        assert_eq!(overview.badge(), 12);
        assert_eq!(overview.needs.as_ref().unwrap().pages, [1, 2, 1, 2]);
        assert_eq!(overview.status["decisions_open"], json!([]));
        assert_eq!(overview.status["waiting"], json!([]));
        assert_eq!(app.selected()["id"], "B1");
        assert!(
            app.rows
                .iter()
                .any(|r| r["id"] == "X" && r["queue"] == "blocked")
        );
        assert!(
            app.rows
                .iter()
                .any(|r| r["id"] == "Y" && r["queue"] == "in_progress")
        );
    }

    #[tokio::test]
    async fn overview_restarts_all_loaded_queues_on_staleness() {
        let overview = service::overview(
            &Client {
                unblock: true,
                unblocked: Arc::default(),
            },
            Some(service::NeedsRequest {
                project: None,
                pages: [1, 2, 1, 2],
            }),
        )
        .await
        .unwrap();
        assert_eq!(overview.status["in_progress_roots"][1]["id"], "X");
        assert!(
            !overview.status["blocked"]
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row["id"] == "X")
        );
        assert_eq!(overview.badge(), 11);
    }

    #[tokio::test]
    async fn sibling_staleness_rejects_the_entire_replay() {
        let app = extend(true).await;
        assert!(
            app.view_error()
                .is_some_and(|text| text.contains("X unblocked")),
            "{:?}",
            app.view_error()
        );
        assert_eq!(app.overview.as_ref().unwrap().badge(), 11);
        assert!(
            app.rows
                .iter()
                .any(|r| r["id"] == "X" && r["queue"] == "in_progress")
        );
        assert!(app.load_more_selected());
    }
}
