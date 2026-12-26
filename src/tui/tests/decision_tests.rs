use super::*;

fn check_card_attribution(answer: &str) {
    let mut app = written_card(Some(answer));
    app.loc.owner["answerer"] = json!({"kind":"owner"});
    app.loc.owner["answered_at"] = json!("2026-12-17T12:00:00Z");
    let screen = render_at(&mut app, 80, 24, "2026-12-17T12:01:00Z".parse().unwrap()).0;
    let mut lines = screen
        .lines()
        .map(|line| line.trim().trim_matches('│').trim());
    assert!(
        lines.any(|l| l.ends_with("Radio"))
            && lines
                .next()
                .unwrap()
                .starts_with("written answer · by You today"),
        "{screen}"
    );
}

fn small_conflict_card() -> App {
    let mut app = ready();
    review_first_option(&mut app);
    paste(&mut app, "The lens passed inspection.");
    press(&mut app, KeyCode::Enter);
    let (id, _) = take_tool(&mut app, "task_answer");
    app.accept(
        id,
        Err(super::service::ServiceError {
            code: Some(crate::error::ErrorCode::Conflict),
            message: "Question already closed".into(),
            fix: "Read the current answer.".into(),
            detail: json!({"current_revision":8}),
        }
        .into()),
    );
    respond(
        &mut app,
        json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Which lamp?",
        "revision":8,"resolution":"answered","options":["First","Second"],"parent":"T1",
        "answer":"Second","chosen_option":2,
        "reason":"Passes the fog test and delivers the required brightness even at long distances.",
        "answerer":{"kind":"agent","agent":"reviewer"},"answered_at":"2026-12-16T23:59:00Z"}),
    );
    app
}

fn compact_card(answer: &str) -> App {
    let mut app = written_card(Some(answer));
    app.loc.owner["title"] = json!("Which\nsupplier?");
    app.loc.owner["desc"] = json!("First\nSecond\nThird");
    app.loc.owner["answered_at"] = json!("2026-12-17T12:00:00Z");
    app.loc.owner["answerer"] = json!({"kind":"owner"});
    app.loc.owner["reason"] = json!("One\nTwo\nThree");
    app.loc.owner["options"] = json!(["First option", "Second option"]);
    app
}

fn crowded_card() -> App {
    let mut app = ready();
    review_first_option(&mut app);
    press(&mut app, KeyCode::Esc);
    app.loc.owner["title"] = json!("Which lamp\nfor the pier?");
    app.loc.owner["desc"] = json!("First line\nSecond line\nThird line");
    let options = (1..=12).map(|n| format!("Lamp {n}")).collect::<Vec<_>>();
    app.loc.owner["options"] = json!(options);
    app.rows = options
        .iter()
        .enumerate()
        .map(|(i, title)| json!({"option":i,"title":title}))
        .collect();
    app
}

fn answered_options() -> App {
    let mut app = ready();
    press(&mut app, KeyCode::Tab);
    let options = (1..=12).map(|n| format!("Lamp {n}")).collect::<Vec<_>>();
    let question = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Which lamp?",
        "resolution":"answered","revision":7,"options":options,"chosen_option":12,
        "answer":"Lamp 12","desc":"Line\n".repeat(6)});
    respond(&mut app, json!({"items":[question]}));
    press(&mut app, KeyCode::Enter);
    respond(&mut app, question);
    app
}

#[test]
fn decisions_preserve_option_order_and_log_history_is_owner_scoped() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    let decision = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Choose?",
        "parent":"T1","revision":5,"resolution":"open","options":["one","two","three"]});
    respond(&mut app, json!({"items":[decision]}));
    app.open().unwrap();
    let (request, args) = take_tool(&mut app, "task_show");
    assert_eq!(args, json!({"project":PROJECT,"task":"Q1"}));
    app.accept(request, Ok(Reply::Data(decision)));
    assert_eq!(app.loc.owner["options"], json!(["one", "two", "three"]));
    assert_eq!(app.loc.owner["type"], "decision");
    assert_eq!(app.loc.owner["parent"], "T1");
    let options: Vec<_> = app
        .rows
        .iter()
        .filter(|row| row["option"].is_u64())
        .map(|row| {
            (
                row["title"].as_str().unwrap(),
                row["option"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(options, [("one", 0), ("two", 1), ("three", 2)]);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Enter);
    let (_, args) = take_tool(&mut app, "task_answer");
    assert_eq!(args["task"], "Q1");
    assert_eq!(args["answer"], 3);
    assert_eq!(args["author"], json!({"kind":"owner"}));

    assert_owner_scoped_log_history(&mut ready());
}

#[test]
fn question_record_actions_address_the_task_and_switch_response_formats() {
    let mut app = ready();
    press(&mut app, KeyCode::Tab);
    let mut decision = json!({"project":PROJECT,"id":"ALPHA-Q-4","type":"decision",
        "title":"Which?","revision":5,"resolution":"open","options":["First"]});
    respond(&mut app, json!({"items":[decision]}));
    app.open().unwrap();
    let (request, args) = take_tool(&mut app, "task_show");
    assert_eq!(args["task"], "ALPHA-Q-4");
    app.accept(request, Ok(Reply::Data(decision.clone())));
    assert_eq!(app.loc.owner["options"], json!(["First"]));

    press(&mut app, KeyCode::Esc);
    decision["options"] = json!([]);
    respond(&mut app, json!({"items":[decision]}));
    app.open().unwrap();
    let (request, args) = take_tool(&mut app, "task_show");
    assert_eq!(args["task"], "ALPHA-Q-4");
    app.accept(request, Ok(Reply::Data(decision.clone())));
    assert_eq!(app.loc.owner["options"], json!([]));
    assert!(
        !app.rows.iter().any(|row| row["option"].is_u64()),
        "A decision without options offered a numbered answer"
    );
    assert_eq!(app.top_layer(), Layer::Form);
    paste(&mut app, "Another supplier");
    control(&mut app, 's');
    let (request, args) = take_tool(&mut app, "task_answer");
    assert_eq!(args["task"], "ALPHA-Q-4");
    assert_eq!(args["answer"], "Another supplier");
    assert_eq!(args["if_revision"], 5);
    assert_eq!(args["author"], json!({"kind":"owner"}));

    app.accept(request, Ok(Reply::Data(json!({"id":"ALPHA-Q-4"}))));
    decision["options"] = json!(["Second"]);
    respond(&mut app, json!({"items":[decision]}));
    app.open().unwrap();
    let (request, args) = take_tool(&mut app, "task_show");
    assert_eq!(args["task"], "ALPHA-Q-4");
    app.accept(request, Ok(Reply::Data(decision)));
    assert_eq!(app.loc.owner["options"], json!(["Second"]));
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Enter);
    let (_, args) = take_tool(&mut app, "task_answer");
    assert_eq!(args["task"], "ALPHA-Q-4");
    assert_eq!(args["answer"], 1);
}

#[test]
fn scoped_inbox_reads_exact_decision_and_retains_duplicate_choice_by_ordinal() {
    let mut app = ready();
    let addr = json!("BETA-Q-3");
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('2'));
    let (id, args) = take_tool(&mut app, "task_decisions");
    assert_eq!(args, json!({"all":true,"state":"open","limit":50}));
    let summary = json!({"project":"/work/Beta","id":addr,"type":"decision","title":"Choose one"});
    app.accept(id, Ok(Reply::Data(json!({"items":[summary.clone()]}))));
    app.open().unwrap();
    let (id, args) = take_tool(&mut app, "task_show");
    assert_eq!(args["project"], "/work/Beta");
    assert_eq!(args["task"], addr);
    let mut row = summary.clone();
    row["options"] = json!(["same", "second", "second"]);
    row["revision"] = json!(7);
    row["resolution"] = json!("open");
    app.accept(id, Ok(Reply::Data(row.clone())));
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Enter);
    assert!(app.has_layer(app::Layer::Review));
    assert!(
        !app.requests
            .iter()
            .any(|(_, q)| matches!(q,Query::Operation{name,..} if name=="task_answer"))
    );
    press(&mut app, KeyCode::Enter);
    let (id, args) = take_tool(&mut app, "task_answer");
    assert_eq!(args["answer"], 3);
    assert_eq!(args["if_revision"], 7);
    assert_eq!(args["author"], json!({"kind":"owner"}));
    press(&mut app, KeyCode::Enter);
    assert!(
        !app.requests
            .iter()
            .any(|(_, q)| matches!(q,Query::Operation{name,..} if name=="task_answer"))
    );
    app.accept(id, Ok(Reply::Data(json!({"id":addr}))));
    assert_eq!(app.loc.view.title(), "Open decisions");
    assert!(
        render(&mut app, 80, 30)
            .0
            .contains("Recorded “second” for BETA-Q-3.")
    );
}

#[test]
fn decision_confirmation_keeps_the_chosen_option_selected_while_editing_reason() {
    use ratatui::style::Modifier;

    let mut app = ready();
    press(&mut app, KeyCode::Tab);
    let question = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Which supplier?",
        "resolution":"open","revision":7,"options":["First supplier","Second supplier"],
        "desc":"The selected supplier will deliver the lenses before the end of the month."});
    respond(&mut app, json!({"items":[question]}));
    press(&mut app, KeyCode::Enter);
    respond(&mut app, question.clone());
    press(&mut app, KeyCode::Down);

    let now = jiff::Timestamp::UNIX_EPOCH;
    let assert_selected_option = |buffer: &ratatui::buffer::Buffer| {
        let selected_rows: Vec<_> = buffer
            .content
            .chunks(usize::from(buffer.area.width))
            .skip(3)
            .filter(|row| {
                row.iter()
                    .any(|cell| cell.modifier.contains(Modifier::REVERSED))
            })
            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
            .collect();
        assert_eq!(
            selected_rows.len(),
            1,
            "expected one selected option: {selected_rows:?}"
        );
        assert!(
            selected_rows[0].contains("▌ 2  Second supplier"),
            "{selected_rows:?}"
        );
    };
    assert_selected_option(&render_buffer(&mut app, 80, 24, now).0);

    press(&mut app, KeyCode::Enter);
    assert_eq!(app.top_layer(), Layer::Review);
    assert!(
        !app.requests.iter().any(
            |(_, query)| matches!(query, Query::Operation { name, .. } if name == "task_answer")
        )
    );
    let reason_text = "Delivers on time";
    paste(&mut app, reason_text);
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let (buffer, _) = render_buffer(&mut app, width, height, now);
        assert!(
            !buffer
                .content
                .iter()
                .skip(usize::from(buffer.area.width) * 3)
                .any(|c| c.modifier.contains(Modifier::REVERSED))
        );
        let (text, _) = render(&mut app, width, height);
        let lines = text.lines().collect::<Vec<_>>();
        let heading = lines
            .iter()
            .position(|line| line.contains("Record “Second supplier” for Q1?"))
            .unwrap();
        assert!(lines[heading - 1].contains("───"), "{text}");
        let reason = lines
            .iter()
            .position(|line| line.contains(reason_text))
            .expect("rendered Reason input");
        assert_eq!(reason, heading + 2, "{text}");
        assert!(heading < 20, "{text}");
        assert!(lines[heading + 2].contains("▌Delivers on time▏"));
        assert!(text.contains("✓ selected") && !text.contains("Write a different"));
        assert_eq!(text.matches('▌').count(), 1, "{text}");
        let row = buffer
            .content
            .chunks_exact(usize::from(width))
            .nth(reason)
            .unwrap();
        let start = row.iter().position(|cell| cell.symbol() == "D").unwrap();
        assert!(
            row.iter()
                .all(|cell| !cell.modifier.contains(Modifier::REVERSED)),
            "{text}"
        );
        assert!(
            row[start..][..reason_text.len()]
                .iter()
                .all(|cell| cell.modifier.contains(Modifier::UNDERLINED)),
            "{text}"
        );
    }

    press(&mut app, KeyCode::Enter);
    let (_, args) = take_tool(&mut app, "task_answer");
    assert_eq!(args["answer"], 2);
    assert_eq!(args["reason"], "Delivers on time");
}

#[test]
fn card_scrolls_loaded_options_and_reads_context_on_demand() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    let options = (1..=25).map(|n| format!("Berth {n}")).collect::<Vec<_>>();
    let mut question = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Which berth?",
        "resolution":"open","revision":7,"options":options[..20],"options_total":25,
        "desc":"The berth lights must stay visible in fog. ".repeat(10),
        "continuations":[{"field":"/desc","cursor":"context"}]});
    respond(&mut app, json!({"items":[question]}));
    press(&mut app, KeyCode::Enter);
    let (request, args) = take_tool(&mut app, "task_show");
    assert_eq!(args, json!({"project":PROJECT,"task":"Q1"}));
    question["options"] = json!(options);
    app.accept(request, Ok(Reply::Data(question)));
    for (index, up, down) in [
        (1, "", "↓ 16 more options"),
        (13, "↑ 7 more", "↓ 10 more options"),
        (25, "↑ 16 more", ""),
    ] {
        press(&mut app, KeyCode::Home);
        for _ in 1..index {
            press(&mut app, KeyCode::Down);
        }
        let (text, hits) = render(&mut app, 80, 24);
        assert!(text.contains(&format!("option {index} of 25")), "{text}");
        let rows = text.lines().take(23).collect::<Vec<_>>().join("\n");
        assert_eq!(rows.contains("↑ "), !up.is_empty(), "{text}");
        assert_eq!(rows.contains("↓ "), !down.is_empty(), "{text}");
        assert_eq!(text.matches('▌').count(), 1, "{text}");
        for (rect, _) in hits {
            assert!(rect.right() <= 80 && rect.bottom() <= 24, "{rect:?}");
        }
    }
    press(&mut app, KeyCode::Char('+'));
    let (request, query) = app.requests.pop().unwrap();
    assert!(
        matches!(query, Query::DecisionContext { record, .. } if record["continuations"][0]["cursor"] == "context")
    );
    app.accept(
        request,
        Ok(Reply::Data(json!(
            "The final paragraph includes the tide tables."
        ))),
    );
    assert!(
        render(&mut app, 80, 24)
            .0
            .contains("The final paragraph includes the tide tables.")
    );
    press(&mut app, KeyCode::Esc);
    assert!(render(&mut app, 80, 24).0.contains("option 25 of 25"));
}

#[test]
fn answer_conflict_renders_the_other_author_choice_and_reason() {
    let mut app = ready();
    review_first_option(&mut app);
    press(&mut app, KeyCode::Enter);
    let (request, _) = take_tool(&mut app, "task_answer");
    app.accept(
        request,
        Err(super::service::ServiceError {
            code: Some(crate::error::ErrorCode::Conflict),
            message: "Question already closed".into(),
            fix: "Read the current answer.".into(),
            detail: json!({"current_revision":8}),
        }
        .into()),
    );
    let (request, args) = take_tool(&mut app, "task_show");
    assert_eq!(args["task"], "Q1");
    app.accept(
        request,
        Ok(Reply::Data(json!({
            "project":PROJECT,"id":"Q1","type":"decision","title":"Which lamp?",
            "revision":8,"resolution":"answered","options":["First","Second"],"parent":"T1",
            "answer":"Second","chosen_option":2,"reason":"Passes the fog test.",
            "answerer":{"kind":"agent","agent":"reviewer","session":"private-session"},
            "answered_at":"2026-12-16T23:59:00Z"
        }))),
    );
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let (text, _) = render_at(
            &mut app,
            width,
            height,
            "2026-12-17T00:00:00Z".parse().unwrap(),
        );
        assert!(text.contains("Your answer was not recorded."), "{text}");
        assert!(
            text.contains("reviewer answered this decision 1 min ago"),
            "{text}"
        );
        assert!(
            text.split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .contains("Your choice: “First”"),
            "{text}"
        );
        assert!(
            text.contains("Second  option 2 of 2 · by reviewer"),
            "{text}"
        );
        let answer = text
            .lines()
            .find(|line| line.contains("Answer  Second"))
            .unwrap();
        let reason = text
            .lines()
            .find(|line| line.contains("“Passes the fog test.”"))
            .unwrap();
        assert_eq!(reason.find('“'), answer.find("Second"), "{text}");
        assert!(!text.contains('▌') && !text.contains("session"), "{text}");
    }
    press(&mut app, KeyCode::Char('h'));
    let (_, args) = take_tool(&mut app, "task_history");
    assert_eq!(args["task"], "Q1");
}

#[test]
fn free_text_confirmation_has_no_selection_fill() {
    use ratatui::style::Modifier;

    let mut app = ready();
    review_first_option(&mut app);
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Char('w'));
    assert_eq!(app.top_layer(), Layer::Form);
    paste(&mut app, "Another supplier");
    let (buffer, _) = render_buffer(&mut app, 80, 24, jiff::Timestamp::UNIX_EPOCH);
    assert!(
        buffer
            .content
            .iter()
            .skip(usize::from(buffer.area.width) * 3)
            .all(|cell| !cell.modifier.contains(Modifier::REVERSED))
    );
}

#[test]
fn written_card_refusal_enter_preserves_draft() {
    let mut app = written_card(None);
    paste(&mut app, "Green");
    control(&mut app, 's');
    let (id, _) = take_tool(&mut app, "task_answer");
    app.accept(id, Err(service_failure("invalid_argument", "Moved")));
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Enter);
    assert!(app.requests.is_empty());
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("Green") && screen.contains("i details"),
        "{screen}"
    );
    let footer = footer_row(&screen);
    assert!(!footer.contains("enter"));
    assert!(footer.contains("tab next field · esc back"), "{footer}");
}

#[test]
fn written_card_reason_enter_preserves_draft() {
    let mut app = written_card(None);
    paste(&mut app, "Green");
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Cost");
    let screen = render(&mut app, 120, 40).0;
    press(&mut app, KeyCode::Enter);
    assert!(app.requests.is_empty(), "{screen}");
    control(&mut app, 's');
    assert_eq!(take_tool(&mut app, "task_answer").1["reason"], "Cost");
    assert_eq!(
        footer_row(&screen).trim(),
        "ctrl-s record answer · tab next field · esc back"
    );
}

#[test]
fn written_card_answer_lines_align() {
    let mut app = written_card(Some("Green with white\nsecond line"));
    app.loc.owner["answerer"] = json!({"kind":"owner"});
    assert_history_roles(
        &mut app,
        &[
            ("Green with white", theme::Role::Text, true),
            ("second line", theme::Role::Text, true),
            ("You", theme::Role::Needs, true),
        ],
    );
    let screen = render(&mut app, 120, 40).0;
    let mut lines = screen.lines();
    let first = lines.find(|line| line.contains("Answer  Green")).unwrap();
    assert_eq!(
        lines.next().unwrap().find("second line"),
        first.find("Green"),
        "{first}"
    );
}

#[test]
fn written_answer_submits_multiline_text_without_a_selection_fill() {
    use ratatui::style::Modifier;

    let mut app = ready();
    press(&mut app, KeyCode::Tab);
    let question = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Which supplier?",
        "resolution":"open","revision":7,"options":[]});
    respond(&mut app, json!({"items":[question]}));
    press(&mut app, KeyCode::Enter);
    respond(&mut app, question);
    assert_eq!(app.top_layer(), Layer::Form);
    paste(&mut app, "Another supplier");
    press(&mut app, KeyCode::Enter);
    paste(&mut app, "The contract is ready.");
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Lower cost");
    let (buffer, _) = render_buffer(&mut app, 80, 24, jiff::Timestamp::UNIX_EPOCH);
    assert!(
        buffer
            .content
            .iter()
            .skip(usize::from(buffer.area.width) * 3)
            .all(|cell| !cell.modifier.contains(Modifier::REVERSED))
    );
    control(&mut app, 's');
    let (_, args) = take_tool(&mut app, "task_answer");
    assert_eq!(args["answer"], "Another supplier\nThe contract is ready.");
    assert_eq!(args["reason"], "Lower cost");
}

#[test]
fn compact_project_decisions_keep_the_question_parent_root_and_asker_together() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    let question = json!({
        "project":PROJECT,"id":"TEST-Q-1","type":"decision","title":"Which method?",
        "parent":"TEST-S-2","parent_title":"Compare options",
        "root":{"id":"TEST-T-1","title":"Release"},
        "asker":{"kind":"agent","agent":"reviewer","session":"setup"},
        "created_at":"2026-12-14T08:00:00Z","status":"planned","resolution":"open",
        "options":["First"]
    });
    respond(&mut app, json!({"items":[question]}));
    assert_eq!(app.selected()["parent"], "TEST-S-2");
    assert_eq!(app.selected()["root"]["id"], "TEST-T-1");
    for width in [80, 120, 200] {
        let (screen, _) = render(&mut app, width, 24);
        for expected in ["Which method?", "Open", "PREVIEW · TEST-Q-1"] {
            assert!(
                screen.contains(expected),
                "{expected} absent at {width} columns\n{screen}"
            );
        }
    }
    press(&mut app, KeyCode::Enter);
    respond(&mut app, question);
    for width in [80, 120, 200] {
        let (screen, _) = render(&mut app, width, 24);
        for expected in [
            "Which method?",
            "Release / Compare options",
            "asked by reviewer",
        ] {
            assert!(
                screen.contains(expected),
                "{expected} absent at {width} columns\n{screen}"
            );
        }
    }
}

#[test]
fn compact_project_decisions_keep_the_question_path_and_age() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"TEST-Q-1","type":"decision","title":"Which method?","parent":"TEST-S-2","parent_title":"Compare options","root":{"id":"TEST-T-1","title":"Release"},"asker":{"kind":"agent","agent":"reviewer","session":"setup"},"created_at":"2026-12-14T08:00:00Z","status":"planned","resolution":"open"}]}),
    );
    for width in [80, 120, 160] {
        let (screen, _) = render(&mut app, width, 24);
        let row = screen
            .lines()
            .map(|l| l.split('│').next().unwrap())
            .find(|line| line.contains("Which method?"))
            .unwrap();
        assert!(row.trim_end().ends_with("Open"), "{screen}");
        assert!(!row.contains("reviewer"), "{screen}");
        if width >= 110 {
            assert!(
                screen.contains("Release / Compare options") && screen.contains("reviewer"),
                "{screen}"
            );
        }
        assert!(!screen.contains("setup"), "{screen}");
    }
}

#[test]
fn answered_decisions_footer_opens_the_card() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    press(&mut app, KeyCode::Char('v'));
    respond(&mut app, json!({"items":[]}));
    let (text, _) = render(&mut app, 80, 24);
    assert!(
        text.lines()
            .last()
            .unwrap()
            .trim_start()
            .starts_with("→/enter open ·"),
        "{text}"
    );
}

#[test]
fn answered_decisions_refresh_second_page() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('v'));
    assert!(app.loc.view == View::Inbox(app::DecisionFilter::Answered));
    check_second_page_refresh(app);
}

#[test]
fn open_decisions_refresh_second_page() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    check_second_page_refresh(app);
}

#[test]
fn all_decisions_refresh_second_page() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('v'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('v'));
    assert!(app.loc.view == View::Inbox(app::DecisionFilter::All));
    check_second_page_refresh(app);
}

#[test]
fn project_decisions_refresh_second_page() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    assert_eq!(app.loc.project.as_deref(), Some(PROJECT));
    check_second_page_refresh(app);
}

#[test]
fn cancelling_dirty_answer_review_runs_the_deferred_decision_read_once() {
    let mut app = ready();
    review_first_option(&mut app);
    let decision = app.loc.owner.clone();
    paste(&mut app, "Draft reason");
    app.retry();
    app.refresh_if_changed();
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":1}],"counts":{"attention":1,"open_decisions":1,"blocked":0}}),
        vec![],
    );
    let (_, args) = take_tool(&mut app, "task_show");
    assert_eq!(args["task"], "Q1");
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Enter);
    app.refresh_if_changed();
    let (read, args) = take_tool(&mut app, "task_show");
    assert_eq!(args["task"], "Q1");
    app.accept(read, Ok(Reply::Data(decision)));
    app.refresh_if_changed();
    assert!(app.requests.is_empty());
}

#[test]
fn escape_protects_only_a_typed_reason() {
    let mut app = ready();
    review_first_option(&mut app);
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), app::Layer::Decision);
    press(&mut app, KeyCode::Enter);
    paste(&mut app, "reason");
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), app::Layer::Discard);
    press(&mut app, KeyCode::Esc);
    assert!(render(&mut app, 120, 40).0.contains("reason"));
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.top_layer(), app::Layer::Decision);
}

#[test]
fn closed_branch_answer_is_a_refusal() {
    let mut app = ready();
    review_first_option(&mut app);
    press(&mut app, KeyCode::Enter);
    let (id, _) = take_tool(&mut app, "task_answer");
    let message = "question belongs to a closed branch";
    app.accept(id, Err(service_failure("conflict", message)));
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains(message) && app.requests.is_empty(),
        "{screen}"
    );
}

#[test]
fn recheck_stale_question_has_one_reload() {
    let mut app = ready();
    review_first_option(&mut app);
    press(&mut app, KeyCode::Enter);
    let (request, _) = take_tool(&mut app, "task_answer");
    app.accept(
        request,
        Err(super::service::ServiceError {
            code: Some(crate::error::ErrorCode::Conflict),
            message: "Question already closed".into(),
            fix: "Read the current answer.".into(),
            detail: json!({"current_revision":8}),
        }
        .into()),
    );
    let (request, args) = take_tool(&mut app, "task_show");
    assert_eq!(args["task"], "Q1");
    app.accept(
        request,
        Ok(Reply::Data(
            json!({"project":PROJECT,"id":"Q1","resolution":"open","revision":8}),
        )),
    );
    let screen = render(&mut app, 120, 40).0;
    assert_eq!(screen.matches("ctrl-r reload").count(), 1, "{screen}");
}
#[test]
fn decision_history_uses_actor_and_action() {
    let mut app = ready();
    app.set_view(View::History);
    app.loc.owner = json!({"type":"decision","id":"Q1"});
    app.rows = vec![
        json!({"type":"created","status":"planned","author":{"kind":"owner"}}),
        json!({"type":"task_reopen","previous_status":"closed","new_status":"planned","author":{"kind":"owner"}}),
    ];
    let frame = render(&mut app, 120, 40).0;
    for verb in ["asked", "reopened the decision"] {
        assert!(
            frame
                .lines()
                .any(|l| l.contains("You") && l.contains(verb) && !l.contains("Planned")),
            "{frame}"
        );
    }
}

#[test]
fn history_decision_panel_and_footer() {
    let mut app = ready();
    app.set_view(View::History);
    app.loc.owner =
        json!({"type":"decision","id":"BCN-Q-18","title":"Which lamp supplier ".repeat(10)});
    app.rows = vec![
        json!({"task_id":"BCN-Q-18","type":"created","author":{"kind":"owner"}}),
        json!({"task_id":"BCN-Q-18","type":"task_answer","author":{"agent":"reviewer"}}),
    ];
    let frame = render(&mut app, 80, 24).0;
    assert!(
        frame.lines().any(|l| l.contains("History · BCN-Q-18")),
        "{frame}"
    );
    assert_eq!(frame.matches("BCN-Q-18").count(), 1);
    assert_history_roles(
        &mut app,
        &[
            ("History", theme::Role::Text, true),
            ("reviewer", theme::Role::Accent, true),
            ("answered", theme::Role::Muted, false),
        ],
    );
    for (count, allowed) in [
        (
            2,
            "→/enter view event · i details · ↑↓ move · ←/esc back · ? keys",
        ),
        (1, "→/enter view event · i details · ←/esc back · ? keys"),
        (0, "←/esc back · ? keys"),
    ] {
        app.rows.truncate(count);
        let frame = render(&mut app, 120, 40).0;
        assert_eq!(
            frame
                .lines()
                .last()
                .unwrap()
                .trim()
                .split("  ")
                .next()
                .unwrap(),
            allowed
        );
    }
}

#[test]
fn regression_decision_detail() {
    let mut app = ready();
    app.set_view(View::History);
    app.loc.owner = json!({"type":"decision","id":"Q1"});
    app.rows =
        vec![json!({"type":"created","event_id":"E1","revision":42,"author":{"kind":"owner"}})];
    press(&mut app, KeyCode::Enter);
    let frame = render(&mut app, 120, 40).0;
    assert!(
        frame.contains("asked")
            && frame.contains("revision    r42")
            && frame.contains("Technical details"),
        "{frame}"
    );
}

#[test]
fn decision_footer_names_the_owner() {
    let mut app = ready();
    app.set_view(View::Decision);
    app.loc.owner = json!({"id":"Q1","type":"decision","title":"Which lamp?",
        "resolution":"answered","parent":"BCN-M-4","answer":"First","options":["First"]});
    for conflict in [None, Some("Second".into())] {
        app.answer_conflict = conflict;
        let screen = render(&mut app, 120, 40).0;
        let footer = footer_row(&screen);
        assert!(footer.contains("o open BCN-M-4"), "{footer}");
    }
}

#[test]
fn decision_fill_uses_available_options_width() {
    let mut app = ready();
    review_first_option(&mut app);
    press(&mut app, KeyCode::Esc);
    for width in [120, 80, 160] {
        let (buffer, _) = render_buffer(&mut app, width, 24, jiff::Timestamp::UNIX_EPOCH);
        let row = buffer
            .content
            .chunks(usize::from(width))
            .find(|row| row[3].symbol() == "▌")
            .unwrap();
        let selected = |cell: &ratatui::buffer::Cell| {
            cell.modifier.contains(ratatui::style::Modifier::REVERSED)
        };
        assert_eq!(row.iter().position(selected), Some(4));
        assert_eq!(row.iter().rposition(selected), Some(usize::from(width - 3)));
    }
}

#[test]
fn card_multiline_attribution() {
    check_card_attribution("Lamp\nLens\nRotation\nFuel\nBattery\nLog book\nRadio");
}
#[test]
fn card_multiline_wrapped() {
    check_card_attribution(&format!(
        "{}\n{}\n{}Radio",
        "Lamp ".repeat(20),
        "Lens ".repeat(20),
        "Fuel ".repeat(10)
    ));
}

#[test]
fn card_overflow() {
    let mut app = written_card(Some(&"Lamp\n".repeat(40)));
    let screen = render(&mut app, 80, 24).0;
    assert!(
        screen.lines().any(|l| l.trim() == "…") && screen.contains("written answer · by"),
        "{screen}"
    );
}

#[test]
fn answered_card_context_key() {
    let mut app = answered_options();
    let screen = render(&mut app, 120, 24).0;
    assert!(footer_row(&screen).contains("+ whole context"), "{screen}");
    press(&mut app, KeyCode::Char('+'));
    assert!(app.decision_expanded, "answered card ignored +");
    respond(&mut app, json!("Full context"));
    let screen = render(&mut app, 120, 24).0;
    assert!(footer_row(&screen).contains("+ whole context"), "{screen}");
    press(&mut app, KeyCode::Char('+'));
    assert!(!app.decision_expanded);
    let screen = render(&mut app, 120, 24).0;
    assert!(screen.contains("Lamp 12   Chosen"));
    assert!(footer_row(&screen).contains("+ whole context"), "{screen}");
}

#[test]
fn small_conflict_card_chosen_option() {
    let mut app = small_conflict_card();
    let screen = render(&mut app, 60, 20).0;
    assert!(screen.contains("Second   Chosen"), "{screen}");
}

#[test]
fn small_conflict_card_reason() {
    let mut app = small_conflict_card();
    let screen = render(&mut app, 60, 14).0;
    assert!(
        screen
            .lines()
            .any(|line| line.contains("“Passes") && line.trim_end().ends_with('…')),
        "{screen}"
    );
}

#[test]
fn small_confirmation_card_reason_input() {
    let mut app = ready();
    review_first_option(&mut app);
    paste(&mut app, "Fog test");
    let screen = render(&mut app, 60, 14).0;
    assert!(
        screen.contains("Record “First”") && screen.contains("Fog test"),
        "{screen}"
    );
}

#[test]
fn card_short_conflict() {
    let mut app = written_card(Some("Radio"));
    app.answer_conflict = Some("Lamp\n".repeat(40));
    app.loc.owner["answered_at"] = json!("2026-12-17T12:00:00Z");
    app.loc.owner["answerer"] = json!({"kind":"owner"});
    app.loc.owner["desc"] = json!("First\nSecond\nThird");
    app.loc.owner["title"] = json!("Which\nsupplier?");
    app.deferred = Some("Changed while editing".into());
    for height in [19, 20, 18] {
        let screen = render(&mut app, 60, height).0;
        assert_eq!(
            screen.matches('“').count(),
            screen.matches('”').count(),
            "{screen}"
        );
        assert!(screen.contains("Answer  Radio"), "{screen}");
    }
}

#[test]
fn card_short_answer() {
    let mut app = written_card(Some("Radio\nLamp\nLens"));
    app.loc.owner["answered_at"] = json!("2026-12-17T12:00:00Z");
    app.loc.owner["desc"] = json!("First\nSecond\nThird");
    app.loc.owner["title"] = json!("Which\nsupplier?");
    app.deferred = Some("Changed while editing\nReview changes".into());
    for height in [17, 18] {
        let screen = render(&mut app, 60, height).0;
        assert!(screen.contains("Answer  Radio…"), "{screen}");
    }
}

#[test]
fn card_long_answer_reserves_reason_and_options() {
    let mut app = written_card(Some(&"Lamp\n".repeat(40)));
    app.loc.owner["reason"] = json!("Necessary for night work");
    app.loc.owner["options"] = json!(["Radio", "Lamp"]);
    let screen = render(&mut app, 80, 24).0;
    assert!(screen.contains("Necessary for night work"), "{screen}");
    assert!(
        screen.contains("Options") && screen.contains("Radio"),
        "{screen}"
    );
}

#[test]
fn card_conflict_overflow() {
    let mut app = written_card(Some("Radio"));
    app.answer_conflict = Some("Lamp\n".repeat(40));
    let screen = render(&mut app, 80, 24).0;
    assert!(
        screen.contains("…”.") && screen.contains("Answer  Radio"),
        "{screen}"
    );
}

#[test]
fn long_option_bounds() {
    let mut app = ready();
    review_first_option(&mut app);
    press(&mut app, KeyCode::Esc);
    app.loc.owner["options"][0] = json!("Lamp".repeat(30));
    let (screen, hits) = render(&mut app, 120, 40);
    let row = screen.lines().find(|l| l.contains("Recommended")).unwrap();
    let rect = hits
        .iter()
        .find(|(_, h)| matches!(h, Hit::Open(0)))
        .unwrap()
        .0;
    assert_eq!(
        (row.trim_end().chars().count(), rect.x, rect.right()),
        (118, 3, 118),
        "{row}"
    );
    assert!(row.contains("…   Recommended"));
}

#[test]
fn answered_refresh_keeps_up_presses() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('v'));
    assert!(app.loc.view == View::Inbox(app::DecisionFilter::Answered));
    check_refresh_keeps_up_presses(app, "id");
}

#[test]
fn answered_decision_omits_empty_context() {
    let mut app = written_card(Some("Lamp"));
    assert!(!render(&mut app, 120, 40).0.contains("No context."));
}

#[test]
fn answered_refresh_tracks_identity_across_three_pages() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('v'));
    let page = |n| {
        json!({"items":[{"project":PROJECT,"id":format!("Q{n}"),"resolution":"answered",
            "answered_at":format!("2026-12-17T12:00:0{n}Z")}],"next_cursor":(n < 3).then_some("more")})
    };
    for n in 1..=3 {
        if n > 1 {
            press(&mut app, KeyCode::Char(']'));
        }
        respond(&mut app, page(n));
    }
    app.select_row(1);
    assert_eq!(app.selected()["id"], "Q2");
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(&mut app, page(1));
    respond(&mut app, page(2));
    assert_eq!(app.selected()["id"], "Q2");
    respond(&mut app, page(3));
    assert_eq!(app.selected()["id"], "Q2");
}

#[test]
fn inbox_refresh_enter_opens_visible_row() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    let page = |id, next| json!({"items":[{"project":PROJECT,"type":"decision","id":id,"resolution":"open"}],"next_cursor":next});
    respond(&mut app, page("Q1", Some("more")));
    press(&mut app, KeyCode::Char(']'));
    respond(&mut app, page("Q2", None));
    app.select_row(1);
    let selected = app.selected();
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(&mut app, page("Q1", Some("more")));
    assert!(app.loc.index < app.rows.len());
    render(&mut app, 80, 24);
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.loc.owner["id"], "Q2");
    respond(&mut app, selected.clone());
    press(&mut app, KeyCode::Esc);
    respond(&mut app, page("Q1", Some("more")));

    respond(&mut app, page("Q2", None));
    respond(&mut app, page("Q2", None));
    assert_eq!(app.rows.len(), 2);
    assert_eq!(app.selected(), selected);
}

#[test]
fn decision_task_budget_owner() {
    let mut app = written_card(Some("Lamp"));
    app.loc.owner["parent"] = json!("S1");
    press(&mut app, KeyCode::Char('o'));
    let data = json!({"record":{"id":"S1","title":"Lens","project":PROJECT,"parent":"M1","root":{"id":"T1"}},"flow":{"state":"running","budget":{"cap":8,"used":4,"open":1}},"page":{"items":[]}});
    respond(&mut app, data.clone());
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Flow))
        .unwrap();
    respond(&mut app, data);
    let screen = render(&mut app, 120, 40).0;
    assert!(screen.contains("o open T1"), "{screen}");
    press(&mut app, KeyCode::Char('o'));
    let (_, Query::Task { id, .. }) = app.requests.pop().unwrap() else {
        panic!()
    };
    assert_eq!(id, "T1");
}

#[test]
fn regression_answer_with_no_space() {
    let mut app = compact_card(&"Z".repeat(45));
    app.deferred = Some("Changed while editing\nReview changes".into());
    let screen = render(&mut app, 60, 14).0;
    assert!(
        !footer_row(&screen).contains("ZZ"),
        "answer leaked into footer\n{screen}"
    );
}

#[test]
fn regression_options_require_a_row() {
    let mut app = compact_card("Radio\nLamp");
    let screen = render(&mut app, 60, 20).0;
    assert!(
        !screen.contains("Options") || screen.contains("First option"),
        "orphan Options\n{screen}"
    );
}

#[test]
fn regression_attribution_before_extra_reason_rows() {
    let mut app = compact_card("Radio\nLamp");
    app.deferred = Some("Changed while editing\nReview changes".into());
    let screen = render(&mut app, 60, 20).0;
    assert!(
        screen.contains("12:00") && screen.contains("One"),
        "missing attribution or reason\n{screen}"
    );
}

#[test]
fn card_fitting_context() {
    for mut app in [small_conflict_card(), answered_options(), crowded_card()] {
        app.loc.owner["desc"] = json!("Compare delivery times.");
        app.loc.owner["parent"] = json!("BCN-T-3");
        let screen = render(&mut app, 160, 40).0;
        let footer = footer_row(&screen).trim();
        assert!(!screen.contains("whole context"), "{screen}");
        if app.loc.owner["resolution"] == "answered" {
            assert_eq!(
                footer,
                "R reopen · h history · o open BCN-T-3 · ←/esc back · a actions · ? keys"
            );
        } else {
            assert!(
                footer.starts_with(
                    "→/enter choose · ↑↓ move · w write an answer · h history · ←/esc back · a actions · ? keys"
                ),
                "{footer}"
            );
            assert!(footer.ends_with("option 1 of 12"), "{footer}");
        }
        press(&mut app, KeyCode::Char('+'));
        assert!(!app.decision_expanded);
        app.loc.owner["desc"] = json!("Line\n".repeat(6));
        let screen = render(&mut app, 160, 40).0;
        assert!(screen.contains("… + whole context"), "{screen}");
        assert!(footer_row(&screen).contains("+ whole context"));
        press(&mut app, KeyCode::Char('+'));
        assert!(app.decision_expanded);
    }
}

#[test]
fn card_narrow_asker() {
    let mut app = crowded_card();
    app.loc.owner["id"] = json!("BCN-D-3");
    app.loc.owner["asker"] = json!({"kind":"agent","agent":"tide-reviewer"});
    let screen = render(&mut app, 28, 10).0;
    assert!(screen.contains("asked by tide-…"), "{screen}");
}

#[test]
fn card_narrow_markers() {
    let mut app = answered_options();
    app.loc.owner["answerer"] = json!({"kind":"owner"});
    app.loc.owner["reason"] = json!("Fog");
    app.loc.owner["options"] = json!(vec!["Lamp"; 25]);
    for index in [0, 14] {
        app.scroll = index;
        let screen = render(&mut app, 28, 10).0;
        assert!(
            screen
                .lines()
                .any(|line| line.contains("Options") && line.trim_end().ends_with('…')),
            "{screen}"
        );
    }
}

#[test]
fn card_single_remaining_option() {
    let mut app = small_conflict_card();
    app.loc.owner["answer"] = json!("First");
    app.loc.owner["chosen_option"] = json!(1);
    app.loc.owner["answered_at"] = Value::Null;
    app.scroll = 0;
    let screen = render(&mut app, 60, 10).0;
    assert!(
        screen
            .lines()
            .any(|line| line.trim_end().ends_with("↓ 1 more option")),
        "{screen}"
    );
}

#[test]
fn card_initial_option_capacity() {
    for count in [6, 12] {
        let mut app = crowded_card();
        app.loc.owner["title"] = json!("Which lamp?");
        app.loc.owner["desc"] = json!("Compare delivery times.");
        app.loc.owner["options"]
            .as_array_mut()
            .unwrap()
            .truncate(count);
        app.rows.truncate(count);
        let first = render(&mut app, 60, 14).0;
        press(&mut app, KeyCode::Down);
        let next = render(&mut app, 60, 14).0;
        assert_eq!(
            first.matches("Lamp ").count(),
            next.matches("Lamp ").count(),
            "{first}\n{next}"
        );
        assert!(first.contains("Lamp 5"), "{first}");
    }
}

#[test]
fn card_narrow_conflict_attribution() {
    let mut app = small_conflict_card();
    app.loc.owner["options"] = json!(["First", "B", "C", "D", "E", "F"]);
    app.loc.owner["chosen_option"] = json!(1);
    app.loc.owner["answer"] = json!("First");
    app.loc.owner["answerer"]["agent"] = json!("lighthouse-reviewer");
    for height in 9..=11 {
        let screen = render(&mut app, 28, height).0;
        assert!(screen.contains("by lighthouse-r…"), "{screen}");
    }
}

#[test]
fn card_narrow_write() {
    let mut app = crowded_card();
    for width in 28..=32 {
        let screen = render(&mut app, width, 40).0;
        assert!(
            screen
                .lines()
                .any(|row| row.contains("w  Write") && row.trim_end().ends_with('…')),
            "{screen}"
        );
    }
}

#[test]
fn card_narrow_conflict() {
    let mut app = small_conflict_card();
    let screen = render(&mut app, 28, 10).0;
    assert!(
        screen.lines().nth(7).unwrap().trim_end().ends_with('…'),
        "{screen}"
    );
    assert!(
        screen.contains("Your choice: “First”") && screen.contains("Second   Chosen +1"),
        "{screen}"
    );
}

#[test]
fn crowded_conflict_choice() {
    let mut app = small_conflict_card();
    app.loc.owner["title"] = json!("Which lamp\nfor the pier?");
    app.loc.owner["desc"] = json!("Light ".repeat(50));
    app.loc.owner["options"] = json!(vec!["Bright lamp ".repeat(6); 6]);
    app.loc.owner["answer"] = app.loc.owner["options"][1].clone();
    app.loc.owner["reason"] = json!("Visibility in fog. ".repeat(8));
    let screen = render(&mut app, 60, 20).0;
    assert!(
        screen.contains("Your choice: “First”") && screen.contains("Chosen"),
        "{screen}"
    );
}

#[test]
fn crowded_open_option() {
    let mut app = crowded_card();
    let screen = render(&mut app, 60, 14).0;
    assert!(
        screen.contains("Lamp 1 ")
            && screen.contains("more options")
            && screen.contains("option 1 of 12"),
        "{screen}"
    );
}

#[test]
fn crowded_confirm_input() {
    let mut app = crowded_card();
    press(&mut app, KeyCode::Enter);
    paste(&mut app, "Fog test");
    let screen = render(&mut app, 60, 14).0;
    assert!(
        screen.contains("Record “Lamp 1”")
            && screen.contains("Fog test")
            && screen.contains("more options"),
        "{screen}"
    );
}

#[test]
fn crowded_confirm_marker() {
    let mut app = crowded_card();
    press(&mut app, KeyCode::Enter);
    let screen = render(&mut app, 60, 20).0;
    assert!(screen.contains("more options"), "{screen}");
    let first = screen.lines().nth(1).unwrap();
    assert!(
        screen.contains("asked by") && !first.contains('─'),
        "{first}"
    );
}

#[test]
fn crowded_answered_options() {
    let mut app = crowded_card();
    app.loc.owner["resolution"] = json!("answered");
    app.loc.owner["chosen_option"] = json!(1);
    app.loc.owner["answer"] = json!("Lamp 1");
    app.loc.owner["reason"] = json!("Fog test");
    let screen = render(&mut app, 60, 14).0;
    assert!(
        screen.contains("Options") && screen.contains("Chosen") && screen.contains("more options"),
        "{screen}"
    );
}

#[test]
fn answered_after_history() {
    let mut app = answered_options();
    let question = app.loc.owner.clone();
    press(&mut app, KeyCode::Char('h'));
    respond(&mut app, json!({"events":[]}));
    press(&mut app, KeyCode::Esc);
    respond(&mut app, question);
    assert!(render(&mut app, 60, 14).0.contains("Lamp 12   Chosen"));
}

#[test]
fn answered_end() {
    let mut app = answered_options();
    render(&mut app, 60, 14);
    press(&mut app, KeyCode::End);
    let last = app.last_option_offset;
    assert_eq!(app.scroll, last);
    press(&mut app, KeyCode::Up);
    assert_eq!(app.scroll, last - 1);
    for _ in 0..8 {
        press(&mut app, KeyCode::Down);
    }
    press(&mut app, KeyCode::PageUp);
    assert_eq!(app.scroll, last.saturating_sub(app.visible_options as u16));
}

#[test]
fn single_option_row() {
    let mut app = small_conflict_card();
    app.loc.owner["answered_at"] = Value::Null;
    app.loc.owner["reason"] = Value::Null;
    app.loc.owner["answerer"] = json!({"kind":"owner"});
    let screen = render(&mut app, 28, 10).0;
    assert!(
        screen.contains("Chosen") && screen.contains("+1"),
        "{screen}"
    );
    app.loc.owner["options"][1] = json!("A long chosen option that needs truncation");
    let screen = render(&mut app, 28, 10).0;
    assert!(screen.contains("Chosen +1"), "{screen}");
}

#[test]
fn crowded_chosen_after_context() {
    let mut app = answered_options();
    assert!(app.rows.is_empty());
    render(&mut app, 60, 20);
    press(&mut app, KeyCode::Char('+'));
    assert!(app.decision_expanded, "answered card ignored +");
    assert_eq!(app.scroll, 0);
    respond(&mut app, json!("Full context"));
    press(&mut app, KeyCode::Char('+'));
    assert!(!app.decision_expanded);
    let screen = render(&mut app, 60, 20).0;
    assert!(screen.contains("Lamp 12   Chosen"), "{screen}");
}

#[test]
fn confirm_context_uses_full_width() {
    let mut app = crowded_card();
    app.loc.owner["desc"] = json!("Compare delivery times. More details");
    press(&mut app, KeyCode::Enter);
    let screen = render(&mut app, 28, 10).0;
    assert!(screen.contains("Compare delivery times.…"), "{screen}");
}

#[test]
fn written_answer_context_uses_full_width() {
    let mut app = crowded_card();
    app.loc.owner["desc"] = json!("First line\nCompare delivery times. More details");
    press(&mut app, KeyCode::Char('w'));
    assert_eq!(app.top_layer(), Layer::Form);
    let screen = render(&mut app, 28, 24).0;
    assert!(!screen.contains("whole context"), "{screen}");
    assert!(screen.contains("Compare delivery times.…"), "{screen}");
}

#[test]
fn crowded_confirm_single_context_row() {
    let mut app = crowded_card();
    press(&mut app, KeyCode::Enter);
    paste(&mut app, "Fog test");
    press(&mut app, KeyCode::Char('+'));
    for height in [10, 40] {
        let screen = render(&mut app, 60, height).0;
        assert!(
            screen.contains("First line") && screen.contains("Fog test+"),
            "{screen}"
        );
        assert!(!screen.contains("whole context"), "{screen}");
        let context = screen
            .split_once("First line")
            .unwrap()
            .1
            .split_once("Options")
            .unwrap()
            .0;
        assert!(context.contains('…'), "{screen}");
    }
}

#[test]
fn regression_answered_offsets() {
    for conflict in [false, true] {
        let mut app = answered_options();
        if conflict {
            app.answer_conflict = Some("Other".into());
        }
        let first = |app: &mut App| {
            render(app, 60, 18)
                .0
                .lines()
                .skip(3)
                .find_map(|l| l.split_whitespace().next()?.parse::<u16>().ok())
                .unwrap()
        };
        assert!(render(&mut app, 60, 18).0.contains("Lamp 12   Chosen"));
        press(&mut app, KeyCode::Home);
        assert_eq!(first(&mut app), 1);
        press(&mut app, KeyCode::Down);
        assert_eq!(first(&mut app), 2);
        press(&mut app, KeyCode::End);
        let last = first(&mut app);
        assert_eq!(app.scroll, last - 1);
        press(&mut app, KeyCode::Up);
        assert_eq!(first(&mut app), last - 1);
    }
}

#[test]
fn regression_option_pages() {
    let mut app = crowded_card();
    for key in [
        KeyCode::PageDown,
        KeyCode::PageDown,
        KeyCode::PageUp,
        KeyCode::PageUp,
    ] {
        let count = render(&mut app, 60, 16)
            .1
            .iter()
            .filter(|(_, h)| matches!(h, Hit::Open(_)))
            .count();
        assert!(count > 0);
        let expected = if key == KeyCode::PageDown {
            (app.loc.index + count).min(11)
        } else {
            app.loc.index.saturating_sub(count)
        };
        press(&mut app, key);
        assert_eq!(app.loc.index, expected);
    }
}

#[test]
fn regression_short_written_answer() {
    let mut app = crowded_card();
    app.loc.owner["desc"] = json!("context ".repeat(100));
    press(&mut app, KeyCode::Char('w'));
    paste(&mut app, "draft");
    for w in [28, 40, 60] {
        for h in 9..=12 {
            let screen = render(&mut app, w, h).0;
            assert!(
                screen.contains("Written answer")
                    && screen.contains("draft▏")
                    && screen.contains("Reason"),
                "{screen}"
            );
            if screen.contains("context") {
                assert!(
                    screen
                        .lines()
                        .any(|line| line.contains("context") && line.contains('…')),
                    "{screen}"
                );
            }
        }
    }
}

#[test]
fn regression_multiline_cursor() {
    let mut app = written_card(None);
    paste(&mut app, "first\nsecond\nthird\nfourth\nlast");
    let screen = render(&mut app, 60, 20).0;
    assert!(
        screen.contains("last") && !screen.contains("first"),
        "{screen}"
    );
    paste(&mut app, &format!("{}end", "word ".repeat(60)));
    assert!(render(&mut app, 60, 20).0.contains("end"));
}

#[test]
fn regression_review_notices() {
    for (w, h) in [(60, 20), (80, 24)] {
        let mut app = crowded_card();
        press(&mut app, KeyCode::Enter);
        paste(&mut app, "justification");
        app.deferred = Some("The question changed. Your draft is kept.".into());
        for notice in ["The question changed.", "Discard changes?"] {
            let screen = render(&mut app, w, h).0;
            assert!(
                screen.contains(notice) && screen.contains("justification"),
                "{screen}"
            );
            press(&mut app, KeyCode::Esc);
        }
    }
}

#[test]
fn project_decision_segments_preserve_scope() {
    let mut app = ready();
    app.project(PROJECT.into());
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('2'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('v'));
    assert!(app.loc.view == View::Inbox(app::DecisionFilter::Answered));
    respond(&mut app, json!({"items":[]}));
    assert_eq!(app.loc.project.as_deref(), Some(PROJECT));
    let screen = render(&mut app, 120, 40).0;
    assert!(footer_row(&screen).contains("next segment"));
    key(
        &mut app,
        KeyEvent::new(KeyCode::Char('V'), KeyModifiers::SHIFT),
    )
    .unwrap();
    assert!(app.loc.view == View::Inbox(app::DecisionFilter::Open));
    press(&mut app, KeyCode::Char('?'));
    assert!(
        render(&mut app, 120, 40)
            .0
            .contains("next / previous segment")
    );
}

#[test]
fn regression_cursor_in_wrapped_word() {
    let mut app = written_card(None);
    paste(&mut app, "first\nsecond\n");
    paste(&mut app, &format!("{} abcdefghijkl", "x".repeat(49)));
    for _ in 0..10 {
        press(&mut app, KeyCode::Left);
    }
    let screen = render(&mut app, 60, 20).0;
    assert!(screen.contains("ab▏cd"), "{screen}");
    press(&mut app, KeyCode::Home);
    assert!(render(&mut app, 60, 20).0.contains("▏first"));
}

#[test]
fn inbox_group_headings() {
    let mut app = ready();
    for (key, ids, more, heading) in [
        ('2', &["Q1"][..], false, "Alpha · 1 open · oldest first"),
        (
            'v',
            &["Q1"],
            true,
            "Alpha · 1 answered · more pages available",
        ),
        (
            ']',
            &["Q2"],
            false,
            "Alpha · 2 answered · newest answer first",
        ),
        ('v', &["Q1", "Q2"], false, "Alpha · 2 decisions"),
    ] {
        press(&mut app, KeyCode::Char(key));
        let items = ids
            .iter()
            .map(|id| json!({"project":PROJECT,"id":id}))
            .collect::<Vec<_>>();
        respond(
            &mut app,
            json!({"items":items,"next_cursor":more.then_some("more")}),
        );
        let screen = render(&mut app, 120, 40).0;
        assert!(screen.contains(&format!("── {heading} ──")), "{screen}");
    }
}

#[test]
fn answered_order_hint_requires_last_page() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    respond(&mut app, json!({"items":[],"next_cursor":null}));
    press(&mut app, KeyCode::Char('v'));
    for n in 1..=2 {
        if n == 2 {
            press(&mut app, KeyCode::Char(']'));
        }
        respond(
            &mut app,
            json!({"items":[{"project":PROJECT,"id":format!("Q{n}"),"resolution":"answered","answered_at":format!("2026-12-17T12:00:0{n}Z")}],"next_cursor":(n==1).then_some("more")}),
        );
        let screen = render(&mut app, 120, 40).0;
        let heading = screen.as_str();
        assert_eq!(heading.contains("newest answer first"), n == 2);
        assert_eq!(heading.contains("more pages available"), n == 1);
    }
}

#[test]
fn answered_pages_use_visible_options() {
    let mut app = answered_options();
    render(&mut app, 60, 14);
    for (key, sign) in [(KeyCode::PageUp, -1), (KeyCode::PageDown, 1)] {
        let expected = app
            .scroll
            .saturating_add_signed(sign * app.visible_options as i16)
            .min(app.last_option_offset);
        press(&mut app, key);
        assert_eq!(app.scroll, expected);
        render(&mut app, 60, 14);
    }
}

#[test]
fn answered_resize_reveals_chosen_option() {
    let mut app = answered_options();
    for height in [40, 18, 14] {
        assert!(
            render(&mut app, 60, height).0.contains("Lamp 12   Chosen"),
            "height {height}"
        );
    }
}

#[test]
fn review_fills_option_window_before_gaps() {
    let mut app = crowded_card();
    let options = (1..=25).map(|n| format!("Lamp {n}")).collect::<Vec<_>>();
    app.loc.owner["options"] = json!(options);
    app.rows = options
        .iter()
        .enumerate()
        .map(|(i, title)| json!({"option":i,"title":title}))
        .collect();
    app.loc.index = 12;
    press(&mut app, KeyCode::Enter);
    for height in 18..=50 {
        let screen = render(&mut app, 80, height).0;
        assert!(screen.contains("Record “Lamp 13”"), "{screen}");
        if app.visible_options < 25 {
            let gaps = screen
                .lines()
                .skip(1)
                .take_while(|l| !l.contains("Record “"))
                .filter(|l| l.trim().is_empty())
                .count();
            assert_eq!(gaps, 0, "{screen}");
        }
    }
}

#[test]
fn decision_history_inline_details() {
    let mut app = ready();
    app.set_view(View::History);
    app.loc.owner = json!({"id":"Q1","type":"decision","title":"Which light?"});
    app.rows = vec![json!({"type":"created","recorded_at":"2026-01-01T00:00:00Z","event_id":"E1"})];
    for (w, h) in [(80, 24), (120, 40), (160, 40)] {
        let frame = render(&mut app, w, h).0;
        assert!(
            frame.contains("History · Q1")
                && frame.contains("Which light?")
                && !frame.contains("All tasks")
                && !frame.contains("Technical details")
        );
        press(&mut app, KeyCode::Char('i'));
        let frame = render(&mut app, w, h).0;
        assert!(
            frame.contains("2026-01-01 00:00:00 · 2026-01-01T00:00:00Z")
                && frame.contains("Event E1 · r—"),
            "{frame}"
        );
        press(&mut app, KeyCode::Char('i'));
    }
    app.rows = vec![json!({"type":"task_reopen","revision":2,"reason":"Needs review"})];
    let frame = render(&mut app, 120, 40).0;
    assert!(
        frame
            .lines()
            .any(|line| line.starts_with("     Needs review")),
        "{frame}"
    );
    press(&mut app, KeyCode::Char('i'));
    let frame = render(&mut app, 120, 40).0;
    assert!(
        frame.contains("Revision r2") && !frame.contains("Event —"),
        "{frame}"
    );
}

#[test]
fn project_decisions_restore_answered_segment() {
    let mut app = ready();
    for code in [
        KeyCode::Char('2'),
        KeyCode::Char('v'),
        KeyCode::Char('3'),
        KeyCode::Char('2'),
    ] {
        press(&mut app, code);
        respond(&mut app, json!({"items":[]}));
    }
    assert!(app.loc.view == View::Inbox(app::DecisionFilter::Answered));
}

#[test]
fn live_offline_answer() {
    let mut app = written_card(None);
    paste(&mut app, "Green");
    control(&mut app, 's');
    let (id, _) = take_tool(&mut app, "task_answer");
    app.changed(changes::Update::Offline("Disconnected".into()));
    app.accept(id, Err(service::Unreachable.into()));
    let small = render(&mut app, 28, 9).0;
    assert!(
        small.contains("answer not saved") && small.contains("Green"),
        "{small}"
    );
    for (w, h) in [(120, 40), (80, 24), (80, 16), (80, 13)] {
        let s = render(&mut app, w, h).0;
        assert!(
            s.contains("Green")
                && s.contains("Ori did not record the answer.")
                && s.matches("Ori daemon is not reachable").count() == 2,
            "{s}"
        );
    }
}

#[test]
fn live_selected_option() {
    let mut app = ready();
    review_first_option(&mut app);
    let frame = render(&mut app, 120, 40).0;
    let (y, line) = frame
        .lines()
        .enumerate()
        .find(|(_, l)| l.contains("✓ selected"))
        .unwrap();
    for theme in THEMES {
        let (buffer, _) =
            render_buffer_with_theme(&mut app, 120, 40, jiff::Timestamp::UNIX_EPOCH, theme);
        for label in ["First", "✓ selected"] {
            let x = line[..line.find(label).unwrap()].chars().count();
            let cell = &buffer[(x as u16, y as u16)];
            assert!(cell.modifier.contains(ratatui::style::Modifier::BOLD));
            if let Some(accent) = theme.palette().style(theme::Role::Accent).fg {
                assert_eq!(cell.fg, accent);
            }
        }
    }
}

#[test]
fn quick_decision_cancel_and_reopen_confirm_before_submitting() {
    let mut app = ready();
    let mut decision = json!({"id":"Q1","type":"decision","project":PROJECT,"resolution":"open","revision":4,"title":"Choose","options":["One","Two"]});
    press(&mut app, KeyCode::Char('2'));
    respond(&mut app, json!({"items":[decision.clone()]}));
    press(&mut app, KeyCode::Char('w'));
    respond(&mut app, decision.clone());
    assert!(matches!(&app.mode, Mode::Form(f) if f.kind==FormKind::Answer));
    assert!(app.requests.is_empty());
    press(&mut app, KeyCode::Esc);
    assert!(matches!(app.loc.view, View::Inbox(_)));
    app.requests.clear();
    decision["resolution"] = json!("answered");
    decision["answer"] = json!("Two");
    app.rows = vec![decision.clone()];
    app.open().unwrap();
    respond(&mut app, decision);
    press(&mut app, KeyCode::Char('R'));
    let screen = render(&mut app, 80, 24).0;
    assert!(screen.contains("Reopen Q1?"), "{screen}");
    assert!(
        screen.contains("The recorded answer stays in the history."),
        "{screen}"
    );
    assert!(app.requests.is_empty());
    control(&mut app, 's');
    let (_, args) = take_tool(&mut app, "task_reopen");
    assert_eq!(args["task"], "Q1");
    assert_eq!(args["project"], PROJECT);
    assert_eq!(args["if_revision"], 4);
}

#[test]
fn preview_keeps_decision_options_and_overflow_visible_after_long_context() {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let options = (1..=12).map(|n| format!("Choice {n}")).collect::<Vec<_>>();
    let row = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Choose method","resolution":"open","desc":"Detailed context ".repeat(150),"options":options});
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":1}],"counts":{"attention":1,"open_decisions":1,"blocked":0},"decisions_open":[row]}),
        vec![],
    );
    let screen = render(&mut app, 120, 36).0;
    assert!(
        screen.contains("Choice 1") && screen.contains("more options"),
        "{screen}"
    );
}

#[test]
fn decision_summary_and_options_use_inspector_width() {
    let mut app = written_card(Some("Northlight"));
    app.loc.owner["desc"] = "The replacement lamp must be visible in fog".into();
    let (screen, _) = render(&mut app, 160, 48);
    let lines = screen.lines().collect::<Vec<_>>();
    let title = lines
        .iter()
        .find(|line| line.contains("Which supplier?"))
        .unwrap();
    assert!(
        title.contains('│') && title.trim_end().ends_with('│'),
        "{screen}"
    );
    assert!(title.chars().count() >= 156, "{screen}");
}

mod decision_project_order {
    use super::*;

    fn order(view: app::DecisionFilter, projects: &[&str]) -> Vec<(String, Vec<usize>)> {
        let mut app = ready();
        app.projects = vec![
            "/work/Alpha".into(),
            "/work/Beta".into(),
            "/work/Gamma".into(),
        ];
        app.loc.project = None;
        app.set_view(View::Inbox(view));
        let rows: Vec<Value> = projects
            .iter()
            .map(|project| json!({"project":project}))
            .collect();
        app.grouped_decisions(&rows)
            .into_iter()
            .map(|(project, indices)| (project.to_owned(), indices))
            .collect()
    }

    #[test]
    fn open_decisions_follow_the_project_tab_order() {
        let groups = order(
            app::DecisionFilter::Open,
            &["/work/Gamma", "/work/Beta", "/work/Alpha", "/work/Beta"],
        );
        assert_eq!(
            groups,
            [
                ("/work/Alpha".to_owned(), vec![2]),
                ("/work/Beta".to_owned(), vec![1, 3]),
                ("/work/Gamma".to_owned(), vec![0]),
            ]
        );
    }

    #[test]
    fn answered_decisions_group_by_project_in_tab_order_keeping_server_order() {
        let groups = order(
            app::DecisionFilter::Answered,
            &["/work/Beta", "/work/Alpha", "/work/Beta"],
        );
        assert_eq!(
            groups,
            [
                ("/work/Alpha".to_owned(), vec![1]),
                ("/work/Beta".to_owned(), vec![0, 2]),
            ]
        );
    }
}

mod server_decision_order {
    use super::*;

    #[test]
    fn decisions_keep_the_order_the_server_returned() {
        for (filter, rows) in [
            (
                app::DecisionFilter::Answered,
                vec![
                    json!({"project":PROJECT,"id":"Q1","resolution":"answered","answered_at":"2026-01-01T00:00:00Z"}),
                    json!({"project":PROJECT,"id":"Q2","resolution":"answered","answered_at":"2026-01-03T00:00:00Z"}),
                    json!({"project":PROJECT,"id":"Q3","resolution":"answered","answered_at":"2026-01-02T00:00:00Z"}),
                ],
            ),
            (
                app::DecisionFilter::Open,
                vec![
                    json!({"project":PROJECT,"id":"Q1","resolution":"open","created_at":"2026-01-03T00:00:00Z"}),
                    json!({"project":PROJECT,"id":"Q2","resolution":"open","created_at":"2026-01-01T00:00:00Z"}),
                ],
            ),
        ] {
            let mut app = ready();
            app.set_view(View::Inbox(filter));
            app.load(false);
            let expected: Vec<Value> = rows.iter().map(|row| row["id"].clone()).collect();
            respond(&mut app, json!({"items":rows}));
            let ids: Vec<Value> = app.rows.iter().map(|row| row["id"].clone()).collect();
            assert_eq!(ids, expected);
        }
    }
}

mod decision_rows {
    use super::*;

    fn question(id: &str, resolution: &str) -> Value {
        json!({"project":PROJECT,"id":id,"type":"decision","title":"Which supplier?",
            "resolution":resolution,"status":if resolution == "open" { "planned" } else { "closed" },
            "revision":7,"options":["First","Second"],"created_at":"2026-12-16T23:59:00Z"})
    }

    #[test]
    fn rows_read_with_capitalised_status_and_the_heading_agrees_in_number() {
        let mut app = ready();
        press(&mut app, KeyCode::Char('2'));
        respond(&mut app, json!({"items":[question("ALP-Q-1", "open")]}));
        let open = render(&mut app, 120, 36).0;
        let row = open
            .lines()
            .find(|l| l.contains("ALP-Q-1 Which"))
            .unwrap_or_else(|| panic!("{open}"));
        let left = row.split('│').next().unwrap().trim_end();
        assert!(left.ends_with("Open"), "{open}");
        press(&mut app, KeyCode::Char('v'));
        respond(&mut app, json!({"items":[question("ALP-Q-2", "answered")]}));
        press(&mut app, KeyCode::Char('v'));
        respond(&mut app, json!({"items":[question("ALP-Q-1", "open")]}));
        let all = render(&mut app, 120, 36).0;
        assert!(
            all.contains("1 decision ") || all.contains("1 decision ─"),
            "{all}"
        );
        assert!(!all.contains("1 decisions"), "{all}");
    }
}

#[test]
fn tags_on_short_decision_cards_leave_context_and_scroll_every_label() {
    let mut app = answered_options();
    let tags = (0..16)
        .map(|i| format!("{i:02}{}", "a".repeat(46)))
        .collect::<Vec<_>>();
    app.loc.owner["tags"] = json!(tags);
    app.loc.owner["desc"] = json!("Read this context");
    let card = render(&mut app, 80, 18).0;
    assert!(
        card.contains("Read this context") && card.contains("whole context"),
        "{card}"
    );
    press(&mut app, KeyCode::Char('+'));
    assert!(app.decision_expanded);
    respond(&mut app, json!("Read this context"));
    let mut seen = render(&mut app, 80, 18).0;
    for _ in 0..20 {
        press(&mut app, KeyCode::Down);
        seen.push_str(&render(&mut app, 80, 18).0);
    }
    assert!(seen.contains("Read this context"));
    for tag in tags {
        assert!(seen.contains(&tag), "missing {tag}");
    }
}

#[test]
fn decision_reader_tags_have_a_muted_label_and_prefix() {
    use super::task_tests::{assert_tag_roles, cell_colors};
    let mut app = answered_options();
    app.loc.owner["tags"] = json!(["api", "auth"]);
    app.loc.owner["desc"] = json!("Line\n".repeat(40));
    let check = |app: &mut App| {
        assert_tag_roles(app, 120, 36, &["#api", "#auth"]);
        let theme = theme::Theme::Light;
        let buffer = render_buffer_with_theme(app, 120, 36, jiff::Timestamp::UNIX_EPOCH, theme).0;
        let muted = theme.palette().style(theme::Role::Muted).fg.unwrap();
        assert_eq!(cell_colors(&buffer, "Tags"), vec![muted; 4]);
    };
    check(&mut app);
    press(&mut app, KeyCode::Char('+'));
    assert!(app.decision_expanded);
    respond(&mut app, json!("Read this context"));
    check(&mut app);
}
