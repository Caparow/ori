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

fn answer_conflict() -> anyhow::Error {
    super::service::ServiceError {
        code: Some(crate::error::ErrorCode::Conflict),
        message: "Question already closed".into(),
        fix: "Read the current answer.".into(),
        detail: json!({"current_revision":8}),
    }
    .into()
}

fn small_conflict_card() -> App {
    let mut app = ready();
    review_first_option(&mut app);
    paste(&mut app, "The lens passed inspection.");
    control(&mut app, 's');
    let (id, _) = take_tool(&mut app, "task_answer");
    app.accept(id, Err(answer_conflict()));
    respond(
        &mut app,
        json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Which lamp?",
        "revision":8,"resolution":"answered","options_total":2,"options":["First","Second"],"parent":"T1",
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
    app.loc.owner["options_total"] = json!(options.len());
    app.loc.owner["options"] = json!(options);
    app.rows = options
        .iter()
        .enumerate()
        .map(|(i, title)| json!({"option":i,"title":title}))
        .collect();
    app
}

fn answered_options() -> App {
    let options = (1..=12).map(|n| format!("Lamp {n}")).collect::<Vec<_>>();
    let question = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Which lamp?",
        "resolution":"answered","revision":7,"options_total":12,"options":options,"chosen_option":12,
        "answer":"Lamp 12","desc":"Line\n".repeat(6)});
    decision_card(question)
}

#[test]
fn decisions_preserve_option_order_and_log_history_is_owner_scoped() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    let decision = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Choose?",
        "parent":"T1","revision":5,"resolution":"open","options":["one","two","three"]});
    respond(&mut app, json!({"items":[decision_summary(&decision)]}));
    app.open().unwrap();
    let (request, args) = take_tool(&mut app, "task_show");
    assert_eq!(args, json!({"project":PROJECT,"task":"Q1"}));
    app.accept(request, Ok(decision_reply(decision)));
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
    control(&mut app, 's');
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
    respond(&mut app, json!({"items":[decision_summary(&decision)]}));
    app.open().unwrap();
    let (request, args) = take_tool(&mut app, "task_show");
    assert_eq!(args["task"], "ALPHA-Q-4");
    app.accept(request, Ok(decision_reply(decision.clone())));
    assert_eq!(app.loc.owner["options"], json!(["First"]));

    press(&mut app, KeyCode::Esc);
    decision["options"] = json!([]);
    respond(&mut app, json!({"items":[decision_summary(&decision)]}));
    app.open().unwrap();
    let (request, args) = take_tool(&mut app, "task_show");
    assert_eq!(args["task"], "ALPHA-Q-4");
    app.accept(request, Ok(decision_reply(decision.clone())));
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
    respond(&mut app, json!({"items":[decision_summary(&decision)]}));
    app.open().unwrap();
    let (request, args) = take_tool(&mut app, "task_show");
    assert_eq!(args["task"], "ALPHA-Q-4");
    app.accept(request, Ok(decision_reply(decision)));
    assert_eq!(app.loc.owner["options"], json!(["Second"]));
    press(&mut app, KeyCode::Enter);
    control(&mut app, 's');
    let (_, args) = take_tool(&mut app, "task_answer");
    assert_eq!(args["task"], "ALPHA-Q-4");
    assert_eq!(args["answer"], 1);
}

#[test]
fn scoped_inbox_reads_exact_decision_and_retains_duplicate_choice_by_ordinal() {
    let mut app = ready();
    let addr = json!("BETA-Q-3");
    app.overview.as_mut().unwrap().status["projects"][1]["open_decisions"] = json!(1);
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('2'));
    let (id, args) = take_tool(&mut app, "task_decisions");
    assert_eq!(
        args,
        json!({"all":true,"project_order":[PROJECT,"/work/Beta"],"state":"open","limit":50})
    );
    let mut summary =
        json!({"project":"/work/Beta","id":addr,"type":"decision","title":"Choose one"});
    decision_fields(&mut summary, PROJECT);
    app.accept(
        id,
        Ok(Reply::Data(
            json!({"unavailable":[],"items":[summary.clone()]}),
        )),
    );
    app.open().unwrap();
    let (id, args) = take_tool(&mut app, "task_show");
    assert_eq!(args["project"], "/work/Beta");
    assert_eq!(args["task"], addr);
    let mut row = summary.clone();
    row["options"] = json!(["same", "second", "second"]);
    row["revision"] = json!(7);
    row["resolution"] = json!("open");
    app.accept(id, Ok(decision_reply(row.clone())));
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Enter);
    assert!(app.has_layer(app::Layer::Review));
    assert!(
        !app.requests
            .iter()
            .any(|(_, q)| matches!(q,Query::Operation{name,..} if name=="task_answer"))
    );
    control(&mut app, 's');
    let (id, args) = take_tool(&mut app, "task_answer");
    assert_eq!(args["answer"], 3);
    assert_eq!(args["if_revision"], 7);
    assert_eq!(args["author"], json!({"kind":"owner"}));
    control(&mut app, 's');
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

    let question = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Which supplier?",
        "resolution":"open","revision":7,"options":["First supplier","Second supplier"],
        "desc":"The selected supplier will deliver the lenses before the end of the month."});
    let mut app = decision_card(question.clone());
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
        assert_eq!(text.matches("✓ selected").count(), 1, "{text}");
        assert!(text.contains("2  Second supplier   ✓ selected"), "{text}");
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

    control(&mut app, 's');
    let (_, args) = take_tool(&mut app, "task_answer");
    assert_eq!(args["answer"], 2);
    assert_eq!(args["reason"], "Delivers on time");

    for width in [60, 100, 140] {
        let mut question = question.clone();
        let prefix = "Same supplier terms ".repeat(60);
        question["options"] = json!([format!("{prefix}north"), format!("{prefix}south")]);
        let mut app = decision_card(question);
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Enter);
        paste(&mut app, reason_text);
        let mut text = render(&mut app, width, 24).0;
        assert!(text.contains("Record “Same"), "{text}");
        for _ in 0..40 {
            if text.contains("Q1?") {
                break;
            }
            press(&mut app, KeyCode::PageDown);
            text = render(&mut app, width, 24).0;
        }
        assert!(text.contains("south”") && text.contains("Q1?"), "{text}");
        assert!(text.contains(reason_text), "{text}");
        press(&mut app, KeyCode::PageUp);
        let previous = render(&mut app, width, 24).0;
        assert!(
            !previous.contains("Q1?") && previous.contains(reason_text),
            "{previous}"
        );
        control(&mut app, 's');
        let (_, args) = take_tool(&mut app, "task_answer");
        assert_eq!(args["answer"], 2);
        assert_eq!(args["reason"], reason_text);
    }
}

fn option_ordinals(screen: &str, label: &str) -> Vec<u16> {
    screen
        .lines()
        .filter_map(|row| {
            let mut words = row.trim_start_matches([' ', '▌']).split_whitespace();
            let ordinal = words.next()?.parse().ok()?;
            (words.next()? == label).then_some(ordinal)
        })
        .collect()
}

#[test]
fn card_scrolls_loaded_options_and_reads_context_on_demand() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    let options = (1..=25).map(|n| format!("Berth {n}")).collect::<Vec<_>>();
    let question = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Which berth?",
        "resolution":"open","revision":7,"options":options,"options_total":25,
        "desc":"The berth lights must stay visible in fog. ".repeat(10),
        "continuations":[{"field":"/desc","cursor":"context"}]});
    respond(&mut app, json!({"items":[decision_summary(&question)]}));
    press(&mut app, KeyCode::Enter);
    let (request, args) = take_tool(&mut app, "task_show");
    assert_eq!(args, json!({"project":PROJECT,"task":"Q1"}));
    app.accept(request, Ok(decision_reply(question)));
    for index in [1, 13, 25] {
        press(&mut app, KeyCode::Home);
        for _ in 1..index {
            press(&mut app, KeyCode::Down);
        }
        let (text, hits) = render(&mut app, 80, 24);
        assert!(text.contains(&format!("option {index} of 25")), "{text}");
        let rows = text.lines().take(23).collect::<Vec<_>>().join("\n");
        let visible = option_ordinals(&rows, "Berth");
        assert!(visible.contains(&index), "{text}");
        let up = visible[0] - 1;
        let down = 25 - visible.last().unwrap();
        assert_eq!(rows.contains("↑ "), up > 0, "{text}");
        assert_eq!(rows.contains("↓ "), down > 0, "{text}");
        assert!(up == 0 || rows.contains(&format!("↑ {up} more")), "{text}");
        assert!(
            down == 0 || rows.contains(&format!("↓ {down} more options")),
            "{text}"
        );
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
    paste(&mut app, "Safer at low tide");
    control(&mut app, 's');
    let (request, _) = take_tool(&mut app, "task_answer");
    app.accept(request, Err(answer_conflict()));
    let (request, args) = take_tool(&mut app, "task_show");
    assert_eq!(args["task"], "Q1");
    app.accept(
        request,
        Ok(decision_reply(json!({
            "project":PROJECT,"id":"Q1","type":"decision","title":"Which lamp?",
            "revision":8,"resolution":"answered","options_total":2,"options":["First","Second"],"parent":"T1",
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
        assert!(text.contains("Your reason: Safer at low tide"), "{text}");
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
        screen.contains("Green") && screen.contains("i info"),
        "{screen}"
    );
    let footer = footer_row(&screen);
    assert!(!footer.contains("Enter"));
    assert!(
        footer.contains("Tab next field · i info · Esc back"),
        "{footer}"
    );
}

#[test]
fn written_card_reason_enter_preserves_draft() {
    let mut app = written_card(None);
    paste(&mut app, "Green");
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Cost");
    press(&mut app, KeyCode::Enter);
    let screen = render(&mut app, 120, 40).0;
    assert!(app.requests.is_empty(), "{screen}");
    assert!(
        matches!(&app.mode, Mode::Form(f) if f.kind==FormKind::Answer && f.fields[0].input.value=="Green" && f.fields[1].input.value=="Cost")
    );
    control(&mut app, 's');
    let (_, args) = take_tool(&mut app, "task_answer");
    assert_eq!(args["reason"], "Cost");
    assert_eq!(args["answer"], "Green");
    assert_eq!(
        footer_row(&screen).trim(),
        "Ctrl+S record answer · Tab next field · Esc back"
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

    let question = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Which supplier?",
        "resolution":"open","revision":7,"options":[]});
    let mut app = decision_card(question);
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
        "options_total":1,"option_previews":[{"label":"First","truncated":false}],"desc_truncated":false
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
    let mut detail = question;
    let fields = detail.as_object_mut().unwrap();
    fields.remove("option_previews");
    fields.remove("desc_truncated");
    detail["author"] = fields.remove("asker").unwrap();
    detail["options"] = json!(["First"]);
    respond(&mut app, detail);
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
        json!({"items":[{"project":PROJECT,"id":"TEST-Q-1","option_previews":[],"desc_truncated":false,"options_total":0,"type":"decision","title":"Which method?","parent":"TEST-S-2","parent_title":"Compare options","root":{"id":"TEST-T-1","title":"Release"},"asker":{"kind":"agent","agent":"reviewer","session":"setup"},"created_at":"2026-12-14T08:00:00Z","status":"planned","resolution":"open"}]}),
    );
    for width in [80, 120, 160] {
        let (screen, _) = render_at(&mut app, width, 24, "2026-12-14T08:17:00Z".parse().unwrap());
        let row = screen
            .lines()
            .map(|l| l.split('│').next().unwrap())
            .find(|line| line.contains("Which method?"))
            .unwrap();
        assert!(row.trim_end().ends_with("Open"), "{screen}");
        assert!(!row.contains("reviewer"), "{screen}");
        if width >= 100 {
            assert!(
                screen.contains("Release / Compare options")
                    && screen.contains("reviewer · 17 min ago"),
                "{screen}"
            );
        }
        assert!(!screen.contains("setup"), "{screen}");
    }
}

#[test]
fn answered_decisions_footer_opens_the_card() {
    let mut app = answered_inbox();
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"Q1","option_previews":[],"desc_truncated":false,"options_total":0,"type":"decision","title":"Which?","resolution":"answered"}]}),
    );
    let (text, _) = render(&mut app, 80, 24);
    assert!(
        text.lines()
            .last()
            .unwrap()
            .trim_start()
            .starts_with("Enter open ·"),
        "{text}"
    );
    press(&mut app, KeyCode::Enter);
    let (id, args) = take_tool(&mut app, "task_show");
    assert_eq!(args, json!({"project":PROJECT,"task":"Q1"}));
    assert!(app.requests.is_empty());
    app.accept(id,Ok(decision_reply(json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Which?","resolution":"answered","answer":"Green","options":[],"revision":8}))));
    assert_eq!(app.top_layer(), Layer::Decision);
    assert_eq!(app.loc.owner["id"], "Q1");
    assert!(render(&mut app, 80, 24).0.contains("Answer  Green"));
}

#[test]
fn answered_decisions_refresh_second_page() {
    let app = answered_inbox();
    assert!(app.loc.view == View::Inbox(app::DecisionFilter::Answered));
    check_second_page_refresh(app);
}

#[test]
fn open_decisions_refresh_second_page() {
    let mut app = ready();
    app.loc.project = None;
    press(&mut app, KeyCode::Char('2'));
    let args = pending_operation(&app, "task_decisions");
    assert_eq!(args["all"], true);
    assert!(!args.contains_key("project"));
    assert_eq!(args["project_order"], json!([PROJECT, "/work/Beta"]));
    check_second_page_refresh(app);
}

#[test]
fn all_decisions_refresh_second_page() {
    let mut app = answered_inbox();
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
    app.accept(read, Ok(decision_reply(decision)));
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
    control(&mut app, 's');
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
fn stale_question_shows_reload_in_notice_and_footer() {
    let mut app = ready();
    review_first_option(&mut app);
    control(&mut app, 's');
    let (request, _) = take_tool(&mut app, "task_answer");
    app.accept(request, Err(answer_conflict()));
    let (request, args) = take_tool(&mut app, "task_show");
    assert_eq!(args["task"], "Q1");
    app.accept(
        request,
        Ok(decision_reply(
            json!({"project":PROJECT,"id":"Q1","resolution":"open","revision":8}),
        )),
    );
    let screen = render(&mut app, 120, 40).0;
    assert_eq!(screen.matches("Ctrl+R reload").count(), 2, "{screen}");
    assert!(footer_row(&screen).contains("Ctrl+R reload"), "{screen}");
    assert!(
        screen
            .lines()
            .any(|row| row.contains("The question changed.") && row.contains("Ctrl+R reload")),
        "{screen}"
    );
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
fn decision_history_selection_and_clicks_include_the_reason_and_details() {
    for theme in THEMES {
        let mut app = ready();
        app.set_view(View::History);
        app.loc.owner = json!({"type":"decision","id":"Q1"});
        app.rows = vec![
            json!({"type":"created","event_id":"E1"}),
            json!({
                "type":"task_reopen", "event_id":"E2", "reason":"First line\n\nLast line"
            }),
        ];
        let (_, hits) = render(&mut app, 80, 24);
        let record = hits
            .iter()
            .find(|(_, h)| matches!(h, Hit::Open(1)))
            .unwrap()
            .0;
        assert_eq!(record.height, 4);
        let tail = Rect::new(record.x, record.bottom() - 1, 1, 1);
        let click = MouseEventKind::Down(MouseButton::Left);
        mouse(&mut app, &hits, tail, click);
        assert_eq!(app.loc.index, 1);
        let (buffer, _) =
            render_buffer_with_theme(&mut app, 80, 24, jiff::Timestamp::UNIX_EPOCH, theme);
        assert_record_selection(&buffer, theme, record);
        press(&mut app, KeyCode::Char('i'));
        let (buffer, hits) =
            render_buffer_with_theme(&mut app, 80, 24, jiff::Timestamp::UNIX_EPOCH, theme);
        assert_record_selection(&buffer, theme, record);
        mouse(&mut app, &hits, tail, click);
        assert!(app.loc.view == View::HistoryEvent);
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
        (2, "→/Enter open · i info · ↑↓ move · ←/Esc back · ? keys"),
        (1, "→/Enter open · i info · ←/Esc back · ? keys"),
        (0, "←/Esc back · ? keys"),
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
    for conflict in [
        None,
        Some(app::SubmittedAnswer {
            choice: "Second".into(),
            reason: None,
        }),
    ] {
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
    app.answer_conflict = Some(app::SubmittedAnswer {
        choice: "Lamp\n".repeat(40),
        reason: None,
    });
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
    app.answer_conflict = Some(app::SubmittedAnswer {
        choice: "Lamp\n".repeat(40),
        reason: None,
    });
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
    let app = answered_inbox();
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
    let mut app = answered_inbox();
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
    respond(&mut app, page(2));
    respond(&mut app, page(1));
    assert_eq!(app.selected()["id"], "Q2");
    respond(&mut app, page(3));
    assert_eq!(app.selected()["id"], "Q2");
    assert_eq!(app.loc.index, 0);
}

#[test]
fn inbox_refresh_enter_opens_visible_row() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    let page = |id, next| json!({"items":[{"project":PROJECT,"option_previews":[],"desc_truncated":false,"options_total":0,"type":"decision","id":id,"resolution":"open"}],"next_cursor":next});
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
                "R reopen · o open BCN-T-3 · h history · a actions · ←/Esc back · ? keys"
            );
        } else {
            assert!(
                footer.starts_with(
                    "→/Enter choose · w write answer · h history · a actions · ↑↓ move · ←/Esc back · ? keys"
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
    app.loc.owner["author"] = json!({"kind":"agent","agent":"tide-reviewer"});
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
            && footer_row(&screen).contains("Enter choose · w write answer · Esc back · ? keys"),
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
    let end = option_ordinals(&render(&mut app, 60, 14).0, "Lamp");
    assert_eq!(end, [10, 11, 12]);
    press(&mut app, KeyCode::Home);
    assert_eq!(app.scroll, 0);
    assert_eq!(
        option_ordinals(&render(&mut app, 60, 14).0, "Lamp"),
        [1, 2, 3]
    );
    press(&mut app, KeyCode::End);
    let last = end[0] - 1;
    assert_eq!(app.scroll, last);
    press(&mut app, KeyCode::Up);
    assert_eq!(app.scroll, last - 1);
    for _ in 0..8 {
        press(&mut app, KeyCode::Down);
    }
    press(&mut app, KeyCode::PageUp);
    assert_eq!(app.scroll, last.saturating_sub(end.len() as u16));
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
            app.answer_conflict = Some(app::SubmittedAnswer {
                choice: "Other".into(),
                reason: None,
            });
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
    assert!(screen.contains("v/V"));
    key(
        &mut app,
        KeyEvent::new(KeyCode::Char('V'), KeyModifiers::SHIFT),
    )
    .unwrap();
    assert!(app.loc.view == View::Inbox(app::DecisionFilter::Open));
    press(&mut app, KeyCode::Char('?'));
    assert!(render(&mut app, 120, 40).0.contains("previous segment"));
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
    assert!(render(&mut app, 60, 20).0.contains("▏xxx"));
    for _ in 0..2 {
        press(&mut app, KeyCode::Up);
    }
    assert!(render(&mut app, 60, 20).0.contains("▏first"));
}

#[test]
fn inbox_group_headings() {
    let mut app = ready();
    let counts = &mut app.overview.as_mut().unwrap().status["projects"][0];
    counts["open_decisions"] = json!(3);
    counts["answered_decisions"] = json!(2);
    counts["all_decisions"] = json!(5);
    for (key, ids, more, heading) in [
        ('2', &["Q1"][..], false, "Alpha · 3 open · oldest first"),
        ('v', &["Q1"], true, "Alpha · 2 answered"),
        (
            ']',
            &["Q2"],
            false,
            "Alpha · 2 answered · newest answer first",
        ),
        ('v', &["Q1", "Q2"], false, "Alpha · 5 decisions"),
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
        assert!(!heading.contains("more pages available"));
    }
}

#[test]
fn answered_pages_use_visible_options() {
    let mut app = answered_options();
    for (key, sign) in [(KeyCode::PageUp, -1), (KeyCode::PageDown, 1)] {
        let visible = option_ordinals(&render(&mut app, 60, 14).0, "Lamp");
        let expected = (visible[0] - 1).saturating_add_signed(sign * visible.len() as i16);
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
        let visible = option_ordinals(&screen, "Lamp");
        assert_eq!(app.visible_options, visible.len(), "{screen}");
        if visible.len() < 25 {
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
            .any(|line| line.starts_with("  ▌  Needs review")),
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
fn refused_reopen_exposes_the_error_code() {
    let mut app = answered_options();
    press(&mut app, KeyCode::Char('R'));
    control(&mut app, 's');
    let (write, _) = take_tool(&mut app, "task_reopen");
    app.accept(
        write,
        Err(service_failure("invalid_argument", "Cannot reopen.")),
    );
    assert!(!render(&mut app, 120, 40).0.contains("invalid_argument"));
    press(&mut app, KeyCode::Char('i'));
    let screen = render(&mut app, 120, 40).0;
    assert!(screen.contains("invalid_argument"), "{screen}");
    press(&mut app, KeyCode::Char('i'));
    assert!(!render(&mut app, 120, 40).0.contains("invalid_argument"));
}

#[test]
fn quick_decision_cancel_and_reopen_confirm_before_submitting() {
    let mut app = ready();
    let mut decision = json!({"id":"Q1","type":"decision","project":PROJECT,"resolution":"open","revision":4,"title":"Choose","options":["One","Two"]});
    press(&mut app, KeyCode::Char('2'));
    respond(&mut app, json!({"items":[decision_summary(&decision)]}));
    press(&mut app, KeyCode::Char('w'));
    respond(&mut app, decision.clone());
    assert!(matches!(&app.mode, Mode::Form(f) if f.kind==FormKind::Answer));
    assert!(app.requests.is_empty());
    press(&mut app, KeyCode::Esc);
    assert!(matches!(app.loc.view, View::Inbox(_)));
    let args = pending_operation(&app, "task_decisions");
    assert_eq!(args["state"], "open");
    assert_eq!(args["project"], PROJECT);
    respond(&mut app, json!({"items":[decision_summary(&decision)]}));
    decision["resolution"] = json!("answered");
    decision["answer"] = json!("Two");
    app.rows = vec![decision_summary(&decision)];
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
    let row = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Choose method","resolution":"open","desc":"Detailed context ".repeat(150),"options_total":12,"option_previews":options.iter().map(|label| json!({"label":label,"truncated":false})).collect::<Vec<_>>(),"desc_truncated":true});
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
    let mut app = decision_card(
        json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Which supplier?",
        "resolution":"answered","revision":7,"answer":"Northlight","options_total":1,
        "options":["B".repeat(200)],"desc":"A".repeat(200)}),
    );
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
    assert_eq!(title.find('│'), Some(1));
    assert_eq!(title.chars().rev().position(|c| c == '│'), Some(1));
    assert!(screen.contains(&"A".repeat(155)), "{screen}");
    assert!(screen.contains(&"B".repeat(149)), "{screen}");
}

#[test]
fn decisions_request_pinned_tab_order_in_every_segment() {
    for filter in [
        app::DecisionFilter::Open,
        app::DecisionFilter::Answered,
        app::DecisionFilter::All,
    ] {
        let mut app = ready();
        app.projects.reverse();
        let expected = app.projects.clone();
        app.loc.project = None;
        app.set_view(View::Inbox(filter));
        app.load(false);
        let (_, args) = take_tool(&mut app, "task_decisions");
        assert_eq!(args["project_order"], json!(expected));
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
            "revision":7,"option_previews":[{"label":"First","truncated":false},{"label":"Second","truncated":false}],"desc_truncated":false,"options_total":2,"created_at":"2026-12-16T23:59:00Z"})
    }

    #[test]
    fn rows_read_with_capitalised_status_and_the_heading_agrees_in_number() {
        let mut app = ready();
        app.overview.as_mut().unwrap().status["projects"][0]["all_decisions"] = json!(1);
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
        app.overview.as_mut().unwrap().status["projects"][0]["answered_decisions"] = json!(1);
        let answered = render(&mut app, 120, 36).0;
        assert!(
            answered.contains("Alpha · 1 answered ·") && !answered.contains("1 decisions"),
            "{answered}"
        );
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

mod paged_lists {
    use super::*;

    const PAGE: usize = 50;
    const SIZES: [(u16, u16); 3] = [(80, 24), (120, 40), (140, 40)];
    const OPEN_TOTAL: usize = 70;

    fn question(n: usize, project: &str, resolution: &str) -> Value {
        json!({"project":project,"id":format!("Q{n}"),"type":"decision","title":format!("Lamp {n}"),
            "resolution":resolution,"status":"planned","revision":1,"option_previews":[{"label":"First","truncated":false},{"label":"Second","truncated":false}],"desc_truncated":false,"options_total":2})
    }

    fn page(from: usize, count: usize, next: Option<&str>, resolution: &str) -> Value {
        let items = (from..from + count)
            .map(|n| question(n, PROJECT, resolution))
            .collect::<Vec<_>>();
        list_fixture(
            json!({"unavailable":[],"items":items,"next_cursor":next}),
            service::TaskList::Decisions,
            PROJECT,
        )
    }

    fn first_page(segment: usize, project: Option<&str>) -> (App, &'static str) {
        let mut app = ready();
        let status = &mut app.overview.as_mut().unwrap().status;
        status["projects"][0]["open_decisions"] = json!(OPEN_TOTAL);
        status["projects"][0]["answered_decisions"] = json!(60);
        status["projects"][0]["all_decisions"] = json!(130);
        status["counts"]["open_decisions"] = json!(OPEN_TOTAL);
        app.loc.project = project.map(str::to_owned);
        press(&mut app, KeyCode::Char('2'));
        for _ in 0..segment {
            respond(&mut app, json!({"items":[]}));
            press(&mut app, KeyCode::Char('v'));
        }
        let resolution = if segment == 1 { "answered" } else { "open" };
        respond(&mut app, page(1, PAGE, Some("page-2"), resolution));
        (app, resolution)
    }

    fn load_more_row(screen: &str) -> Option<String> {
        screen
            .lines()
            .map(|line| line.split('│').next().unwrap())
            .find(|line| line.contains("Load more"))
            .map(str::to_owned)
    }

    fn take_next_page(app: &mut App, tool: &str) -> u64 {
        let (id, args) = take_tool(app, tool);
        assert_eq!(args["cursor"], "page-2", "{args}");
        assert!(app.requests.is_empty());
        id
    }

    #[test]
    fn decisions_end_with_a_selectable_load_more_row_while_a_page_remains() {
        for segment in 0..3 {
            for project in [Some(PROJECT), None] {
                for (width, height) in SIZES {
                    let case = format!("{segment} {project:?} {width}x{height}");
                    for clicked in [false, true] {
                        let (mut app, resolution) = first_page(segment, project);
                        app.move_by(PAGE as isize - 1);
                        assert_eq!(app.selected()["id"], "Q50", "{case}");
                        press(&mut app, KeyCode::Down);
                        let (screen, hits) = render(&mut app, width, height);
                        let row =
                            load_more_row(&screen).unwrap_or_else(|| panic!("{case}\n{screen}"));
                        assert!(row.contains('▌'), "{case}\n{screen}");
                        let lines = screen.lines().collect::<Vec<_>>();
                        let y = lines
                            .iter()
                            .position(|l| l.split('│').next().unwrap().contains("Load more"))
                            .unwrap();
                        assert!(lines[y - 1].contains("Q50 "), "{case}\n{screen}");
                        assert!(footer_row(&screen).contains("] load more"), "{screen}");
                        assert!(!screen.contains("0 more rows"), "{screen}");
                        let (rect, _) = hits
                            .iter()
                            .find(|(rect, _)| usize::from(rect.y) == y && rect.x < 10)
                            .unwrap_or_else(|| panic!("{case}: no target"));

                        assert!(app.requests.is_empty(), "{case}");
                        if clicked {
                            mouse(
                                &mut app,
                                &hits,
                                *rect,
                                MouseEventKind::Down(MouseButton::Left),
                            );
                        } else {
                            press(&mut app, KeyCode::Enter);
                        }
                        let id = take_next_page(&mut app, "task_decisions");
                        app.accept(id, Ok(Reply::Data(page(51, 20, None, resolution))));
                        assert_eq!(app.selected()["id"], "Q51", "{case}");
                        press(&mut app, KeyCode::End);
                        assert_eq!(app.selected()["id"], "Q70", "{case}");
                        let screen = render(&mut app, width, height).0;
                        assert!(load_more_row(&screen).is_none(), "{case}\n{screen}");
                        assert!(!footer_row(&screen).contains("load more"), "{screen}");
                    }
                }
            }
        }
    }

    #[test]
    fn load_more_row_is_not_a_decision() {
        for project in [Some(PROJECT), None] {
            let (mut app, _) = first_page(0, project);
            for code in [KeyCode::End, KeyCode::Char('G')] {
                press(&mut app, KeyCode::Home);
                press(&mut app, code);
                assert!(load_more_row(&render(&mut app, 120, 40).0).is_some());
                assert!(app.selected().is_null());
            }
            assert!(app.target().is_none());
            app.request_page_details();
            assert!(
                !app.requests
                    .iter()
                    .any(|(_, query)| matches!(query, Query::RowPreview { .. }))
            );
            app.requests.clear();
            let screen = render(&mut app, 140, 40).0;
            let footer = footer_row(&screen);
            assert!(
                !footer.contains("answer") && !footer.contains("a actions"),
                "{footer}"
            );
            assert!(!screen.contains("── PREVIEW ─"), "{screen}");
            assert!(!screen.contains("PREVIEW"), "{screen}");
            for code in ['w', 'a', 's', 'e', 'c', 'R'] {
                let _ = key(
                    &mut app,
                    KeyEvent::new(KeyCode::Char(code), KeyModifiers::NONE),
                );
                assert!(app.requests.is_empty(), "{code}");
                if app.top_layer() != app::Layer::Browse {
                    press(&mut app, KeyCode::Esc);
                }
            }
            assert!(matches!(app.loc.view, View::Inbox(_)));
            press(&mut app, KeyCode::Up);
            assert_eq!(app.selected()["id"], "Q50");
        }
    }

    #[test]
    fn next_page_key_keeps_a_selected_decision() {
        let (mut app, resolution) = first_page(0, Some(PROJECT));
        app.select_row(3);
        press(&mut app, KeyCode::Char(']'));
        let id = take_next_page(&mut app, "task_decisions");
        app.accept(id, Ok(Reply::Data(page(51, 20, None, resolution))));
        assert_eq!(app.selected()["id"], "Q4");
    }

    #[test]
    fn each_page_lands_on_its_first_new_row_while_another_remains() {
        let (mut app, resolution) = first_page(0, Some(PROJECT));
        press(&mut app, KeyCode::End);
        press(&mut app, KeyCode::Enter);
        let id = take_next_page(&mut app, "task_decisions");
        app.accept(
            id,
            Ok(Reply::Data(page(51, PAGE, Some("page-3"), resolution))),
        );
        assert_eq!(app.selected()["id"], "Q51");
        press(&mut app, KeyCode::End);
        assert!(load_more_row(&render(&mut app, 120, 40).0).is_some_and(|row| row.contains('▌')));
        press(&mut app, KeyCode::Enter);
        let (id, args) = take_tool(&mut app, "task_decisions");
        assert_eq!(args["cursor"], "page-3", "{args}");
        app.accept(id, Ok(Reply::Data(page(101, 5, None, resolution))));
        assert_eq!(app.selected()["id"], "Q101");
        assert!(!app.has_load_more_row());
    }

    #[test]
    fn a_decision_selected_after_load_more_is_followed_through_a_refresh() {
        type Step = fn(&mut App);
        let refreshed: Step = |app| {
            page_change(app, 1);
            burst_overview(app, 1);
            respond(app, page(1, PAGE, None, "open"));
        };
        let returned: Step = |app| {
            press(app, KeyCode::Char('3'));
            respond(app, json!({"items":[]}));
            press(app, KeyCode::Esc);
            respond(app, page(1, PAGE, None, "open"));
        };
        let appended: Step = |app| {
            press(app, KeyCode::Enter);
            respond(app, page(51, 20, None, "open"));
        };
        for (name, step, selected) in [
            ("refreshed", refreshed, "Q50"),
            ("returned", returned, "Q50"),
            ("appended", appended, "Q51"),
        ] {
            let mut app = first_page(0, Some(PROJECT)).0;
            press(&mut app, KeyCode::End);
            step(&mut app);
            assert_eq!(app.selected()["id"], selected, "{name}");
            page_change(&mut app, 2);
            burst_overview(&mut app, 2);
            if name == "appended" {
                respond(&mut app, page(0, PAGE, Some("page-2"), "open"));
                respond(&mut app, page(PAGE, 21, None, "open"));
            } else {
                respond(&mut app, page(0, PAGE + 1, None, "open"));
            }
            assert_eq!(app.selected()["id"], selected, "{name}");
        }
    }

    fn unreadable_projects_line() -> App {
        let mut app = workspace_with_unreadable_projects(3);
        press(&mut app, KeyCode::Char('2'));
        respond(&mut app, page(1, PAGE, Some("page-2"), "open"));
        assert!(app.unavailable_line_selected());
        app
    }

    #[test]
    fn unavailable_row_counts_in_page_steps_and_jumps() {
        let mut app = unreadable_projects_line();
        for (key, index) in [
            (KeyCode::PageDown, Some(9)),
            (KeyCode::PageUp, None),
            (KeyCode::End, Some(PAGE)),
            (KeyCode::Up, Some(PAGE - 1)),
            (KeyCode::Home, None),
            (KeyCode::Down, Some(0)),
            (KeyCode::PageDown, Some(10)),
            (KeyCode::PageUp, Some(0)),
            (KeyCode::Up, None),
            (KeyCode::Char('G'), Some(PAGE)),
            (KeyCode::Char('g'), None),
            (KeyCode::Char('j'), Some(0)),
            (KeyCode::Char('k'), None),
        ] {
            press(&mut app, key);
            let (screen, _) = render(&mut app, 160, 65);
            assert_eq!(app.unavailable_line_selected(), index.is_none(), "{key:?}");
            assert_eq!(app.loc.index, index.unwrap_or(0), "{key:?}");
            assert_eq!(app.load_more_selected(), index == Some(PAGE), "{key:?}");
            let selected = screen.lines().find(|line| line.contains('▌')).unwrap();
            let label = match index {
                None => "Unavailable projects".to_owned(),
                Some(PAGE) => "Load more".to_owned(),
                Some(i) => format!("Q{}", i + 1),
            };
            assert!(selected.contains(&label), "{key:?} {selected}");
        }
    }

    #[test]
    fn unavailable_row_and_only_load_more_move_without_scrolling() {
        let mut app = workspace_with_unreadable_projects(2);
        press(&mut app, KeyCode::Char('2'));
        respond(&mut app, page(1, 0, Some("page-2"), "open"));
        for (key, more) in [
            (KeyCode::End, true),
            (KeyCode::PageDown, true),
            (KeyCode::Home, false),
            (KeyCode::Down, true),
            (KeyCode::PageUp, false),
        ] {
            press(&mut app, key);
            assert_eq!(app.load_more_selected(), more, "{key:?}");
            assert_eq!(app.unavailable_line_selected(), !more, "{key:?}");
            assert_eq!(app.scroll, 0, "{key:?}");
        }
    }

    #[test]
    fn a_click_leaves_the_unavailable_projects_line() {
        let click = |app: &mut App, wanted: fn(&Hit) -> bool| {
            let (_, hits) = render(app, 160, 65);
            let rect = hits.iter().find(|(_, hit)| wanted(hit)).expect("target").0;
            mouse(app, &hits, rect, MouseEventKind::Down(MouseButton::Left));
        };
        let mut app = unreadable_projects_line();
        click(&mut app, |hit| matches!(hit, Hit::Preview(PAGE)));
        assert_eq!(app.top_layer(), Layer::Browse);
        take_next_page(&mut app, "task_decisions");

        let mut app = unreadable_projects_line();
        click(&mut app, |hit| matches!(hit, Hit::Open(3)));
        assert!(!app.unavailable_line_selected());
        assert_eq!(app.selected()["id"], "Q4");

        let mut app = unreadable_projects_line();
        click(&mut app, |hit| matches!(hit, Hit::Open(0)));
        assert!(!app.unavailable_line_selected());
        assert_eq!(app.selected()["id"], "Q1");
        assert!(matches!(app.loc.view, View::Inbox(_)));
        click(&mut app, |hit| matches!(hit, Hit::Open(0)));
        assert!(app.loc.view == View::Decision);

        let mut app = unreadable_projects_line();
        app.load(false);
        respond(&mut app, page(1, PAGE, Some("page-2"), "open"));
        assert!(app.unavailable_line_selected());
    }

    #[test]
    fn the_unavailable_projects_line_takes_the_selection_from_load_more() {
        let mut app = first_page(0, None).0;
        press(&mut app, KeyCode::End);
        assert!(app.load_more_selected());
        let error = json!({"message":"Unavailable","fix":"Retry."});
        app.overview.as_mut().unwrap().status["projects"] = json!([
            {"project":"/work/Beta","error":error}, {"project":"/work/Gamma","error":error}
        ]);
        assert!(app.unavailable_line_selected());
        assert!(!app.load_more_selected());
        let screen = render(&mut app, 160, 65).0;
        assert_eq!(screen.matches('▌').count(), 1, "{screen}");
        press(&mut app, KeyCode::Enter);
        assert_eq!(app.top_layer(), Layer::Unavailable);
        assert!(app.requests.is_empty());
    }

    #[test]
    fn the_preview_of_load_more_is_empty() {
        for (width, height) in SIZES {
            let mut app = first_page(0, Some(PROJECT)).0;
            press(&mut app, KeyCode::End);
            for reading in [false, true] {
                if reading {
                    press(&mut app, KeyCode::Enter);
                }
                let (screen, hits) = render(&mut app, width, height);
                assert!(!screen.contains("PREVIEW"), "{screen}");
                if width >= 100 {
                    assert!(
                        screen.lines().nth(2).unwrap().contains("ALPHA STATUS"),
                        "{screen}"
                    );
                    assert!(!screen.contains("┌──"), "{screen}");
                }
                assert!(
                    !hits
                        .iter()
                        .any(|(rect, hit)| rect.x >= width / 2 && matches!(hit, Hit::Preview(_))),
                    "{width}: {screen}"
                );
            }
        }
    }

    #[test]
    fn the_rows_below_the_last_visible_one_are_named_beside_the_rail() {
        for width in [80, 100, 109, 120, 140] {
            for project in [Some(PROJECT), None] {
                let mut app = first_page(0, project).0;
                let screen = render(&mut app, width, 30).0;
                assert!(screen.contains("↓ "), "{width}: {screen}");
                assert!(screen.contains(" more rows"), "{width}: {screen}");
                app.select_row(PAGE - 1);
                let screen = render(&mut app, width, 30).0;
                assert!(
                    load_more_row(&screen).is_some_and(|row| !row.contains('▌')),
                    "{width}: {screen}"
                );
            }
            let mut app = ready();
            app.set_view(View::Workspace);
            app.rows = (1..=40)
                .map(|n| json!({"project":PROJECT,"id":format!("T{n}"),"title":"Lamp","section":"Blocked","status":"blocked"}))
                .collect();
            let screen = render(&mut app, width, 30).0;
            assert!(screen.contains(" more rows"), "{width}: {screen}");
        }
        let narrow = render(&mut first_page(0, None).0, 79, 30).0;
        assert!(!narrow.contains(" more rows"), "{narrow}");
    }

    #[test]
    fn load_more_row_follows_the_last_project_group() {
        let rows = (40..=PAGE)
            .chain(1..40)
            .map(|n| question(n, if n < 40 { "/work/Beta" } else { PROJECT }, "open"))
            .collect::<Vec<_>>();
        let mut app = super::grouped_inbox(&rows, json!("page-2"));
        press(&mut app, KeyCode::End);
        assert!(app.selected().is_null());
        press(&mut app, KeyCode::Up);
        assert_eq!(app.selected()["id"], "Q39");
    }

    #[test]
    fn load_more_stays_selected_through_a_refresh_and_a_return() {
        let (mut app, resolution) = first_page(0, Some(PROJECT));
        press(&mut app, KeyCode::End);
        let row = load_more_row(&render(&mut app, 120, 40).0).unwrap();
        assert!(row.contains('▌'));
        app.load(false);
        respond(&mut app, page(1, PAGE, Some("updated"), resolution));
        assert_eq!(app.next, "updated");
        assert_eq!(app.loc.index, PAGE);
        assert_eq!(load_more_row(&render(&mut app, 120, 40).0).unwrap(), row);
        press(&mut app, KeyCode::Char('3'));
        respond(&mut app, json!({"items":[]}));
        press(&mut app, KeyCode::Esc);
        respond(&mut app, page(1, PAGE, Some("page-2"), resolution));
        assert!(load_more_row(&render(&mut app, 120, 40).0).is_some_and(|row| row.contains('▌')));

        let (mut app, resolution) = first_page(0, Some(PROJECT));
        app.select_row(PAGE - 1);
        press(&mut app, KeyCode::Char('3'));
        respond(&mut app, json!({"items":[]}));
        press(&mut app, KeyCode::Esc);
        respond(&mut app, page(2, PAGE - 1, Some("page-2"), resolution));
        assert_eq!(app.selected()["id"], "Q50");

        app.load(false);
        app.loc.index = PAGE;
        respond(&mut app, page(1, PAGE, None, resolution));
        assert_eq!(app.selected()["id"], "Q50");
    }

    #[test]
    fn stale_next_page_restarts_the_list_and_lands_on_its_first_new_row() {
        for (moves, selected) in [
            (&[][..], "Q51"),
            (&[KeyCode::Up], "Q50"),
            (&[KeyCode::Up, KeyCode::End], "Q51"),
        ] {
            let (mut app, resolution) = first_page(0, Some(PROJECT));
            press(&mut app, KeyCode::End);
            press(&mut app, KeyCode::Enter);
            let id = take_next_page(&mut app, "task_decisions");
            app.accept(
                id,
                Err(service::ServiceError {
                    code: Some(crate::error::ErrorCode::CursorStale),
                    message: "The list changed.".into(),
                    fix: String::new(),
                    detail: Value::Null,
                }
                .into()),
            );
            for code in moves {
                press(&mut app, *code);
            }
            render(&mut app, 80, 24);
            respond(&mut app, page(1, PAGE, Some("page-2"), resolution));
            respond(&mut app, page(51, 20, None, resolution));
            assert_eq!(app.selected()["id"], selected);
        }
    }

    #[test]
    fn open_heading_counts_every_open_decision_of_the_project() {
        for project in [Some(PROJECT), None] {
            let (mut app, resolution) = first_page(0, project);
            let screen = render(&mut app, 140, 40).0;
            assert!(
                screen.contains("── Alpha · 70 open · oldest first ──"),
                "{screen}"
            );
            assert!(screen.contains("2 Decisions (70)"), "{screen}");
            assert!(!screen.contains("50 open"), "{screen}");
            press(&mut app, KeyCode::Char(']'));
            respond(&mut app, page(51, 20, None, resolution));
            let screen = render(&mut app, 140, 40).0;
            assert!(screen.contains("── Alpha · 70 open"), "{screen}");
        }
        let mut app = first_page(0, None).0;
        let status = &mut app.overview.as_mut().unwrap().status;
        status["projects"][0]["open_decisions"] = json!(45);
        status["projects"][1]["open_decisions"] = json!(25);
        app.rows = (1..=PAGE)
            .map(|n| question(n, if n <= 45 { PROJECT } else { "/work/Beta" }, "open"))
            .collect();
        let screen = render(&mut app, 140, 65).0;
        for heading in [
            "── Alpha · 45 open",
            "── Beta · 25 open",
            "2 Decisions (70)",
        ] {
            assert!(screen.contains(heading), "{heading}: {screen}");
        }
        for (segment, heading) in [
            (1, "── Alpha · 60 answered ──"),
            (2, "── Alpha · 130 decisions ──"),
        ] {
            let (mut app, _) = first_page(segment, Some(PROJECT));
            let screen = render(&mut app, 140, 40).0;
            assert!(screen.contains(heading), "{screen}");
        }
    }

    #[test]
    fn flows_end_with_load_more() {
        let mut app = ready();
        press(&mut app, KeyCode::Char('5'));
        let page = |range: std::ops::RangeInclusive<usize>, next: Option<&str>| {
            let items = range.map(|n| json!({"project":PROJECT,"task_id":format!("T{n}"),"title":"Flow","state":"running"})).collect::<Vec<_>>();
            json!({"items":items,"next_cursor":next})
        };
        check_list(
            app,
            "flow_list",
            [page(1..=50, Some("page-2")), page(51..=60, None)],
            ("T50", "T51", "task_id"),
        );
    }

    #[test]
    fn stale_workspace_project_replays_from_the_first_readable_project() {
        for missing in ["unreadable", "removed", "empty"] {
            let mut app = ready();
            app.loc.project = None;
            let beta = "/work/Beta";
            let last = "/work/Last";
            app.projects.push(last.into());
            app.overview.as_mut().unwrap().status["projects"] = json!([
                {"project":PROJECT,"open_decisions":1},{"project":beta,"open_decisions":1},{"project":last,"open_decisions":1}]);
            let row = |project, id| json!({"project":project,"id":id,"option_previews":[],"desc_truncated":false,"options_total":0,"type":"decision","title":"Example"});
            press(&mut app, KeyCode::Char('2'));
            respond(
                &mut app,
                json!({"items":[row(PROJECT,"A")],"next_cursor":"old","next_project":beta}),
            );
            let projects = &mut app.overview.as_mut().unwrap().status["projects"];
            match missing {
                "unreadable" => projects[1]["error"] = json!({"message":"offline","fix":"restore"}),
                "removed" => {
                    projects.as_array_mut().unwrap().remove(1);
                }
                _ => projects[1]["open_decisions"] = json!(0),
            }
            press(&mut app, KeyCode::End);
            press(&mut app, KeyCode::Enter);
            let (id, args) = take_tool(&mut app, "task_decisions");
            assert_eq!(args["cursor"], "old");
            let order = if missing == "removed" {
                json!([PROJECT, last])
            } else {
                json!([PROJECT, beta, last])
            };
            assert_eq!(args["project_order"], order);
            app.accept(
                id,
                Err(service_failure("cursor_stale", "Workspace changed")),
            );
            app.refresh_if_changed();
            let status = app.overview.as_ref().unwrap().status.clone();
            overview_reply(&mut app, status, vec![]);
            let args = pending_operation(&app, "task_decisions");
            assert_eq!(args["project_order"], order);
            assert_eq!(args["all"], true);
            assert!(!args.contains_key("project"));
            assert_eq!(args["state"], "open");
            assert!(!args.contains_key("cursor"));
            respond(
                &mut app,
                json!({"items":[row(PROJECT,"A")],"next_cursor":"boundary","next_project":last}),
            );
            let args = pending_operation(&app, "task_decisions");
            assert_eq!(args["project_order"], order);
            assert_eq!(args["all"], true);
            assert!(!args.contains_key("project"));
            assert_eq!(args["state"], "open");
            assert_eq!(args["cursor"], "boundary");
            respond(&mut app, json!({"items":[row(last,"B")]}));
            assert_eq!(app.rows.len(), 2);
            assert_eq!(app.selected()["id"], "B");
        }
    }

    #[test]
    fn decisions_continue_after_empty_projects() {
        let mut app = ready();
        app.overview.as_mut().unwrap().status["projects"][0]["open_decisions"] = json!(1);
        app.loc.project = None;
        press(&mut app, KeyCode::Char('2'));
        empty_pages_until_manual_read(
            &mut app,
            "task_decisions",
            json!({"items":[],"next_project":PROJECT}),
        );
        let screen = render(&mut app, 100, 24).0;
        assert!(
            screen
                .lines()
                .any(|row| row.contains('▌') && row.contains("Load more")),
            "{screen}"
        );
        assert!(app.requests.is_empty());
        press(&mut app, KeyCode::Enter);
        assert_eq!(take_tool(&mut app, "task_decisions").1["cursor"], "15");
    }

    #[test]
    fn decisions_use_project_tab_order() {
        let mut app = ready();
        app.loc.project = None;
        app.overview.as_mut().unwrap().status["projects"][1]["open_decisions"] = json!(2);
        press(&mut app, KeyCode::Char('2'));
        let (_, args) = take_tool(&mut app, "task_decisions");
        assert_eq!(args["project_order"], json!([PROJECT, "/work/Beta"]));
        assert_eq!(args["all"], true);
    }
    fn check_list(mut app: App, tool: &str, pages: [Value; 2], ids: (&str, &str, &str)) {
        let (last, first_new, field) = ids;
        respond(&mut app, pages[0].clone());
        let screen = render(&mut app, 100, 24).0;
        assert!(screen.contains("more rows"), "{tool} {screen}");
        for (width, height) in SIZES {
            press(&mut app, KeyCode::End);
            assert!(app.selected().is_null());
            let (screen, hits) = render(&mut app, width, height);
            let row = load_more_row(&screen).unwrap_or_else(|| panic!("{screen}"));
            assert!(row.contains('▌'), "{screen}");
            assert!(footer_row(&screen).contains("50/50+"), "{screen}");
            assert!(footer_row(&screen).contains("] load more"), "{screen}");
            let y = screen
                .lines()
                .position(|l| l.split('│').next().unwrap().contains("Load more"))
                .unwrap();
            assert!(
                hits.iter()
                    .any(|(rect, hit)| usize::from(rect.y) == y && matches!(hit, Hit::Preview(_)))
            );
            press(&mut app, KeyCode::Up);
            assert_eq!(app.selected()[field], last);
        }
        for width in [72, 80, 100, 109, 120] {
            for height in [29, 30] {
                let screen = render(&mut app, width, height).0;
                let list = screen
                    .lines()
                    .map(|line| line.split('│').next().unwrap())
                    .collect::<Vec<_>>();
                assert!(
                    list.iter().any(|line| line.contains('▌')),
                    "{width}x{height}: {screen}"
                );
                assert!(
                    load_more_row(&screen).is_some_and(|row| !row.contains('▌')),
                    "{width}x{height}: {screen}"
                );
            }
        }
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Enter);
        let id = take_next_page(&mut app, tool);
        app.accept(id, Err(anyhow::anyhow!("page unavailable")));
        assert!(app.load_more_selected());
        press(&mut app, KeyCode::Enter);
        let id = take_next_page(&mut app, tool);
        app.accept(id, Err(service_failure("cursor_stale", "changed")));
        respond(&mut app, pages[0].clone());
        respond(&mut app, pages[1].clone());
        assert_eq!(app.selected()[field], first_new);
        press(&mut app, KeyCode::End);
        let screen = render(&mut app, 80, 24).0;
        assert!(load_more_row(&screen).is_none(), "{screen}");
        assert!(!footer_row(&screen).contains("load more"), "{screen}");
    }

    #[test]
    fn project_files_end_with_load_more() {
        let mut app = ready();
        press(&mut app, KeyCode::Char('6'));
        let files = |range: std::ops::RangeInclusive<usize>, next: Option<&str>| {
            let items = range
                .map(|n| json!({"project":PROJECT,"name":format!("file-{n}.txt"),"source":"stored","revision":1,"size":10}))
                .collect::<Vec<_>>();
            json!({"items":items,"next_cursor":next})
        };
        check_list(
            app,
            "artifact_list",
            [files(1..=50, Some("page-2")), files(51..=60, None)],
            ("file-50.txt", "file-51.txt", "name"),
        );
        let mut app = ready();
        press(&mut app, KeyCode::Char('6'));
        respond(&mut app, files(1..=50, Some("page-2")));
        press(&mut app, KeyCode::End);
        for height in [39, 40] {
            let screen = render(&mut app, 120, height).0;
            let y = screen
                .lines()
                .position(|line| line.split('│').next().unwrap().contains("Load more"))
                .unwrap_or_else(|| panic!("{screen}"));
            let last_list_line = usize::from(height) - 2;
            assert!(last_list_line - y <= 1, "{height}: {screen}");
        }
    }

    #[test]
    fn task_history_ends_with_load_more() {
        let history = || {
            let mut app = ready();
            press(&mut app, KeyCode::Char('2'));
            respond(
                &mut app,
                json!({"items":[question(1, PROJECT, "answered")]}),
            );
            press(&mut app, KeyCode::Enter);
            respond(
                &mut app,
                json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Lamp 1","resolution":"answered","revision":1,"options_total":2,"options":["First","Second"]}),
            );
            app.requests.clear();
            press(&mut app, KeyCode::Char('h'));
            app
        };
        let events = |range: std::ops::RangeInclusive<usize>, next: Option<&str>| {
            let items = range
                .map(|n| json!({"event_id":format!("E{n}"),"type":"note","text":format!("Note {n}"),"recorded_at":"2026-12-17T12:00:00Z"}))
                .collect::<Vec<_>>();
            json!({"events":items,"next_cursor":next})
        };
        check_list(
            history(),
            "task_history",
            [events(1..=50, Some("page-2")), events(51..=60, None)],
            ("E50", "E51", "event_id"),
        );
        let mut app = history();
        respond(&mut app, events(1..=50, Some("page-2")));
        assert!(footer_row(&render(&mut app, 140, 40).0).contains("i info"));
        press(&mut app, KeyCode::End);
        let screen = render(&mut app, 140, 40).0;
        let footer = footer_row(&screen);
        assert!(!footer.contains("i info"), "{footer}");
        assert!(footer.contains("Enter load more"), "{footer}");
        press(&mut app, KeyCode::Enter);
        let id = take_next_page(&mut app, "task_history");
        app.accept(
            id,
            Err(anyhow::anyhow!(
                "Page unavailable. Please retry loading the next page."
            )),
        );
        for width in [28, 40] {
            let (screen, _) = render(&mut app, width, 9);
            assert!(
                screen.contains("Page unavailable")
                    && screen.contains("History · Q1")
                    && load_more_row(&screen).is_some_and(|row| row.contains('▌')),
                "{screen}"
            );
        }
        assert!(app.load_more_selected());
        press(&mut app, KeyCode::Enter);
        let id = take_next_page(&mut app, "task_history");
        app.accept(id, Ok(Reply::Data(events(51..=60, None))));
        assert_eq!(app.selected()["event_id"], "E51");
        press(&mut app, KeyCode::Up);
        press(&mut app, KeyCode::Char('i'));
        let screen = render(&mut app, 70, 9).0;
        assert!(screen.contains('▌'), "{screen}");
        assert!(screen.contains("Technical details"), "{screen}");
    }

    #[test]
    fn the_last_record_and_load_more_fill_the_pane_exactly() {
        const PANE_ROWS: usize = 6;
        let mut app = ready();
        app.set_view(View::History);
        app.loc.owner = json!({"id":"T1","title":"Inspect source"});
        let reason = (1..=PANE_ROWS - 2)
            .map(|n| format!("Reason {n}"))
            .collect::<Vec<_>>();
        app.rows = vec![
            json!({"type":"note","event_id":"E1","text":"Earlier note"}),
            json!({"type":"task_reopen","event_id":"E2","reason":reason.join("\n")}),
        ];
        app.next = json!("page-2");
        app.select_row(1);
        let screen = render(&mut app, 70, 12).0;
        let lines = screen.lines().collect::<Vec<_>>();
        let selected = lines
            .iter()
            .position(|line| line.contains('▌'))
            .unwrap_or_else(|| panic!("{screen}"));
        assert!(!screen.contains("Earlier note"), "{screen}");
        assert!(
            lines[selected + PANE_ROWS - 1].contains("Load more"),
            "{screen}"
        );
        assert_eq!(selected + PANE_ROWS, lines.len() - 1, "{screen}");
    }
}

#[test]
fn review_submission_requires_control_s() {
    let mut app = ready();
    review_first_option(&mut app);
    press(&mut app, KeyCode::Enter);
    assert!(app.requests.is_empty(), "Enter sent an empty reason");
    paste(&mut app, "Safe\r\nchoice");
    press(&mut app, KeyCode::Enter);
    assert!(app.requests.is_empty(), "Enter sent a reason");
    control(&mut app, 's');
    control(&mut app, 's');
    let (_, args) = take_tool(&mut app, "task_answer");
    assert_eq!(args["reason"], "Safe choice");
    assert!(app.requests.is_empty());
}
#[test]
fn review_submission_reload_and_discard() {
    let mut app = ready();
    review_first_option(&mut app);
    paste(&mut app, "Draft");
    app.deferred = Some("Changed".into());
    assert!(footer_row(&render(&mut app, 120, 40).0).contains("Ctrl+R reload"));
    control(&mut app, 'r');
    let (id, _) = take_tool(&mut app, "task_show");
    let mut latest = app.loc.owner.clone();
    latest["revision"] = json!(8);
    app.accept(id, Ok(decision_reply(latest)));
    assert_eq!(app.review().form.fields[0].input.value, "Draft");
    assert_eq!(app.loc.owner["revision"], 8);
    assert!(app.deferred.is_none());
    assert!(app.requests.is_empty());
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Discard);
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Review);
    control(&mut app, 's');
    let (_, args) = take_tool(&mut app, "task_answer");
    assert_eq!(args["if_revision"], 8);
    assert_eq!(args["answer"], 1);
    assert_eq!(args["reason"], "Draft");
}

#[test]
fn changed_choices_require_fresh_review_and_keep_the_reason() {
    for options in [
        json!(["Second", "First"]),
        json!(["Third", "Second"]),
        json!(["Second"]),
    ] {
        let mut app = ready();
        review_first_option(&mut app);
        paste(&mut app, "Keep this reason");
        app.deferred = Some("Changed".into());
        control(&mut app, 'r');
        let (id, _) = take_tool(&mut app, "task_show");
        let mut latest = app.loc.owner.clone();
        latest["revision"] = 8.into();
        latest["options_total"] = options.as_array().unwrap().len().into();
        latest["options"] = options.clone();
        app.accept(id, Ok(decision_reply(latest)));
        assert_eq!(app.top_layer(), Layer::Decision);
        assert_eq!(app.loc.owner["options"], options);
        assert!(app.requests.is_empty());
        press(&mut app, KeyCode::Home);
        press(&mut app, KeyCode::Enter);
        assert_eq!(app.review().form.fields[0].input.value, "Keep this reason");
        assert_eq!(app.review().answer, options[0]);
        control(&mut app, 's');
        let (_, args) = take_tool(&mut app, "task_answer");
        assert_eq!(args["reason"], "Keep this reason");
        assert_eq!(args["if_revision"], 8);
        assert_eq!(args["answer"], 1);
    }
}

#[test]
fn stale_reload_cannot_change_a_replacement_review() {
    let mut app = ready();
    review_first_option(&mut app);
    paste(&mut app, "Discard this");
    app.deferred = Some("Changed".into());
    control(&mut app, 'r');
    let (id, _) = take_tool(&mut app, "task_show");
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    let mut latest = app.loc.owner.clone();
    latest["revision"] = 19.into();
    app.accept(id, Ok(decision_reply(latest)));
    assert_eq!(app.review().answer, "Second");
    assert_eq!(app.review().form.reload_scope()["if_revision"], 7);
}
#[test]
fn review_submission_offline() {
    let mut app = ready();
    review_first_option(&mut app);
    app.changed(changes::Update::Offline("disconnected".into()));
    let screen = render(&mut app, 120, 40).0;
    let footer = footer_row(&screen);
    assert!(
        footer.contains("back to options") && !footer.contains("record answer"),
        "{footer}"
    );
    app.requests.clear();
    control(&mut app, 's');
    assert_eq!(app.top_layer(), Layer::Review);
    assert!(
        app.requests
            .iter()
            .all(|(_, query)| !matches!(query, Query::Operation { .. })),
        "the answer was sent while offline"
    );
}

fn inbox_row(group: char, n: usize) -> Value {
    let project = if group == 'A' { PROJECT } else { "/work/Beta" };
    json!({"project":project,"id":format!("{group}{n}"),"option_previews":[],"desc_truncated":false,"options_total":0,"type":"decision","resolution":"open","title":"Decide"})
}

fn grouped_inbox(rows: &[Value], next: Value) -> App {
    let mut app = ready();
    app.loc.project = None;
    app.set_view(View::Inbox(app::DecisionFilter::Open));
    app.load(false);
    respond(&mut app, json!({"items":rows,"next_cursor":next}));
    press(&mut app, KeyCode::Home);
    app
}

fn inbox_top(app: &mut App) -> Value {
    let (screen, hits) = render(app, 80, 10);
    hits.iter()
        .find_map(|(_, hit)| match hit {
            Hit::Open(i) => Some(app.rows[*i]["id"].clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{screen}"))
}

#[test]
fn inbox_append_keeps_the_served_order() {
    let rows = (1..=15).map(|n| inbox_row('B', n)).collect::<Vec<_>>();
    for scrolled in [false, true] {
        let mut app = grouped_inbox(&rows, json!("next"));
        if scrolled {
            app.move_by(9);
            inbox_top(&mut app);
            app.move_by(-2);
        } else {
            press(&mut app, KeyCode::Down);
        }
        let first = inbox_top(&mut app);
        assert_eq!(first == "B1", !scrolled);
        press(&mut app, KeyCode::Char(']'));
        respond(
            &mut app,
            json!({"items":[inbox_row('A',1),inbox_row('A',2)]}),
        );
        assert_eq!(app.selected()["id"], if scrolled { "B8" } else { "B2" });
        assert_eq!(inbox_top(&mut app), first);
        let actual = app
            .rows
            .iter()
            .map(|row| (&row["project"], &row["id"]))
            .collect::<Vec<_>>();
        let tail = [inbox_row('A', 1), inbox_row('A', 2)];
        let expected = rows
            .iter()
            .chain(&tail)
            .map(|row| (&row["project"], &row["id"]))
            .collect::<Vec<_>>();
        assert_eq!(actual, expected);
    }
}

fn refresh_grouped_inbox(scrolled: bool) -> Value {
    let mut rows = (1..=15).map(|n| inbox_row('A', n)).collect::<Vec<_>>();
    rows.extend((1..=5).map(|n| inbox_row('B', n)));
    let mut app = grouped_inbox(&rows, Value::Null);
    if scrolled {
        press(&mut app, KeyCode::End);
        assert_eq!(inbox_top(&mut app), "B1");
        app.move_by(-3);
    } else {
        assert_eq!(inbox_top(&mut app), "A1");
        press(&mut app, KeyCode::Down);
    }
    assert_eq!(inbox_top(&mut app), if scrolled { "B1" } else { "A1" });
    page_change(&mut app, 1);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT},{"project":"/work/Beta"}],"counts":{"open_decisions":21,"attention":0,"blocked":0}}),
        vec![],
    );
    app.refresh_if_changed();
    rows.insert(0, inbox_row('A', 0));
    respond(&mut app, json!({"items":rows}));
    assert_eq!(app.selected()["id"], if scrolled { "B2" } else { "A2" });
    inbox_top(&mut app)
}

#[test]
fn inbox_refresh_stays_at_display_start() {
    assert_eq!(refresh_grouped_inbox(false), "A0");
}

#[test]
fn inbox_refresh_tracks_scrolled_first_decision() {
    assert_eq!(refresh_grouped_inbox(true), "B1");
}

#[test]
fn decision_lists_require_the_served_preview_fields() {
    let mut summary = json!({"id":"D", "options_total":1, "desc_truncated":false, "answer_truncated":false,
        "option_previews":[{"label":"Amber", "truncated":false}]});
    decision_fields(&mut summary, PROJECT);
    let validate = |row: Value| {
        service::validate_operation("task_decisions", &json!({"items":[row], "unavailable":[]}))
    };
    validate(summary.clone()).unwrap();
    for key in [
        "options_total",
        "desc_truncated",
        "option_previews",
        "answer_truncated",
    ] {
        let mut row = summary.clone();
        row.as_object_mut().unwrap().remove(key);
        assert!(validate(row).is_err(), "accepted missing {key}");
    }
    for key in ["label", "truncated"] {
        let mut row = summary.clone();
        row["option_previews"][0]
            .as_object_mut()
            .unwrap()
            .remove(key);
        assert!(validate(row).is_err(), "accepted missing {key}");
    }
}

#[test]
fn task_summary_never_reads_decision_preview_fields() {
    let mut app = ready();
    app.loc.project = None;
    app.set_view(View::AllTasks(app::TaskFilter::All));
    app.load(false);
    respond(
        &mut app,
        json!({"items":[{"id":"Q1","type":"decision","title":"Choose a lamp"}]}),
    );
    let screen = render(&mut app, 160, 36).0;
    assert!(screen.contains("Choose a lamp"), "{screen}");
    assert!(app.rows[0].get("option_previews").is_none());
    app.rows[0]["option_previews"] = json!([{"label":"Preview-only choice","truncated":false}]);
    app.rows[0]["options_total"] = 1.into();
    assert_eq!(render(&mut app, 160, 36).0, screen);
    app.request_page_details();
    assert!(
        matches!(app.requests.as_slice(),[(_,Query::RowPreview{args,..})] if args["project"]==PROJECT && args["task"]=="Q1")
    );
    respond(
        &mut app,
        json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Choose a lamp","options":["Loaded choice"],"options_total":1}),
    );
    let loaded = render(&mut app, 160, 36).0;
    assert!(
        loaded.contains("Loaded choice") && !loaded.contains("Preview-only choice"),
        "{loaded}"
    );
}
