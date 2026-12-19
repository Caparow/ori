use super::{
    app::View,
    service::{EditLatest, Overview, Query, Reply, TaskWriteDetails, TaskWriteRequest},
    *,
};
use crate::operations;
use crate::tui::form::FormKind;
use crossterm::event::{KeyEventState, MouseEvent, MouseEventKind};
use ratatui::{backend::TestBackend, layout::Rect, style::Style};
use serde_json::{Value, json};
const PROJECT: &str = "/work/Alpha";

fn overview_reply(app: &mut App, mut status: Value, flows: Vec<Value>) {
    let (id, query) = app.requests.pop().expect("overview request");
    let Query::Overview { needs_you } = query else {
        panic!("expected overview")
    };
    if needs_you && status["in_progress_roots"].is_null() {
        status["in_progress_roots"] = json!([]);
    }
    app.accept(id, Ok(Reply::Overview(Overview { status, flows })));
}

fn ready() -> App {
    let mut app = App::new(PROJECT.into(), true, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({
            "projects": [{"project": PROJECT}, {"project": "/work/Beta"}],
            "counts": {"open_decisions": 0, "blocked": 0},
        }),
        vec![],
    );
    respond(
        &mut app,
        json!({"items":[{"parent":null,"id":"T1","title":"Inspect source","revision":4,"status":"in-progress"}],"next_cursor":null}),
    );
    app.changed(changes::Update::Online);
    app.requests.clear();
    app
}

#[test]
fn draw_frame_synchronizes_terminal_output() {
    let mut output = Vec::new();
    let mut terminal = Terminal::with_options(
        CrosstermBackend::new(&mut output),
        ratatui::TerminalOptions {
            viewport: ratatui::Viewport::Fixed(Rect::new(0, 0, 8, 1)),
        },
    )
    .unwrap();
    draw_frame(&mut terminal, |frame| {
        frame.render_widget("contents", frame.area());
    })
    .unwrap();
    drop(terminal);
    let bytes = String::from_utf8(output).unwrap();
    assert!(bytes.starts_with("\x1b[?2026h"), "{bytes:?}");
    let (frame, _) = bytes
        .split_once("\x1b[?2026l")
        .expect("end synchronized update");
    assert!(frame.contains("contents"));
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
fn opening_workspace_and_project_share_the_first_overview() {
    let mut home = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    assert!(matches!(
        home.requests.as_slice(),
        [(_, Query::Overview { .. })]
    ));
    overview_reply(
        &mut home,
        json!({"projects": [], "counts": {"open_decisions": 0, "blocked": 0}}),
        vec![],
    );
    assert!(home.requests.is_empty());
    assert!(render(&mut home, 80, 24).0.contains("No projects yet"));

    let mut project = App::new(PROJECT.into(), true, jiff::tz::TimeZone::UTC);
    assert!(matches!(
        project.requests.as_slice(),
        [(_, Query::Overview { .. })]
    ));
    overview_reply(
        &mut project,
        json!({"projects": [{"project": PROJECT}], "counts": {"open_decisions": 0, "blocked": 0}}),
        vec![],
    );
    let (_, args) = take_tool(&mut project, "task_list");
    assert_eq!(args["project"], PROJECT);
}
fn respond(app: &mut App, data: Value) {
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Ok(Reply::Data(data)));
}
fn take_task_write(app: &mut App, expected: form::TaskWrite) -> (u64, Value) {
    let (id, query) = app.requests.pop().expect("task write preflight");
    let Query::TaskWriteDetails {
        write: TaskWriteRequest::Form(write),
        scope,
        ..
    } = query
    else {
        panic!("expected task write preflight");
    };
    assert!(write == expected);
    (id, Value::Object(scope))
}

fn respond_to_task_write(app: &mut App, write: form::TaskWrite, details: TaskWriteDetails) {
    let (id, _) = take_task_write(app, write);
    app.accept(id, Ok(Reply::TaskWriteDetails(details)));
}

fn respond_to_link_choices(app: &mut App, record: Value, links: Vec<Value>) {
    let (id, query) = app.requests.pop().expect("link choices request");
    assert!(matches!(
        query,
        Query::TaskWriteDetails {
            write: TaskWriteRequest::Unlink,
            ..
        }
    ));
    app.accept(
        id,
        Ok(Reply::TaskWriteDetails(TaskWriteDetails {
            record,
            links,
            ..TaskWriteDetails::default()
        })),
    );
}

fn edit_selected(app: &mut App) {
    let record = app.selected();
    press(app, KeyCode::Enter);
    respond(app, json!({"record":record,"page":{"items":[]}}));
    press(app, KeyCode::Char('e'));
}

fn respond_to_edit(app: &mut App, record: Value) {
    respond_to_task_write(
        app,
        form::TaskWrite::Edit,
        TaskWriteDetails {
            record,
            ..TaskWriteDetails::default()
        },
    );
}

fn take_tool(app: &mut App, expected: &str) -> (u64, Value) {
    let (id, query) = app.requests.pop().unwrap();
    let (name, args) = match query {
        Query::Operation { name, args, .. } => (name, args),
        Query::Decision(args) => ("task_show".into(), args),
        _ => panic!("expected {expected}"),
    };
    assert_eq!(name, expected);
    (id, Value::Object(args))
}

fn press(app: &mut App, code: KeyCode) {
    key(app, KeyEvent::new(code, KeyModifiers::NONE), 120).unwrap();
}
fn control(app: &mut App, c: char) {
    key(
        app,
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL),
        120,
    )
    .unwrap();
}
fn paste(app: &mut App, value: &str) {
    event(app, Event::Paste(value.into()), &vec![], 120).unwrap();
}
fn render(app: &mut App, width: u16, height: u16) -> (String, Hits) {
    render_at(app, width, height, jiff::Timestamp::UNIX_EPOCH)
}
fn render_at(app: &mut App, width: u16, height: u16, now: jiff::Timestamp) -> (String, Hits) {
    let (buffer, hits) = render_buffer(app, width, height, now);
    let lines = (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>();
    (lines.join("\n"), hits)
}

fn render_buffer(
    app: &mut App,
    width: u16,
    height: u16,
    now: jiff::Timestamp,
) -> (ratatui::buffer::Buffer, Hits) {
    render_buffer_with_theme(app, width, height, now, theme::Theme::Terminal)
}

fn render_buffer_with_theme(
    app: &mut App,
    width: u16,
    height: u16,
    now: jiff::Timestamp,
    theme: theme::Theme,
) -> (ratatui::buffer::Buffer, Hits) {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    let mut hits = vec![];
    terminal
        .draw(|f| hits = screen::draw(f, app, &theme.palette(), now, std::time::Instant::now()))
        .unwrap();
    (terminal.backend().buffer().clone(), hits)
}
fn mouse(app: &mut App, hits: &Hits, rect: Rect, kind: MouseEventKind) {
    event(
        app,
        Event::Mouse(MouseEvent {
            kind,
            column: rect.x,
            row: rect.y,
            modifiers: KeyModifiers::NONE,
        }),
        hits,
        120,
    )
    .unwrap();
}

#[test]
fn help_lists_available_keyboard_actions_and_returns_to_the_selection() {
    let mut app = ready();
    let selected = app.selected();
    press(&mut app, KeyCode::Char('?'));
    let (help, _) = render(&mut app, 80, 24);
    assert!(help.contains("Keys"), "{help}");
    assert!(help.contains("Views") && help.contains("enter"));
    assert!(
        help.lines()
            .any(|line| line.trim_start().starts_with("1 2 3")
                && line.trim_end().ends_with("needs you, decisions, timeline")),
        "{help}"
    );
    assert!(help.contains("Lists") && help.contains("↑↓"), "{help}");
    press(&mut app, KeyCode::End);
    let (scrolled, _) = render(&mut app, 80, 24);
    assert!(
        !scrolled.lines().nth(1).unwrap().contains('─'),
        "{scrolled}"
    );
    assert!(
        scrolled
            .lines()
            .any(|line| line.split_whitespace().eq(["ctrl-c", "exit"]))
            && !scrolled.contains("↓ Tasks"),
        "{scrolled}"
    );
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.selected(), selected);
}

#[test]
fn browse_routes_search_files_and_timeline_through_keys() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('/'));
    assert_eq!(app.top_layer(), app::Layer::Search);
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Char('A'));
    assert_eq!(app.project_tab(), Some(3));
    press(&mut app, KeyCode::Tab);
    assert_eq!(app.project_tab(), Some(0));
    press(&mut app, KeyCode::Char('3'));
    assert!(matches!(app.loc.view, View::Timeline));
}

#[test]
fn errors_preserve_the_guarded_payload_and_identical_request_identity() {
    let mut app = ready();
    edit_selected(&mut app);
    let full = app.selected();
    respond_to_edit(&mut app, full);
    control(&mut app, 'u');
    paste(&mut app, "Revised title");
    app.submit().unwrap();
    let (id, before) = take_tool(&mut app, "task_update");
    assert_eq!(before["title"], "Revised title");
    assert_eq!(before["if_revision"], 4);
    assert!(!before["request_key"].is_null());
    assert!(before.get("state").is_none());
    app.accept(id, Err(anyhow::anyhow!("connection lost")));
    assert!(app.error);
    assert!(render(&mut app, 80, 24).0.contains("Revised title"));
    app.submit().unwrap();
    let (id, again) = take_tool(&mut app, "task_update");
    assert_eq!(again, before);
    app.accept(id, Err(anyhow::anyhow!("revision conflict")));
    paste(&mut app, " again");
    app.submit().unwrap();
    let (_, after) = take_tool(&mut app, "task_update");
    assert_ne!(after["request_key"], before["request_key"]);
}
#[test]
fn navigation_discards_a_late_reply_and_uses_selected_scope_and_cursor() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('t'));
    let (old, _) = take_tool(&mut app, "task_list");
    app.project("/work/Beta".into());
    let (now, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["project"], "/work/Beta");
    let rows = app.rows.clone();
    app.accept(
        old,
        Ok(Reply::Data(json!({"items":[{"id":"old","title":"old"}]}))),
    );
    assert_eq!(app.rows, rows);
    app.accept(
        now,
        Ok(Reply::Data(json!({
            "items":[{"id":"T2","title":"Beta task"}],"next_cursor":{"after":4},"unavailable":[{"project":PROJECT}]
        }))),
    );
    assert_eq!(app.rows[0]["title"], "Beta task");
    assert!(app.status.contains("1 unavailable"), "{}", app.status);
    press(&mut app, KeyCode::Char(']'));
    let (id, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], json!({"after":4}));
    app.accept(
        id,
        Ok(Reply::Data(
            json!({"items":[{"id":"T3","title":"next row"}]}),
        )),
    );
    assert_eq!(app.rows.len(), 2);
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.status, "End of results");
}
#[test]
fn keyboard_and_actual_rendered_mouse_targets_navigate_and_protect_drafts() {
    let mut app = ready();
    let (wide, hits) = render(&mut app, 160, 40);
    assert!(wide.contains("All projects") && wide.contains("/ search"));
    assert!(!wide.contains(" / Actions"));
    let project = hits
        .iter()
        .find(|(_, h)| matches!(h,Hit::Project(p) if p.ends_with("Beta")))
        .unwrap()
        .0;
    mouse(&mut app, &hits, project, MouseEventKind::ScrollDown);
    assert_eq!(app.sidebar_selection(), Some(1));
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.loc.project.as_deref(), Some("/work/Beta"));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('N'));
    app.submit().unwrap();
    assert!(render(&mut app, 80, 24).0.contains("Title is required"));
    assert!(matches!(app.mode, Mode::Form(_)));
    paste(&mut app, "T2");
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Reviewed ♥");
    press(&mut app, KeyCode::Esc);
    let (narrow, hits) = render(&mut app, 48, 16);
    assert!(narrow.contains("Discard changes?"));
    let keep = hits
        .iter()
        .find(|(_, h)| matches!(h, Hit::Binding(binding) if binding.key == KeyCode::Esc))
        .unwrap()
        .0;
    mouse(
        &mut app,
        &hits,
        keep,
        MouseEventKind::Down(MouseButton::Left),
    );
    assert!(render(&mut app, 48, 16).0.contains("Reviewed ♥"));
    assert!(matches!(app.mode, Mode::Form(_)));
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Enter);
    assert!(matches!(app.mode, Mode::Browse));
    let (small, _) = render(&mut app, 25, 6);
    assert!(small.contains("Enlarge the terminal") && small.contains("Ctrl-C exits"));
    control(&mut app, 'c');
    assert!(app.quit);
}
#[test]
fn log_history_is_owner_scoped() {
    let mut app = ready();
    assert_owner_scoped_log_history(&mut app);
}

fn assert_owner_scoped_log_history(app: &mut App) {
    let mut record = app.selected();
    record["type"] = json!("decision");
    record["resolution"] = json!("answered");
    app.set_view(View::Decision);
    app.loc.owner = record;
    press(app, KeyCode::Char('h'));
    let (id, args) = take_tool(app, "task_history");
    assert_eq!(args["task"], "T1");
    app.accept(
        id,
        Ok(Reply::Data(
            json!({"events":[{"event":{"text":"Progress"}}]}),
        )),
    );
    app.open().unwrap();
    assert!(render(app, 120, 40).0.contains("Progress"));
}

#[test]
fn decisions_preserve_option_order_and_log_history_is_owner_scoped() {
    let mut app = ready();
    press(&mut app, KeyCode::Tab);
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
fn schema_forms_and_unicode_input_do_not_lose_values() {
    let mut app = ready();
    edit_selected(&mut app);
    respond_to_edit(
        &mut app,
        json!({"project":PROJECT,"id":"T1","type":"defect","title":"Before",
            "revision":2,"finding":{"blocking":true}}),
    );
    control(&mut app, 'u');
    paste(&mut app, "a♥界");
    press(&mut app, KeyCode::Left);
    press(&mut app, KeyCode::Backspace);
    press(&mut app, KeyCode::Home);
    press(&mut app, KeyCode::Delete);
    press(&mut app, KeyCode::Right);
    paste(&mut app, ".md");
    let Mode::Form(form) = &mut app.mode else {
        panic!("expected typed Edit form");
    };
    assert_eq!(form.text_input().unwrap().value, "界.md");
    form.toggle_more();
    let blocking = form
        .fields
        .iter()
        .position(|f| f.key == "blocking")
        .unwrap();
    form.fields[blocking].input = form::Editor::from("?");
    assert!(form.arguments().is_err());
    form.focus = form::Focus::Field(blocking);
    form.fields[blocking].input = form::Editor::from("true");
    press(&mut app, KeyCode::Char('z'));
    let Mode::Form(form) = &mut app.mode else {
        unreachable!()
    };
    assert_eq!(form.fields[blocking].input.value, "true");
    form.cycle_choice(1);
    let args = form.arguments().unwrap();
    assert_eq!(args["blocking"], false);
    assert_eq!(args["title"], "界.md");
    assert_eq!(args["project"], PROJECT);
    assert!(matches!(
        app.loc.view,
        View::Tree(crate::tui::app::TaskFilter::Current)
    ));
}

#[test]
fn create_refusal_names_the_task() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('N'));
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Task");
    control(&mut app, 's');
    let (id, _) = take_tool(&mut app, "task_add");
    app.accept(id, Err(anyhow::anyhow!("Daemon unavailable")));
    let screen = render(&mut app, 120, 40).0;
    assert!(screen.contains("Ori did not create the task."), "{screen}");
}

#[test]
fn typed_create_form_retains_unicode_and_validates_required_fields() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('N'));
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "a♥界");
    press(&mut app, KeyCode::Left);
    press(&mut app, KeyCode::Backspace);
    press(&mut app, KeyCode::Home);
    press(&mut app, KeyCode::Delete);
    press(&mut app, KeyCode::Right);
    paste(&mut app, ".md");

    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Evidence");
    app.submit().unwrap();
    let (_, args) = take_tool(&mut app, "task_add");
    assert_eq!(args["title"], "界.md");
    assert_eq!(args["project"], PROJECT);
    assert_eq!(args["desc"], "Evidence");
    assert_eq!(args["status"], "planned");
    assert!(matches!(
        app.loc.view,
        View::Tree(crate::tui::app::TaskFilter::Current)
    ));
}

#[test]
fn scrolling_to_end_leaves_the_last_wrapped_line_visible() {
    let mut app = ready();
    app.open().unwrap();
    let long = (0..65)
        .map(|i| format!("line {i} work continued"))
        .collect::<Vec<_>>()
        .join("\n");
    respond(
        &mut app,
        json!({"record":{"id":"T1","title":"Long text","desc":long,"revision":2},"page":{"items":[]}}),
    );
    press(&mut app, KeyCode::End);
    let (screen, _) = render(&mut app, 48, 16);
    assert!(screen.contains("line 64 work continued"), "{screen}");
    press(&mut app, KeyCode::Home);
    assert!(render(&mut app, 48, 16).0.contains("Long text"));
}
#[test]
fn clearing_an_optional_field_removes_the_current_assignment() {
    let mut app = ready();
    app.rows[0]["assignee"] = json!("Owner");
    edit_selected(&mut app);
    let full = app.selected();
    respond_to_edit(&mut app, full);
    let Mode::Form(f) = &mut app.mode else {
        panic!()
    };
    f.focus = form::Focus::Field(f.fields.iter().position(|v| v.key == "assignee").unwrap());
    control(&mut app, 'u');
    app.submit().unwrap();
    let (_, args) = take_tool(&mut app, "task_update");
    assert_eq!(args.get("assignee"), Some(&Value::Null));
}

#[test]
fn forms_load_the_exact_owner_and_discard_replies_when_focus_changes() {
    let mut app = ready();
    edit_selected(&mut app);
    let (id, args) = take_task_write(&mut app, form::TaskWrite::Edit);
    assert_eq!(args, json!({"project":PROJECT,"task":"T1"}));
    press(&mut app, KeyCode::Esc);
    app.project("/work/Beta".into());
    app.accept(
        id,
        Ok(Reply::TaskWriteDetails(TaskWriteDetails {
            record: json!({"id":args["task"],"title":"Late","revision":7}),
            ..TaskWriteDetails::default()
        })),
    );
    assert!(matches!(app.mode, Mode::Browse));
    respond(
        &mut app,
        json!({"items":[{"id":"T2","type":"task","title":"Now","revision":2}]}),
    );
    edit_selected(&mut app);
    let (request, scope) = take_task_write(&mut app, form::TaskWrite::Edit);
    assert_eq!(scope, json!({"project":"/work/Beta","task":"T2"}));
    app.accept(
        request,
        Ok(Reply::TaskWriteDetails(TaskWriteDetails {
            record: json!({"id":"T2","type":"task","title":"Now","revision":2}),
            ..TaskWriteDetails::default()
        })),
    );
    let Mode::Form(form) = &app.mode else {
        panic!("expected typed Edit form")
    };
    assert!(form.is_write(super::form::TaskWrite::Edit));
    assert_eq!(form.title, "Edit T2");
    assert_eq!(form.fields[0].input.value, "Now");
}
#[test]
fn shared_project_names_remain_distinct_in_the_workspace_project_picker() {
    let paths = ["/work/qa/shared".into(), "/work/prod/shared".into()];
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":paths.iter().map(|p:&String|json!({"project":p})).collect::<Vec<_>>(), "counts":{"open_decisions":0,"blocked":0}}),
        vec![],
    );
    press(&mut app, KeyCode::Char('6'));
    press(&mut app, KeyCode::Tab);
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
fn scoped_inbox_reads_exact_decision_and_retains_duplicate_choice_by_ordinal() {
    let mut app = ready();
    let addr = json!("BETA-Q-3");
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

fn review_first_option(app: &mut App) {
    let decision = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Which lamp?",
        "revision":7,"resolution":"open","options":["First","Second"],"parent":"T1","detail_loaded":true});
    app.loc.owner = decision;
    app.set_view(View::Decision);
    app.loc.index = 0;
    app.rows = vec![
        json!({"option":0,"title":"First"}),
        json!({"option":1,"title":"Second"}),
    ];
    press(app, KeyCode::Enter);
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
    press(&mut app, KeyCode::Tab);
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
        assert_eq!(
            rows.lines()
                .find(|line| line.contains("↑ "))
                .map(str::trim)
                .unwrap_or(""),
            up,
            "{text}"
        );
        assert_eq!(
            rows.lines()
                .find(|line| line.contains("↓ "))
                .map(str::trim)
                .unwrap_or(""),
            down,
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
            text.contains("reviewer answered this decision 1m ago"),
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
            .all(|cell| !cell.modifier.contains(Modifier::REVERSED))
    );
}

fn written_card(answer: Option<&str>) -> App {
    let mut app = ready();
    press(&mut app, KeyCode::Tab);
    let resolution = if answer.is_some() { "answered" } else { "open" };
    let question = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Which supplier?",
        "resolution":resolution,"revision":7,"options":[],"answer":answer});
    respond(&mut app, json!({"items":[question]}));
    press(&mut app, KeyCode::Enter);
    respond(&mut app, question);
    app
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
    let footer = screen.lines().last().unwrap();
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
        screen.lines().last().unwrap().trim(),
        "ctrl-s record answer · tab next field · esc back"
    );
}

#[test]
fn search_refusal_preserves_fix_lines() {
    let mut app = ready();
    find(&mut app, "lamp");
    let (id, _) = take_tool(&mut app, "search_query");
    app.accept(
        id,
        Err(service::ServiceError {
            code: Some(crate::error::ErrorCode::Conflict),
            message: "Unavailable".into(),
            fix: "Check settings.\nTry again.".into(),
            detail: Value::Null,
        }
        .into()),
    );
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.lines().any(|line| line.trim() == "Try again."),
        "{screen}"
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
            ("You", theme::Role::Text, true),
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
            .all(|cell| !cell.modifier.contains(Modifier::REVERSED))
    );
    control(&mut app, 's');
    let (_, args) = take_tool(&mut app, "task_answer");
    assert_eq!(args["answer"], "Another supplier\nThe contract is ready.");
    assert_eq!(args["reason"], "Lower cost");
}

fn take_settings(app: &mut App) -> u64 {
    let (id, query) = app.requests.pop().expect("settings request");
    assert!(matches!(query, Query::Settings));
    id
}

fn settings(app: &mut App, semantic_search: bool, semantic_fix: Option<&str>) {
    let id = take_settings(app);
    app.accept(
        id,
        Ok(Reply::Settings(service::Settings {
            semantic_search,
            semantic_fix: semantic_fix.map(str::to_owned),
        })),
    );
}

fn find(app: &mut App, query: &str) {
    press(app, KeyCode::Char('/'));
    settings(app, true, None);
    paste(app, query);
    app.request_search();
}

#[test]
fn search_groups_tasks_and_project_files_and_restores_selection() {
    let mut app = ready();
    find(&mut app, "目標");
    let (id, args) = take_tool(&mut app, "search_query");
    assert_eq!(
        args,
        json!({"project":PROJECT,"text":"目標","mode":"ranked","verbose":true,"active_only":true})
    );
    let hit = |project: &str, task: &str, field: &str| {
        json!({
            "project":project,"task_id":task,"task_title":"Inspect source","task_status":"in-progress","field":field,"snippet":"目標",
        })
    };
    app.accept(
        id,
        Ok(Reply::Data(json!({"items":[
        hit(PROJECT, "T1", "description"), hit(PROJECT, "T1", "description"),
        hit(PROJECT, "T1", "note"), hit(PROJECT, "T1", "requirements"),
        {"project":PROJECT,"artifact":"plan.md","snippet":"目標"},
        {"project":PROJECT,"artifact":"plan.md","snippet":"目標"}
    ],"next_cursor":"next"}))),
    );
    press(&mut app, KeyCode::Down);
    app.search.as_mut().unwrap().more();
    app.request_search();
    let (id, args) = take_tool(&mut app, "search_query");
    assert_eq!(args["cursor"], "next");
    app.accept(
        id,
        Ok(Reply::Data(json!({"items":[
            hit(PROJECT, "T1", "title"), hit("/work/Beta", "T1", "title")
        ]}))),
    );
    for (w, h) in [(80, 24), (120, 40), (160, 40)] {
        let screen = render(&mut app, w, h).0;
        assert!(screen.lines().any(|s| s.trim() == "Project files"));
        assert!(screen.lines().position(|s| s.contains("plan.md")).unwrap() < 20);
    }
    let search = app.search.as_ref().unwrap();
    assert_eq!(search.results.tasks.len(), 2);
    assert_eq!(search.results.tasks[0].fields.len(), 2);
    assert!(search.results.tasks[0].title.is_some());
    assert_eq!(search.results.files.len(), 1);
    assert_eq!(search.selected, 2);
    press(&mut app, KeyCode::Enter);
    let (_, query) = app.requests.last().unwrap();
    assert!(
        matches!(query, Query::FileDetails(args) if args["project"] == PROJECT && args["name"] == "plan.md")
    );
    respond(&mut app, json!({"name":"plan.md","source":"stored"}));
    assert!(app.loc.view == View::File);
    press(&mut app, KeyCode::Esc);
    let search = app.search.as_ref().unwrap();
    assert_eq!(search.editor.value, "目標");
    assert_eq!(search.selected, 2);
    assert!(
        app.requests
            .iter()
            .all(|(_, query)| !matches!(query, Query::Settings))
    );
    app.requests.clear();

    press(&mut app, KeyCode::Up);
    press(&mut app, KeyCode::Enter);
    let (_, query) = app.requests.last().unwrap();
    assert!(
        matches!(query, Query::Task { project, id, .. } if project == "/work/Beta" && id == "T1")
    );
    respond(
        &mut app,
        json!({"record":{"project":"/work/Beta","id":"T1","title":"Inspect source"}}),
    );
    assert_eq!(app.top_layer(), app::Layer::Task);
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), app::Layer::Search);
    assert_eq!(app.search.as_ref().unwrap().selected, 1);
}

fn queued_search_file_activation() -> (App, u64) {
    let mut app = ready();
    find(&mut app, "lantern");
    respond(
        &mut app,
        json!({"items":[
            {"project":PROJECT,"task_id":"Q1","task_title":"Which lantern?","task_type":"decision","field":"question"},
            {"project":PROJECT,"artifact":"plan.md","snippet":"The lantern goes on berth 1."}
        ]}),
    );
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"id":"Q1","type":"decision","title":"Which lantern?","status":"planned"}),
    );
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Search);
    assert!(app.busy());
    let (refresh, _) = take_tool(&mut app, "task_list");

    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    (app, refresh)
}

fn assert_search_file_activation_cancelled(mut app: App, refresh: u64) {
    app.accept(refresh, Ok(Reply::Data(json!({"items":[]}))));
    assert!(
        app.requests
            .iter()
            .all(|(_, query)| !matches!(query, Query::FileDetails(_))),
        "invalidated search requested file details"
    );
    assert_eq!(app.top_layer(), Layer::Search);
    assert!(app.loc.view != View::File);
}

#[test]
fn search_file_activation_cancelled_by_query_edit() {
    let (mut app, refresh) = queued_search_file_activation();
    press(&mut app, KeyCode::Char('s'));
    assert_eq!(app.search.as_ref().unwrap().editor.value, "lanterns");
    assert_search_file_activation_cancelled(app, refresh);
}

#[test]
fn search_file_activation_cancelled_by_scope_change() {
    let (mut app, refresh) = queued_search_file_activation();
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Right);
    assert!(app.search.as_ref().unwrap().results.files.is_empty());
    assert_search_file_activation_cancelled(app, refresh);
}

#[test]
fn search_file_activation_waits_for_the_browse_refresh_after_escaping_a_result() {
    let (mut app, refresh) = queued_search_file_activation();
    app.accept(refresh, Ok(Reply::Data(json!({"items":[]}))));
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::FileDetails(args))]
            if args["project"] == PROJECT && args["name"] == "plan.md"),
        "activation should open the file after the refresh"
    );
    respond(&mut app, json!({"name":"plan.md","source":"stored"}));
    assert!(app.loc.view == View::File);
    press(&mut app, KeyCode::Esc);
    let search = app.search.as_ref().unwrap();
    assert_eq!(search.editor.value, "lantern");
    assert_eq!(search.selected, 1);
}

#[test]
fn search_uses_a_decisions_question_as_its_title_match() {
    let mut app = ready();
    find(&mut app, "lantern");
    respond(
        &mut app,
        json!({"items":[
            {"project":PROJECT,"task_id":"Q1","task_title":"Which lantern?","task_type":"decision",
                "field":"question","snippet":"Which lantern?","highlights":[{"start_byte":6,"end_byte":13}]},
            {"project":PROJECT,"task_id":"Q1","field":"description","snippet":"Test the lantern."},
            {"project":PROJECT,"task_id":"Q1","field":"note","snippet":"Inspect the lantern."}
        ]}),
    );
    let result = &app.search.as_ref().unwrap().results.tasks[0];
    assert_eq!(
        result.title.as_ref().map(|hit| &hit["field"]),
        Some(&json!("question"))
    );
    assert_eq!(
        result
            .fields
            .iter()
            .map(|hit| hit["field"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["description", "note"]
    );
    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        screen
            .lines()
            .any(|line| line.contains("Q1") && line.contains("Which lantern?"))
    );
    assert_eq!(screen.matches("Which lantern?").count(), 1);
}

#[test]
fn search_rereads_settings_on_reconnect_without_refreshing_on_project_changes() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('/'));
    for key in [KeyCode::Tab, KeyCode::Tab, KeyCode::Left] {
        press(&mut app, key);
    }
    settings(&mut app, false, Some("The daemon's specific fix."));
    assert!(
        render(&mut app, 80, 24)
            .0
            .contains("The daemon's specific fix.")
    );
    press(&mut app, KeyCode::BackTab);
    press(&mut app, KeyCode::BackTab);
    paste(&mut app, "lantern");
    app.request_search();
    assert!(app.requests.is_empty());
    app.changed(changes::Update::Changed {
        project: PROJECT.into(),
        generation: Some(42),
    });
    assert!(app.requests.is_empty());
    app.changed(changes::Update::Offline("Disconnected".into()));
    app.changed(changes::Update::Online);
    settings(&mut app, true, None);
    app.request_search();
    let (_, args) = take_tool(&mut app, "search_query");
    assert_eq!(args["mode"], "semantic");
    assert_eq!(args["text"], "lantern");
}

#[test]
fn search_keeps_the_browse_view_live_and_renders_at_each_design_size() {
    use ratatui::style::{Color, Modifier};
    use theme::Role;
    let mut app = ready();
    find(&mut app, "lantern");
    respond(
        &mut app,
        json!({"items":[
            {"project":PROJECT,"task_id":"BCN-M-4","task_title":"Commission the lantern","task_status":"in-progress",
                "field":"title","snippet":"Commission the lantern","highlights":[{"start_byte":15,"end_byte":22}]},
            {"project":PROJECT,"task_id":"BCN-M-4","source_label":"Description","field":"description",
                "snippet":"Before the lantern test."},
            {"project":PROJECT,"task_id":"BCN-D-7","task_title":"Lantern rotation drifts","task_status":"blocked",
                "field":"title","snippet":"Lantern rotation drifts","highlights":[{"start_byte":0,"end_byte":7}]},
            {"project":PROJECT,"artifact":"harbour-plan.md","snippet":"The lantern goes on berth 1.","highlights":[{"start_byte":4,"end_byte":11}]}
        ]}),
    );
    app.changed(changes::Update::Changed {
        project: PROJECT.into(),
        generation: Some(42),
    });
    app.refresh_if_changed();
    overview_reply(
        &mut app,
        json!({
            "projects":[{"project":PROJECT}],"counts":{"open_decisions":0,"blocked":0}
        }),
        vec![],
    );
    let (id, _) = take_tool(&mut app, "task_list");
    app.accept(
        id,
        Ok(Reply::Data(
            json!({"items":[{"project":PROJECT,"id":"T1","title":"Updated below search"}]}),
        )),
    );
    assert_eq!(app.rows[0]["title"], "Updated below search");

    for theme in THEMES {
        let palette = theme.palette();
        for (width, height) in [(80, 24), (120, 40), (160, 40)] {
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            terminal
                .draw(|frame| {
                    screen::draw(
                        frame,
                        &mut app,
                        &palette,
                        jiff::Timestamp::UNIX_EPOCH,
                        std::time::Instant::now(),
                    );
                })
                .unwrap();
            let buffer = terminal.backend().buffer();
            let lines = buffer
                .content()
                .chunks(usize::from(width))
                .map(|line| {
                    line.iter()
                        .map(ratatui::buffer::Cell::symbol)
                        .collect::<String>()
                })
                .collect::<Vec<_>>();
            assert!(lines[2].contains("/ lantern▏"), "{theme:?} {width}");
            assert!(
                lines[3].contains("In Alpha · Best match · closed hidden"),
                "{theme:?} {width}"
            );
            assert!(
                lines[5].contains("▌BCN-M-4") && lines[5].contains("◐ In progress"),
                "{:?}",
                lines[5]
            );
            let y = lines
                .iter()
                .position(|line| line.contains("Lantern rotation drifts"))
                .unwrap();
            let x = lines[y].find("Lantern rotation drifts").unwrap();
            let match_cell = &buffer[(x as u16, y as u16)];
            assert!(match_cell.modifier.contains(Modifier::BOLD));
            assert_eq!(
                match_cell.fg,
                palette.style(Role::Accent).fg.unwrap_or(Color::Reset)
            );
            let heading = lines
                .iter()
                .position(|s| s.trim() == "Project files")
                .unwrap();
            assert!(lines[heading + 1].contains("harbour-plan.md") && heading < 18);
            let file = &lines[heading + 1];
            let x = file[..file.find("lantern").unwrap()].chars().count();
            let matched = &buffer[(x as u16, heading as u16 + 1)];
            assert!(matched.modifier.contains(Modifier::BOLD));
            assert_eq!(
                matched.fg,
                palette.style(Role::Accent).fg.unwrap_or(Color::Reset)
            );
            let setting = lines.iter().position(|s| s.contains("Best match")).unwrap();
            let x = lines[setting][..lines[setting].find("Best match").unwrap()]
                .chars()
                .count();
            assert_eq!(
                buffer[(x as u16, setting as u16)].fg,
                palette.style(Role::Muted).fg.unwrap_or(Color::Reset)
            );
            let footer = lines.last().unwrap();
            assert!(
                footer.contains("2 tasks, 1 file") && !footer.contains("? keys"),
                "{footer}"
            );
        }
    }
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.rows[0]["title"], "Updated below search");
}

#[test]
fn overview_drives_badge_and_projects_counts() {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"open_tasks":3,"states":{"planned":4,"blocked":1},"open_decisions":15,"blocked":0},
          "decisions_open":[{"project":PROJECT,"id":"Q1","type":"decision","title":"Choose now"}]}),
        vec![json!({"project":PROJECT,"task_id":"T1","state":"waiting","title":"Await delivery"})],
    );
    let (screen, _) = render(&mut app, 120, 32);
    assert!(screen.contains("Needs you 16"), "{screen}");
    assert!(
        screen.lines().any(|line| line.starts_with(" 4 All tasks")
            && line
                .split('│')
                .next()
                .unwrap()
                .trim_end()
                .ends_with("5 open"))
            && screen.lines().any(|line| line.starts_with(" 5 All flows")
                && line.split('│').next().unwrap().trim_end().ends_with('1')),
        "{screen}"
    );
}

#[test]
fn create_child_sends_parent_type_and_creator_identity() {
    let mut app = ready();
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"record":{"project":PROJECT,"id":"T1","title":"Inspect source","type":"task"}}),
    );
    press(&mut app, KeyCode::Char('a'));
    press(&mut app, KeyCode::Char('n'));
    let kinds = operations::KINDS
        .into_iter()
        .filter(|key| *key != "decision")
        .collect::<Vec<_>>();
    let mut observed = Vec::new();
    for _ in &kinds {
        let Mode::Form(form) = &app.mode else {
            panic!("create form")
        };
        observed.push(form.fields[0].input.value.clone());
        assert_eq!(
            form.field_display(&form.fields[0]),
            crate::vocabulary::kind_label(&form.fields[0].input.value)
        );
        press(&mut app, KeyCode::Right);
    }
    assert!(
        kinds
            .iter()
            .all(|kind| observed.iter().any(|actual| actual == kind))
    );
    assert!(!observed.iter().any(|kind| kind == "decision"));
    for _ in 0..4 {
        press(&mut app, KeyCode::Right);
    }
    press(&mut app, KeyCode::Tab);
    for (index, text) in ["Milestone", "Body"].iter().enumerate() {
        if index > 0 {
            press(&mut app, KeyCode::Tab);
        }
        paste(&mut app, text);
    }
    app.submit().unwrap();
    let (_, args) = take_tool(&mut app, "task_add");
    assert_eq!(args["parent"], "T1");
    assert_eq!(args["type"], "milestone");
    assert_eq!(args["author"], json!({"kind":"owner"}));
    assert!(args.get("id").is_none());
}

const THEMES: [theme::Theme; 3] = [
    theme::Theme::Terminal,
    theme::Theme::Light,
    theme::Theme::Dark,
];
const FOREGROUND_ROLES: [theme::Role; 9] = [
    theme::Role::Text,
    theme::Role::Muted,
    theme::Role::Faint,
    theme::Role::Accent,
    theme::Role::SelectionText,
    theme::Role::Success,
    theme::Role::Failure,
    theme::Role::Attention,
    theme::Role::Needs,
];
const MINIMUM_TEXT_CONTRAST: f64 = 4.5;
const MINIMUM_INDICATOR_CONTRAST: f64 = 3.0;
const RATIO_PRECISION: f64 = 100.;
const ANSI_SLOTS: u8 = 16;

fn rgb(color: Option<ratatui::style::Color>) -> [u8; 3] {
    match color {
        Some(ratatui::style::Color::Rgb(r, g, b)) => [r, g, b],
        other => panic!("expected an RGB colour, found {other:?}"),
    }
}
fn contrast(a: [u8; 3], b: [u8; 3]) -> f64 {
    fn luminance([r, g, b]: [u8; 3]) -> f64 {
        let linear = |v: u8| {
            let c = f64::from(v) / 255.;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
    }
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
fn drawn(
    style: Style,
) -> (
    Option<ratatui::style::Color>,
    Option<ratatui::style::Color>,
    ratatui::style::Modifier,
) {
    (style.fg, style.bg, style.add_modifier)
}
fn cell_drawn(
    cell: &ratatui::buffer::Cell,
) -> (
    Option<ratatui::style::Color>,
    Option<ratatui::style::Color>,
    ratatui::style::Modifier,
) {
    (Some(cell.fg), Some(cell.bg), cell.modifier)
}
fn ansi_or_default(color: Option<ratatui::style::Color>) -> bool {
    use ratatui::style::Color;
    match color {
        None | Some(Color::Reset) => true,
        Some(Color::Indexed(n)) => n < ANSI_SLOTS,
        Some(Color::Rgb(..)) => false,
        Some(_) => true,
    }
}

#[test]
fn every_design_contrast_pair_meets_its_ratio() {
    use theme::Role::*;
    type Pair = (theme::Role, theme::Role, f64);
    let design: [(theme::Theme, &[Pair]); 2] = [
        (
            theme::Theme::Light,
            &[
                (Text, Canvas, 13.44),
                (Text, Surface, 11.96),
                (Muted, Canvas, 5.07),
                (Muted, Surface, 4.51),
                (Accent, Canvas, 5.20),
                (Accent, Surface, 4.62),
                (SelectionText, Selection, 12.22),
                (Success, Canvas, 5.10),
                (Success, Surface, 4.54),
                (Failure, Canvas, 7.22),
                (Failure, Surface, 6.42),
                (Attention, Canvas, 5.07),
                (Attention, Surface, 4.51),
                (Needs, Canvas, 5.08),
                (Needs, Surface, 4.52),
            ],
        ),
        (
            theme::Theme::Dark,
            &[
                (Text, Canvas, 14.21),
                (Text, Surface, 12.37),
                (Muted, Canvas, 5.93),
                (Muted, Surface, 5.16),
                (Accent, Canvas, 6.66),
                (Accent, Surface, 5.80),
                (SelectionText, Selection, 8.16),
                (Success, Canvas, 6.49),
                (Success, Surface, 5.65),
                (Failure, Canvas, 6.54),
                (Failure, Surface, 5.69),
                (Attention, Canvas, 7.12),
                (Attention, Surface, 6.20),
                (Needs, Canvas, 6.54),
                (Needs, Surface, 5.70),
            ],
        ),
    ];
    for (theme, pairs) in design {
        let palette = theme.palette();
        for &(fg, bg, expected) in pairs {
            let ratio = contrast(rgb(palette.style(fg).fg), rgb(palette.style(bg).bg));
            assert_eq!(
                (ratio * RATIO_PRECISION).round() / RATIO_PRECISION,
                expected,
                "{theme:?} {fg:?} on {bg:?}"
            );
            assert!(
                ratio >= MINIMUM_TEXT_CONTRAST,
                "{theme:?} {fg:?} on {bg:?} {ratio}"
            );
        }
    }
}

#[test]
fn terminal_theme_uses_default_colours_attributes_and_ansi_slots_only() {
    use theme::Role::*;
    let palette = theme::Theme::Terminal.palette();
    for role in [Canvas, Surface, Selection]
        .into_iter()
        .chain(FOREGROUND_ROLES)
    {
        let style = palette.style(role);
        assert!(
            ansi_or_default(style.fg) && ansi_or_default(style.bg),
            "{role:?} {style:?}"
        );
    }
}

#[test]
fn a_selected_row_replaces_a_glyph_in_the_marker_column() {
    use ratatui::buffer::Buffer;
    use theme::Role;

    for theme in THEMES {
        let palette = theme.palette();
        let area = Rect::new(0, 0, 2, 1);
        let mut buffer = Buffer::empty(area);
        palette.fill(&mut buffer, area);
        buffer[(0, 0)].set_symbol("›");
        theme::DrawContext::new(&palette, true).select(&mut buffer, area, true);
        let bar = &buffer[(0, 0)];
        assert_eq!(
            bar.symbol(),
            theme::SELECTION_BAR,
            "{theme:?} marker column"
        );
        let accent = palette
            .style(Role::Canvas)
            .patch(palette.style(Role::Accent));
        assert_eq!(cell_drawn(bar), drawn(accent), "{theme:?} marker style");
    }
}

#[test]
fn selection_requires_room_for_both_the_bar_and_fill() {
    use ratatui::buffer::Buffer;

    let area = Rect::new(0, 0, 1, 1);
    for theme in THEMES {
        let palette = theme.palette();
        let mut buffer = Buffer::empty(area);
        palette.fill(&mut buffer, area);
        buffer[(0, 0)].set_symbol("›");
        let before = buffer.clone();
        theme::DrawContext::new(&palette, true).select(&mut buffer, area, true);
        assert_eq!(buffer, before, "{theme:?}");
    }
}

#[test]
fn selection_fill_rejects_every_foreground_role_except_selection_text() {
    use ratatui::buffer::Buffer;
    use theme::Role;

    for theme in THEMES {
        let palette = theme.palette();
        let canvas = palette.style(Role::Canvas);
        let fill = palette.style(Role::Selection);
        let selected = fill.patch(palette.style(Role::SelectionText));
        let area = Rect::new(0, 0, 2, 1);
        for role in [Role::Canvas, Role::Surface, Role::Selection]
            .into_iter()
            .chain(FOREGROUND_ROLES)
        {
            let incoming = canvas.patch(palette.style(role));
            let mut buffer = Buffer::empty(area);
            buffer[(1, 0)].set_symbol("x").set_style(incoming);
            theme::DrawContext::new(&palette, true).select(&mut buffer, area, true);
            let actual = cell_drawn(&buffer[(1, 0)]);
            assert_eq!(actual, drawn(selected), "{theme:?} {role:?} on the fill");
            if !matches!(theme, theme::Theme::Terminal) && role != Role::SelectionText {
                assert_ne!(
                    actual.0, incoming.fg,
                    "{theme:?} retained the foreground of {role:?} on the fill"
                );
            }
        }
    }
}

#[test]
fn a_selected_row_takes_selection_text_on_the_fill_and_an_accent_bar_on_the_canvas() {
    use ratatui::{buffer::Buffer, style::Modifier, text::Span};
    use theme::Role;
    for theme in THEMES {
        let palette = theme.palette();
        let spans: Vec<Span> = FOREGROUND_ROLES
            .iter()
            .map(|&role| Span::styled(format!("{role:?} "), palette.style(role)))
            .collect();
        let width = spans.iter().map(Span::width).sum::<usize>() as u16 + 1;
        let area = Rect::new(0, 0, width, 1);
        let mut buffer = Buffer::empty(area);
        palette.fill(&mut buffer, area);
        buffer.set_line(1, 0, &ratatui::text::Line::from(spans), width - 1);
        theme::DrawContext::new(&palette, true).select(&mut buffer, area, true);
        let selected = palette
            .style(Role::Selection)
            .patch(palette.style(Role::SelectionText));
        let bar = &buffer[(0, 0)];
        assert_eq!(bar.symbol(), theme::SELECTION_BAR, "{theme:?}");
        let accent = palette
            .style(Role::Canvas)
            .patch(palette.style(Role::Accent));
        assert_eq!(cell_drawn(bar), drawn(accent), "{theme:?} bar");
        for x in 1..width {
            let cell = &buffer[(x, 0)];
            assert_eq!(
                cell_drawn(cell),
                drawn(selected),
                "{theme:?} {:?} keeps a role on the fill",
                cell.symbol()
            );
        }
        if matches!(theme, theme::Theme::Terminal) {
            assert!(
                selected
                    .add_modifier
                    .contains(Modifier::REVERSED | Modifier::BOLD)
            );
            assert!(!bar.modifier.contains(Modifier::REVERSED));
            continue;
        }
        assert!(selected.add_modifier.contains(Modifier::BOLD));
        let fill = rgb(palette.style(Role::Selection).bg);
        assert!(
            contrast(rgb(selected.fg), fill) >= MINIMUM_TEXT_CONTRAST,
            "{theme:?}"
        );
        assert!(
            contrast(rgb(bar.style().fg), rgb(bar.style().bg)) >= MINIMUM_INDICATOR_CONTRAST,
            "{theme:?} bar contrast"
        );
    }
}

#[test]
fn a_selected_timeline_entry_keeps_its_time_and_marks_its_heading() {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::Timeline))
        .unwrap();
    respond(
        &mut app,
        json!({"items":[{"event_id":"E","task_id":"T1","type":"created","title":"Timeline sample",
            "recorded_at":"2026-12-17T13:45:00Z","text":"Inspect the new lamp."}]}),
    );

    let (screen, hits) = render(&mut app, 80, 24);
    let rows = hits
        .iter()
        .filter_map(|(row, hit)| matches!(hit, Hit::Open(0)).then_some(*row))
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 2, "{screen}");
    assert_eq!(rows[0].height, 1);
    assert_eq!(rows[1].y, rows[0].y + 1);
    let lines = screen.lines().collect::<Vec<_>>();
    let heading = lines[usize::from(rows[0].y)]
        .chars()
        .skip(usize::from(rows[0].x))
        .collect::<String>();
    assert!(heading.starts_with("▌13:45"), "{screen}");
    assert!(heading.contains("Timeline sample"), "{screen}");
    assert!(lines[usize::from(rows[1].y)].contains("Inspect the new lamp."));
    assert_eq!(screen.matches('▌').count(), 1, "{screen}");
}

#[test]
fn timeline_rows_and_details_fit_with_one_focused_selection() {
    let mut app = ready();
    app.time =
        time::LocalTime::new(jiff::tz::TimeZone::posix("EET-2EEST,M3.5.0/3,M10.5.0/4").unwrap());
    let now = "2026-12-17T22:30:00Z".parse().unwrap();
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
        if width >= 120 {
            assert_eq!(first.x, 25);
        }
        let lines = screen.lines().collect::<Vec<_>>();
        for (index, header, expected) in [
            (
                0,
                "Today",
                "▌00:23  harbour-reviewer ○ Planned → ■ Blocked  T1 Inspect the light",
            ),
            (1, "Yesterday", " 23:21  You asked Q2 Which lamp?"),
            (
                2,
                "Monday 7 December",
                " —      You logged progress on T1 Inspect the light",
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
            assert!(main(row.y).starts_with(expected), "{screen}");
            assert_eq!(main(row.y).contains("  Alpha"), width >= 120, "{screen}");
        }
        assert!(
            lines[usize::from(first.y + 1)].contains("“The lamp failed.”"),
            "{screen}"
        );
        let technical = [
            "0123456789ab0123456789ab01234567",
            "revision 339",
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
        assert!(expanded.contains("Event 0123456789ab0123456789ab01234567 · revision 339"));
        assert!(expanded.contains("2026-12-17T22:23:40.045Z"));

        for theme in THEMES {
            for project_focus in [false, true] {
                app.set_focused_project(project_focus.then_some(0), width == 80 && project_focus);
                let palette = theme.palette();
                let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                terminal
                    .draw(|frame| {
                        screen::draw(frame, &mut app, &palette, now, std::time::Instant::now());
                    })
                    .unwrap();
                let buffer = terminal.backend().buffer();
                let bars: Vec<_> = (0..height)
                    .flat_map(|y| (0..width).map(move |x| (x, y)))
                    .filter(|&cell| buffer[cell].symbol() == "▌")
                    .collect();
                assert_eq!(bars.len(), 1, "{theme:?} {width} {project_focus}");
                let (x, y) = bars[0];
                if project_focus {
                    let label = (x..width)
                        .map(|x| buffer[(x, y)].symbol())
                        .collect::<String>();
                    assert!(label.contains("Alpha"), "{theme:?} {width}: {label}");
                } else {
                    assert_eq!((x, y), (first.x, first.y));
                }
            }
            app.set_focused_project(None, false);
        }
        press(&mut app, KeyCode::Char('i'));
        assert!(
            !render_at(&mut app, width, height, now)
                .0
                .contains("revision 339")
        );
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
            json!({"record":{"id":"T1","type":"decision"},"page":{"items":[]}}),
        )),
    );
    assert!(app.inspector.is_none());
    assert!(app.loc.view == View::Decision);
    assert_eq!(app.loc.owner["id"], "T1");
}

#[test]
fn task_inspector_browses_timeline_with_valid_filters() {
    for (logs, expected_filter) in [
        (false, json!({"task":"T1"})),
        (true, json!({"task":"T2","event":["log"]})),
    ] {
        let mut app = ready();
        app.open().unwrap();
        let record = json!({"project":PROJECT,"id":"T1","parent":"T2","root":{"id":"T2"}});
        respond(&mut app, json!({"record":record,"page":{"items":[]}}));
        app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Timeline))
            .unwrap();
        respond(&mut app, json!({"record":record,"page":{"items":[]}}));

        app.inspector_action(app::InspectorAction::BrowseTimeline(logs))
            .unwrap();

        let (id, args) = take_tool(&mut app, "timeline");
        operations::lookup("timeline")
            .unwrap()
            .validate(args.as_object().unwrap())
            .expect("valid timeline arguments");
        let mut expected_args = expected_filter.clone();
        expected_args["project"] = PROJECT.into();
        expected_args["limit"] = 25.into();
        assert_eq!(args, expected_args);
        assert_eq!(app.loc.owner, expected_filter);
        assert_eq!(app.project_tab(), None);

        app.accept(id, Ok(Reply::Data(json!({"items":[]}))));
        app.loc.owner["query"] = "event=created".into();
        app.load(false);
        let (_, args) = take_tool(&mut app, "timeline");
        assert_eq!(args, expected_args);
    }
}

#[test]
fn timeline_period_error_wraps_at_eighty_columns() {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::Timeline))
        .unwrap();
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('f'));
    press(&mut app, KeyCode::BackTab);
    press(&mut app, KeyCode::BackTab);
    paste(&mut app, "not-a-date");
    control(&mut app, 's');

    let (screen, _) = render(&mut app, 80, 24);
    let text = screen.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        text.contains(
            "Period from: Enter a date (YYYY-MM-DD) or a local date and time (YYYY-MM-DD HH:MM)"
        ),
        "{screen}"
    );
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
    assert_eq!(args["project"], PROJECT);
    assert!(
        args.get("event").is_none(),
        "daemon excludes logs by default"
    );
    app.accept(initial, Ok(Reply::Data(json!({"items":[]}))));
    app.time = time::LocalTime::new(jiff::tz::TimeZone::get("Europe/Kyiv").unwrap());
    press(&mut app, KeyCode::Char('f'));
    select_timeline_notes(&mut app);
    press(&mut app, KeyCode::Char(' '));
    press(&mut app, KeyCode::Tab);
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
            "project":PROJECT,"limit":25,"task":"T1","event":["note","log"],
            "since":"2026-11-30T22:00:00Z","until":"2026-12-03T06:15:00Z",
        })
    );
    let cursor = json!({"after":1});
    let latest = json!({"event_id":"latest","task_id":"T1","type":"note","text":"Newest note"});
    let oldest = json!({"event_id":"oldest","task_id":"T1","type":"log","text":"First log"});
    app.accept(
        first,
        Ok(Reply::Data(json!({"items":[latest],"next_cursor":cursor}))),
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
        Ok(Reply::Data(json!({"items":[latest],"next_cursor":cursor}))),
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
        screen.contains("First log") && !screen.contains("] load older"),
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
    press(&mut app, KeyCode::Char('3'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('f'));
    let (screen, _) = render(&mut app, 80, 24);
    for text in [
        "Filter events",
        "Status",
        "Notes",
        "Decisions",
        "Files",
        "Flows",
        "Structure",
        "Logs",
        "[x] Status",
        "[ ] Logs",
        "Period from (UTC)",
        "Period to (UTC, exclusive)",
        "ctrl-s apply",
    ] {
        assert!(screen.contains(text), "{screen}");
    }
    for _ in 0..7 {
        press(&mut app, KeyCode::Tab);
    }
    assert!(!screen.contains("Task ID"));
    paste(&mut app, "2026-01-01");
    let screen = render(&mut app, 80, 24).0;
    assert!(screen.contains("2026-01-01▏"));
    assert!(app.requests.is_empty());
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
    assert!(
        screen.contains("T16") && !screen.contains("T17"),
        "{screen}"
    );
    assert!(screen.contains("↓ 9 more events"), "{screen}");
    press(&mut app, KeyCode::End);
    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        screen.contains("T25") && !screen.contains("more events"),
        "{screen}"
    );
}

#[test]
fn timeline_filter_uses_space_on_event_groups() {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::Timeline))
        .unwrap();
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('f'));
    let (screen, _) = render(&mut app, 80, 24);
    assert!(screen.contains("space toggle"), "{screen}");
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
    app.accept(id, Ok(Reply::Data(json!({"items":[]}))));
    assert!(matches!(app.mode, Mode::Browse));
}

#[test]
fn clearing_timeline_keeps_a_filter_form_opened_while_waiting() {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::Timeline))
        .unwrap();
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('f'));
    press(&mut app, KeyCode::Char(' '));
    control(&mut app, 's');
    respond(&mut app, json!({"items":[]}));

    press(&mut app, KeyCode::Char('x'));
    press(&mut app, KeyCode::Char('f'));
    assert!(matches!(app.mode, Mode::Form(_)));
    respond(&mut app, json!({"items":[]}));
    assert!(matches!(app.mode, Mode::Form(_)));
    assert_eq!(app.loc.owner, json!({}));
}

fn select_timeline_notes(app: &mut App) {
    for disable in [true, false, true, true, true, true] {
        if disable {
            press(app, KeyCode::Char(' '));
        }
        press(app, KeyCode::Tab);
    }
}

#[test]
fn rejected_timeline_filter_keeps_the_applied_filter_and_rows() {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::Timeline))
        .unwrap();
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('f'));
    select_timeline_notes(&mut app);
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
    for _ in 0..5 {
        press(&mut app, KeyCode::Tab);
    }
    press(&mut app, KeyCode::Char(' '));
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "T999");
    control(&mut app, 's');
    let (id, args) = take_tool(&mut app, "timeline");
    assert_eq!(args["event"], json!(["log"]));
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
            screen.contains("Filter events") && screen.contains("T999"),
            "{screen}"
        );
        assert!(screen.contains(message), "{screen}");
        assert_eq!(app.loc.owner, json!({"event":["note"]}));
        assert_eq!(app.rows[0]["text"], "Keep this note.");
        control(&mut app, 's');
        let (retry, request) = take_tool(&mut app, "timeline");
        assert_eq!(request, args);
        id = retry;
    }
    app.accept(id, Ok(Reply::Data(json!({"items":[]}))));
    assert!(matches!(app.mode, Mode::Browse));
    assert_eq!(app.loc.owner, json!({"event":["log"],"task":"T999"}));
}

#[test]
fn project_and_overlays_apply_the_selection_rule_in_every_theme() {
    use ratatui::style::Modifier;
    use theme::Role;
    let mut app = ready();
    app.project(PROJECT.into());
    respond(
        &mut app,
        json!({"items":[{"parent":null,"id":"T1","title":"Inspect color","status":"blocked","needs_input":true}],"next_cursor":null}),
    );
    for theme in THEMES {
        let palette = theme.palette();
        let selected = drawn(
            palette
                .style(Role::Selection)
                .patch(palette.style(Role::SelectionText)),
        );
        let bar = drawn(
            palette
                .style(Role::Canvas)
                .patch(palette.style(Role::Accent)),
        );
        let mut terminal = Terminal::new(TestBackend::new(100, 32)).unwrap();
        for view in ["project", "search", "form", "project"] {
            match view {
                "search" => app.open_search(),
                "form" => {
                    press(&mut app, KeyCode::Esc);
                    press(&mut app, KeyCode::Char('N'));
                }
                _ => {
                    app.set_mode(Mode::Browse);
                }
            }
            terminal
                .draw(|frame| {
                    screen::draw(
                        frame,
                        &mut app,
                        &palette,
                        jiff::Timestamp::UNIX_EPOCH,
                        std::time::Instant::now(),
                    );
                })
                .unwrap();
            let buffer = terminal.backend().buffer();
            let fill = palette.style(Role::Selection);
            let on_fill = |cell: &ratatui::buffer::Cell| match theme {
                theme::Theme::Terminal => cell.modifier.contains(Modifier::REVERSED),
                _ => fill.bg == Some(cell.bg),
            };
            let mut bars = 0;
            for y in 0..buffer.area.height {
                for x in 0..buffer.area.width {
                    let cell = &buffer[(x, y)];
                    if on_fill(cell) {
                        assert_eq!(cell_drawn(cell), selected, "{theme:?} {view} {x},{y}");
                        if x > 0 && buffer[(x - 1, y)].symbol() == theme::SELECTION_BAR {
                            assert_eq!(cell_drawn(&buffer[(x - 1, y)]), bar, "{theme:?} {view}");
                            bars += 1;
                        }
                    }
                    if matches!(theme, theme::Theme::Terminal) {
                        assert!(
                            ansi_or_default(Some(cell.fg)) && ansi_or_default(Some(cell.bg)),
                            "{view} {:?}",
                            cell.style()
                        );
                    } else {
                        assert!(
                            matches!(cell.fg, ratatui::style::Color::Rgb(..))
                                && matches!(cell.bg, ratatui::style::Color::Rgb(..)),
                            "{theme:?} {view} {x},{y} {:?}",
                            cell.style()
                        );
                    }
                }
            }
            if view == "project" {
                assert!(bars > 0, "{theme:?} {view} selection bar");
            } else {
                assert_eq!(bars, 0, "{theme:?} {view} input uses the surface");
                if view != "search" {
                    assert!(
                        buffer
                            .content()
                            .iter()
                            .any(|cell| cell.symbol() == theme::SELECTION_BAR)
                    );
                }
            }
        }
    }
}

#[test]
fn inspector_keeps_long_identity_and_title_readable_without_background_actions() {
    let mut app = ready();
    app.project(PROJECT.into());
    let id = format!("T{}-IdentityEnd", "X".repeat(90));
    let title = format!("{} TitleEnd", "long title ".repeat(12));
    let rec = json!({"project":PROJECT,"parent":null,"id":id,"title":title,"status":"planned","has_children":false,"revision":7});
    respond(&mut app, json!({"items":[rec.clone()],"next_cursor":null}));
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":rec,"page":{"items":[],"next_cursor":null}}),
    );
    let mut all = String::new();
    for _ in 0..12 {
        let view = render(&mut app, 48, 18).0;
        assert!(view.contains("? keys") && view.contains("tab next tab"));
        assert!(!view.contains("← Parent") && !view.contains("→ Expand"));
        all.push_str(&view);
        press(&mut app, KeyCode::PageDown);
    }
    assert!(
        all.contains("IdentityEnd") && all.contains("TitleEnd"),
        "Long identity and title must be readable"
    );
}

#[test]
fn task_layer_keeps_long_identity_and_title_readable_at_80_columns() {
    let mut app = ready();
    app.project(PROJECT.into());
    let id = format!("T{}-IdentityEnd", "X".repeat(90));
    let title = format!("{} TitleEnd", "long title ".repeat(12));
    let rec = json!({"project":PROJECT,"parent":null,"id":id,"title":title,"status":"planned","has_children":false,"revision":7});
    respond(&mut app, json!({"items":[rec.clone()],"next_cursor":null}));
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":rec,"page":{"items":[],"next_cursor":null}}),
    );
    let mut all = String::new();
    for _ in 0..12 {
        let view = render(&mut app, 80, 24).0;
        assert!(view.contains("? keys") && view.contains("tab next tab"));
        assert!(!view.contains("← Parent") && !view.contains("→ Expand"));
        all.push_str(&view);
        press(&mut app, KeyCode::PageDown);
    }
    assert!(
        all.contains("IdentityEnd") && all.contains("TitleEnd"),
        "Long identity and title must be readable"
    );
}

fn service_failure(code: &str, message: &str) -> anyhow::Error {
    serde_json::from_value::<service::ServiceError>(json!({
        "code":code,"message":message,"fix":"Check the request."
    }))
    .unwrap()
    .into()
}

#[test]
fn pagination_recovery_depends_only_on_the_service_code() {
    for filtered in [false, true] {
        for code in [
            Some("future_code"),
            Some("conflict"),
            None,
            Some("cursor_stale"),
        ] {
            let mut app = ready();
            app.project(PROJECT.into());
            if filtered {
                respond(&mut app, json!({"items":[]}));
                app.filter_tree("shared".into());
            }
            respond(
                &mut app,
                json!({"items":[{"parent":null,"id":"A"}],"next_cursor":"next"}),
            );
            app.move_by(1);
            let original = app.selected().clone();
            app.open().unwrap();
            let (read, args) = take_tool(&mut app, "task_list");
            assert_eq!(args["cursor"], "next");
            let misleading = "cursor_stale: unrelated message";
            let failure = match code {
                Some("cursor_stale") => service_failure("cursor_stale", "Data changed"),
                Some(other) => service_failure(other, misleading),
                None => anyhow::anyhow!(misleading),
            };
            let display = failure.to_string();
            app.accept(read, Err(failure));
            if code == Some("cursor_stale") {
                if filtered {
                    assert_eq!(app.selected()["filter_more"], true);
                    assert!(!app.error);
                } else {
                    assert!(app.selected().get("page_owner").is_some());
                    assert!(!app.error);
                }
                let (_, args) = take_tool(&mut app, "task_list");
                assert!(args.get("cursor").is_none());
            } else {
                assert_eq!(app.selected(), original, "{code:?} filtered={filtered}");
                assert!(app.status.contains(&display));
                assert!(app.requests.is_empty());
            }
        }
    }
}

#[test]
fn tree_paginates_each_parent_and_retries_stale_children_without_losing_roots() {
    let mut app = App::new(PROJECT.into(), true, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0,"blocked":0}}),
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
    app.filter_tree("shared".into());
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
fn inspector_archived_records_display_state_and_decisions_without_mutations() {
    let mut app = ready();
    app.project(PROJECT.into());
    let record = json!({"parent":null,"id":"A","archived":true,"status":"blocked","title":"Archive",
        "notes":[{"text":"Archived note","author":{"kind":"owner"}}]});
    respond(&mut app, json!({"items":[record]}));
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":record,"page":{"items":[
            {"id":"Q1","resolution":"open","title":"Still pending?"}
        ]}}),
    );
    let (work, _) = render(&mut app, 80, 24);
    for label in ["Archived", "Blocked", "Still pending?", "Archived note"] {
        assert!(work.contains(label), "{work}");
    }
    assert!(
        app.inspector
            .as_ref()
            .unwrap()
            .older_notes_entry()
            .is_none()
    );
    assert!(
        !work.contains("s status") && !work.contains("c add note"),
        "{work}"
    );

    press(&mut app, KeyCode::Tab);
    respond(
        &mut app,
        json!({"record":record,"page":{"items":[
            {"id":"Q1","resolution":"open","title":"Still pending?"},
            {"id":"Q2","resolution":"answered","title":"Read only"}
        ]}}),
    );
    let (decisions, _) = render(&mut app, 80, 24);
    assert!(
        decisions.contains("Still pending?") && decisions.contains("Answered"),
        "{decisions}"
    );
    for unavailable in ["Change status", "Write an answer", "Reopen decision"] {
        assert!(!decisions.contains(unavailable), "{decisions}");
    }
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.selected()["id"], record["id"]);
}

#[test]
fn task_layer_keeps_archived_decisions_readable() {
    let mut app = ready();
    app.project(PROJECT.into());
    let record = json!({"parent":null,"id":"A","archived":true,"status":"blocked","title":"Archive","has_children":false});
    respond(&mut app, json!({"items":[record]}));
    app.open().unwrap();
    respond(&mut app, json!({"record":record,"page":{"items":[]}}));
    press(&mut app, KeyCode::Tab);
    respond(
        &mut app,
        json!({"record":record,"page":{"items":[
            {"id":"Q1","resolution":"open","title":"Still pending?"},
            {"id":"Q2","resolution":"answered","title":"Earlier answered?"}
        ]}}),
    );
    let (screen, _) = render(&mut app, 80, 24);
    for expected in [
        "Archived",
        "Blocked",
        "Still pending?",
        "Earlier answered?",
        "Answered",
    ] {
        assert!(screen.contains(expected), "{screen}");
    }
    assert!(
        !screen.contains("s status") && !screen.contains("L append log"),
        "{screen}"
    );
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.selected()["id"], record["id"]);
}

#[test]
fn closed_branch_retains_options_and_answers_without_decision_actions() {
    let mut app = ready();
    let record =
        json!({"parent":null,"id":"A","historical":true,"status":"closed","title":"Rejected"});
    app.project(PROJECT.into());
    respond(&mut app, json!({"items":[record]}));
    app.open().unwrap();
    respond(&mut app, json!({"record":record,"page":{"items":[]}}));
    press(&mut app, KeyCode::Tab);
    let open = json!({"id":"Q1","ancestor_historical":true,"resolution":"open","title":"Earlier open?","options":["First","Second"]});
    let done = json!({"id":"Q2","ancestor_historical":true,"resolution":"answered","title":"Earlier answered?","answer":"Second","options":["First","Second"]});
    respond(
        &mut app,
        json!({"record":record,"page":{"items":[open,done]}}),
    );
    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        screen.contains("Earlier open?") && screen.contains("Earlier answered?"),
        "{screen}"
    );
    assert!(
        !screen.contains("Write an answer") && !screen.contains("Reopen"),
        "{screen}"
    );
    app.close_inspector();
    app.set_view(super::app::View::Decision);
    app.loc.owner = done;
    assert!(!bindings::hints(&app).iter().any(|hint| hint.chord == "w"));
    assert!(
        bindings::resolve(&app, KeyEvent::new(KeyCode::Char('e'), KeyModifiers::NONE)).is_none()
    );
}

#[test]
fn focused_sidebar_and_popup_use_the_same_picker() {
    for width in [109, 110] {
        let mut app = ready();
        press(&mut app, KeyCode::Char('1'));
        let (screen, _) = render(&mut app, width, 32);
        assert_eq!(screen.contains("All projects"), width == 110);
        key(
            &mut app,
            KeyEvent::new(KeyCode::Char('p'), KeyModifiers::NONE),
            width,
        )
        .unwrap();
        assert_eq!(app.project_popup(), width == 109);
        assert!(render(&mut app, width, 32).0.contains("All projects"));
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Enter);
        assert_eq!(app.loc.project.as_deref(), Some("/work/Beta"));
        press(&mut app, KeyCode::Esc);
        assert!(matches!(app.loc.view, View::Workspace));
    }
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
            app::event_label(&event),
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
fn compact_project_decisions_keep_the_question_parent_root_and_asker_together() {
    let mut app = ready();
    press(&mut app, KeyCode::Tab);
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
        for expected in ["Which method?", "Open", "Release / Compare options"] {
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
    press(&mut app, KeyCode::Tab);
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"TEST-Q-1","type":"decision","title":"Which method?","parent":"TEST-S-2","parent_title":"Compare options","root":{"id":"TEST-T-1","title":"Release"},"asker":{"kind":"agent","agent":"reviewer","session":"setup"},"created_at":"2026-12-14T08:00:00Z","status":"planned","resolution":"open"}]}),
    );
    for (width, asker) in [
        (80, "just now"),
        (120, "reviewer · just now"),
        (160, "reviewer · just now"),
    ] {
        let (screen, _) = render(&mut app, width, 24);
        let row = screen
            .lines()
            .find(|line| line.contains("Which method?"))
            .unwrap();
        assert!(row.trim_end().ends_with(asker), "{screen}");
        assert_eq!(row.contains("reviewer"), width >= 72, "{screen}");
        assert!(screen.contains("Release / Compare options"), "{screen}");
        assert!(!screen.contains("setup"), "{screen}");
    }
}

#[test]
fn needs_you_caps_decisions_and_excludes_tasks_by_project_and_id() {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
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
        json!({"projects":[{"project":PROJECT},{"project":"/work/Beta"}],
            "counts":{"open_decisions":15,"blocked":1},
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
        [
            "Decisions  15 open, oldest first",
            "Blocked  1",
            "Waiting on a reply  1",
            "In progress  1 top-level"
        ]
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
                "8 more in Decisions"
            } else {
                "3 more in Decisions"
            }),
            "{text}"
        );
        let row = text
            .lines()
            .find(|line| line.contains("ALPHA-Q-1 "))
            .unwrap();
        assert_eq!(row.contains("reviewer · 1m ago"), width >= 120, "{text}");
        assert!(!text.contains("hidden"), "{text}");
        assert!(text.contains("15 decisions · 1 waiting on a reply · 1 blocked"));
        app.loc.index = if height == 24 { 8 } else { 13 };
        let (text, hits) = render_at(&mut app, width, height, now);
        assert!(
            text.contains("“Waiting for the replacement motor.”"),
            "{text}"
        );
        assert_eq!(text.matches('▌').count(), 1, "{text}");
        assert!(
            hits.iter()
                .all(|(rect, _)| rect.right() <= width && rect.bottom() <= height)
        );
    }
}

#[test]
fn needs_you_places_project_names_after_titles() {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({
            "projects":[{"project":PROJECT},{"project":"/work/Beta"}],
            "counts":{"open_decisions":1,"blocked":1},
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
        if width == 120 {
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
        let decision = text.lines().find(|line| line.contains("ALP-Q-1")).unwrap();
        let blocked = text
            .lines()
            .find(|line| line.contains("BET-T-100000"))
            .unwrap();
        assert!(
            decision.contains("?  Alpha") && blocked.contains("motor  Beta"),
            "{text}"
        );
    }
}

#[test]
fn needs_you_reports_missing_daemon_counts() {
    for (counts, missing) in [
        (json!({"blocked":1}), "open_decisions"),
        (json!({"open_decisions":1}), "blocked"),
    ] {
        let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT}],"counts":counts,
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
fn answered_decisions_footer_opens_the_card() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    press(&mut app, KeyCode::Tab);
    respond(&mut app, json!({"items":[]}));
    let (text, _) = render(&mut app, 80, 24);
    assert!(
        text.lines()
            .last()
            .unwrap()
            .trim_start()
            .starts_with("enter open ·"),
        "{text}"
    );
}

#[test]
fn answered_decisions_refresh_second_page() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Tab);
    assert!(app.loc.view == View::Inbox(app::DecisionFilter::Answered));
    check_second_page_refresh(app);
}

fn check_second_page_refresh(mut app: App) {
    let page = |start| {
        let items = (start..start + 50)
            .map(|i| match app.loc.view {
                View::ProjectFiles => json!({"name":format!("file-{i}")}),
                View::Inbox(app::DecisionFilter::Answered) => json!({
                    "project":PROJECT,"id":format!("Q{i}"),"resolution":"answered",
                    "answered_at":format!("2026-12-17T12:{:02}:{:02}Z", i / 60, i % 60)
                }),
                _ => json!({"project":PROJECT,"id":format!("Q{i}"),"resolution":"open"}),
            })
            .collect::<Vec<_>>();
        json!({"items":items,"next_cursor":(start == 0).then_some("more")})
    };
    let (mut first, mut second) = (page(0), page(50));
    respond(&mut app, first.clone());
    press(&mut app, KeyCode::Char(']'));
    respond(&mut app, second.clone());
    if app.loc.view != View::Inbox(app::DecisionFilter::Answered) {
        app.loc.index = 50;
    }
    assert_eq!(app.loc.index, 50);
    let selected = app.selected();
    let status = app.status.clone();
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    for page in [&mut first, &mut second] {
        for row in page["items"].as_array_mut().unwrap() {
            row["revision"] = json!(2);
        }
    }
    respond(&mut app, first);
    app.refresh_if_changed();
    assert_eq!(app.rows.len(), 100);
    assert_eq!(app.selected(), selected);
    assert_eq!(app.status, status);
    render(&mut app, 80, 24);
    assert!(app.loc.index < app.rows.len());
    respond(&mut app, second);
    app.refresh_if_changed();
    assert_eq!(app.rows.len(), 100);
    let mut refreshed = selected;
    refreshed["revision"] = json!(2);
    assert_eq!(app.selected(), refreshed);
    assert!(app.rows.iter().all(|row| row["revision"] == 2));
    render(&mut app, 80, 24);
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
    press(&mut app, KeyCode::Tab);
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Tab);
    assert!(app.loc.view == View::Inbox(app::DecisionFilter::All));
    check_second_page_refresh(app);
}

#[test]
fn project_decisions_refresh_second_page() {
    let mut app = ready();
    press(&mut app, KeyCode::Tab);
    assert_eq!(app.loc.project.as_deref(), Some(PROJECT));
    check_second_page_refresh(app);
}

#[test]
fn files_refresh_second_page() {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::ProjectFiles))
        .unwrap();
    check_second_page_refresh(app);
}

#[test]
fn overview_lists_refresh_second_page_selection() {
    for route in [Navigation::WorkspaceFlows, Navigation::Projects] {
        let mut app = ready();
        app.activate(Command::Navigate(route)).unwrap();
        if !app.requests.is_empty() {
            burst_overview(&mut app, 0);
        }
        let projects = (0..100)
            .map(|i| json!({"project":format!("/work/{i}")}))
            .collect::<Vec<_>>();
        let flows = (0..100)
            .map(|i| json!({"project":PROJECT,"task_id":format!("T{i}"),"state":"running"}))
            .collect();
        page_change(&mut app, 1);
        overview_reply(
            &mut app,
            json!({"projects":projects,"counts":{"blocked":0,"open_decisions":0}}),
            flows,
        );
        app.refresh_if_changed();
        assert_eq!(app.rows.len(), 100);
        app.loc.index = 50;
        render(&mut app, 80, 24);
        page_change(&mut app, 2);
        burst_overview(&mut app, 2);
        assert_eq!(app.rows.len(), 1);
        assert_eq!(app.loc.index, 0);
        render(&mut app, 80, 24);
    }
}

#[test]
fn calm_workspace_explains_when_agents_will_ask() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('1'));
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"blocked":0,"open_decisions":0}}),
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
fn empty_history_names_the_view_and_recovery_action() {
    let mut app = ready();
    app.set_view(app::View::History);
    app.rows.clear();

    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        screen.contains("No history") && screen.contains("Esc"),
        "{screen}"
    );
}

#[test]
fn unavailable_projects_keep_workspace_coverage_visible_through_refresh() {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    let available = json!([{"project":"/one"},{"project":"/two"}]);
    let partial = json!([{"project":"/one"},{"project":"/two","error":{"code":"not_found","message":"offline","fix":"Check the folder."}}]);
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
            json!({"projects":projects,"counts":{"open_decisions":0,"blocked":items.len()},"blocked":items}),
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
            assert!(screen.contains("Check the folder."), "{screen}");
            assert!(!screen.contains("Nothing needs"), "{screen}");
        } else {
            assert!(screen.contains("Nothing needs you right now"), "{screen}");
        }
        assert_eq!(screen.contains("previously loaded work"), stale, "{screen}");
        assert_eq!(screen.contains("Compare revisions"), work, "{screen}");
    }
}

#[test]
fn task_header_uses_branch_counts_and_parent_without_hiding_history() {
    let mut app = ready();
    app.open().unwrap();
    let notes = (1..=7)
        .map(|n| json!({"text":format!("Note {n}")}))
        .collect::<Vec<_>>();
    let task = json!({"id":"T1","title":"Inspect source","project":PROJECT,"status":"blocked","parent":"M-1",
        "ancestors":[{"title":"Prepare release"}],"next":"Deliver a working package","assignee":"Reviewer",
        "desc":"Review the source","revision":2,"branch_counts":{"decisions":1,"open_decisions":1,"artifacts":0},"counts":{"children":3,"decisions":2,"notes":7},"notes":notes,
        "needs_input":true});
    respond(
        &mut app,
        json!({"record":task,"page":{"items":[
            {"id":"Q-9","parent":"T1","title":"Choose format?","resolution":"open"}
        ]},"work":{
            "children":{"items":[{"id":"S1","title":"One"},{"id":"S2","title":"Two"},{"id":"S3","title":"Three"}]},
            "history":{"events":[{"id":5,"type":"created","author":{"kind":"owner"}}]}
        }}),
    );
    let (screen, _) = render(&mut app, 80, 40);
    assert!(!screen.contains("Decisions 2"));
    assert!(screen.find("Open decisions") < screen.find("Subtasks"));
    for label in [
        "Alpha / Prepare release",
        "Assignee     Reviewer",
        "Next step",
        "Deliver a working package",
        "Needs input",
        "Q-9",
        "Subtasks  3",
        "1 in this branch",
        "↑↓ navigate",
        "Notes  7",
        "History",
        "s status",
    ] {
        assert!(screen.contains(label), "{label}\n{screen}");
    }
    press(&mut app, KeyCode::Char('s'));
    respond_to_task_write(
        &mut app,
        form::TaskWrite::Status,
        TaskWriteDetails {
            record: task,
            ..TaskWriteDetails::default()
        },
    );
    let status = render(&mut app, 80, 40).0;
    assert!(
        status.contains("‹ ■ Blocked ›") && status.contains("was ■ Blocked"),
        "{status}"
    );
    assert!(status.contains("enter change status"), "{status}");
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Home);
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.loc.owner["id"], "Q-9");
}

#[test]
fn task_work_renders_labelled_fields_and_deduplicates_tasks() {
    let mut app = ready();
    app.open().unwrap();
    let task = json!({"id":"T1","title":"Inspect source","project":PROJECT,"type":"sub_task","status":"blocked",
        "parent":"M-1","ancestors":[{"title":"Prepare release"}],"next":"Deliver a working package",
        "desc":"Review the source","assignee":"Reviewer","needs_input":true,"branch_counts":{"decisions":2,"open_decisions":2,"artifacts":1},"counts":{"decisions":2,"artifacts":1}});
    respond(
        &mut app,
        json!({"record":task,"page":{"items":[
            {"id":"Q1","title":"Choose format?","resolution":"open","parent":"T1"},
            {"id":"S-12","title":"Duplicated decision","resolution":"open"}
        ]},"work":{
            "children":{"items":[{"id":"S-12","title":"Test the package across every supported architecture","type":"sub_task","status":"in-progress"}]},
            "links":{"items":[{"source":"T1","target":"S-12","relation":"relate"},{"source":"T1","target":"T2","relation":"block"}]},
            "history":{"events":[{"id":5,"type":"created","author":{"kind":"owner"}}]}
        }}),
    );
    let (screen, _) = render(&mut app, 160, 40);
    for label in [
        "Alpha / Prepare release",
        "T1 · Subtask · • Needs input",
        "Next step",
        "Deliver a working package",
        "Description",
        "Review the source",
        "Assignee",
        "Reviewer",
        "Decisions 2",
        "Files 1   Timeline",
        "Subtasks",
        "Choose format?",
        "Links",
        "History",
    ] {
        assert!(screen.contains(label), "{label}\n{screen}");
    }
    assert_eq!(screen.matches("S-12").count(), 2, "{screen}");
    assert!(
        screen.lines().any(|row| row.contains("S-12")
            && row.contains("Test the package across")
            && row.contains("◐ In progress")),
        "{screen}"
    );
    assert!(
        !screen.contains("Duplicated decision") && !screen.contains("desc="),
        "{screen}"
    );
    assert!(
        !screen.contains("Log") && !screen.contains("Flow"),
        "{screen}"
    );
    press(&mut app, KeyCode::Home);
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.loc.owner["id"], "Q1");
}

#[test]
fn task_work_right_aligns_subtask_statuses() {
    let mut app = ready();
    app.open().unwrap();
    let long_title = "Test the package across every supported architecture ".repeat(4);
    respond(
        &mut app,
        json!({"record":{"id":"T1","title":"Inspect source"},"page":{"items":[]},"work":{
            "children":{"items":[
                {"id":"S-12","title":"Check build","type":"sub_task","status":"blocked"},
                {"id":"S-13","title":long_title,"type":"sub_task","status":"in-progress"}
            ]}
        }}),
    );
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let (screen, _) = render(&mut app, width, height);
        let short = screen.lines().find(|row| row.contains("S-12")).unwrap();
        let long = screen.lines().find(|row| row.contains("S-13")).unwrap();
        let short = short.split('│').next().unwrap();
        let long = long.split('│').next().unwrap();
        assert!(short.ends_with("■ Blocked      "), "{width}: {short}");
        assert!(long.ends_with("◐ In progress  "), "{width}: {long}");
        assert!(long.contains('…'), "{width}: {long}");
    }
}

#[test]
fn task_work_end_selects_and_reveals_the_last_history_row_with_older_notes() {
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let mut app = ready();
        app.open().unwrap();
        let description = if width == 160 {
            "Task description\n".repeat(80)
        } else {
            String::new()
        };
        let mut events = (2..=40)
            .rev()
            .map(|id| json!({"id":id,"type":"note"}))
            .collect::<Vec<_>>();
        events.push(json!({"id":1,"type":"import","desc":"Oldest entry"}));
        respond(
            &mut app,
            json!({"record":{"id":"T1","title":"Inspect source","desc":description,"notes":[
                {"text":"An older note"},{"text":"The latest note"}
            ]},"page":{"items":[]},"work":{"history":{"events":events}}}),
        );
        let (initial, _) = render(&mut app, width, height);
        assert!(!initial.contains("Oldest entry"));
        press(&mut app, KeyCode::End);
        let (screen, _) = render(&mut app, width, height);
        assert!(
            screen
                .lines()
                .any(|row| row.contains(theme::SELECTION_BAR) && row.contains("Oldest entry")),
            "{width}x{height}\n{screen}"
        );
        assert!(matches!(
            app.inspector.as_ref().unwrap().selected_action(),
            Some(app::InspectorAction::History(event)) if event["id"] == 1
        ));
    }
}

#[test]
fn task_tabs_and_ancestor_path_fit_the_three_design_sizes() {
    let mut app = ready();
    app.open().unwrap();
    let ancestors = (1..=16)
        .map(|level| json!({"title":format!("Chain level {level}")}))
        .collect::<Vec<_>>();
    respond(
        &mut app,
        json!({
            "record":{"id":"T1","parent":"S16","title":"Chain level 17","type":"sub_task",
                "status":"planned","ancestors":ancestors,"ancestors_omitted":1,
                "branch_counts":{"decisions":2,"open_decisions":2,"artifacts":1},"counts":{"decisions":2,"artifacts":1,"logs":10}},
            "flow":{"state":"absent"},"page":{"items":[]}
        }),
    );
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let (screen, _) = render(&mut app, width, height);
        let path = screen
            .lines()
            .find(|row| row.contains("Chain level 16"))
            .unwrap();
        assert!(
            path.contains("Alpha / … /") && !path.contains("Chain level 0"),
            "{screen}"
        );
        let tabs = screen
            .lines()
            .find(|row| row.contains("Decisions") && row.contains("Files 1"))
            .unwrap();
        assert!(
            tabs.contains("Work")
                && tabs.contains("Timeline")
                && !tabs.contains("Log")
                && !tabs.contains("Flow"),
            "{screen}"
        );
    }
}

#[test]
fn task_timeline_keeps_descendant_identity_and_gates_system_data() {
    let mut app = ready();
    app.open().unwrap();
    let task = json!({"id":"T1","title":"Inspect source","project":PROJECT});
    respond(&mut app, json!({"record":task,"page":{"items":[]}}));
    press(&mut app, KeyCode::BackTab);
    assert!(
        matches!(app.requests.last(), Some((_, Query::Task { id, tab: app::TaskTab::Timeline, .. })) if id == "T1")
    );
    respond(
        &mut app,
        json!({"record":task,"page":{"items":[{
            "type":"flow_await","task_id":"S-42","task_title":"Confirm the light characteristic",
            "reason":"Harbour master checks the light.\nDeputy signs if absent.","event_id":"event-from-daemon",
            "recorded_at":"2026-12-17T00:00:00Z","author":{"kind":"owner","session":"private-session"}
        }],"next_cursor":"timeline-older"}}),
    );
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let (screen, _) = render(&mut app, width, height);
        assert!(
            screen
                .lines()
                .any(|line| line.contains("You are waiting for a reply on")
                    && line.contains("S-42 Confirm the light characteristic")),
            "{screen}"
        );
        let quote = screen
            .lines()
            .find(|line| line.contains("Harbour master checks"))
            .unwrap();
        let continued = screen
            .lines()
            .find(|line| line.contains("Deputy signs"))
            .unwrap();
        assert_eq!(
            quote.find("Harbour master checks"),
            continued.find("Deputy signs"),
            "{screen}"
        );
        for hidden in [
            "event-from-daemon",
            "private-session",
            "2026-12-17T00:00:00Z",
        ] {
            assert!(!screen.contains(hidden), "{screen}");
        }
    }
    press(&mut app, KeyCode::Char('i'));
    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        screen.contains("Event event-from-daemon · revision none")
            && screen.contains("2026-12-17T00:00:00Z"),
        "{screen}"
    );
    assert_eq!(
        screen.lines().last().unwrap().trim(),
        "enter open · tab next tab · i details · esc close · ? keys"
    );
    press(&mut app, KeyCode::Esc);
    assert!(app.inspector.is_some());
    assert!(!render(&mut app, 80, 24).0.contains("event-from-daemon"));
    press(&mut app, KeyCode::Char(']'));
    assert!(matches!(
        app.requests.last(),
        Some((_, Query::TaskPage { list: service::TaskList::Timeline, cursor, .. }))
            if cursor == "timeline-older"
    ));
}

#[test]
fn task_flow_reads_budget_wait_handoff_outcome_and_opens_the_root() {
    let mut app = ready();
    app.open().unwrap();
    let root = json!({"id":"T1","title":"Inspect source","project":PROJECT,"branch_counts":{"decisions":0,"open_decisions":0,"artifacts":2},"counts":{"decisions":9,"artifacts":2,"logs":1}});
    let budget = json!({"used":4,"open":1,"cap":8,"deadline":"2026-12-20T18:23:00Z"});
    let flow = json!({"state":"running","budget":budget,"open_passes":[],"checkpoint":"Checkpoint from agent."});
    respond(
        &mut app,
        json!({"record":root,"flow":flow,"page":{"items":[]}}),
    );
    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        screen.lines().any(
            |line| ["Work", "Decisions 0   Files 2", "Log 1", "Flow", "Timeline"]
                .iter()
                .all(|label| line.contains(label))
        ),
        "{screen}"
    );
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Flow))
        .unwrap();
    let events = json!({"items":[{"type":"flow_pass_finish","key":"round-3","assignment":"Verify optics","outcome":"Optics verified."}]});
    respond(&mut app, json!({"record":root,"flow":flow,"page":events}));
    let (screen, _) = render(&mut app, 120, 40);
    assert!(
        screen.contains("3 of 8 rounds used, 1 in progress. Deadline Sun 20 Dec 18:23."),
        "{screen}"
    );
    assert!(
        screen.contains("1 pass below this task counts against the budget.")
            && screen.contains("Optics verified."),
        "{screen}"
    );
    assert!(
        screen.contains("↑↓ scroll")
            && screen.contains("shift-tab previous tab")
            && screen.contains("Checkpoint from agent."),
        "{screen}"
    );
    for (state, expected) in [
        ("waiting", "harbour-master-reply"),
        ("paused", "Checkpoint from agent."),
        ("closed", "Fog signal tested and accepted."),
    ] {
        let task = app.inspector.as_mut().unwrap();
        task.flow["state"] = state.into();
        task.flow["wait"] = json!({"key":"harbour-master-reply","reason":"Harbour master confirms the characteristic."});
        task.flow["outcome"] = "Fog signal tested and accepted.".into();
        let (screen, _) = render(&mut app, 120, 40);
        assert!(screen.contains(expected), "{screen}");
    }
    let task = app.inspector.as_mut().unwrap();
    task.record = json!({"id":"S1","title":"Calibrate the lens","parent":"M1","root":{"id":"T1"}});
    task.flow = json!({"state":"running","budget":budget,"open_passes":[{"key":"lens-check","assignment":"Check the lens focus."}]});
    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        screen.contains("Passes here count against the budget of T1.")
            && screen.contains("lens-check"),
        "{screen}"
    );
    press(&mut app, KeyCode::Char('o'));
    assert!(
        matches!(app.requests.last(), Some((_, Query::Task { id, tab: app::TaskTab::Flow, .. })) if id == "T1")
    );
}

#[test]
fn log_append_keeps_the_task_scope_and_pins_the_named_file() {
    let mut app = ready();
    app.open().unwrap();
    let task = json!({"id":"T1","title":"Inspect source","project":PROJECT});
    respond(&mut app, json!({"record":task,"page":{"items":[]}}));
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Log))
        .unwrap();
    respond(
        &mut app,
        json!({"record":task,"page":{"items":[{"event_id":"E1","type":"log","text":"Earlier log entry"}]}}),
    );
    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        screen.contains("Earlier log entry") && screen.contains("L append log"),
        "{screen}"
    );
    press(&mut app, KeyCode::Char('L'));
    paste(&mut app, "Review complete");
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "report.txt");
    app.submit().unwrap();
    let (request, args) = take_tool(&mut app, "task_log");
    assert_eq!(args["project"], PROJECT);
    assert_eq!(args["task"], "T1");
    assert_eq!(args["text"], "Review complete");
    assert_eq!(args["artifact"], "report.txt");
    operations::lookup("task_log")
        .unwrap()
        .validate(args.as_object().unwrap())
        .unwrap();
    app.accept(request, Ok(Reply::Data(json!({"event_id":"new log"}))));
    assert_eq!(app.inspector.as_ref().unwrap().tab, app::TaskTab::Log);
    assert_eq!(app.toast.as_ref().unwrap().text, "Log entry appended.");
}

#[test]
fn task_files_save_the_opened_revision_and_gate_the_digest() {
    let mut app = ready();
    app.open().unwrap();
    let task = json!({"id":"T1","title":"Inspect source","project":PROJECT});
    respond(&mut app, json!({"record":task,"page":{"items":[]}}));
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Files))
        .unwrap();
    let row = json!({"name":"report.txt","task_id":"T1","source":"stored","revision":5,"size":25,"version_count":2});
    respond(&mut app, json!({"record":task,"page":{"items":[row]}}));
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let (buffer, hits) = render_buffer(&mut app, width, height, jiff::Timestamp::UNIX_EPOCH);
        let bars = buffer
            .content()
            .iter()
            .filter(|cell| cell.symbol() == theme::SELECTION_BAR)
            .count();
        assert_eq!(bars, 1, "{width}x{height}");
        for (rect, hit) in hits {
            if matches!(hit, Hit::Inspector(_) | Hit::InspectorIndex(_)) {
                assert!(
                    rect.y > 0 && rect.bottom() < height && rect.right() <= width,
                    "{rect:?} at {width}x{height}"
                );
            }
        }
    }
    press(&mut app, KeyCode::Enter);
    let (id, query) = app.requests.pop().unwrap();
    let Query::FileDetails(args) = query else {
        panic!("expected file details")
    };
    assert_eq!(args["revision"], 5);
    assert_eq!(args["task"], "T1");
    assert_eq!(args["versions"], true);
    let digest = "0123456789abcdef".repeat(4);
    app.accept(
        id,
        Ok(Reply::Data(
            json!({"versions":[{"revision":5,"sha256":digest},{"revision":3,"sha256":digest}]}),
        )),
    );
    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        screen.contains("Revisions   2") && !screen.contains(&digest[..12]),
        "{screen}"
    );
    press(&mut app, KeyCode::Char('i'));
    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        screen.contains(&format!("sha256 {}…", &digest[..12])) && !screen.contains(&digest),
        "{screen}"
    );
    let (screen, _) = render(&mut app, 120, 40);
    assert!(
        screen.contains(&format!("sha256 {}…", &digest[..12])) && !screen.contains(&digest),
        "{screen}"
    );
    assert!(
        screen.contains("revision 5 ·") && screen.contains("revision 3 ·"),
        "{screen}"
    );
    press(&mut app, KeyCode::Char('s'));
    paste(&mut app, "/tmp/ori-copy.txt");
    app.submit().unwrap();
    let (_, Query::SaveCopy(args)) = app.requests.pop().unwrap() else {
        panic!("expected file transfer")
    };
    assert_eq!(args["task"], "T1");
    assert_eq!(args["name"], "report.txt");
    assert_eq!(args["revision"], 5);
}

#[test]
fn task_file_details_name_the_file_owner_with_a_descendant_file_selected() {
    let mut app = ready();
    app.open().unwrap();
    let task = json!({"id":"T1","title":"Inspect source","project":PROJECT});
    respond(&mut app, json!({"record":task,"page":{"items":[]}}));
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Files))
        .unwrap();
    respond(
        &mut app,
        json!({"record":task,"page":{"items":[
            {"name":"drawings.pdf","task_id":"S1","source":"linked","revision":7}
        ]}}),
    );
    assert!(render(&mut app, 80, 24).0.contains("on S1"));
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"task_title":"Review drawings","path":"/work/Alpha/drawings.pdf","versions":[]}),
    );
    let (screen, _) = render(&mut app, 120, 40);
    assert!(
        screen.contains("Owner       S1 Review drawings"),
        "{screen}"
    );
    assert!(screen.contains("/work/Alpha/drawings.pdf"), "{screen}");
}

#[test]
fn task_history_technical_details_require_i() {
    let mut app = ready();
    app.open().unwrap();
    respond(
        &mut app,
        json!({
            "record":{"id":"T1","title":"Inspect source","project":PROJECT},
            "page":{"items":[]},
            "work":{"history":{"events":[{"id":1,"type":"created","revision":42}]}}
        }),
    );
    press(&mut app, KeyCode::Home);
    press(&mut app, KeyCode::Enter);
    assert!(app.requests.is_empty(), "Enter requested technical history");
    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        !screen.contains("Revision") && !screen.contains("revision 42"),
        "{screen}"
    );
    press(&mut app, KeyCode::Char('i'));
    assert!(matches!(
        app.requests.last(),
        Some((_, Query::History { .. }))
    ));
}

#[test]
fn changing_task_tabs_discards_an_inflight_file_page() {
    let mut app = ready();
    app.open().unwrap();
    let task = json!({"id":"T1","title":"Inspect source","project":PROJECT});
    respond(&mut app, json!({"record":task,"page":{"items":[]}}));
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Files))
        .unwrap();
    respond(
        &mut app,
        json!({"record":task,"page":{"items":[],"next_cursor":"file-page"}}),
    );
    press(&mut app, KeyCode::Enter);
    let (old, query) = app.requests.pop().unwrap();
    assert!(matches!(
        query,
        Query::TaskPage {
            list: service::TaskList::Files,
            ..
        }
    ));
    press(&mut app, KeyCode::Tab);
    app.accept(
        old,
        Ok(Reply::Data(json!({"items":[{"name":"obsolete file"}]}))),
    );
    app.refresh_if_changed();
    assert!(matches!(
        app.requests.last(),
        Some((
            _,
            Query::Task {
                tab: app::TaskTab::Log,
                ..
            }
        ))
    ));
    let current = app.inspector.as_ref().unwrap();
    assert_eq!(current.tab, app::TaskTab::Log);
    assert!(current.questions.is_empty());
}

#[test]
fn task_flow_and_file_mutations_have_no_tui_entry_point() {
    let mut app = ready();
    press(&mut app, KeyCode::Enter);
    let record = json!({"id":"T1","project":PROJECT,"title":"Inspect source"});
    let flow = json!({"state":"running"});
    respond(
        &mut app,
        json!({"record":record,"flow":flow,"page":{"items":[]}}),
    );
    for tab in [app::TaskTab::Files, app::TaskTab::Flow] {
        app.inspector_action(app::InspectorAction::Tab(tab))
            .unwrap();
        respond(
            &mut app,
            json!({"record":record,"flow":flow,"page":{"items":[]}}),
        );
        for key in ['P', 'S', 'U', 'D'] {
            press(&mut app, KeyCode::Char(key));
            assert!(matches!(app.mode, Mode::Browse) && app.requests.is_empty());
        }
        let footer = render(&mut app, 160, 40).0;
        for action in [
            "Start flow",
            "Pause",
            "Store file",
            "Replace",
            "Remove file",
        ] {
            assert!(!footer.lines().last().unwrap().contains(action));
        }
    }
}

#[test]
fn compact_passages_show_the_match_and_word_boundaries_with_display_labels() {
    let mut app = ready();
    find(&mut app, "merge");
    let text = "head of the document. Context before the target merge between stores with Japanese 日本語, more context after the result and a long closing phrase.";
    let start = text.find("merge").unwrap();
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"task_id":"S1","task_title":"Keep writes","field":"description","source_label":"Description","source_kind":"entry","snippet":text,"snippet_truncated_start":true,"snippet_truncated_end":true,"highlights":[{"start_byte":start,"end_byte":start+5}]}]}),
    );
    let (screen, _) = render(&mut app, 80, 24);
    let line = screen.lines().find(|l| l.contains("description")).unwrap();
    assert!(
        line.contains("merge") && line.trim_end().ends_with('…'),
        "{line}"
    );
    let shown = line.split('…').nth(1).unwrap();
    let begin = text.find(shown).unwrap();
    assert!(begin == 0 || text[..begin].ends_with(char::is_whitespace));
    let finish = begin + shown.len();
    assert!(finish == text.len() || text[finish..].starts_with(char::is_whitespace));
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|frame| {
            screen::draw(
                frame,
                &mut app,
                &theme::Theme::Terminal.palette(),
                jiff::Timestamp::UNIX_EPOCH,
                std::time::Instant::now(),
            );
        })
        .unwrap();
    let buf = terminal.backend().buffer();
    let y = screen.lines().position(|l| l == line).unwrap() as u16;
    let x = line[..line.find("merge").unwrap()].chars().count() as u16;
    assert!(
        buf[(x, y)]
            .modifier
            .contains(ratatui::style::Modifier::BOLD)
    );
}

#[test]
fn footer_fits_every_supported_width_and_reserves_the_keys_hint() {
    let mut app = ready();
    app.project(PROJECT.into());
    respond(
        &mut app,
        json!({"items":[{"id":"T1","title":"Inspect cue","parent":null}]}),
    );
    for width in 40..=200 {
        let (screen, _) = render(&mut app, width, 24);
        let footer = screen.lines().last().unwrap();
        assert!(ratatui::text::Span::raw(footer).width() <= usize::from(width));
        assert!(footer.contains("? keys"), "{width}: {footer}");
    }
    assert!(bindings::hints(&app).iter().any(|hint| hint.chord == "N"));
    press(&mut app, KeyCode::Char('1'));
    assert!(!bindings::hints(&app).iter().any(|hint| hint.chord == "N"));
}

#[test]
fn question_mark_is_text_in_search_and_title_but_opens_keys_from_a_choice() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('/'));
    press(&mut app, KeyCode::Char('?'));
    assert_eq!(app.search.as_ref().unwrap().editor.value, "?");
    assert!(
        !render(&mut app, 120, 24)
            .0
            .lines()
            .last()
            .unwrap()
            .contains("? keys")
    );
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Char('?'));
    assert!(app.has_layer(app::Layer::Keys));
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Esc);
    app.project(PROJECT.into());
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('N'));
    press(&mut app, KeyCode::Char('?'));
    assert!(app.has_layer(Layer::Keys));
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Char('?'));
    assert!(matches!(&app.mode, Mode::Form(form) if form.fields[1].input.value == "?"));
    assert!(
        !render(&mut app, 120, 24)
            .0
            .lines()
            .last()
            .unwrap()
            .contains("? keys")
    );
}

#[test]
fn rails_appear_at_150_columns_and_tab_does_not_focus_them() {
    let mut app = ready();
    app.overview.as_mut().unwrap().status["recent"] =
        json!([{"type":"created","title":"Task","task_id":"T1"}]);
    press(&mut app, KeyCode::Char('1'));
    for width in [149, 150] {
        let (before, _) = render(&mut app, width, 24);
        assert_eq!(before.contains("Recent changes"), width == 150);
        let selection = app.selected();
        press(&mut app, KeyCode::Tab);
        assert_eq!(app.top_layer(), app::Layer::Browse);
        assert_eq!(app.selected(), selection);
        let (after, hits) = render(&mut app, width, 24);
        assert_eq!(before, after);
        if width == 150 {
            let rail = after
                .lines()
                .find_map(|line| line.find("Recent changes"))
                .unwrap() as u16;
            assert!(
                hits.iter()
                    .all(|(rect, _)| rect.y == 0 || rect.y == 23 || rect.right() <= rail)
            );
        }
    }
}

#[test]
fn three_changes_coalesce_into_one_follow_up_overview() {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::Overview { .. })]
    ));
    for (project, generation) in [("/one", Some(1)), ("/two", Some(2)), ("/one", Some(3))] {
        app.changed(changes::Update::Changed {
            project: project.into(),
            generation,
        });
        app.refresh_if_changed();
        assert_eq!(app.requests.len(), 1);
    }
    let status = json!({"projects": [], "counts": {"open_decisions": 0, "blocked": 0}});
    overview_reply(&mut app, status.clone(), vec![]);
    app.refresh_if_changed();
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::Overview { .. })]
    ));
    overview_reply(&mut app, status, vec![]);
    app.refresh_if_changed();
    assert!(app.requests.is_empty());
    app.changed(changes::Update::Changed {
        project: "/one".into(),
        generation: Some(2),
    });
    app.refresh_if_changed();
    assert!(app.requests.is_empty());
}

fn burst_events(generation: u64) -> Vec<Value> {
    (-13..=generation as i64)
        .rev()
        .map(|n| {
            json!({"project":PROJECT,"task_id":"T1","event_id":n.to_string(),
                "type":"note","text":format!("tl {n}"),"recorded_at":"2026-12-17T12:00:00Z"})
        })
        .collect()
}

fn burst_task(generation: u64) -> Value {
    json!({"project":PROJECT,"id":"T1","title":"Task","status":"blocked","revision":generation})
}

fn burst_overview(app: &mut App, generation: u64) {
    assert_eq!(app.requests.len(), 1);
    let mut recent = burst_events(generation).remove(0);
    recent["task_id"] = json!(format!("T{generation}"));
    overview_reply(
        app,
        json!({"projects":[{"project":PROJECT,"open_tasks":generation}],
            "counts":{"blocked":1,"open_decisions":0},"blocked":[burst_task(generation)],
            "recent":[recent]}),
        vec![json!({"project":PROJECT,"task_id":"T1","state":"running","revision":generation})],
    );
    app.refresh_if_changed();
}

fn refresh_burst(app: &mut App, reply: fn(&mut App, u64)) {
    for (start, end) in [(1, 7), (8, 10), (11, 11)] {
        page_change(app, start);
        if start < end {
            page_change(app, start + 1);
        }
        let overview_only = app.inspector.is_none()
            && matches!(
                app.loc.view,
                View::Workspace | View::AllFlows(_) | View::Projects
            );
        if !overview_only {
            burst_overview(app, start);
        }
        for n in start + 2..=end {
            page_change(app, n);
        }
        if overview_only {
            burst_overview(app, start);
        }
        reply(app, start);
        app.refresh_if_changed();
        if end != start {
            burst_overview(app, end);
            reply(app, end);
            app.refresh_if_changed();
        }
        assert!(app.requests.is_empty() && !app.busy());
        assert_eq!(
            app.overview.as_ref().unwrap().status["recent"][0]["text"],
            format!("tl {end}")
        );
    }
}

fn burst_list(app: &mut App, generation: u64) {
    assert_eq!(app.requests.len(), 1);
    let items = match app.loc.view {
        View::Timeline => burst_events(generation),
        View::Inbox(_) => vec![json!({"project":PROJECT,"id":"D1","revision":generation})],
        View::ProjectFiles => vec![json!({"name":"file","revision":generation})],
        View::AllTasks(_) => vec![burst_task(generation)],
        _ => unreachable!(),
    };
    respond(app, json!({"items":items}));
    assert!(!app.error, "{}", app.status);
}

fn timeline_burst(route: Navigation) {
    let mut app = ready();
    app.activate(Command::Navigate(route)).unwrap();
    burst_list(&mut app, 0);
    refresh_burst(&mut app, burst_list);
    assert_eq!(app.rows[0]["text"], "tl 11");
    let screen = render(&mut app, 80, 24).0;
    let footer = if app.loc.project.is_some() {
        "20 more events"
    } else {
        "17 more events"
    };
    assert!(
        screen.contains("tl 11") && screen.contains(footer),
        "{screen}"
    );
    assert_eq!(app.loc.index, 0);
}

#[test]
fn workspace_timeline_follows_burst() {
    timeline_burst(Navigation::WorkspaceTimeline);
}

#[test]
fn project_timeline_follows_burst() {
    timeline_burst(Navigation::Timeline);
}

fn covered_list_timeline(route: Navigation) {
    let mut app = ready();
    app.activate(Command::Navigate(route)).unwrap();
    burst_list(&mut app, 0);
    press(&mut app, KeyCode::Home);
    let opened = app.selected();
    press(&mut app, KeyCode::Enter);
    burst_inspector(&mut app, 0);
    page_change(&mut app, 3);
    burst_overview(&mut app, 3);
    burst_list(&mut app, 3);
    burst_inspector(&mut app, 3);
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Browse);
    assert_eq!(app.rows[0]["text"], "tl 3");
    assert_eq!(app.selected(), opened);
}

#[test]
fn covered_workspace_timeline_keeps_event() {
    covered_list_timeline(Navigation::WorkspaceTimeline);
}

#[test]
fn covered_project_timeline_keeps_event() {
    covered_list_timeline(Navigation::Timeline);
}

#[test]
fn covered_file_timeline_keeps_event() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let file = json!({"name":"log.txt","revision":7,"project":PROJECT,"source":"stored"});
    let opened =
        json!({"event_id":"E","type":"artifact_add","project":PROJECT,"artifact_change":file});
    respond(&mut app, json!({"items":[opened]}));
    press(&mut app, KeyCode::Enter);
    respond(&mut app, file);
    assert!(app.loc.view == View::File);
    page_change(&mut app, 3);
    burst_overview(&mut app, 3);
    press(&mut app, KeyCode::Esc);
    assert!(app.loc.view == View::Timeline);
    assert_eq!(app.requests.len(), 1, "expected Timeline refresh on return");
    let mut events = burst_events(3);
    events.push(opened.clone());
    respond(&mut app, json!({"items":events}));
    assert_eq!(app.rows, events);
    assert_eq!(app.selected(), opened);
}

fn covered_task_timeline(form: bool) {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    burst_overview(&mut app, 0);
    app.open().unwrap();
    burst_inspector(&mut app, 0);
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Timeline))
        .unwrap();
    burst_inspector(&mut app, 0);
    if form {
        app.write_on_task(form::TaskWrite::Note).unwrap();
        respond_to_task_write(
            &mut app,
            form::TaskWrite::Note,
            TaskWriteDetails {
                record: burst_task(0),
                ..TaskWriteDetails::default()
            },
        );
        assert_eq!(app.top_layer(), Layer::Form);
    } else {
        app.inspector_action(app::InspectorAction::OpenPeer(json!({"id":"T2"})))
            .unwrap();
        respond(&mut app, json!({"record":{"id":"T2"},"page":{"items":[]}}));
    }
    page_change(&mut app, 3);
    burst_overview(&mut app, 3);
    respond(
        &mut app,
        json!({"record":burst_task(3),"flow":{"state":"running"},"page":{"items":burst_events(3)}}),
    );
    if !form {
        app.refresh_if_changed();
        respond(&mut app, json!({"record":{"id":"T2"},"page":{"items":[]}}));
    }
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Task);
    let task = app.inspector.as_ref().unwrap();
    assert_eq!(task.questions[0]["text"], "tl 3");
    assert_eq!(task.questions[task.index]["text"], "tl 0");
}

#[test]
fn covered_task_timeline_keeps_event_under_inspector() {
    covered_task_timeline(false);
}

#[test]
fn covered_task_timeline_keeps_event_under_form() {
    covered_task_timeline(true);
}

#[test]
fn timeline_refresh_respects_navigation_during_the_read() {
    for details in [false, true] {
        let mut app = ready();
        press(&mut app, KeyCode::Char('3'));
        burst_list(&mut app, 0);
        page_change(&mut app, 1);
        burst_overview(&mut app, 1);
        if details {
            app.toggle_timeline_details();
        } else {
            press(&mut app, KeyCode::Down);
        }
        let selected = app.selected();
        burst_list(&mut app, 1);
        assert_eq!(app.selected(), selected);
        assert_eq!(app.timeline_details(&selected), details);
    }
}

#[test]
fn discarded_timeline_reply_after_reload() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    burst_list(&mut app, 0);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    let (id, _) = take_tool(&mut app, "timeline");
    app.load(false);
    burst_list(&mut app, 2);
    app.accept(id, Ok(Reply::Data(json!({"items":burst_events(1)}))));
    app.refresh_if_changed();
    assert!(
        app.requests.is_empty(),
        "older reply scheduled another refresh"
    );
    assert_eq!(app.rows[0]["text"], "tl 2");
}

#[test]
fn lists_refresh_after_burst() {
    for route in [
        Navigation::WorkspaceDecisions,
        Navigation::Decisions(app::DecisionFilter::Open),
        Navigation::ProjectFiles,
        Navigation::WorkspaceTasks,
    ] {
        let mut app = ready();
        app.activate(Command::Navigate(route)).unwrap();
        burst_list(&mut app, 0);
        refresh_burst(&mut app, burst_list);
        assert_eq!(app.rows[0]["revision"], 11);
    }
}

#[test]
fn overview_views_refresh_after_burst() {
    for route in [
        Navigation::NeedsYou,
        Navigation::WorkspaceFlows,
        Navigation::Projects,
    ] {
        let mut app = ready();
        app.activate(Command::Navigate(route)).unwrap();
        if !app.requests.is_empty() {
            burst_overview(&mut app, 0);
        }
        refresh_burst(&mut app, |_, _| {});
        let field = if app.loc.view == View::Projects {
            "open_tasks"
        } else {
            "revision"
        };
        assert_eq!(app.rows[0][field], 11);
        if app.loc.view == View::Workspace {
            let screen = render(&mut app, 160, 40).0;
            assert!(
                screen.contains("Recent changes") && screen.contains("T11"),
                "{screen}"
            );
        }
    }
}

fn burst_inspector(app: &mut App, generation: u64) {
    let tab = app.inspector.as_ref().unwrap().tab;
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Task { tab: requested, .. })] if *requested == tab)
    );
    let items = if tab == app::TaskTab::Timeline {
        burst_events(generation)
    } else {
        vec![]
    };
    respond(
        app,
        json!({"record":burst_task(generation),"flow":{"state":"running"},"page":{"items":items}}),
    );
}

#[test]
fn task_tabs_refresh_after_burst() {
    use app::TaskTab::*;
    for tab in [Work, Decisions, Files, Log, Flow, Timeline] {
        let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
        burst_overview(&mut app, 0);
        app.open().unwrap();
        burst_inspector(&mut app, 0);
        if tab != Work {
            app.inspector_action(app::InspectorAction::Tab(tab))
                .unwrap();
            burst_inspector(&mut app, 0);
        }
        refresh_burst(&mut app, burst_inspector);
        let task = app.inspector.as_ref().unwrap();
        assert_eq!(task.tab, tab);
        assert_eq!(task.record["revision"], 11);
        if tab == Timeline {
            assert_eq!(task.questions[task.index]["text"], "tl 11");
        }
    }
}

#[test]
fn overview_refreshes_workspace_then_the_task_and_keeps_both_selections() {
    let task = json!({"project":PROJECT,"id":"T1","title":"Before","status":"blocked"});
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    let overview = |task: &Value, count| {
        json!({
            "projects":[{"project":PROJECT}],"blocked":[task],
            "counts":{"open_decisions":count,"blocked":1}
        })
    };
    overview_reply(&mut app, overview(&task, 1), vec![]);
    app.open().unwrap();
    respond(&mut app, json!({"record":task,"page":{"items":[]}}));
    let mut renamed = task.clone();
    renamed["title"] = "After".into();
    app.changed(changes::Update::Changed {
        project: PROJECT.into(),
        generation: Some(1),
    });
    app.refresh_if_changed();
    overview_reply(&mut app, overview(&renamed, 2), vec![]);
    assert_eq!(app.selected()["title"], "After");
    assert!(matches!(app.requests.as_slice(), [(_, Query::Task { .. })]));
    respond(&mut app, json!({"record":renamed,"page":{"items":[]}}));
    assert_eq!(app.inspector.as_ref().unwrap().record["title"], "After");
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.selected()["id"], "T1");
    assert!(render(&mut app, 120, 24).0.contains("2 decisions"));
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
fn offline_waits_for_a_successful_overview_and_toasts_expire() {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    let status =
        json!({"projects": [{"project":PROJECT}], "counts": {"open_decisions":0, "blocked": 0}});
    overview_reply(&mut app, status.clone(), vec![]);
    app.changed(changes::Update::Offline("socket closed".into()));
    let (offline, _) = render(&mut app, 80, 24);
    let mut rows = offline.lines().map(str::trim);
    assert_eq!(rows.nth(2), Some("Ori daemon is not reachable."));
    assert_eq!(
        rows.next(),
        Some("Showing data from just now. Start it with ori serve; Ori reconnects on its own.")
    );
    assert!(rows.next_back().unwrap().contains("r retry"));
    app.changed(changes::Update::Online);
    assert!(!app.connected());
    app.refresh_if_changed();
    overview_reply(&mut app, status, vec![]);
    assert!(app.connected());
    assert!(app.connection_notice().is_none());
    app.toast("Registered");
    assert!(
        render(&mut app, 80, 24)
            .0
            .lines()
            .last()
            .unwrap()
            .contains("✓ Registered")
    );
    app.toast.as_mut().unwrap().expires = std::time::Instant::now();
    assert!(
        render(&mut app, 80, 24)
            .0
            .lines()
            .last()
            .unwrap()
            .contains("? keys")
    );
}

#[test]
fn selected_link_keeps_task_write_shortcuts_without_footer_hints() {
    use bindings::Action;
    let mut app = ready();
    app.open().unwrap();
    respond(
        &mut app,
        json!({
            "record":{"project":PROJECT,"id":"T1","parent":null,"title":"Inspect source"},
            "page":{"items":[]},
            "work":{"links":{"items":[{"source":"T1","target":"T2","relation":"block"}]}}
        }),
    );
    press(&mut app, KeyCode::Home);
    assert!(matches!(
        app.inspector.as_ref().unwrap().selected_action(),
        Some(app::InspectorAction::Link(_))
    ));
    let hints: Vec<_> = bindings::hints(&app)
        .iter()
        .map(|hint| hint.chord)
        .collect();
    assert_eq!(hints, ["x", "enter", "esc", "?"]);
    let shortcuts = [
        (KeyCode::Tab, Action::Tab(1)),
        (KeyCode::Char('s'), Action::Run(Command::Status)),
        (KeyCode::Char('a'), Action::Actions),
        (KeyCode::Char('c'), Action::Run(Command::Note)),
        (
            KeyCode::Char('e'),
            Action::Menu(crate::tui::bindings::TaskAction::Edit),
        ),
        (
            KeyCode::Char('n'),
            Action::Menu(crate::tui::bindings::TaskAction::Add),
        ),
        (
            KeyCode::Char('k'),
            Action::Menu(crate::tui::bindings::TaskAction::Link),
        ),
        (
            KeyCode::Char('m'),
            Action::Menu(crate::tui::bindings::TaskAction::Move),
        ),
        (KeyCode::Char('i'), Action::Details),
        (KeyCode::Enter, Action::Open),
        (KeyCode::Char('x'), Action::RemoveLink),
    ];
    let actual =
        shortcuts.map(|(code, _)| bindings::resolve(&app, KeyEvent::new(code, KeyModifiers::NONE)));
    assert_eq!(actual, shortcuts.map(|(_, action)| Some(action)));
    let append = KeyEvent::new(KeyCode::Char('L'), KeyModifiers::NONE);
    assert_eq!(bindings::resolve(&app, append), None);
    app.inspector.as_mut().unwrap().tab = app::TaskTab::Log;
    assert_eq!(
        bindings::resolve(&app, append),
        Some(Action::Run(Command::AppendLog))
    );
    press(&mut app, KeyCode::Char('L'));
    assert!(matches!(&app.mode, Mode::Form(form) if form.kind == FormKind::AppendLog));
}

#[test]
fn x_resolves_actions_before_links_before_the_filter() {
    let mut app = ready();
    app.project(PROJECT.into());
    let root = json!({"project":PROJECT,"id":"T1","title":"Inspect source","parent":null});
    respond(&mut app, json!({"items":[root]}));
    app.tree.query = "inspect".into();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":root,"page":{"items":[{"id":"Q1","title":"Choose a lamp"}]},"work":{"links":{"items":[{"source":"T1","target":"T2","relation":"block"}]}}}),
    );
    let task = app.inspector.as_mut().unwrap();
    let index = task
        .actions()
        .position(|action| matches!(action, app::InspectorAction::Link(_)))
        .unwrap();
    task.index = index;
    task.work_selected = true;
    assert_eq!(
        bindings::resolve(&app, KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
        Some(bindings::Action::RemoveLink)
    );
    press(&mut app, KeyCode::Char('a'));
    assert_eq!(
        bindings::resolve(&app, KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
        Some(bindings::Action::Menu(
            crate::tui::bindings::TaskAction::Archive
        ))
    );
    press(&mut app, KeyCode::Char('x'));
    let (_, query) = app.requests.pop().expect("archive preflight");
    assert!(
        matches!(query, Query::TaskWriteDetails { write: TaskWriteRequest::Form(form::TaskWrite::Archive), scope, .. }
        if scope["project"] == PROJECT && scope["task"] == "T1")
    );
    assert!(!app.has_layer(Layer::RemoveLink));
    app.cancel_prepare();
    press(&mut app, KeyCode::Char('x'));
    assert!(app.has_layer(Layer::RemoveLink));
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.tree.query, "inspect");

    app.inspector.as_mut().unwrap().record["parent"] = json!("T0");
    press(&mut app, KeyCode::Char('a'));
    press(&mut app, KeyCode::Char('x'));
    assert!(app.has_layer(Layer::Actions));
    assert!(!app.has_layer(Layer::RemoveLink));
    assert!(app.requests.is_empty());
    assert!(
        render(&mut app, 80, 24)
            .0
            .contains("Only top-level tasks can be archived")
    );
    press(&mut app, KeyCode::Esc);
    app.inspector.as_mut().unwrap().index = 0;
    assert_eq!(
        bindings::resolve(&app, KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
        Some(bindings::Action::ClearFilter)
    );
}

#[test]
fn typed_edit_retries_disjoint_changes_and_resolves_overlapping_changes() {
    for resolution in [None, Some('o'), Some('r')] {
        let mut app = ready();
        let mut original = app.selected();
        original["type"] = json!("task");
        edit_selected(&mut app);
        respond_to_edit(&mut app, original.clone());
        control(&mut app, 'u');
        paste(&mut app, "Owner draft");
        control(&mut app, 's');
        let (request, first) = take_tool(&mut app, "task_update");
        let changed = if resolution.is_some() {
            "title"
        } else {
            "next"
        };
        let refusal: service::ServiceError = serde_json::from_value(json!({
            "code":"conflict","message":"The revision changed.","fix":"Reload.",
            "detail":{"current_revision":5,"changed_fields":[changed]}
        }))
        .unwrap();
        app.accept(request, Err(refusal.into()));
        let (read, query) = app.requests.pop().expect("edit re-read");
        assert!(
            matches!(query, Query::EditLatest(scope) if scope["project"] == PROJECT && scope["task"] == "T1")
        );
        let mut latest = original.clone();
        latest["revision"] = json!(5);
        latest[changed] = json!("Agent edit");
        app.accept(
            read,
            Ok(Reply::EditLatest(EditLatest {
                record: latest,
                author: json!({"kind":"agent","agent":"tide-planner"}),
            })),
        );
        if let Some(chord) = resolution {
            let screen = render(&mut app, 80, 24).0;
            assert!(screen.contains("tide-planner changed this task while you were editing."));
            let (buffer, _) =
                render_buffer_with_theme(&mut app, 80, 24, jiff::Timestamp::UNIX_EPOCH, THEMES[1]);
            let (y, l) = screen
                .lines()
                .enumerate()
                .find(|(_, l)| l.contains("tide-planner"))
                .unwrap();
            let start = l.find("tide-planner").unwrap();
            for x in start..l.trim_end().len() {
                let cell = &buffer[(x as u16, y as u16)];
                assert!(
                    cell.modifier.contains(ratatui::style::Modifier::BOLD)
                        && Some(cell.fg) == THEMES[1].palette().style(theme::Role::Failure).fg,
                    "{x} {cell:?}"
                );
            }
            assert!(
                screen.contains("Field")
                    && screen.contains("Yours")
                    && screen.contains("Now saved")
            );
            assert!(screen.lines().any(|line| line.contains("Title")
                && line.contains("Owner draft")
                && line.contains("Agent edit")));
            assert_eq!(
                screen.lines().last().unwrap().trim(),
                "ctrl-o save mine · ctrl-r use saved · esc cancel · ? keys"
            );
            control(&mut app, chord);
        }
        if resolution == Some('r') {
            assert!(app.requests.is_empty());
            assert!(
                matches!(&app.mode, Mode::Form(form) if form.fields[0].input.value == "Agent edit" && !form.dirty())
            );
            assert_eq!(
                app.toast.unwrap().text,
                "Loaded the saved version. Your draft was discarded."
            );
        } else {
            let (write, args) = take_tool(&mut app, "task_update");
            assert_eq!(args["title"], "Owner draft");
            assert_eq!(args["if_revision"], 5);
            assert!(args.get("next").is_none());
            assert_ne!(args["request_key"], first["request_key"]);
            app.accept(
                write,
                Ok(Reply::Data(
                    json!({"id":"T1","title":"Owner draft","revision":6}),
                )),
            );
            let expected = if resolution == Some('o') {
                "Saved over the newer version. Both versions are in history."
            } else {
                "Changes saved."
            };
            assert_eq!(app.toast.unwrap().text, expected);
        }
    }
}

#[test]
fn consecutive_overlapping_edits_each_show_the_deferred_change() {
    let mut app = ready();
    let mut record = app.selected();
    record["project"] = json!(PROJECT);
    record["type"] = json!("task");
    app.rows[0] = record.clone();
    app.open().unwrap();
    respond(&mut app, json!({"record":record,"page":{"items":[]}}));
    let actor = json!({"kind":"agent","agent":"reviewer"});
    for round in 0..2 {
        press(&mut app, KeyCode::Char('e'));
        respond_to_edit(&mut app, record.clone());
        assert!(app.deferred.is_none());
        let draft = format!("Owner draft {round}");
        control(&mut app, 'u');
        paste(&mut app, record["title"].as_str().unwrap());
        assert!(matches!(&app.mode, Mode::Form(form) if !form.dirty()));
        control(&mut app, 'u');
        paste(&mut app, &draft);
        let revision = record["revision"].as_u64().unwrap();
        let mut latest = record.clone();
        latest["revision"] = json!(revision + 1);
        latest["title"] = json!(format!("Agent edit {round}"));
        app.changed(changes::Update::Changed {
            project: PROJECT.into(),
            generation: Some(revision + 1),
        });
        app.refresh_if_changed();
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0}}),
            vec![],
        );
        respond(&mut app, json!({"items":[latest]}));
        app.refresh_if_changed();
        let (history, scope) = take_tool(&mut app, "task_history");
        assert_eq!(scope["task"], "T1");
        app.accept(
            history,
            Ok(Reply::Data(json!({"events":[{"author":actor}]}))),
        );
        let screen = render(&mut app, 120, 40).0;
        assert!(
            screen.contains("reviewer changed this task. Your draft is kept."),
            "round {round}, initial {:?}, draft {draft:?}:\n{screen}",
            record["title"]
        );
        control(&mut app, 's');
        let (write, _) = take_tool(&mut app, "task_update");
        let refusal: service::ServiceError = serde_json::from_value(json!({
            "code":"conflict","message":"The revision changed.","fix":"Reload.",
            "detail":{"current_revision":revision + 1,"changed_fields":["title"]}
        }))
        .unwrap();
        app.accept(write, Err(refusal.into()));
        let (read, query) = app.requests.pop().expect("edit re-read");
        assert!(matches!(query, Query::EditLatest(_)));
        app.accept(
            read,
            Ok(Reply::EditLatest(EditLatest {
                record: latest.clone(),
                author: actor.clone(),
            })),
        );
        let screen = render(&mut app, 120, 40).0;
        assert!(screen.lines().any(|line| line.contains("Title")
            && line.contains(&draft)
            && line.contains(latest["title"].as_str().unwrap())));
        if round == 0 {
            control(&mut app, 'o');
            let (overwrite, args) = take_tool(&mut app, "task_update");
            assert_eq!(args["title"], draft);
            record["title"] = json!(draft);
            record["revision"] = json!(revision + 2);
            app.accept(overwrite, Ok(Reply::Data(record.clone())));
            respond(&mut app, json!({"record":record,"page":{"items":[]}}));
        } else {
            control(&mut app, 'r');
            assert!(matches!(&app.mode, Mode::Form(form) if !form.dirty()
                && form.fields[0].input.value == latest["title"]));
        }
    }
}

#[test]
fn slash_opens_search_from_a_choice_and_types_in_a_text_field() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('N'));
    press(&mut app, KeyCode::Right);
    press(&mut app, KeyCode::Char('/'));
    assert_eq!(app.top_layer(), app::Layer::Search);
    press(&mut app, KeyCode::Esc);
    assert!(matches!(&app.mode, Mode::Form(form) if form.choice_focus() && form.dirty()));
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Char('/'));
    assert!(matches!(&app.mode, Mode::Form(form) if form.fields[1].input.value == "/"));
}

#[test]
fn untouched_edit_closes_without_a_write() {
    let mut app = ready();
    let original = app.selected();
    edit_selected(&mut app);
    respond_to_edit(&mut app, original);
    control(&mut app, 's');
    assert!(
        app.requests.is_empty(),
        "unchanged edit submitted task_update"
    );
    assert!(matches!(&app.mode, Mode::Browse));
    assert!(app.toast.is_none());
}

#[test]
fn task_write_preflight_uses_one_query_for_edit_status_and_note() {
    for write in [
        form::TaskWrite::Edit,
        form::TaskWrite::Status,
        form::TaskWrite::Note,
    ] {
        let mut app = ready();
        app.open().unwrap();
        let owner = app.selected();
        respond(&mut app, json!({"record":owner,"page":{"items":[]}}));
        app.write_on_task(write).unwrap();
        let (_, query) = app.requests.pop().unwrap();
        assert!(
            matches!(query, Query::TaskWriteDetails { write: TaskWriteRequest::Form(actual), scope, .. }
            if actual == write && scope["task"] == "T1" && scope["project"] == PROJECT)
        );
    }
}

#[test]
fn remove_link_list_uses_the_actions_footer() {
    let mut app = ready();
    let owner = app.selected();
    app.open().unwrap();
    respond(&mut app, json!({"record":owner,"page":{"items":[]}}));
    app.open_link_choices().unwrap();
    respond_to_link_choices(
        &mut app,
        owner,
        vec![
            json!({"source":"T1","target":"T2","relation":"block"}),
            json!({"source":"T3","target":"T1","relation":"duplicate"}),
        ],
    );
    assert_eq!(app.top_layer(), Layer::Actions);
    use ratatui::style::Modifier;
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let (screen, _) = render(&mut app, width, height);
        assert!(screen.contains("Blocks T2"));
        assert_eq!(
            screen.lines().last().unwrap().trim(),
            "enter choose · ↑↓ move · esc close · ? keys"
        );
        let (buffer, hits) = render_buffer(&mut app, width, height, jiff::Timestamp::UNIX_EPOCH);
        assert!(
            hits.iter().all(|(cell, _)| !cell.is_empty()
                && cell.right() <= width
                && cell.bottom() <= height)
        );
        let mut selected = buffer
            .content()
            .chunks_exact(usize::from(width))
            .filter(|row| {
                row.iter()
                    .any(|cell| cell.modifier.contains(Modifier::REVERSED))
            });
        assert!(selected.next().is_some() && selected.next().is_none());
        assert_eq!(
            buffer
                .content()
                .iter()
                .filter(|cell| cell.symbol() == theme::SELECTION_BAR)
                .count(),
            1
        );
    }
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.link_confirmation().link["source"], "T3");
}

#[test]
fn unlink_refusal_stays_in_the_confirmation() {
    let mut app = ready();
    let owner = app.selected();
    app.open().unwrap();
    respond(&mut app, json!({"record":owner,"page":{"items":[]}}));
    app.confirm_remove_link(json!({"source":"T2","target":"T1","relation":"block"}));
    press(&mut app, KeyCode::Enter);
    let (read, scope) = take_tool(&mut app, "task_show");
    assert_eq!(scope, json!({"project":PROJECT,"task":"T2"}));
    app.accept(read, Ok(Reply::Data(json!({"id":"T2","revision":9}))));
    let (write, args) = take_tool(&mut app, "task_unlink");
    assert_eq!(args["task"], "T2");
    assert_eq!(args["if_revision"], 9);
    assert_eq!(args["targets"], json!(["T1"]));
    app.accept(
        write,
        Err(service_failure("conflict", "The link source changed.")),
    );
    assert!(app.inspector.as_ref().unwrap().error.is_empty());
    assert_eq!(app.top_layer(), Layer::RemoveLink);
    let (screen, _) = render(&mut app, 80, 24);
    assert!(screen.contains("Ori did not remove the link."), "{screen}");
    assert!(screen.contains("The link source changed."), "{screen}");
    assert!(screen.contains("Check the request."), "{screen}");
    assert!(
        !screen.lines().last().unwrap().contains("r retry"),
        "{screen}"
    );
    press(&mut app, KeyCode::Char('i'));
    assert!(
        render(&mut app, 80, 24)
            .0
            .lines()
            .any(|row| row.trim() == "conflict")
    );
    press(&mut app, KeyCode::Enter);
    let (retry, retried_args) = take_tool(&mut app, "task_unlink");
    assert_eq!(retried_args, args);
    app.accept(retry, Ok(Reply::Data(json!({"items":[]}))));
    assert_eq!(app.top_layer(), Layer::Task);
    assert_eq!(
        app.toast.unwrap().text,
        "Removed the link blocked by T2 from T1."
    );
}

#[test]
fn unlink_refusal_closes_when_the_link_disappears_after_refresh() {
    for from_picker in [false, true] {
        let mut app = ready();
        let owner = app.selected();
        let removed = json!({"source":"T1","target":"T2","relation":"block"});
        let remaining = json!({"source":"T1","target":"T3","relation":"block"});
        app.open().unwrap();
        let read =
            |links| json!({"record":owner,"page":{"items":[]},"work":{"links":{"items":links}}});
        respond(&mut app, read(vec![removed.clone(), remaining.clone()]));
        if from_picker {
            app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Decisions))
                .unwrap();
            respond(&mut app, json!({"record":owner,"page":{"items":[]}}));
            app.open_link_choices().unwrap();
            respond_to_link_choices(
                &mut app,
                owner.clone(),
                vec![removed.clone(), remaining.clone()],
            );
            press(&mut app, KeyCode::Enter);
        } else {
            press(&mut app, KeyCode::Home);
            press(&mut app, KeyCode::Char('x'));
        }
        assert_eq!(app.link_confirmation().link, removed);
        press(&mut app, KeyCode::Enter);
        let (write, _) = take_tool(&mut app, "task_unlink");
        app.accept(
            write,
            Err(service_failure("conflict", "The link source changed.")),
        );
        assert_eq!(app.top_layer(), Layer::RemoveLink);

        let refresh = |app: &mut App, generation, links| {
            app.changed(changes::Update::Changed {
                project: PROJECT.into(),
                generation: Some(generation),
            });
            app.refresh_if_changed();
            overview_reply(
                app,
                json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0}}),
                vec![],
            );
            let (list, _) = take_tool(app, "task_list");
            app.accept(
                list,
                Ok(Reply::Data(json!({"items":[owner],"next_cursor":null}))),
            );
            app.refresh_if_changed();
            assert!(matches!(
                app.requests.as_slice(),
                [(_, Query::Task { loaded, .. })] if loaded.all_links == from_picker
            ));
            respond(app, read(links));
        };
        refresh(&mut app, 1, vec![removed, remaining.clone()]);
        assert!(
            render(&mut app, 120, 40)
                .0
                .contains("The link source changed.")
        );
        refresh(&mut app, 2, vec![remaining.clone()]);
        if !from_picker {
            assert!(matches!(
                app.inspector.as_ref().unwrap().selected_action(),
                Some(app::InspectorAction::Link(edge)) if edge == remaining
            ));
        }
        assert_eq!(app.top_layer(), Layer::Task);
        let screen = render(&mut app, 120, 40).0;
        assert!(!screen.contains("Remove this link?"));
        assert!(!screen.contains("The link source changed."));
    }
}

#[test]
fn link_rows_and_choices_share_the_relation_fallback() {
    let mut app = ready();
    let owner = app.selected();
    let edge = json!({"source":"T2","target":"T1","relation":"future-relation"});
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":owner,"page":{"items":[]},"work":{"links":{"items":[edge]}}}),
    );
    assert!(render(&mut app, 120, 40).0.contains("future-relation T2"));
    app.open_link_choices().unwrap();
    respond_to_link_choices(&mut app, owner, vec![edge]);
    assert!(render(&mut app, 120, 40).0.contains("future-relation T2"));
}

#[test]
fn untouched_move_prefills_the_parent_and_does_not_write() {
    let mut app = ready();
    let record = json!({
        "project":PROJECT,"id":"T1","parent":"T0","title":"Inspect source","revision":4
    });
    app.rows[0] = record.clone();
    app.open().unwrap();
    respond(&mut app, json!({"record":record,"page":{"items":[]}}));
    let details = || TaskWriteDetails {
        record: record.clone(),
        branch: vec![record.clone()],
        ..TaskWriteDetails::default()
    };
    press(&mut app, KeyCode::Char('m'));
    respond_to_task_write(&mut app, form::TaskWrite::Move, details());
    let Mode::Form(form) = &app.mode else {
        panic!("move form");
    };
    let parent = form.fields[1].input.value.clone();
    control(&mut app, 's');
    assert_eq!(
        (parent.as_str(), app.requests.is_empty(), app.top_layer()),
        ("T0", true, Layer::Task),
    );

    press(&mut app, KeyCode::Char('m'));
    respond_to_task_write(&mut app, form::TaskWrite::Move, details());
    press(&mut app, KeyCode::Right);
    assert!(matches!(&app.mode, Mode::Form(form) if form.fields[1].input.value.is_empty()));
    press(&mut app, KeyCode::Left);
    assert!(matches!(&app.mode, Mode::Form(form) if form.fields[1].input.value == "T0"));
    press(&mut app, KeyCode::Tab);
    control(&mut app, 'u');
    control(&mut app, 's');
    let (_, args) = take_tool(&mut app, "task_move");
    assert_eq!(args["root"], true);
    assert!(args.get("parent").is_none() && args.get("to_project").is_none());
}

fn refused_status() -> App {
    let mut app = ready();
    let record = json!({"id":"T1","project":PROJECT,"parent":null,"type":"task",
        "title":"Release the harbour beacon","next":"Check focus","status":"in-progress","revision":4});
    app.rows[0] = record.clone();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":record,"page":{"items":[]},"work":{
            "links":{"items":[{"source":"T2","target":"T1","relation":"block"}]}
        }}),
    );
    press(&mut app, KeyCode::Home);
    assert!(matches!(
        app.inspector.as_ref().unwrap().selected_action(),
        Some(app::InspectorAction::Link(_))
    ));
    press(&mut app, KeyCode::Char('s'));
    let (read, scope) = take_task_write(&mut app, form::TaskWrite::Status);
    assert_eq!(scope, json!({"project":PROJECT,"task":"T1"}));
    app.accept(
        read,
        Ok(Reply::TaskWriteDetails(TaskWriteDetails {
            record,
            ..TaskWriteDetails::default()
        })),
    );
    for _ in 0..3 {
        press(&mut app, KeyCode::Right);
    }
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Lens checks are complete.");
    press(&mut app, KeyCode::Enter);
    let (write, args) = take_tool(&mut app, "task_update");
    assert_eq!(args["task"], scope["task"]);
    assert_eq!(args["status"], "closed");
    assert_eq!(args["disposition"], "completed");
    assert_eq!(args["reason"], "Lens checks are complete.");
    app.accept(
        write,
        Err(serde_json::from_value::<service::ServiceError>(json!(
            crate::error::OriError::classify(anyhow::anyhow!(
                "conflict: an open decision in the active subtree requires an answer"
            ))
        ))
        .unwrap()
        .into()),
    );
    app
}

#[test]
fn refused_status_discard_prompt_precedes_panel() {
    let mut app = refused_status();
    press(&mut app, KeyCode::Esc);
    let screen = render(&mut app, 120, 40).0;
    let mut lines = screen
        .lines()
        .skip_while(|l| !l.contains("Discard changes?"));
    assert!(lines.next().is_some());
    assert!(
        lines.next().unwrap().trim_start().starts_with("Status"),
        "{screen}"
    );
    assert!(!screen.contains('▏'));
}

#[test]
fn inline_status_retains_reason_and_refusal_at_all_design_sizes() {
    use ratatui::style::Modifier;
    let mut app = refused_status();
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let (screen, _) = render(&mut app, width, height);
        assert!(
            screen.contains("Closed as")
                && screen.contains("Lens checks are complete.")
                && screen.contains("Ori did not close T1.")
                && screen.contains("Check focus"),
            "{screen}"
        );
        let rows: Vec<_> = screen.lines().map(str::trim_end).collect();
        assert!(
            rows.windows(3).any(|lines| lines
                == [
                    "  Ori did not close T1.",
                    "  an open decision in the active subtree requires an answer",
                    "  Fix: Answer or close the open decision first.",
                ]),
            "{screen}"
        );
        assert_eq!(
            screen.lines().last().unwrap().trim(),
            "enter retry · esc cancel"
        );
        let (buffer, hits) = render_buffer(&mut app, width, height, jiff::Timestamp::UNIX_EPOCH);
        assert!(
            hits.iter()
                .all(|(cell, _)| cell.right() <= width && cell.bottom() <= height)
        );
        assert!(
            buffer
                .content()
                .iter()
                .all(|cell| !cell.modifier.contains(Modifier::REVERSED))
        );
        assert_eq!(
            buffer
                .content()
                .iter()
                .filter(|cell| cell.symbol() == theme::SELECTION_BAR)
                .count(),
            1
        );
    }
}

#[test]
fn status_panel_matches_approved_rows_before_and_after_refusal() {
    let mut app = written_card(Some("Lamp"));
    let record = json!({"id":"BCN-T-3","project":PROJECT,"parent":null,"type":"task",
        "title":"Release the harbour beacon","status":"in-progress","revision":4});
    app.loc.owner["parent"] = record["id"].clone();
    press(&mut app, KeyCode::Char('o'));
    respond(
        &mut app,
        json!({"record":record,"page":{"items":[]},"work":{}}),
    );
    press(&mut app, KeyCode::Char('s'));
    respond_to_task_write(
        &mut app,
        form::TaskWrite::Status,
        TaskWriteDetails {
            record,
            ..TaskWriteDetails::default()
        },
    );
    for _ in 0..3 {
        press(&mut app, KeyCode::Right);
    }
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Firmware released to all berths.");
    press(&mut app, KeyCode::BackTab);
    press(&mut app, KeyCode::BackTab);

    let expected_fields = [
        "",
        " ▌Status     ‹ ✓ Closed ›    was ◐ In progress",
        "  Closed as  ‹ Completed ›",
        "  Reason     Firmware released to all berths.",
        "",
    ];
    for refused in [false, true] {
        let mut expected = expected_fields.to_vec();
        if refused {
            press(&mut app, KeyCode::Enter);
            let (write, _) = take_tool(&mut app, "task_update");
            let refusal: service::ServiceError = serde_json::from_value(json!({
                "code":"conflict",
                "message":"9 open decisions are under this task. Answer or close them first.",
                "fix":""
            }))
            .unwrap();
            app.accept(write, Err(refusal.into()));
            let screen = render(&mut app, 120, 40).0;
            let footer = screen.lines().last().unwrap().trim();
            assert!(footer.starts_with("enter retry"), "{footer}");
            assert!(!footer.contains("· r retry"), "{footer}");
            expected.extend([
                "  Ori did not close BCN-T-3.",
                "  9 open decisions are under this task. Answer or close them first.",
            ]);
        } else {
            expected.push("");
        }
        for (width, height) in [(80, 24), (120, 40), (160, 40)] {
            let rule = format!("  {}", "─".repeat(usize::from(width - 4)));
            let mut expected = expected.clone();
            expected.push(&rule);
            for theme in [
                theme::Theme::Dark,
                theme::Theme::Light,
                theme::Theme::Terminal,
            ] {
                let (buffer, _) = render_buffer_with_theme(
                    &mut app,
                    width,
                    height,
                    jiff::Timestamp::UNIX_EPOCH,
                    theme,
                );
                let rendered: Vec<String> = buffer
                    .content()
                    .chunks_exact(usize::from(width))
                    .skip(8)
                    .take(expected.len())
                    .map(|row| {
                        let line: String = row.iter().map(|cell| cell.symbol()).collect();
                        line.trim_end().to_owned()
                    })
                    .collect();
                assert_eq!(
                    rendered, expected,
                    "{width}x{height} {theme:?}, refused={refused}"
                );
                if refused {
                    assert!(
                        render(&mut app, width, height)
                            .0
                            .lines()
                            .last()
                            .unwrap()
                            .contains("i details")
                    );
                }
                for (x, y, role) in [
                    (13, 9, theme::Role::Accent),
                    (24, 9, theme::Role::Accent),
                    (13, 10, theme::Role::Accent),
                    (25, 10, theme::Role::Accent),
                ] {
                    assert!(
                        !buffer[(x, y)]
                            .modifier
                            .contains(ratatui::style::Modifier::UNDERLINED)
                    );
                    let cell = &buffer[(x, y)];
                    let style = theme.palette().style(role);
                    assert!(matches!(cell.symbol(), "‹" | "›"));
                    assert_eq!(Some(cell.fg), style.fg);
                    assert!(cell.modifier.contains(style.add_modifier));
                }
            }
        }
    }
}

#[test]
fn focused_form_cursor_uses_accent() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('N'));
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Fit the lens hood");
    for theme in [
        theme::Theme::Dark,
        theme::Theme::Light,
        theme::Theme::Terminal,
    ] {
        let (buffer, _) =
            render_buffer_with_theme(&mut app, 120, 40, jiff::Timestamp::UNIX_EPOCH, theme);
        let cursor = buffer
            .content()
            .iter()
            .find(|cell| cell.symbol() == "▏")
            .unwrap();
        let accent = theme.palette().style(theme::Role::Accent);
        assert_eq!(Some(cursor.fg), accent.fg, "{theme:?}");
        assert!(cursor.modifier.contains(accent.add_modifier), "{theme:?}");
    }
}

#[test]
fn task_write_forms_fit_the_design_sizes_with_design_focus_styles() {
    use form::TaskWrite;
    use ratatui::style::Modifier;
    let record = json!({"id":"T1","project":PROJECT,"parent":null,"type":"defect",
        "title":"Inspect the reflector","status":"planned","revision":4});
    let mut failures = Vec::new();
    for (write, heading) in [
        (TaskWrite::Add, "New task in Alpha"),
        (TaskWrite::Edit, "Type"),
        (TaskWrite::Move, "Parent"),
        (TaskWrite::Archive, "Archive is not available yet"),
        (TaskWrite::Restore, "It returns as In progress."),
        (TaskWrite::Link, "IDs, comma-separated"),
        (TaskWrite::Note, "Add note to T1"),
    ] {
        let mut app = ready();
        let mut owner = record.clone();
        owner["archived"] = (write == TaskWrite::Restore).into();
        app.rows[0] = owner.clone();
        app.open().unwrap();
        respond(
            &mut app,
            json!({"record":owner,"page":{"items":[]},"work":{}}),
        );
        app.write_on_task(write).unwrap();
        if write != TaskWrite::Add {
            respond_to_task_write(
                &mut app,
                write,
                TaskWriteDetails {
                    record: owner,
                    branch: if matches!(
                        write,
                        TaskWrite::Move | TaskWrite::Archive | TaskWrite::Restore
                    ) {
                        vec![
                            record.clone(),
                            json!({"id":"T2","title":"Inspect the lens"}),
                        ]
                    } else {
                        Vec::new()
                    },
                    passes: vec![json!({"key":"lens-check","task_id":"T2"})],
                    unlisted_passes: 0,
                    flows: vec![json!({"task_id":"T1","state":"running"})],
                    archive: Some(
                        json!({"type":"archive","disposition":"cancelled","previous_status":"in-progress","author":{"kind":"owner"}}),
                    ),
                    links: Vec::new(),
                    candidates: vec![
                        json!({"project":PROJECT,"id":"T3","title":"Inspect the fixture"}),
                    ],
                },
            );
        }
        for (width, height) in [(80, 24), (120, 40), (160, 40)] {
            let (screen, _) = render(&mut app, width, height);
            assert!(screen.contains(heading), "{screen}");
            if write == TaskWrite::Archive {
                for code in [
                    KeyCode::Tab,
                    KeyCode::BackTab,
                    KeyCode::Right,
                    KeyCode::Down,
                ] {
                    assert!(
                        bindings::resolve(&app, KeyEvent::from(code)).is_none(),
                        "blocked archive still accepts {code:?}"
                    );
                }
                let rows: Vec<_> = screen.lines().map(str::trim_end).collect();
                if !rows.windows(4).any(|lines| {
                    lines
                        == [
                            "  Archive is not available yet:",
                            "  A pass is still in progress. Finish lens-check on T2 first.",
                            "  Open flows in this branch: T1.",
                            "  Agents close flows over MCP or the CLI.",
                        ]
                }) {
                    failures.push(format!(
                        "Archive blocker lines at {width}x{height}:\n{screen}"
                    ));
                }
            }
            if write == TaskWrite::Note
                && !screen
                    .lines()
                    .any(|row| row.starts_with("  Note ") && row.contains("required"))
            {
                failures.push(format!("Note required hint at {width}x{height}:\n{screen}"));
            }
            if screen.contains('▌') == (write == TaskWrite::Archive) {
                failures.push(format!(
                    "{heading} selection bar at {width}x{height}:\n{screen}"
                ));
            }
            let (buffer, hits) =
                render_buffer(&mut app, width, height, jiff::Timestamp::UNIX_EPOCH);
            assert!(hits.iter().all(|(cell, _)| !cell.is_empty()
                && cell.right() <= width
                && cell.bottom() <= height));
            let mut selected_rows = 0;
            let mut markers = 0;
            for y in 0..height {
                selected_rows += usize::from(
                    (0..width).any(|x| buffer[(x, y)].modifier.contains(Modifier::REVERSED)),
                );
                markers += (0..width)
                    .filter(|&x| buffer[(x, y)].symbol() == theme::SELECTION_BAR)
                    .count();
            }
            assert_eq!(
                (selected_rows, markers),
                (0, usize::from(write != TaskWrite::Archive)),
                "{heading} at {width}x{height}"
            );
        }
        if write == TaskWrite::Edit {
            for _ in 0..5 {
                press(&mut app, KeyCode::Tab);
            }
            let screen = render(&mut app, 80, 24).0;
            if !screen.lines().any(|row| row.starts_with(" ▌▸ More fields")) {
                failures.push(format!("More fields selection bar:\n{screen}"));
            }
            press(&mut app, KeyCode::Enter);
            press(&mut app, KeyCode::Tab);
            for label in [
                "Severity",
                "Evidence",
                "Blocking",
                "PR URL",
                "Position",
                "Working revision",
            ] {
                let screen = render(&mut app, 80, 24).0;
                assert!(screen.contains(label), "{screen}");
                press(&mut app, KeyCode::Tab);
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn refresh_waits_for_an_inflight_write_and_preserves_dirty_form_values() {
    let mut app = ready();
    edit_selected(&mut app);
    let original = app.selected();
    respond_to_edit(&mut app, original.clone());
    control(&mut app, 'u');
    paste(&mut app, "Unpublished title");
    control(&mut app, 's');
    let (write, _) = take_tool(&mut app, "task_update");
    app.changed(changes::Update::Changed {
        project: PROJECT.into(),
        generation: Some(2),
    });
    app.refresh_if_changed();
    assert!(app.requests.is_empty());
    app.accept(write, Err(service_failure("conflict", "Revision changed")));
    app.refresh_if_changed();
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0,"blocked":0}}),
        vec![],
    );
    respond(&mut app, json!({"items":[original],"next_cursor":null}));
    app.refresh_if_changed();
    let (history, scope) = take_tool(&mut app, "task_history");
    assert_eq!(scope["task"], "T1");
    app.accept(
        history,
        Ok(Reply::Data(
            json!({"events":[{"author":{"kind":"agent","agent":"reviewer"}}]}),
        )),
    );
    assert_eq!(
        app.deferred.as_deref(),
        Some("reviewer changed this task. Your draft is kept.")
    );
    assert!(
        matches!(&app.mode, Mode::Form(form) if form.fields[0].input.value == "Unpublished title")
    );
}

#[test]
fn task_actions_show_a_disabled_archive_reason_for_a_child() {
    let mut app = ready();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":{"id":"T1","parent":"T0","title":"Child task"},"page":{"items":[]}}),
    );
    press(&mut app, KeyCode::Char('a'));
    press(&mut app, KeyCode::Char('x'));
    assert_eq!(app.action_selection(), 0);
    press(&mut app, KeyCode::End);
    assert!(!render(&mut app, 80, 24).0.contains("enter choose"));
    assert!(app.requests.is_empty());
    assert!(
        render(&mut app, 80, 24)
            .0
            .contains("Only top-level tasks can be archived")
    );
    press(&mut app, KeyCode::Esc);
    let (screen, _) = render(&mut app, 80, 24);
    assert!(!screen.contains("Only top-level tasks can be archived"));
    assert!(!screen.contains("Reload inspector"));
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
            "enter answer or open · tab next tab · v next segment · V previous segment · shift-tab previous tab · ? keys",
        ),
        (
            View::Timeline,
            "timeline",
            "enter open task · tab next tab · i details · f filter · ↑↓ move · ? keys",
        ),
        (
            View::ProjectFiles,
            "artifact_list",
            "enter details · tab next tab · ? keys",
        ),
    ] {
        press(&mut app, KeyCode::Tab);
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
        let footer = screen.lines().last().unwrap().trim_start();
        assert_eq!(
            footer.split("  ").next().unwrap().trim_end(),
            expected_footer
        );
        if view == View::Timeline {
            assert!(screen.contains("Timeline  Alpha, newest first"), "{screen}");
            assert!(
                screen.contains(
                    "Showing status, notes, decisions, files, flows, structure  logs off"
                ),
                "{screen}"
            );
            assert!(screen.contains("Project timeline note."), "{screen}");
            assert!(!screen.contains("project-note"), "{screen}");
            press(&mut app, KeyCode::Char('i'));
            assert!(
                render(&mut app, 120, 40)
                    .0
                    .contains("Event project-note · revision 4")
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
            app.accept(id, Ok(Reply::Data(json!({"items":items}))));
            let (screen, _) = render(&mut app, 120, 40);
            assert!(screen.contains("logs off · T1"), "{screen}");
            assert!(
                screen.lines().last().unwrap().contains("tab next tab"),
                "{screen}"
            );
        }
    }
    press(&mut app, KeyCode::BackTab);
    assert!(app.loc.view == View::Timeline);
}

#[test]
fn workspace_refresh_reports_an_unreadable_project_until_retry_succeeds() {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    let healthy = json!({
        "projects":[{"project":PROJECT},{"project":"/work/Harbor","key":"HRB"}],
        "counts":{"open_decisions":0,"blocked":1},
        "blocked":[{"id":"ALP-T-1","project":PROJECT,"title":"Inspect source","status":"blocked"}]
    });
    overview_reply(&mut app, healthy.clone(), vec![]);
    let mut partial = healthy.clone();
    let fix = "Check the project folder, restore access and refresh.";
    partial["projects"][1]["error"] = json!({
        "code":"project_unavailable","message":"Cannot read the project folder: os error 2","fix":fix
    });
    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    overview_reply(&mut app, partial, vec![]);
    let screen = render(&mut app, 160, 30).0;
    for text in ["HRB", "Cannot read the project folder", fix, "r retry"] {
        assert!(screen.contains(text), "{text} missing\n{screen}");
    }

    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    overview_reply(&mut app, healthy, vec![]);
    let screen = render(&mut app, 160, 30).0;
    assert!(!screen.contains("Cannot read the project folder"));
    assert!(!screen.contains(fix));
    assert!(!screen.contains("r retry"));
}

#[test]
fn retrying_a_project_read_error_toasts_recovery() {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    let bad = json!({"project": PROJECT, "key": "ALP", "error": {
        "code": "project_unavailable", "message": "Cannot read Alpha.", "fix": "Restore access."
    }});
    overview_reply(
        &mut app,
        json!({"projects":[bad],"counts":{"open_decisions":0,"blocked":0}}),
        vec![],
    );
    let (screen, _) = render(&mut app, 120, 24);
    assert!(
        screen.contains("! ALP  Alpha — Cannot read Alpha.") && screen.contains("Restore access.")
    );
    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0,"blocked":0}}),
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
fn refused_form_keeps_letters_typed_in_the_path() {
    let mut app = refused_register_form();
    control(&mut app, 'u');
    for letter in "registered".chars() {
        event(
            &mut app,
            Event::Key(KeyEvent::new(KeyCode::Char(letter), KeyModifiers::NONE)),
            &vec![],
            80,
        )
        .unwrap();
    }

    let Mode::Form(form) = &app.mode else {
        panic!("expected Register")
    };
    assert_eq!(form.fields[0].input.value, "registered");
    assert!(!form.show_code);
}

fn refused_register_form() -> App {
    let mut app = ready();
    press(&mut app, KeyCode::Char('R'));
    control(&mut app, 'u');
    paste(&mut app, "absent-project");
    control(&mut app, 's');
    let (id, _) = take_tool(&mut app, "project_add");
    app.accept(
        id,
        Err(service_failure(
            "invalid_argument",
            "Directory could not be read",
        )),
    );
    app
}

#[test]
fn refused_form_code_is_available_off_field_through_keys_and_mouse() {
    let mut app = refused_register_form();
    let (focused, _) = render(&mut app, 80, 24);
    assert!(!focused.contains("i details"));
    assert!(focused.contains("  Ori did not register"));
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);

    let (screen, hits) = render(&mut app, 80, 24);
    assert!(screen.contains(" ▌Ori did not register"), "{screen}");
    let footer = screen.lines().last().unwrap();
    assert!(
        footer.contains("i details") && footer.contains("? keys"),
        "{screen}"
    );
    let (narrow, _) = render(&mut app, 40, 24);
    assert!(
        narrow
            .lines()
            .next_back()
            .unwrap()
            .contains("ctrl-s register · esc cancel · ? keys")
    );
    let code_hint = hits
        .iter()
        .find_map(|(rect, hit)| {
            matches!(hit, Hit::Binding(binding) if binding.chord == "i").then_some(*rect)
        })
        .expect("error code footer hit");
    paste(&mut app, "ignored");
    assert!(render(&mut app, 80, 24).0.contains("absent-project"));
    assert!(!render(&mut app, 80, 24).0.contains("ignored"));

    event(
        &mut app,
        Event::Key(KeyEvent::new_with_kind_and_state(
            KeyCode::Char('i'),
            KeyModifiers::NONE,
            KeyEventKind::Release,
            KeyEventState::NONE,
        )),
        &hits,
        80,
    )
    .unwrap();
    assert!(!render(&mut app, 80, 24).0.contains("invalid_argument"));

    mouse(
        &mut app,
        &hits,
        code_hint,
        MouseEventKind::Down(MouseButton::Left),
    );
    assert!(render(&mut app, 80, 24).0.contains("invalid_argument"));
    press(&mut app, KeyCode::Char('i'));
    assert!(!render(&mut app, 80, 24).0.contains("invalid_argument"));
    press(&mut app, KeyCode::BackTab);
    assert!(!render(&mut app, 80, 24).0.contains("i details"));
}

#[test]
fn dispatch_handles_queue_backpressure_then_sends_the_retry() {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    let (requests, mut worker) = mpsc::channel(1);
    assert!(
        requests
            .try_send((0, Query::Overview { needs_you: false }))
            .is_ok()
    );

    dispatch(&mut app, &requests).unwrap();
    assert!(
        app.overview_error
            .as_deref()
            .unwrap()
            .contains("Request queue full")
    );
    assert!(matches!(worker.try_recv(), Ok((0, Query::Overview { .. }))));

    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    dispatch(&mut app, &requests).unwrap();
    assert!(matches!(worker.try_recv(), Ok((id, Query::Overview {..})) if id != 0));
}

#[test]
fn dispatch_reports_a_closed_worker() {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    let (requests, worker) = mpsc::channel(1);
    drop(worker);
    assert_eq!(
        dispatch(&mut app, &requests).unwrap_err().to_string(),
        "HTTP worker exited"
    );
}

#[test]
fn empty_workspace_keeps_the_register_shortcut_in_the_footer() {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[],"counts":{"open_decisions":0,"blocked":0}}),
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
                .skip(1)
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
        assert_eq!(
            screen.matches("R register ").count(),
            if width >= 110 { 2 } else { 1 },
            "{screen}"
        );
    }
}

#[test]
fn rail_keeps_the_clock_and_task_in_separate_rows_and_marks_truncation() {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({
            "projects":[{"project":PROJECT}],
            "counts":{"open_decisions":0,"blocked":0},
            "recent":[{"event_id":"E","task_id":"BCN-T-1","title":"Inspect the harbour generator before the scheduled maintenance",
            "type":"updated","recorded_at":"2026-12-17T12:34:00Z","author":{"kind":"owner"}}]
        }),
        vec![
            json!({"project":PROJECT,"task_id":"BCN-T-1","title":"Inspect the harbour generator before the scheduled maintenance","state":"paused"}),
        ],
    );
    let (screen, _) = render(&mut app, 160, 24);
    let rail = screen
        .lines()
        .filter_map(|line| line.split('│').nth(2))
        .collect::<Vec<_>>();
    assert!(
        rail.windows(2).any(|rows| rows[0].contains("12:34 You")
            && rows[1].trim_start().starts_with("BCN-T-1")
            && rows[1].trim_end().ends_with('…')),
        "{screen}"
    );
    assert!(
        rail.windows(2)
            .any(|rows| rows[0].trim_start().starts_with("BCN-T-1")
                && rows[0].trim_end().ends_with('…')
                && rows[1].contains("Flow paused")),
        "{screen}"
    );
}

mod review_t2 {
    use super::*;

    fn record(title: &str) -> Value {
        json!({"project":PROJECT,"id":"T1","title":title,"revision":4,"status":"in-progress","parent":null})
    }

    fn change(app: &mut App, generation: u64) {
        app.changed(changes::Update::Changed {
            project: PROJECT.into(),
            generation: Some(generation),
        });
        app.refresh_if_changed();
    }

    fn describe(app: &App) -> Vec<String> {
        app.requests
            .iter()
            .map(|(id, q)| match q {
                Query::Overview { .. } => format!("{id}:overview"),
                Query::Task { id: task_id, .. } => format!("{id}:inspector {task_id}"),
                Query::Operation { name, .. } => format!("{id}:tool {name}"),
                _ => format!("{id}:other"),
            })
            .collect()
    }

    #[test]
    fn discarded_draft_runs_the_deferred_task_refresh() {
        let mut app = ready();
        app.open().unwrap();
        eprintln!("after open: {:?}", describe(&app));
        respond(
            &mut app,
            json!({"record":record("Before"),"page":{"items":[]}}),
        );
        assert!(app.inspector.is_some());
        press(&mut app, KeyCode::Char('c'));
        eprintln!("after c: {:?}", describe(&app));
        respond_to_task_write(
            &mut app,
            form::TaskWrite::Note,
            TaskWriteDetails {
                record: record("Before"),
                ..TaskWriteDetails::default()
            },
        );
        assert!(matches!(app.mode, Mode::Form(_)), "form open");
        paste(&mut app, "draft note");
        change(&mut app, 7);
        eprintln!("after change: {:?}", describe(&app));
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0,"blocked":0}}),
            vec![],
        );
        eprintln!("after overview: {:?}", describe(&app));
        if matches!(app.requests.last(), Some((_, Query::Operation { name, .. })) if name == "task_list")
        {
            respond(
                &mut app,
                json!({"items":[record("Before")],"next_cursor":null}),
            );
        }
        app.refresh_if_changed();
        eprintln!("after list: {:?}", describe(&app));
        let (history, _) = take_tool(&mut app, "task_history");
        app.accept(
            history,
            Ok(Reply::Data(
                json!({"events":[{"author":{"kind":"agent","agent":"reviewer"}}]}),
            )),
        );
        assert!(app.deferred.is_some());
        press(&mut app, KeyCode::Esc);
        assert!(app.has_layer(app::Layer::Discard));
        press(&mut app, KeyCode::Enter);
        assert!(matches!(app.mode, Mode::Browse));
        app.refresh_if_changed();
        eprintln!("after discard: {:?}", describe(&app));
        assert!(
            app.requests
                .iter()
                .any(|(_, q)| matches!(q, Query::Task { .. })),
            "deferred task refresh did not run after the draft was discarded: {:?}",
            describe(&app)
        );
    }

    #[test]
    fn foreground_tab_change_preserves_the_previous_task_refresh() {
        let mut app = ready();
        app.open().unwrap();
        respond(
            &mut app,
            json!({"record":record("Before"),"page":{"items":[]}}),
        );
        app.inspector_action(app::InspectorAction::OpenPeer(json!({"id":"T2"})))
            .unwrap();
        eprintln!("after peer: {:?}", describe(&app));
        let peer = json!({"project":PROJECT,"id":"T2","title":"Peer","revision":1,"status":"open","parent":null});
        respond(&mut app, json!({"record":peer,"page":{"items":[]}}));
        change(&mut app, 7);
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0,"blocked":0}}),
            vec![],
        );
        eprintln!("after overview: {:?}", describe(&app));
        if matches!(app.requests.last(), Some((_, Query::Operation { name, .. })) if name == "task_list")
        {
            respond(
                &mut app,
                json!({"items":[record("After")],"next_cursor":null}),
            );
        }
        app.refresh_if_changed();
        eprintln!("live refresh queued: {:?}", describe(&app));
        let (stale_id, query) = app.requests.pop().unwrap();
        assert!(matches!(&query, Query::Task { id: task_id, .. } if task_id == "T1"));
        // The owner switches the tab of the open task while the refresh of the task below is in flight.
        press(&mut app, KeyCode::Tab);
        eprintln!("after tab: {:?}", describe(&app));
        app.accept(
            stale_id,
            Ok(Reply::Data(
                json!({"record":record("After"),"page":{"items":[]}}),
            )),
        );
        app.refresh_if_changed();
        eprintln!("after tab reply: {:?}", describe(&app));
        while let Some((id, query)) = app.requests.pop() {
            if let Query::Task { id: task_id, .. } = &query {
                let data = if task_id == "T1" {
                    record("After")
                } else {
                    peer.clone()
                };
                app.accept(
                    id,
                    Ok(Reply::Data(json!({"record":data,"page":{"items":[]}}))),
                );
                app.refresh_if_changed();
            }
        }
        press(&mut app, KeyCode::Esc);
        app.refresh_if_changed();
        eprintln!("after esc: {:?}", describe(&app));
        assert_eq!(
            app.inspector.as_ref().unwrap().record["title"],
            "After",
            "task below kept the pre-change record and nothing re-queued it: {:?}",
            describe(&app)
        );
    }

    #[test]
    fn badge_never_draws_without_its_tab() {
        let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":15,"blocked":0}}),
            vec![
                json!({"state":"waiting","project":PROJECT,"task_id":"T9","title":"Wait","wait":{"key":"k"}}),
            ],
        );
        let mut failures = Vec::new();
        for width in 28..=200 {
            let (screen, _) = render(&mut app, width, 24);
            let top = screen.lines().next().unwrap().to_owned();
            if top.contains("16") && !top.contains("Needs you 16") {
                failures.push(format!("{width}: {top:?}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn form_footer_prioritizes_cancel_before_the_code_hint() {
        let mut app = refused_register_form();
        press(&mut app, KeyCode::Tab);
        press(&mut app, KeyCode::Tab);
        let hints: Vec<_> = bindings::hints(&app).iter().map(|b| b.chord).collect();
        eprintln!("hints: {hints:?}");
        for width in [40u16, 50, 60] {
            let (screen, _) = render(&mut app, width, 24);
            let footer = screen.lines().last().unwrap();
            eprintln!("{width}: {footer}");
            assert_eq!(footer.contains("tab next field"), width >= 60, "{footer}");
            assert!(footer.contains("esc cancel"), "{footer}");
        }
        assert_eq!(
            hints,
            ["ctrl-s", "tab", "esc", "i", "?"],
            "6.5 order: ctrl-s, tab, ←→, esc, i details, ? keys"
        );
    }
    #[test]
    fn confirmation_is_the_topmost_layer_for_task_keys() {
        let mut app = ready();
        app.project(PROJECT.into());
        let root = json!({"project":PROJECT,"id":"T1","title":"Inspect source","parent":null,"revision":4});
        respond(&mut app, json!({"items":[root]}));
        app.open().unwrap();
        respond(
            &mut app,
            json!({"record":root,"page":{"items":[{"id":"Q1","title":"Choose a lamp"}]},"work":{"links":{"items":[{"source":"T1","target":"T2","relation":"block"}]}}}),
        );
        let task = app.inspector.as_mut().unwrap();
        let index = task
            .actions()
            .position(|action| matches!(action, app::InspectorAction::Link(_)))
            .unwrap();
        task.index = index;
        task.work_selected = true;
        press(&mut app, KeyCode::Char('x'));
        assert!(app.top_layer() == app::Layer::RemoveLink);
        press(&mut app, KeyCode::Char('a'));
        assert_eq!(app.top_layer(), app::Layer::RemoveLink);
        assert!(!app.has_layer(app::Layer::Actions) && app.requests.is_empty());
        assert!(render(&mut app, 120, 24).0.contains("Remove this link?"));
        press(&mut app, KeyCode::Enter);
        let (_, args) = take_tool(&mut app, "task_unlink");
        assert_eq!(args["targets"], json!(["T2"]));
        assert_eq!(args["if_revision"], 4);
        assert!(args["request_key"].is_string());
    }

    #[test]
    fn closing_the_task_layer_preserves_the_list_refresh() {
        let mut app = ready();
        app.open().unwrap();
        respond(
            &mut app,
            json!({"record":record("Before"),"page":{"items":[]}}),
        );
        change(&mut app, 7);
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0,"blocked":0}}),
            vec![],
        );
        let (list, _) = take_tool(&mut app, "task_list");
        press(&mut app, KeyCode::Esc);
        assert!(app.inspector.is_none());
        app.accept(
            list,
            Ok(Reply::Data(
                json!({"items":[record("After")],"next_cursor":null}),
            )),
        );
        app.refresh_if_changed();
        eprintln!(
            "after esc: {:?} rows={:?}",
            describe(&app),
            app.rows
                .iter()
                .map(|r| r["title"].clone())
                .collect::<Vec<_>>()
        );
        assert!(
            app.rows.iter().any(|row| row["title"] == "After")
                || app.requests.iter().any(
                    |(_, q)| matches!(q, Query::Operation { name, .. } if name == "task_list")
                ),
            "list refresh was cancelled by esc and never re-queued"
        );
    }
}

#[test]
fn long_text_field_keeps_the_caret_and_recent_input_visible() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('R'));
    control(&mut app, 'u');
    paste(&mut app, &format!("{}tail", "京".repeat(40)));
    let (screen, _) = render(&mut app, 40, 12);
    assert!(screen.contains("tail▏"), "{screen}");
    let mut app = ready();
    edit_selected(&mut app);
    let original = app.selected();
    respond_to_edit(&mut app, original);
    control(&mut app, 'u');
    paste(&mut app, &format!("{}edit", "🔦".repeat(32)));
    let (screen, _) = render(&mut app, 40, 12);
    assert!(screen.contains("edit▏"), "{screen}");
}

#[test]
fn all_tasks_keeps_identity_and_status_with_a_wide_project_name() {
    let mut app = ready();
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
fn first_event_snapshot_shares_the_startup_overview_in_both_arrival_orders() {
    for events_first in [false, true] {
        let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
        if events_first {
            app.changed(changes::Update::Online);
        }
        overview_reply(
            &mut app,
            json!({"projects": [],"counts":{"open_decisions":0,"blocked":0}}),
            vec![],
        );
        if !events_first {
            app.changed(changes::Update::Online);
        }
        app.refresh_if_changed();
        assert!(app.connected());
        assert!(app.requests.is_empty());
    }
}

#[test]
fn unreachable_overview_preserves_the_workspace_until_manual_retry_succeeds() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('1'));
    let before = app.projects.clone();
    app.retry();
    app.refresh_if_changed();
    let (id, query) = app.requests.pop().unwrap();
    assert!(matches!(query, Query::Overview { .. }));
    app.accept(id, Err(service::Unreachable.into()));
    assert!(!app.connected());
    assert_eq!(app.projects, before);
    let (screen, _) = render(&mut app, 120, 24);
    assert!(screen.contains("Ori daemon is not reachable.") && screen.contains("r retry"));
    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    overview_reply(
        &mut app,
        json!({"projects": [{"project": PROJECT}],"counts":{"open_decisions":0,"blocked":0}}),
        vec![],
    );
    assert!(app.connected());
}

#[test]
fn live_inspector_error_keeps_the_record_and_displays_the_daemon_fix() {
    let mut app = ready();
    app.open().unwrap();
    let record =
        json!({"id":"T1","project":PROJECT,"title":"Inspect source","status":"in-progress"});
    respond(&mut app, json!({"record":record,"page":{"items":[]}}));
    app.activate(Command::Refresh).unwrap();
    app.refresh_if_changed();
    overview_reply(
        &mut app,
        json!({"projects": [{"project": PROJECT}], "counts": {"open_decisions": 0, "blocked": 0}}),
        vec![],
    );
    respond(&mut app, json!({"items":[record]}));
    let (id, query) = app.requests.pop().unwrap();
    assert!(matches!(query, Query::Task { .. }));
    app.accept(
        id,
        Err(service_failure("project_unavailable", "Cannot read Alpha.")),
    );
    let (screen, _) = render(&mut app, 120, 24);
    assert!(screen.contains("Inspect source"), "{screen}");
    assert!(screen.contains("Cannot read Alpha."), "{screen}");
    assert!(screen.contains("Check the request."), "{screen}");
}

#[test]
fn only_the_top_layer_dispatches_keys() {
    use app::Layer;
    let mut app = ready();
    let navigation = KeyCode::Char('1');
    let initial_view = app.loc.view.clone();
    for (view, layer) in [
        (View::Decision, Layer::Decision),
        (View::HistoryEvent, Layer::Detail),
    ] {
        app.set_view(view.clone());
        assert_eq!(app.top_layer(), layer);
        press(&mut app, navigation);
        assert!(app.loc.view == view);
    }
    app.set_view(initial_view);
    app.open().unwrap();
    let task = json!({"id":"T1","project":PROJECT,"title":"Inspect source","status":"in-progress"});
    respond(&mut app, json!({"record":task,"page":{"items":[]}}));
    assert_eq!(app.top_layer(), Layer::Task);
    press(&mut app, navigation);
    assert_eq!(app.top_layer(), Layer::Task);
    press(&mut app, KeyCode::Char('a'));
    assert_eq!(app.top_layer(), Layer::Actions);
    press(&mut app, KeyCode::Tab);
    assert!(app.requests.is_empty());
    app.confirm_remove_link(json!({"source":"T1","target":"T2"}));
    assert_eq!(app.top_layer(), Layer::RemoveLink);
    press(&mut app, KeyCode::Char('e'));
    assert!(app.requests.is_empty());
    press(&mut app, KeyCode::Char('?'));
    assert_eq!(app.top_layer(), Layer::Keys);
    press(&mut app, KeyCode::Enter);
    assert!(app.requests.is_empty());
    for layer in [
        Layer::RemoveLink,
        Layer::Actions,
        Layer::Task,
        Layer::Browse,
    ] {
        press(&mut app, KeyCode::Esc);
        assert_eq!(app.top_layer(), layer);
    }

    press(&mut app, KeyCode::Char('p'));
    assert_eq!(app.top_layer(), Layer::Projects);
    press(&mut app, navigation);
    assert_eq!(app.top_layer(), Layer::Projects);
    press(&mut app, KeyCode::Char('R'));
    assert_eq!(app.top_layer(), Layer::Form);
    press(&mut app, navigation);
    assert!(matches!(&app.mode, Mode::Form(form) if form.fields[0].input.value.ends_with('1')));
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Discard);
    paste(&mut app, "unhandled");
    assert!(
        matches!(&app.mode, Mode::Form(form) if !form.fields[0].input.value.contains("unhandled"))
    );
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.top_layer(), Layer::Browse);
    press(&mut app, KeyCode::Char('/'));
    assert_eq!(app.top_layer(), Layer::Search);
    press(&mut app, navigation);
    assert_eq!(app.search.as_ref().unwrap().editor.value, "1");
    press(&mut app, KeyCode::Esc);

    review_first_option(&mut app);
    assert_eq!(app.top_layer(), Layer::Review);
    press(&mut app, KeyCode::Char('?'));
    assert_eq!(app.review().form.fields[0].input.value, "?");
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Discard);
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.top_layer(), Layer::Decision);
}

#[test]
fn discard_prompt_keeps_its_footer_during_a_toast() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('R'));
    paste(&mut app, "draft");
    app.toast("Project is readable again.");
    press(&mut app, KeyCode::Esc);
    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        screen.contains("Discard changes?")
            && screen.lines().last().unwrap().contains("enter discard")
    );
    assert!(!screen.contains("Project is readable again."));
}

#[test]
fn remove_link_prompt_keeps_its_footer_during_a_toast() {
    let mut app = ready();
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"record":{"id":"T1","project":PROJECT,"title":"Inspect source"},"page":{"items":[]}}),
    );
    app.confirm_remove_link(json!({"source":"T1","target":"T2"}));
    let (before, _) = render(&mut app, 80, 24);
    assert!(before.lines().any(|s| s.trim() == "Remove this link?"));
    assert_eq!(
        before.lines().last().unwrap().trim(),
        "enter remove link · esc keep · ? keys"
    );

    app.toast("Project is readable again.");
    let (during, _) = render(&mut app, 80, 24);
    assert_eq!(during.lines().last(), before.lines().last());

    press(&mut app, KeyCode::Esc);
    let (after, _) = render(&mut app, 80, 24);
    assert_eq!(
        after.lines().last().unwrap().trim(),
        "✓ Project is readable again."
    );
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
        lines[key + 3].starts_with("  Ori did not register "),
        "{screen}"
    );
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
        json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":1,"blocked":0}}),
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
fn changing_the_live_inspectors_tab_queues_a_refresh_for_the_new_tab() {
    let mut app = ready();
    app.open().unwrap();
    let task = json!({"id":"T1","project":PROJECT,"title":"Before","status":"in-progress"});
    let payload = |record: &Value| json!({"record":record,"page":{"items":[]}});
    respond(&mut app, payload(&task));
    app.retry();
    app.refresh_if_changed();
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0,"blocked":0}}),
        vec![],
    );
    respond(&mut app, json!({"items":[task]}));
    let (outdated, _) = app.requests.pop().unwrap();
    press(&mut app, KeyCode::Tab);
    app.accept(outdated, Ok(Reply::Data(payload(&task))));
    app.refresh_if_changed();
    let (id, query) = app.requests.pop().unwrap();
    assert!(matches!(
        query,
        Query::Task {
            tab: app::TaskTab::Decisions,
            ..
        }
    ));
    let mut newer = task;
    newer["title"] = "After".into();
    app.accept(id, Ok(Reply::Data(payload(&newer))));
    assert_eq!(app.inspector.as_ref().unwrap().record["title"], "After");
}

fn assert_selection_is_inside_overlay(buffer: &ratatui::buffer::Buffer, overlay: Rect) {
    use ratatui::style::Modifier;

    let mut overlay_has_fill = false;
    let mut overlay_has_bar = false;
    for y in buffer.area.top()..buffer.area.bottom() {
        for x in buffer.area.left()..buffer.area.right() {
            let cell = &buffer[(x, y)];
            let fill = cell.modifier.contains(Modifier::REVERSED);
            let bar = cell.symbol() == theme::SELECTION_BAR;
            if overlay.contains((x, y).into()) {
                overlay_has_fill |= fill;
                overlay_has_bar |= bar;
            } else {
                assert!(
                    !fill && !bar,
                    "{}x{}: selection outside overlay at ({x}, {y}): fill={fill}, glyph={:?}",
                    buffer.area.width,
                    buffer.area.height,
                    cell.symbol()
                );
            }
        }
    }
    assert!(overlay_has_fill && overlay_has_bar);
}

#[test]
fn project_popup_keeps_selection_out_of_needs_you() {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":1,"blocked":0},
            "decisions_open":[{"project":PROJECT,"id":"Q1","type":"decision",
                "title":"Which lamp supplier should we use?"}]}),
        vec![],
    );
    let now = jiff::Timestamp::UNIX_EPOCH;
    let (before, _) = render_buffer(&mut app, 80, 24, now);
    let selected = before
        .content
        .chunks(80)
        .find(|line| line[2].symbol() == theme::SELECTION_BAR)
        .unwrap();
    assert!(
        selected[32]
            .modifier
            .contains(ratatui::style::Modifier::REVERSED)
    );

    key(&mut app, KeyEvent::from(KeyCode::Char('p')), 80).unwrap();
    assert!(app.project_popup());
    let (with_popup, _) = render_buffer(&mut app, 80, 24, now);
    assert_selection_is_inside_overlay(&with_popup, Rect::new(0, 1, 32, 22));
}

fn selection_views() -> Vec<(&'static str, App)> {
    let decision = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Choose a lamp",
        "parent":"T1","resolution":"open","options":["First","Second"]});
    let task = json!({"project":PROJECT,"id":"T1","title":"Inspect lamp","status":"planned"});
    let unrelated = json!({"project":PROJECT,"id":"T2","title":"Replace bulb","status":"blocked",
        "queue":"blocked"});
    let pages = [
        (
            "1",
            View::Workspace,
            None,
            vec![task.clone(), unrelated.clone()],
        ),
        (
            "2",
            View::Inbox(crate::tui::app::DecisionFilter::Open),
            None,
            vec![decision.clone()],
        ),
        (
            "3",
            View::Timeline,
            None,
            vec![json!({"project":PROJECT,"task_id":"T1","type":"created",
            "recorded_at":"2026-12-17T00:00:00Z","title":"Inspect lamp"})],
        ),
        (
            "4",
            View::AllTasks(crate::tui::app::TaskFilter::Current),
            None,
            vec![task.clone()],
        ),
        (
            "5",
            View::AllFlows(app::FlowSegment::Active),
            None,
            vec![json!({"project":PROJECT,"task_id":"F1",
            "title":"Run checks","state":"running"})],
        ),
        ("6", View::Projects, None, vec![json!({"project":PROJECT})]),
        (
            "t",
            View::Tree(crate::tui::app::TaskFilter::All),
            Some(PROJECT),
            vec![task, unrelated],
        ),
        (
            "A",
            View::ProjectFiles,
            Some(PROJECT),
            vec![json!({"project":PROJECT,"id":"A1","name":"lamp.txt"})],
        ),
    ];
    let mut views: Vec<_> = pages
        .into_iter()
        .map(|(name, view, project, rows)| {
            let mut app = ready();
            app.set_view(view);
            app.loc.project = project.map(str::to_owned);
            app.rows = rows;
            (name, app)
        })
        .collect();

    let mut card = ready();
    press(&mut card, KeyCode::Char('2'));
    respond(&mut card, json!({"items":[decision]}));
    press(&mut card, KeyCode::Enter);
    respond(&mut card, decision);
    assert_eq!(card.top_layer(), Layer::Decision);
    views.push(("Decision card", card));
    views
}

#[test]
fn sidebar_focus_leaves_only_the_sidebar_selection_bar() {
    let now = jiff::Timestamp::UNIX_EPOCH;
    let mut positions = Vec::new();
    for (view, mut app) in selection_views()
        .into_iter()
        .filter(|(view, _)| matches!(*view, "2" | "t"))
    {
        app.rows.truncate(1);
        press(&mut app, KeyCode::Char('p'));
        assert_eq!(app.top_layer(), Layer::Projects);
        assert!(!app.project_popup(), "{view} at 120 columns");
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
    assert_eq!(positions, [("2", vec![(0, 7)]), ("t", vec![(0, 7)])]);
}

fn assert_overlay_preserves_cell(
    before: &ratatui::buffer::Buffer,
    with_overlay: &ratatui::buffer::Buffer,
    x: u16,
    y: u16,
) {
    use ratatui::style::Modifier;

    let original = &before[(x, y)];
    let actual = &with_overlay[(x, y)];
    let size = before.area;
    let position = format!(
        "{}x{}: cell ({x}, {y}) outside the overlay",
        size.width, size.height
    );
    if original.modifier.contains(Modifier::REVERSED) {
        assert_eq!(actual.symbol(), original.symbol(), "{position}");
        assert!(!actual.modifier.contains(Modifier::REVERSED), "{position}");
    } else if original.symbol() == theme::SELECTION_BAR {
        assert_eq!(actual.symbol(), " ", "{position}");
        assert!(!actual.modifier.contains(Modifier::REVERSED), "{position}");
    } else {
        assert_eq!(actual, original, "{position}");
    }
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
        key(&mut app, KeyEvent::from(KeyCode::Char('p')), width.min(109)).unwrap();
        assert!(app.project_popup());
        let (with_popup, hits) = render_buffer(&mut app, width, height, now);

        assert_eq!(with_popup[(2, 1)].symbol(), "4");
        assert!(
            hits.iter().all(|(rect, hit)| {
                matches!(hit, Hit::Binding(_)) || rect.right() <= panel_width
            })
        );
        for y in 0..height - 1 {
            let first_visible = if y == 0 { 0 } else { panel_width };
            for x in first_visible..width {
                assert_overlay_preserves_cell(&before, &with_popup, x, y);
            }
        }
        press(&mut app, KeyCode::Esc);
        assert_eq!(render_buffer(&mut app, width, height, now).0, before);
    }
}

#[test]
fn narrow_top_bar_keeps_the_active_view() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(&mut app, json!({"events":[]}));
    let (timeline, _) = render(&mut app, 28, 24);
    assert!(timeline.lines().next().unwrap().contains("Timeline"));
}

#[test]
fn sidebar_truncates_both_project_columns_and_right_aligns_counts() {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    let project = format!("/work/Harbour{}", "川🚢".repeat(16));
    overview_reply(
        &mut app,
        json!({"projects": [
        {"project":PROJECT,"key":"ALP","open_decisions":3},
        {"project":project,"key":"鍵".repeat(20),"open_decisions":54}
    ],"counts":{"open_decisions":57,"open_tasks":12}}),
        vec![],
    );
    let (screen, _) = render(&mut app, 120, 24);
    let columns = screen
        .lines()
        .filter_map(|line| line.split_once('│').map(|(sidebar, _)| sidebar));
    let columns = columns.collect::<Vec<_>>();
    let wide = columns
        .iter()
        .find(|line| line.contains("Harbour"))
        .unwrap();
    assert_eq!(wide.matches('…').count(), 2, "{screen}");
    for number in ["12 open", "3", "54"] {
        let column = columns
            .iter()
            .find(|line| line.trim_end().ends_with(number))
            .unwrap();
        assert_eq!(column.len() - column.trim_end().len(), 1, "{screen}");
    }
}

#[test]
fn search_scope_mode_and_closed_controls_refresh_the_query_and_discard_stale_replies() {
    let mut app = ready();
    find(&mut app, "lamp");
    let (old, args) = take_tool(&mut app, "search_query");
    assert_eq!(args["project"], PROJECT);
    for key in [
        KeyCode::Tab,
        KeyCode::Right,
        KeyCode::Tab,
        KeyCode::Right,
        KeyCode::Tab,
        KeyCode::Right,
    ] {
        press(&mut app, key);
    }
    app.accept(
        old,
        Ok(Reply::Data(
            json!({"items":[{"project":PROJECT,"task_id":"old"}]}),
        )),
    );
    assert_eq!(app.search.as_ref().unwrap().results.len(), 0);
    app.request_search();
    let (read, args) = take_tool(&mut app, "search_query");
    assert_eq!(
        args,
        json!({"text":"lamp","all":true,"mode":"exact","active_only":false,"verbose":true})
    );
    app.accept(read, Ok(Reply::Data(json!({"items":[]}))));
    press(&mut app, KeyCode::Esc);
    assert!(app.loc.view == View::Tree(crate::tui::app::TaskFilter::Current));
}

mod shell_review {
    use super::*;

    fn open_task(app: &mut App) {
        press(app, KeyCode::Enter);
        respond(
            app,
            json!({"record":{"id":"T1","project":PROJECT,"title":"Commission the lantern","status":"planned"},"page":{"items":[]}}),
        );
    }

    fn task_tabs() -> Vec<(&'static str, App)> {
        use app::TaskTab::*;
        [Work, Decisions, Files, Log, Timeline].into_iter().map(|tab| {
            let mut app = ready();
            open_task(&mut app);
            let task = app.inspector.as_mut().unwrap();
            task.tab = tab;task.work_selected=true;
            task.questions = match tab {
                Work | Decisions => vec![json!({"id":"Q2","title":"Choose a lens","resolution":"open"})],
                Timeline => vec![json!({"type":"created","task_id":"T1","task_title":"Inspect lamp","recorded_at":"2026-12-17T00:00:00Z"})],
                Log => vec![json!({"event_id":"E1","type":"log","text":"Inspect lamp","recorded_at":"2026-12-17T00:00:00Z"})],
                Files => vec![json!({"id":"A1","name":"lamp.txt","path":"lamp.txt"})],
                Flow => unreachable!(),
            };
            assert!(task.selected_action().is_some(), "{}", tab.label());
            (tab.label(), app)
        }).collect()
    }

    #[test]
    fn overlays_keep_selection_within_their_rect_in_every_view() {
        let now = jiff::Timestamp::UNIX_EPOCH;
        for (width, height) in [(80, 24), (120, 40)] {
            let views = selection_views().into_iter().chain(task_tabs());
            for (view, mut app) in views {
                let task_layer = app
                    .inspector
                    .as_ref()
                    .is_some_and(|task| task.tab == app::TaskTab::Work);
                let (before, _) = render_buffer(&mut app, width, height, now);
                assert!(
                    before
                        .content()
                        .iter()
                        .any(|cell| cell.symbol() == theme::SELECTION_BAR),
                    "{view} at {width}x{height} needs a selected row"
                );
                // Keep the popup open across a resize and exercise it over every content layer.
                app.toggle_projects(80);
                assert_eq!(app.top_layer(), Layer::Projects);
                let (popup, _) = render_buffer(&mut app, width, height, now);
                assert_selection_is_inside_overlay(&popup, Rect::new(0, 1, 32, height - 2));
                press(&mut app, KeyCode::Esc);

                if task_layer {
                    press(&mut app, KeyCode::Char('a'));
                    assert_eq!(app.top_layer(), Layer::Actions);
                    let (actions, _) = render_buffer(&mut app, width, height, now);
                    let menu_height = bindings::action_items(&app).len() as u16 + 2;
                    let panel = Rect::new(width - 51, 5, 49, menu_height.min(height - 6));
                    assert_selection_is_inside_overlay(&actions, panel);
                }
            }
        }
    }

    #[test]
    fn task_work_without_selectable_rows_has_no_selection_fill() {
        use ratatui::style::Modifier;

        let mut app = ready();
        press(&mut app, KeyCode::Enter);
        respond(
            &mut app,
            json!({"record":{"id":"T1","project":PROJECT,"title":"Commission the lantern",
                "status":"closed","archived":true},"page":{"items":[]}}),
        );
        let inspector = app.inspector.as_ref().unwrap();
        assert!(inspector.tab == app::TaskTab::Work && inspector.selected_action().is_none());

        for (width, height) in [(80, 24), (120, 40)] {
            let (buffer, _) = render_buffer(&mut app, width, height, jiff::Timestamp::UNIX_EPOCH);
            assert!(
                buffer
                    .content
                    .iter()
                    .all(|cell| !cell.modifier.contains(Modifier::REVERSED))
            );
        }
    }

    #[test]
    fn actions_menu_keeps_selection_out_of_task() {
        let now = jiff::Timestamp::UNIX_EPOCH;
        for (width, height) in [(80, 24), (120, 40), (160, 40)] {
            let mut app = ready();
            open_task(&mut app);
            app.inspector.as_mut().unwrap().questions = vec![
                json!({"id":"Q1","title":"Choose a lamp","resolution":"open"}),
                json!({"id":"Q2","title":"Choose a lens","resolution":"open"}),
            ];
            for selection in [KeyCode::Home, KeyCode::End] {
                press(&mut app, selection);
                let (before, _) = render_buffer(&mut app, width, height, now);
                assert!(
                    before
                        .content
                        .iter()
                        .any(|cell| cell.symbol() == theme::SELECTION_BAR)
                );

                press(&mut app, KeyCode::Char('a'));
                assert_eq!(app.top_layer(), Layer::Actions);
                let (with_menu, _) = render_buffer(&mut app, width, height, now);
                let menu_height = bindings::action_items(&app).len() as u16 + 2;
                let panel = Rect::new(width - 51, 5, 49, menu_height.min(height - 6));
                assert_selection_is_inside_overlay(&with_menu, panel);
                press(&mut app, KeyCode::Esc);
            }
        }
    }

    #[test]
    fn actions_menu_preserves_task_cells_outside_the_panel() {
        let mut app = ready();
        open_task(&mut app);
        app.inspector.as_mut().unwrap().record["title"] =
            json!("Release the harbour beacon safely");
        press(&mut app, KeyCode::End);
        let now = jiff::Timestamp::UNIX_EPOCH;
        let height = 24;
        for width in [80, 40, 49, 120, 160] {
            let (before, hits) = render_buffer(&mut app, width, height, now);
            let tabs = hits
                .iter()
                .find(|(_, hit)| matches!(hit, Hit::Inspector(app::InspectorAction::Tab(_))))
                .expect("task tabs")
                .0;
            press(&mut app, KeyCode::Char('a'));
            let (with_menu, _) = render_buffer(&mut app, width, height, now);
            let items = bindings::action_items(&app);
            let panel_width = (width - 2).min(49);
            let panel = Rect::new(
                width - panel_width - 2,
                tabs.y + 1,
                panel_width,
                items.len() as u16 + 2,
            );
            assert_eq!(with_menu[(panel.x, panel.y)].symbol(), "│");
            assert_eq!(with_menu[(panel.x, panel.bottom() - 1)].symbol(), "└");
            assert_eq!(with_menu[(panel.x + 3, panel.y)].symbol(), "e");
            // The last row contains the menu's own shortcuts.
            for y in 0..height - 1 {
                for x in 0..width {
                    if !panel.contains((x, y).into()) {
                        assert_overlay_preserves_cell(&before, &with_menu, x, y);
                    }
                }
            }
            press(&mut app, KeyCode::Esc);
            assert_eq!(render_buffer(&mut app, width, height, now).0, before);
        }
    }

    #[test]
    fn retry_while_offline_with_the_task_layer_open() {
        let mut app = ready();
        open_task(&mut app);
        app.changed(changes::Update::Offline("disconnected".into()));
        let (screen, _) = render(&mut app, 120, 24);
        press(&mut app, KeyCode::Char('r'));
        app.refresh_if_changed();
        assert!(
            screen.lines().last().unwrap().contains("r retry")
                && matches!(app.requests.as_slice(), [(_, Query::Overview { .. })]),
            "{screen}"
        );
    }

    #[test]
    fn narrow_offline_task_footer_prioritizes_retry() {
        let mut app = ready();
        open_task(&mut app);
        app.changed(changes::Update::Offline("disconnected".into()));
        let (screen, _) = render(&mut app, 40, 12);
        let footer = screen.lines().last().unwrap();
        assert_eq!(footer.trim(), "esc close · r retry · ? keys", "{screen}");
        press(&mut app, KeyCode::Char('r'));
        app.refresh_if_changed();
        assert!(matches!(
            app.requests.as_slice(),
            [(_, Query::Overview { .. })]
        ));
    }

    #[test]
    fn offline_footer_draws_only_complete_status() {
        let mut app = ready();
        open_task(&mut app);
        app.changed(changes::Update::Offline("disconnected".into()));
        let status = "At the first screen. Press ? for keys.";
        app.status = status.into();

        for width in [40, 41, 60] {
            let (screen, _) = render(&mut app, width, 24);
            let footer = screen.lines().last().unwrap().trim_end();
            assert!(footer.ends_with("r retry · ? keys"), "{width}: {footer}");
        }

        press(&mut app, KeyCode::Esc);
        app.status = status.into();
        for width in [40, 41, 60] {
            let (screen, _) = render(&mut app, width, 24);
            let footer = screen.lines().last().unwrap();
            let (hints, status_text) = footer.split_once("? keys").unwrap();
            assert!(hints.ends_with("r retry · "), "{width}: {footer}");
            let expected = "";
            assert_eq!(status_text.trim(), expected, "{width}: {footer}");
            assert!(
                expected.is_empty() || status_text.starts_with(' '),
                "{width}: {footer}"
            );
        }
    }

    #[test]
    fn offline_footer_is_not_overwritten_by_task_body_on_short_terminals() {
        let mut app = ready();
        press(&mut app, KeyCode::Enter);
        respond(
            &mut app,
            json!({"record":{"id":"T1","project":PROJECT,"title":"Release the harbour beacon",
                "status":"in-progress","next":"Verify the light sequence.",
                "assignee":"Harbour engineer","updated_at":"2026-12-17T00:00:00Z",
                "pending_decision":{"id":"Q-9","title":"Which lamp supplier for berth 1?",
                    "asker":{"kind":"owner"},"created_at":"2026-12-17T00:00:00Z"}},
                "decisions":{"items":[]}}),
        );
        app.changed(changes::Update::Offline("disconnected".into()));

        let (tall, _) = render(&mut app, 40, 40);
        let tall = tall.lines().map(str::trim_end).collect::<Vec<_>>();
        for height in [12, 14] {
            let (screen, _) = render(&mut app, 40, height);
            for line in screen.lines().map(str::trim_end) {
                assert!(
                    tall.contains(&line),
                    "{height}: line {line:?} was drawn over by another row\n{screen}"
                );
            }
            assert_eq!(
                screen.lines().last().unwrap().trim_end(),
                " esc close · r retry · ? keys",
                "{height}: {screen}"
            );
        }
    }

    fn assert_short_offline_render(name: &str, app: &mut App, height: u16) {
        app.changed(changes::Update::Offline("disconnected".into()));
        let (short, _) = render(app, 40, height);
        let (tall, _) = render(app, 40, 40);
        let tall_lines = tall.lines().collect::<Vec<_>>();
        assert_eq!(
            short.lines().last(),
            tall.lines().last(),
            "{name} at 40x{height}"
        );
        let extra = short
            .lines()
            .enumerate()
            .filter(|(_, line)| !tall_lines.contains(line))
            .collect::<Vec<_>>();
        assert!(
            extra.is_empty(),
            "{name} at 40x{height}: {extra:?}\n{short}"
        );
    }

    #[test]
    fn offline_views_and_layers_fit_on_a_40_by_12_terminal() {
        let mut popup = ready();
        popup.toggle_projects(40);
        let mut actions = ready();
        open_task(&mut actions);
        press(&mut actions, KeyCode::Char('a'));
        let mut search = ready();
        search.open_search();
        let mut keys = ready();
        keys.set_keys(Some(usize::MAX));
        let mut review = ready();
        review_first_option(&mut review);
        let mut form = ready();
        press(&mut form, KeyCode::Char('R'));
        let mut discard = ready();
        press(&mut discard, KeyCode::Char('R'));
        paste(&mut discard, "/work/Other");
        press(&mut discard, KeyCode::Esc);
        assert_eq!(discard.top_layer(), Layer::Discard);
        let mut remove_link = ready();
        open_task(&mut remove_link);
        remove_link.confirm_remove_link(json!({"source":"T1","target":"T2"}));
        let layers = [
            ("Projects popup", popup),
            ("Actions menu", actions),
            ("Search input", search),
            ("Keys", keys),
            ("Decision review", review),
            ("Register form", form),
            ("Discard confirmation", discard),
            ("Remove link confirmation", remove_link),
        ];
        for (name, mut app) in selection_views()
            .into_iter()
            .chain(task_tabs())
            .chain(layers)
        {
            assert_short_offline_render(name, &mut app, 12);
        }
    }

    #[test]
    fn offline_search_settings_stay_above_the_footer_at_minimum_height() {
        let mut app = ready();
        app.open_search();
        assert_short_offline_render("Search input", &mut app, 9);
    }

    #[test]
    fn offline_project_popup_stays_above_the_footer_at_ten_rows() {
        let mut app = ready();
        app.toggle_projects(40);
        app.changed(changes::Update::Offline("disconnected".into()));
        let now = jiff::Timestamp::UNIX_EPOCH;
        let (short, _) = render_buffer(&mut app, 40, 10, now);
        let (tall, _) = render_buffer(&mut app, 40, 40, now);
        assert_eq!(&short.content()[9 * 40..], &tall.content()[39 * 40..]);
    }

    #[test]
    fn sidebar_shortened_by_a_read_error_does_not_put_project_hits_in_the_footer() {
        let mut app = ready();
        app.overview_error =
            Some("Cannot read the overview\nTry again\nThird line\nFourth line\nFifth line".into());
        let (_, hits) = render(&mut app, 120, 9);
        assert!(
            hits.iter()
                .filter(|(_, hit)| matches!(hit, Hit::Cmd(Command::Navigate(Navigation::Projects))))
                .all(|(rect, _)| rect.bottom() <= 8)
        );
    }

    #[test]
    fn needs_you_toast_temporarily_replaces_retry_hint() {
        let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({"projects":[
                {"project":PROJECT,"error":{"code":"project_unavailable",
                    "message":"Cannot read Alpha.","fix":"Restore access."}},
                {"project":"/work/Beta"}
            ],"counts":{"open_decisions":0,"blocked":0}}),
            vec![],
        );

        let (before, _) = render(&mut app, 80, 24);
        assert!(before.contains("Cannot read Alpha."));
        assert!(before.lines().last().unwrap().contains("r retry"));

        app.toast("Registered Beta");
        let (during, _) = render(&mut app, 80, 24);
        assert_eq!(during.lines().last().unwrap().trim(), "✓ Registered Beta");

        app.toast.as_mut().unwrap().expires = std::time::Instant::now();
        let (after, _) = render(&mut app, 80, 24);
        assert_eq!(after.lines().last(), before.lines().last());
    }

    #[test]
    fn narrow_inspector_draws_the_task_title_once() {
        let mut app = ready();
        app.rows[0] =
            json!({"id":"BCN-T-3","project":PROJECT,"title":"Release the harbour beacon"});
        press(&mut app, KeyCode::Enter);
        respond(
            &mut app,
            json!({"record":{"id":"BCN-T-3","project":PROJECT,
            "title":"Release the harbour beacon","status":"in-progress"},"page":{"items":[]}}),
        );
        for (width, height) in [(40, 16), (80, 24)] {
            let (screen, _) = render(&mut app, width, height);
            assert_eq!(
                screen
                    .replace("◐ In progress", "")
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .matches("Release the harbour beacon")
                    .count(),
                1,
                "{screen}"
            );
            assert_eq!(screen.matches("BCN-T-3").count(), 1, "{screen}");
        }
    }

    #[test]
    fn offline_retry_respects_form_text_focus_and_keeps_the_draft() {
        let mut app = refused_register_form();
        app.changed(changes::Update::Offline("disconnected".into()));
        press(&mut app, KeyCode::Char('r'));
        assert!(app.requests.is_empty());
        press(&mut app, KeyCode::Tab);
        press(&mut app, KeyCode::Tab);
        assert!(
            render(&mut app, 120, 24)
                .0
                .lines()
                .last()
                .unwrap()
                .contains("r retry")
        );
        press(&mut app, KeyCode::Char('r'));
        app.refresh_if_changed();
        assert!(matches!(
            app.requests.as_slice(),
            [(_, Query::Overview { .. })]
        ));
        assert!(
            matches!(&app.mode, Mode::Form(form) if form.fields[0].input.value == "absent-projectr")
        );
    }

    #[test]
    fn discarding_refused_register_clears_the_error_and_shows_a_toast() {
        let mut app = refused_register_form();
        press(&mut app, KeyCode::Esc);
        press(&mut app, KeyCode::Enter);
        let (screen, _) = render(&mut app, 80, 24);
        assert!(
            !app.error && screen.lines().last().unwrap().contains("✓ Draft discarded"),
            "{screen}"
        );
        press(&mut app, KeyCode::Char('p'));
        press(&mut app, KeyCode::Esc);
        assert!(
            !render(&mut app, 80, 24)
                .0
                .lines()
                .nth(1)
                .unwrap()
                .contains("Draft discarded")
        );
    }

    #[test]
    fn narrow_top_bar_preserves_the_needs_you_badge() {
        let zone = jiff::tz::TimeZone::posix("EET-2EEST,M3.5.0/3,M10.5.0/4").unwrap();
        let mut app = App::new(String::new(), false, zone);
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":16,"blocked":0}}),
            vec![],
        );
        let missing = [40, 60]
            .into_iter()
            .filter_map(|width| {
                let (screen, _) = render(&mut app, width, 24);
                let top = screen.lines().next().unwrap();
                (!top.contains("Needs you 16")).then(|| top.to_owned())
            })
            .collect::<Vec<_>>();
        assert!(missing.is_empty(), "{missing:?}");
    }

    #[test]
    fn search_result_task_has_its_own_footer() {
        let mut app = ready();
        find(&mut app, "Commission the lantern");
        respond(
            &mut app,
            json!({"items":[{"project":PROJECT,"task_id":"T1",
            "task_title":"Commission the lantern","field":"title","snippet":"Commission the lantern"}]}),
        );
        assert!(
            render(&mut app, 80, 24)
                .0
                .lines()
                .last()
                .unwrap()
                .contains("1 task, 0 files")
        );
        open_task(&mut app);
        let (screen, _) = render(&mut app, 80, 24);
        let footer = screen.lines().last().unwrap();
        assert!(
            footer.contains("esc close") && !footer.contains("0 files"),
            "{footer}"
        );
    }

    #[test]
    fn all_tasks_keeps_the_status_chip_whole_with_a_long_project_key() {
        let mut app = ready();
        press(&mut app, KeyCode::Char('4'));
        let id = format!("{}-T-4", "A".repeat(60));
        respond(
            &mut app,
            json!({"items":[{"project":PROJECT,"id":id,"title":"Harbour beacon","status":"planned"}]}),
        );
        for width in [80, 50] {
            let (screen, _) = render(&mut app, width, 24);
            let row = screen
                .lines()
                .find(|line| line.contains("AAAA"))
                .expect("task row");
            assert!(
                row.contains("AAAA…") && row.trim_end().ends_with("Planned"),
                "{width}: {row}"
            );
        }
    }

    #[test]
    fn form_footer_drops_whole_hints_in_priority_order() {
        let mut app = refused_register_form();
        press(&mut app, KeyCode::Tab);
        press(&mut app, KeyCode::Tab);
        let (screen, hits) = render(&mut app, 40, 24);
        let labels = hits
            .iter()
            .filter_map(|(_, hit)| match hit {
                Hit::Binding(binding) => Some(binding.label),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(labels, ["register", "cancel", "keys"], "{screen}");
    }

    #[test]
    fn keys_layer_layout_at_120x40_and_40x12() {
        let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":16,"blocked":0}}),
            vec![],
        );
        press(&mut app, KeyCode::Char('?'));
        let (wide, _) = render(&mut app, 120, 40);
        press(&mut app, KeyCode::Home);
        let (narrow, _) = render(&mut app, 40, 12);
        for (size, screen) in [("120x40", &wide), ("40x12", &narrow)] {
            println!(
                "{size}\n{}\n",
                screen
                    .lines()
                    .map(str::trim_end)
                    .collect::<Vec<_>>()
                    .join("\n")
            );
        }
        for (width, columns) in [(120, 2), (160, 3)] {
            let screen = render(&mut app, width, 40).0;
            assert!(!screen.contains("more rows"), "{screen}");
            assert!(
                screen.lines().any(|line| line.contains("Views")
                    && line.contains(if columns == 2 {
                        "More"
                    } else {
                        "Forms and confirm"
                    })),
                "{screen}"
            );
            for (title, keys) in bindings::KEYS_HELP {
                assert!(screen.contains(title));
                for (chord, label) in *keys {
                    assert!(
                        screen.contains(chord) && screen.contains(label),
                        "{chord} {label} {screen}"
                    );
                }
            }
        }
        assert!(narrow.contains("more rows") && wide.contains("ctrl-s"));
        for (w, h) in [(28, 9), (80, 24)] {
            assert!(render(&mut app, w, h).0.contains("more rows"));
            press(&mut app, KeyCode::End);
            assert!(render(&mut app, w, h).0.contains("ctrl-c"));
            press(&mut app, KeyCode::Home);
        }
    }

    #[test]
    fn keys_layer_includes_more_project_tasks_and_project_files() {
        let mut app = ready();
        press(&mut app, KeyCode::Char('?'));
        let (screen, _) = render(&mut app, 90, 120);
        for label in ["load more", "project tasks, files"] {
            assert!(screen.contains(label), "{label} omitted");
        }
    }

    #[test]
    fn keys_layer_includes_more_navigation_and_file_actions() {
        let mut app = ready();
        press(&mut app, KeyCode::Char('?'));
        let (screen, _) = render(&mut app, 90, 120);
        for label in ["load more", "project tasks, files"] {
            assert!(screen.contains(label), "{label} omitted");
        }
        for (chord, label) in [("s", "save a copy (file)"), ("o", "open owner")] {
            assert!(
                screen.lines().any(|line| line
                    .trim()
                    .split_once(' ')
                    .is_some_and(|(key, text)| key == chord && text.trim_start() == label)),
                "{chord} {label} omitted"
            );
        }
    }

    #[test]
    fn keys_layer_shows_every_bound_chord_at_most_once_per_group() {
        let expected = bindings::BINDING_TABLES
            .iter()
            .flat_map(|table| table.iter())
            // Combined arrow hints are also used by individual directional bindings.
            .map(|binding| match binding.key {
                KeyCode::Up => "↑",
                KeyCode::Down => "↓",
                KeyCode::Left => "←",
                KeyCode::Right => "→",
                _ => binding.chord,
            })
            .collect::<std::collections::BTreeSet<_>>();
        let mut actual = std::collections::BTreeSet::new();

        let mut app = ready();
        press(&mut app, KeyCode::Char('?'));
        let (screen, _) = render(&mut app, 90, 120);
        let rows = screen
            .lines()
            .filter_map(|line| {
                line.strip_prefix("    ")?
                    .trim_end()
                    .split_once("  ")
                    .map(|(chord, label)| (chord, label.trim_start()))
            })
            .collect::<Vec<_>>();
        let mut group = std::collections::BTreeSet::new();
        for line in screen.lines() {
            let heading = line.strip_prefix("  ").is_some_and(|rest| {
                !rest.starts_with(' ')
                    && !rest.is_empty()
                    && rest != "Keys"
                    && !rest.starts_with(['↓', '↑'])
            });
            if heading {
                group.clear();
            }
            let Some((chord, _)) = line
                .strip_prefix("    ")
                .and_then(|row| row.trim_end().split_once("  "))
            else {
                continue;
            };
            for token in chord.split_whitespace() {
                let chords = match token {
                    "↑↓" => &["↑", "↓"][..],
                    "←→" => &["←", "→"][..],
                    _ => std::slice::from_ref(&token),
                };
                for &key in chords {
                    assert!(group.insert(key), "duplicate key {key} within a group");
                    actual.insert(key);
                }
            }
        }
        assert_eq!(actual, expected);
        assert_eq!(
            rows,
            bindings::KEYS_HELP
                .iter()
                .flat_map(|(_, entries)| entries.iter().copied())
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn history_detail_age_advances_on_redraw() {
        let mut app = ready();
        open_task(&mut app);
        let event = json!({"event_id":"E1","type":"status","new_status":"planned",
            "project":PROJECT,"task_id":"T1","recorded_at":"1970-01-01T00:00:00Z"});
        app.inspector.as_mut().unwrap().work = json!({"history":{"events":[event]}});
        press(&mut app, KeyCode::Home);
        press(&mut app, KeyCode::Char('i'));
        respond(&mut app, event);
        let (initial, _) = render(&mut app, 120, 24);
        let (later, _) = render_at(&mut app, 120, 24, "1970-01-01T00:06:00Z".parse().unwrap());
        assert!(
            initial.contains("just now") && later.contains("6m ago"),
            "{later}"
        );
    }

    #[test]
    fn response_detail_age_advances_on_redraw() {
        let mut app = ready();
        app.set_view(View::HistoryEvent);
        app.loc.owner = json!({"event_id":"E1","type":"status","new_status":"planned",
            "project":PROJECT,"task_id":"T1","recorded_at":"1970-01-01T00:00:00Z"});
        app.load(false);
        let (initial, _) = render(&mut app, 120, 24);
        let (later, _) = render_at(&mut app, 120, 24, "1970-01-01T00:06:00Z".parse().unwrap());
        assert!(
            initial.contains("just now") && later.contains("6m ago"),
            "{later}"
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
    assert!(row.contains("• Needs input"), "{row}");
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
            .find(|line| line.contains("BCN-D-7"))
            .unwrap_or_else(|| panic!("{width}: {screen}"));
        assert!(row.contains("■ Blocked"), "{width}: {row}");
        if matches!(width, 80 | 120) {
            assert!(row.contains(title), "{width}: {row}");
        }
        if width == 80 {
            assert!(row.contains("High") && !row.contains("Blocks"), "{row}");
        }
        if width == 120 {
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
            handle_hit(&mut app, hit, 120).unwrap();
        }
        assert!(app.loc.view == View::Tree(segment), "{command:?}");
        let mut rows: Vec<_> = (1..=total)
            .map(|n| json!({"id":format!("BCN-T-{n}"),"title":"Check the lights","status":"planned"}))
            .collect();
        rows[0]["assignee"] = "Harbour engineer".into();
        respond(&mut app, json!({"items": rows}));
        let screen = render(&mut app, 80, 24).0;
        let footer = screen.lines().last().unwrap();
        assert!(
            footer.contains(&format!("{total} shown")),
            "{command:?}: {screen}"
        );
    }
}

#[test]
fn project_files_show_frame_12_names_and_details_at_80_and_120_columns() {
    let mut app = ready();
    app.project(PROJECT.to_owned());
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::BackTab);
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
    assert!(
        rows[0].contains("link   https://example.test")
            && screen.contains(&format!("on BCN-T-3 · https://{location}")),
        "{screen}"
    );
    for (row, (name, kind, location, editor)) in rows.iter().zip([
        (name, "link", "https://", "You"),
        ("beacon-report.txt", "stored", "25 B", "Harbour re"),
        ("Lantern drawings", "path", "/work", "tide-planner"),
        ("harbour-plan.md", "stored", "1.2 KB", "You"),
    ]) {
        assert!(
            !row.contains("BCN-T-3")
                && row.contains(name)
                && row.contains(location)
                && row.contains(editor)
        );
        assert_eq!(
            row[..row.find(kind).unwrap()].chars().count(),
            rows[0][..rows[0].find("link").unwrap()].chars().count()
        );
    }
    let wide = render(&mut app, 160, 40).0;
    assert!(
        wide.lines()
            .any(|s| s.contains("BCN-T-3  link") && s.contains(location)),
        "{wide}"
    );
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
    let defect_narrow =
        "     │   BCN-D-7 Lantern rotation drifts                    High ■ Blocked";
    let defect_wide = "      │   BCN-D-7 Lantern rotation drifts                   High  Blocks BCN-S-5 ■ Blocked";
    let plain_narrow = "     │   BCN-T-8 Order spare lantern parts                       ○ Planned";
    let plain_wide = "      │   BCN-T-8 Order spare lantern parts                                      ○ Planned";
    for (width, height, list_width, expected_defect, expected_plain) in [
        (80, 24, 80, defect_narrow, plain_narrow),
        (120, 40, 96, defect_wide, plain_wide),
        (160, 40, 95, defect_wide, plain_wide),
    ] {
        for selected in [0, 1] {
            app.loc.index = selected;
            let (screen, hits) = render(&mut app, width, height);
            let lines: Vec<_> = screen.lines().collect();
            let rows: Vec<_> = hits
                .iter()
                .filter_map(|(rect, hit)| matches!(hit, Hit::Open(_)).then_some(*rect))
                .collect();
            assert_eq!(rows.len(), app.rows.len(), "{screen}");
            let list_x = if width >= 110 { 24 } else { 0 };
            for row in &rows {
                assert_eq!(
                    row.height,
                    1 + u16::from(row.y == rows[app.loc.index].y),
                    "{screen}"
                );
                let marker = if width >= 110 { 3 } else { 2 };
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
                    1 + u16::from(index == selected),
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
            assert_eq!(defect.trim_end(), expected_defect, "{width} columns");
            assert_eq!(plain.trim_end(), expected_plain, "{width} columns");
            let status_x = defect.chars().position(|c| c == '■').unwrap();
            assert_eq!(
                needs.chars().position(|c| c == '◐'),
                Some(status_x),
                "{needs}"
            );
            assert!(needs.trim_end().ends_with("• Needs input ◐ In progress"));
            if width == 80 {
                assert!(!screen.contains("Blocks"), "{screen}");
            } else {
                assert!(
                    many.trim_end()
                        .ends_with("…  Medium  Blocks BCN-T-10, BCN-T-11, BCN-T-12 +2 ○ Planned"),
                    "{many}"
                );
                assert!(
                    parent
                        .trim_end()
                        .ends_with("Critical  Blocks parent ■ Blocked"),
                    "{parent}"
                );
            }
            let preview = if selected == 0 {
                "“Waiting for the replacement motor.”"
            } else {
                "Assignee: Electrician"
            };
            assert!(screen.contains(preview), "{screen}");
            if width >= 150 {
                assert!(
                    screen.contains("Waiting for your answer")
                        && screen.contains("tab Waiting for your answer")
                );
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
        assert_eq!(screen.contains("All projects"), width >= 110);
        key(
            &mut app,
            KeyEvent::new(KeyCode::Char('p'), KeyModifiers::NONE),
            width,
        )
        .unwrap();
        assert_eq!(app.project_popup(), width < 110);
        assert!(render(&mut app, width, 40).0.contains("All projects"));
        press(&mut app, KeyCode::Esc);
    }
}

#[test]
fn all_projects_keeps_two_cells_between_the_path_and_decisions() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('6'));
    app.rows =
        vec![json!({"project":format!("/{}/Alpha", "projects/".repeat(20)),"open_decisions":3})];
    let screen = render(&mut app, 120, 40).0;
    let row = screen
        .lines()
        .find(|line| line.contains("3 decisions"))
        .unwrap();
    assert!(
        row.contains("…") && row.contains("/Alpha  3 decisions"),
        "{row}"
    );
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
    press(&mut app, KeyCode::Enter);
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
    assert_eq!(
        screen.lines().last().unwrap().trim(),
        "enter open · tab next tab · v next segment · ? keys  2 match, ancestors dimmed"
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
    assert_eq!(app.requests.len(), unchanged);

    press(&mut app, KeyCode::Char('f'));
    paste(&mut app, "no matching text");
    press(&mut app, KeyCode::Enter);
    respond(&mut app, json!({"items":[]}));
    assert!(
        render(&mut app, 80, 24)
            .0
            .contains("No tasks match this filter.")
    );
    press(&mut app, KeyCode::Char('x'));

    press(&mut app, KeyCode::Char('4'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('f'));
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
    assert!(
        screen.lines().last().unwrap().contains("enter open"),
        "{screen}"
    );
    assert!(screen.contains("Filters Defect, Blocked"), "{screen}");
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
fn workspace_groups_duplicate_task_ids_and_links_them_to_their_project() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('4'));
    let rows = [("/work/ATL", "Chart the approach channel"), ("/work/ATL2", "Rebuild the outer breakwater")]
        .map(|(project, title)| json!({"project":project,"id":"ATL-T-1","title":title,"status":"planned"}));
    respond(&mut app, json!({"items":rows}));
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let screen = render(&mut app, width, height).0;
        assert_eq!(screen.matches("ATL-T-1").count(), 2);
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
    let screen = render(&mut app, 80, 24).0;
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
        press(&mut app, KeyCode::Tab);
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
            assert!(screen.contains("Alpha / … / "));
            assert!(screen.contains(if width < 150 {
                "Budget: BCN-T-1"
            } else {
                "Counts against the budget of BCN-T-1"
            }));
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
fn empty_project_opens_a_typed_top_level_form() {
    let mut app = ready();
    app.project(PROJECT.to_owned());
    respond(&mut app, json!({"items":[]}));
    app.request_page_details();
    let (read, _) = app
        .requests
        .iter()
        .find(|(_, query)| matches!(query, Query::ProjectPage(_)))
        .unwrap();
    app.accept(
        *read,
        Ok(Reply::Data(
            json!({"project":PROJECT,"counts":{"all_tasks":0,"archived_tasks":0}}),
        )),
    );
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let screen = render(&mut app, width, height).0;
        assert!(screen.contains("No tasks yet") && screen.contains("ori project import SNAPSHOT"));
        assert!(
            screen
                .lines()
                .last()
                .unwrap()
                .contains("N new task · p projects · ? keys")
        );
    }
    press(&mut app, KeyCode::Char('N'));
    let screen = render(&mut app, 80, 24).0;
    for label in [
        "New task in Alpha",
        "Type",
        "Title",
        "Description",
        "Status",
    ] {
        assert!(screen.contains(label), "{screen}");
    }
    press(&mut app, KeyCode::Right);
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Check the landing lights");
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Check each berth.");
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Right);
    control(&mut app, 's');
    let (_, args) = take_tool(&mut app, "task_add");
    assert_eq!(args["project"], PROJECT);
    assert_eq!(args["type"], "milestone");
    assert_eq!(args["status"], "in-progress");
    assert_eq!(args["desc"], "Check each berth.");
    assert!(args.get("parent").is_none() && args["request_key"].is_string());
}

fn offline_start() -> App {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(service::Unreachable.into()));
    app
}

#[test]
fn offline_all_flows_waits_for_overview() {
    let mut app = offline_start();
    press(&mut app, KeyCode::Char('5'));
    assert!(render(&mut app, 80, 24).0.contains("No data loaded yet."));
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::Overview { .. })]
    ));
}

#[test]
fn offline_browse_does_not_claim_empty_results() {
    let mut app = offline_start();
    for digit in '1'..='6' {
        press(&mut app, KeyCode::Char(digit));
        let screen = render(&mut app, 120, 40).0;
        let title = [
            "Needs you",
            "Open decisions",
            "Timeline",
            "All tasks",
            "All flows",
            "All projects",
        ][digit.to_digit(10).unwrap() as usize - 1];
        assert!(screen.contains(&format!("│  {title}")), "{digit} {screen}");
        assert!(screen.contains("No data loaded yet."), "{screen}");
        for empty in [
            "No projects",
            "No open tasks",
            "No decisions",
            "Nothing needs",
            "No events",
            "No flows",
            "No changes",
        ] {
            assert!(!screen.contains(empty), "{digit} {screen}");
        }
    }
}

#[test]
fn budget_counts_finished_rounds_in_project_and_all_flows() {
    let mut app = ready();
    app.overview.as_mut().unwrap().flows = vec![
        json!({"project":PROJECT,"task_id":"T1","title":"Inspect source","state":"running","budget":{"used":4,"open":1,"cap":8}}),
    ];
    let project = render(&mut app, 160, 40).0;
    press(&mut app, KeyCode::Char('5'));
    let flows = render(&mut app, 120, 40).0;
    assert!(
        project.contains("3 of 8, 1 in progress") && flows.contains("3 of 8, 1 in progress"),
        "{project}{flows}"
    );
}

#[test]
fn timeline_project_file_hides_technical_fields() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[{"event_id":"E","type":"artifact_add","project":PROJECT,"artifact_change":{"name":"log.txt","revision":7}}]}),
    );
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"project":PROJECT,"name":"log.txt","revision":7,"source":"stored","size":25,"sha256":"123456789abcdef"}),
    );
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("Kind        Stored file") && !screen.contains("123456789abc"),
        "{screen}"
    );
}

#[test]
fn project_file_requests_versions_for_details() {
    let mut app = ready();
    press(&mut app, KeyCode::BackTab);
    respond(
        &mut app,
        json!({"items":[{"name":"log.txt","revision":7,"source":"stored"}]}),
    );
    press(&mut app, KeyCode::Enter);
    assert!(
        matches!(app.requests.last(),Some((_,Query::FileDetails(args))) if args["versions"]==true)
    );
}

#[test]
fn unknown_generation_always_refreshes() {
    let mut app = ready();
    for _ in 0..2 {
        app.changed(changes::Update::Changed {
            project: "/work/Beta".into(),
            generation: None,
        });
        app.refresh_if_changed();
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0}}),
            vec![],
        );
    }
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

struct ReviewClient;
impl crate::native_client::OperationClient for ReviewClient {
    async fn operation(
        &self,
        name: &str,
        _args: serde_json::Map<String, Value>,
    ) -> anyhow::Result<Value> {
        Ok(match name {
            "project_status" => json!({"projects":[],"counts":{"open_decisions":0}}),
            "task_show" => {
                json!({"id":"T1","title":"Inspect source","project":PROJECT,"revision":4})
            }
            "task_list" if _args.contains_key("all") => panic!("unexpected workspace task_list"),
            "task_list" | "flow_list" => json!({"items":[],"next_cursor":null}),
            "flow_pass_assert_idle" => {
                return Err(service::ServiceError {
                    code: Some(crate::error::ErrorCode::OpenPasses),
                    message: "unfinished passes".into(),
                    fix: String::new(),
                    detail: json!({"passes":[{"key":"first","task_id":"T1"}],"total":4}),
                }
                .into());
            }
            _ => panic!("{name}"),
        })
    }
}

#[tokio::test]
async fn project_overview_skips_workspace_tasks() {
    service::overview(&ReviewClient, false).await.unwrap();
}

#[tokio::test]
async fn archive_reports_unlisted_passes() {
    let mut app = ready();
    let write = form::TaskWrite::Archive;
    let details = service::task_write_details(
        &ReviewClient,
        TaskWriteRequest::Form(write),
        operations::into_arguments(json!({"project":PROJECT,"task":"T1"})),
        vec![],
    )
    .await
    .unwrap();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":details.record,"page":{"items":[]}}),
    );
    app.write_on_task(write).unwrap();
    respond_to_task_write(&mut app, write, details);
    let screen = render(&mut app, 120, 40).0;
    assert!(screen.contains("and 3 more"), "{screen}");
}

#[test]
fn needs_you_waits_for_in_progress_roots_after_project_navigation() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('1'));
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::Overview { needs_you: true })]
    ));
    let screen = render(&mut app, 120, 40).0;
    assert!(!screen.contains("Nothing needs you"), "{screen}");
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"blocked":0,"open_decisions":0},
        "in_progress_roots":[{"id":"T1","title":"Check roots","project":PROJECT}]}),
        vec![],
    );
    assert!(render(&mut app, 120, 40).0.contains("Check roots"));
}

#[test]
fn keys_render_while_first_requests_are_pending() {
    for explicit in [false, true] {
        let mut app = App::new(PROJECT.into(), explicit, jiff::tz::TimeZone::UTC);
        for key in ['R', '/', '?'] {
            press(&mut app, KeyCode::Char(key));
            render(&mut app, 80, 24);
            press(&mut app, KeyCode::Esc);
        }
        for key in '1'..='6' {
            press(&mut app, KeyCode::Char(key));
            for code in [
                KeyCode::Tab,
                KeyCode::BackTab,
                KeyCode::Down,
                KeyCode::Right,
                KeyCode::Enter,
            ] {
                press(&mut app, code);
                render(&mut app, 80, 24);
            }
        }
    }
    let mut app = ready();
    press(&mut app, KeyCode::Enter);
    for code in [
        KeyCode::Tab,
        KeyCode::BackTab,
        KeyCode::Down,
        KeyCode::Right,
    ] {
        press(&mut app, code);
        render(&mut app, 120, 40);
    }
}

#[test]
fn review_tree_draw_preserves_status() {
    let mut app = ready();
    let status = app.status.clone();
    render(&mut app, 120, 40);
    assert_eq!(app.status, status);
}
#[test]
fn review_projects_default() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('6'));
    assert!(app.loc.view == View::ActiveProjects);
}
#[test]
fn review_projects_status() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('6'));
    press(&mut app, KeyCode::Char('1'));
    let screen = render(&mut app, 120, 40).0;
    let footer = screen.lines().last().unwrap();
    assert!(
        !footer.contains("registered") && !footer.contains("with open work"),
        "{footer}"
    );
}
#[test]
fn edit_disclosure() {
    let mut app = ready();
    let row = app.selected();
    edit_selected(&mut app);
    respond_to_edit(&mut app, row);
    assert!(render(&mut app, 80, 24).0.contains("↓ more fields"));
    for w in [120, 160] {
        let frame = render(&mut app, w, 40).0;
        assert!(
            frame.contains("▸ More fields") && frame.contains("+1"),
            "{frame}"
        );
    }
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
fn review_clean_edit() {
    let mut app = ready();
    let mut row = app.selected();
    edit_selected(&mut app);
    respond_to_edit(&mut app, row.clone());
    app.changed(changes::Update::Changed {
        project: PROJECT.into(),
        generation: Some(2),
    });
    app.refresh_if_changed();
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0,"blocked":0}}),
        vec![],
    );
    row["title"] = json!("New title");
    row["revision"] = json!(5);
    respond(&mut app, json!({"items":[row]}));
    app.refresh_if_changed();
    respond(&mut app, json!({"record":row,"page":{"items":[]}}));
    let Mode::Form(form) = &app.mode else {
        panic!()
    };
    assert_eq!(form.fields[0].input.value, "New title");
    assert!(!form.dirty() && app.deferred.is_none());
}
#[test]
fn review_description_optional() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('N'));
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "Title");
    app.submit().unwrap();
    assert!(
        !render(&mut app, 80, 24)
            .0
            .contains("Description is required")
    );
    let (_, args) = take_tool(&mut app, "task_add");
    assert_eq!(args["title"], "Title");
}
#[test]
fn review_owner() {
    assert_eq!(app::author_label(&json!({"kind":"owner"})), "You");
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
fn review_actions_keep_head() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(&mut app, json!({"record":row}));
    app.inspector.as_mut().unwrap().error = "Read failed".into();
    press(&mut app, KeyCode::Char('a'));
    let screen = render(&mut app, 80, 24).0;
    assert!(
        screen
            .lines()
            .position(|l| l.contains("Edit fields"))
            .unwrap()
            >= 5,
        "{screen}"
    );
    assert!(screen.lines().nth(6).unwrap().contains("Work"));
}
#[test]
fn review_work_opens_without_selection() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":row,"work":{"children":{"items":[{"id":"T2","title":"Child","status":"planned"}]}}}),
    );
    assert!(!render(&mut app, 120, 40).0.contains('▌'));
}

#[test]
fn review_move_parent_keyboard() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(&mut app, json!({"record":row}));
    press(&mut app, KeyCode::Char('m'));
    respond_to_task_write(
        &mut app,
        form::TaskWrite::Move,
        TaskWriteDetails {
            record: row,
            candidates: vec![
                json!({"id":"T2","project":PROJECT,"title":"North"}),
                json!({"id":"T3","project":PROJECT,"title":"North east"}),
                json!({"id":"T4","project":PROJECT,"title":"North west"}),
                json!({"id":"T5","project":PROJECT,"title":"North gate"}),
                json!({"id":"T6","project":PROJECT,"title":"North pier"}),
            ],
            ..Default::default()
        },
    );
    press(&mut app, KeyCode::Tab);
    assert!(!render(&mut app, 120, 40).0.contains("North east"));
    paste(&mut app, "North");
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("North east") && screen.contains("↓ 1 more") && screen.contains("▌T2"),
        "{screen}"
    );
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    assert!(matches!(&app.mode,Mode::Form(f) if f.fields[1].input.value=="T3"));
}

#[test]
fn review_inline_link_preserves_next_row() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":row,"work":{"links":{"items":[{"source":"T1","target":"T2","relation":"relate","title":"North light"},{"source":"T1","target":"T3","relation":"block"}]}}}),
    );
    press(&mut app, KeyCode::Home);
    press(&mut app, KeyCode::Char('x'));
    for (w, h) in [(80, 24), (120, 40), (160, 40)] {
        let screen = render(&mut app, w, h).0;
        let lines = screen.lines().collect::<Vec<_>>();
        let index = lines
            .iter()
            .position(|line| line.contains("▌Relates to T2 North light"))
            .unwrap();
        assert!(
            lines[index + 1].split('│').next().unwrap().trim_end() == "  Remove this link?"
                && lines[index + 2].contains("Blocks T3"),
            "{screen}"
        );
        assert_eq!(
            lines.last().unwrap().trim(),
            "enter remove link · esc keep · ? keys"
        );
    }
}
#[test]
fn review_task_overflow_names_partial_history() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    let history = vec![json!({"type":"created","author":{"kind":"owner"}}); 50];
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":history}}}),
    );
    for w in [80, 120, 160] {
        let screen = render(&mut app, w, 24).0;
        assert!(screen.contains("↓ more: History"), "{screen}");
    }
}
#[test]
fn review_task_head_survives_wrapping_with_menu() {
    let mut app = ready();
    let mut row = app.selected();
    row["title"] = json!("A long title ".repeat(16));
    app.open().unwrap();
    respond(&mut app, json!({"record":row}));
    let before = render(&mut app, 80, 24).0;
    press(&mut app, KeyCode::Char('a'));
    let after = render(&mut app, 80, 24).0;
    let end = before.lines().position(|l| l.contains("T1")).unwrap();
    assert_eq!(
        before.lines().take(end + 1).collect::<Vec<_>>(),
        after.lines().take(end + 1).collect::<Vec<_>>()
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
        ("status", "○ Planned → ■ Blocked "),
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
        app::event_label(&json!({"type":"artifact_add"})),
        "File added"
    );
}
#[test]
fn review_edit_typed_during_read_keeps_draft() {
    let mut app = ready();
    let mut row = app.selected();
    edit_selected(&mut app);
    respond_to_edit(&mut app, row.clone());
    app.changed(changes::Update::Changed {
        project: PROJECT.into(),
        generation: Some(2),
    });
    app.refresh_if_changed();
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0,"blocked":0}}),
        vec![],
    );
    row["title"] = json!("Remote");
    row["revision"] = json!(5);
    respond(&mut app, json!({"items":[row]}));
    app.refresh_if_changed();
    control(&mut app, 'u');
    paste(&mut app, "Draft");
    respond(&mut app, json!({"record":row,"page":{"items":[]}}));
    let (id, _) = take_tool(&mut app, "task_history");
    app.accept(
        id,
        Ok(Reply::Data(
            json!({"events":[{"type":"note","note":{"author":{"kind":"owner"}}}]}),
        )),
    );
    assert_eq!(
        app.deferred.as_deref(),
        Some("You changed this task. Your draft is kept.")
    );
    assert!(matches!(&app.mode,Mode::Form(f) if f.fields[0].input.value=="Draft"));
}

#[test]
fn review_role_and_column_contracts() {
    use theme::Role;
    let now = jiff::Timestamp::UNIX_EPOCH;
    for theme in THEMES {
        let palette = theme.palette();
        for (width, height) in [(80, 24), (120, 40), (160, 40)] {
            let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
            overview_reply(
                &mut app,
                json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":2,"blocked":0},"decisions_open":[{"project":PROJECT,"id":"BCN-Q-1","title":"First?","type":"decision"},{"project":PROJECT,"id":"BCN-Q-2","title":"Second?","type":"decision"}]}),
                vec![],
            );
            let (buffer, hits) = render_buffer_with_theme(&mut app, width, height, now, theme);
            let bar = if width >= 110 { 27 } else { 2 };
            let expected = |role| drawn(palette.style(Role::Canvas).patch(palette.style(role)));
            assert_eq!(buffer[(bar, 5)].symbol(), "▌");
            assert_eq!(buffer[(bar + 1, 5)].symbol(), "B");
            assert_eq!(cell_drawn(&buffer[(bar, 5)]), expected(Role::Accent));
            assert_eq!(cell_drawn(&buffer[(bar + 1, 7)]), expected(Role::Muted));
            assert!(
                hits.iter()
                    .any(|(rect, hit)| matches!(hit, Hit::Open(0)) && rect.x == bar)
            );
            app.project(PROJECT.to_owned());
            respond(&mut app, json!({"items":[]}));
            app.rows = vec![
                json!({"id":"BCN-T-3","title":"Release","depth":0,"status":"planned"}),
                json!({"id":"BCN-M-4","title":"Commission the lantern","depth":1,
                    "status":"in-progress","has_children":true,"expanded":true}),
            ];
            app.loc.index = 1;
            let (buffer, hits) = render_buffer_with_theme(&mut app, width, height, now, theme);
            let bar = if width >= 110 { 27 } else { 2 };
            let row = hits
                .iter()
                .find_map(|(rect, hit)| matches!(hit, Hit::Open(1)).then_some(rect))
                .unwrap();
            assert_eq!(row.x, bar);
            let prefix: String = (bar..bar + 14)
                .map(|x| buffer[(x, row.y)].symbol())
                .collect();
            assert_eq!(prefix, "▌  │ ▾ BCN-M-4");
            assert!(
                hits.iter()
                    .any(|(rect, hit)| matches!(hit, Hit::TreeToggle(1))
                        && *rect == Rect::new(bar + 5, row.y, 2, 1))
            );

            let mut app = ready();
            press(&mut app, KeyCode::Char('N'));
            let (buffer, _) = render_buffer_with_theme(&mut app, width, height, now, theme);
            assert!((0..width).all(|x| buffer[(x, 1)].symbol()
                == if matches!(theme, theme::Theme::Terminal) {
                    "─"
                } else {
                    " "
                }));
            assert_eq!(buffer[(2, 2)].symbol(), "N");
            assert_eq!(buffer[(1, 6)].symbol(), "▌");
            assert_eq!(buffer[(3, 6)].symbol(), "‹");
            assert_eq!(cell_drawn(&buffer[(2, 5)]), expected(Role::Muted));
            assert_eq!(buffer[(77, 5)].symbol(), "e");
            let mut app = ready();
            let row = app.selected();
            app.open().unwrap();
            respond(
                &mut app,
                json!({"record":row,"flow":{"state":"running","budget":{"cap":8,"used":4,"open":1}}}),
            );
            app.inspector.as_mut().unwrap().tab = app::TaskTab::Flow;
            let (buffer, _) = render_buffer_with_theme(&mut app, width, height, now, theme);
            for (glyph, role) in [
                ("●", Role::Success),
                ("█", Role::Accent),
                ("▒", Role::Accent),
                ("░", Role::Faint),
            ] {
                let cell = buffer
                    .content()
                    .iter()
                    .find(|c| c.symbol() == glyph)
                    .expect("flow cell");
                assert_eq!(cell_drawn(cell), expected(role), "{glyph} {width}");
            }
        }
    }
}

#[test]
fn recheck_refresh_keeps_visible_children_and_current_selection() {
    let mut app = App::new(PROJECT.into(), true, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":11,"blocked":0}}),
        vec![],
    );
    let roots = json!({"items":[{"id":"A","has_children":true},{"id":"B"}]});
    respond(&mut app, roots.clone());
    respond(&mut app, json!({"items":[{"id":"C","parent":"A"}]}));
    app.refresh_tree();
    respond(&mut app, roots);
    assert_eq!(app.rows[1]["id"], "C");
    app.move_by(1);
    respond(
        &mut app,
        json!({"items":[{"id":"D","parent":"A"},{"id":"C","parent":"A"}]}),
    );
    assert_eq!(app.selected()["id"], "C");
}

#[test]
fn recheck_history_objects() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":[
        {"type":"task_link","link":{"source":"T1","target":"T2","relation":"block"}},
        {"type":"flow_budget_adopt"},{"type":"note","note":{"author":{"kind":"owner"}}}
        ]}}}),
    );
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("linked T1 blocks T2")
            && screen.contains("set a budget")
            && screen
                .lines()
                .any(|l| l.contains("You") && l.trim_end().ends_with("added a note")),
        "{screen}"
    );
}
#[test]
fn recheck_multiline_hits() {
    for (view, rows, index) in [
        (
            app::View::Projects,
            vec![json!({"project":PROJECT,"states":{"planned":2}})],
            0,
        ),
        (
            app::View::AllFlows(app::FlowSegment::Active),
            vec![
                json!({"task_id":"A","project":PROJECT,"state":"running"}),
                json!({"task_id":"B","project":PROJECT,"state":"running","budget":{"used":1,"open":0,"cap":2}}),
            ],
            1,
        ),
        (
            app::View::ProjectFiles,
            vec![json!({"id":"F","name":"test","project":PROJECT})],
            0,
        ),
    ] {
        let mut app = ready();
        if view != app::View::ProjectFiles {
            app.loc.project = None;
        }
        app.set_view(view);
        app.rows = rows;
        let (_, hits) = render(&mut app, 120, 40);
        let lines = hits
            .iter()
            .filter(|(_, hit)| matches!(hit,Hit::Open(i) if *i==index))
            .map(|(r, _)| r.height)
            .sum::<u16>();
        assert_eq!(lines, 2, "{}", app.loc.view.title());
    }
}

#[test]
fn recheck_link_title() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":row,"work":{"links":{"items":[{"source":"T1","target":"T2","relation":"block","title":"North light"}]}}}),
    );
    let screen = render(&mut app, 120, 40).0;
    assert!(screen.contains("T2 North light"), "{screen}");
}
#[test]
fn recheck_file_columns() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(&mut app, json!({"record":row}));
    let task = app.inspector.as_mut().unwrap();
    task.tab = app::TaskTab::Files;
    task.questions = vec![
        json!({"name":"one","source":"stored","size":2048}),
        json!({"name":"two","url":"https://example.org/verylongpath","author":{"agent":"harbour-reviewer"}}),
    ];
    let (screen, hits) = render(&mut app, 80, 24);
    let x = |word: &str| {
        screen
            .lines()
            .find_map(|l| l.find(word).map(|i| l[..i].chars().count()))
            .unwrap()
    };
    assert_eq!(x("1 revision"), 6, "{screen}");
    assert_eq!(x("stored"), x("link  "), "{screen}");
    assert!(
        screen.contains("2.0 KB")
            && hits
                .iter()
                .any(|(r, h)| matches!(h, Hit::InspectorIndex(0)) && r.height == 2),
        "{screen}"
    );
}

#[test]
fn recheck_loaded_project() {
    let mut app = App::new(PROJECT.into(), true, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":11,"blocked":0}}),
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
        screen.contains("Next: Verify the light sequence.  11 decisions open in this branch")
            && screen.contains("2 shown · open")
            && screen.contains("Commission the lantern"),
        "{screen}"
    );
}
#[test]
fn recheck_long_quote() {
    let mut app = ready();
    let task = app.selected();
    app.open().unwrap();
    respond(&mut app, json!({"record":task,"page":{"items":[]}}));
    press(&mut app, KeyCode::BackTab);
    respond(
        &mut app,
        json!({"record":task,"page":{"items":[{"event_id":"E","type":"created","task_id":"Q1","description":"The berth lights must stay visible in fog. ".repeat(20)}]}}),
    );
    let screen = render(&mut app, 80, 24).0;
    assert!(
        screen
            .lines()
            .any(|line| line.contains("berth") && line.trim_end().ends_with('…')),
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
fn recheck_flow_columns() {
    let mut app = ready();
    app.loc.project = None;
    app.set_view(View::AllFlows(app::FlowSegment::Active));
    app.project_keys.insert(PROJECT.into(), "BCN".into());
    app.rows=["running","waiting","paused"].into_iter().map(|state|json!({"project":PROJECT,"task_id":"T1","title":"Beacon","state":state,"since":"1970-01-01T00:00:00Z"})).collect();
    for width in [120, 160] {
        let (screen, hits) = render(&mut app, width, 40);
        let columns = hits
            .iter()
            .filter_map(|(cell, hit)| matches!(hit, Hit::Open(_)).then_some(cell.y))
            .map(|y| {
                let line = screen.lines().nth(y as usize).unwrap();
                let x = line.rfind("BCN").unwrap();
                line[..x].chars().count()
            })
            .collect::<Vec<_>>();
        assert_eq!(columns.len(), 3);
        assert!(
            columns.windows(2).all(|pair| pair[0] == pair[1]),
            "{screen}"
        );
    }
}

#[test]
fn timeline_missing_type_shows_error() {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::Timeline))
        .unwrap();
    respond(&mut app, json!({"items":[{"event_id":"E","task_id":"T1"}]}));
    let frame = render(&mut app, 120, 40).0;
    assert!(
        app.error && frame.contains("timeline event type"),
        "{frame}"
    );
}
#[test]
fn task_history_displays_status_and_pass_keys() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":[
        {"type":"updated","previous_status":"planned","new_status":"blocked","author":{"kind":"owner"}},
        {"type":"updated","author":{"kind":"owner"}},
        {"type":"flow_pass_reserve","key":"lantern-pass","author":{"agent":"harbour-reviewer"},"recorded_at":"1970-01-01T00:00:00Z"},
        {"type":"flow_pass_finish","key":"lantern-pass","author":{"agent":"harbour-reviewer"},"recorded_at":"1970-01-01T00:00:00Z"}
        ]}}}),
    );
    let frame = render(&mut app, 160, 40).0;
    assert!(
        frame.contains("○ Planned → ■ Blocked")
            && frame.contains("edited")
            && frame.contains("started pass lantern-pass")
            && frame
                .lines()
                .any(|line| line.contains("harbour-reviewer just now  finished pass lantern-pass")),
        "{frame}"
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
fn start_tree_refresh(more: bool) -> (App, u64, Value, Value) {
    let mut app = App::new(PROJECT.into(), true, jiff::tz::TimeZone::UTC);
    let status =
        json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0,"blocked":0}});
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
fn terminal_guard_ends_synchronized_update_on_unwind() {
    let mut output = Vec::new();
    let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut guard = TerminalGuard(&mut output);
        let mut terminal = Terminal::with_options(
            CrosstermBackend::new(&mut guard.0),
            ratatui::TerminalOptions {
                viewport: ratatui::Viewport::Fixed(Rect::new(0, 0, 8, 1)),
            },
        )
        .unwrap();
        draw_frame(&mut terminal, |_| panic!("render")).unwrap();
    }));
    assert!(panic.is_err());
    let bytes = String::from_utf8(output).unwrap();
    let (frame, _) = bytes.split_once("\x1b[?1049l").unwrap();
    assert!(
        frame.starts_with("\x1b[?2026h") && frame.contains("\x1b[?2026l"),
        "{frame:?}"
    );
}
#[test]
fn selected_project_file_shows_size_once() {
    let mut app = ready();
    app.set_view(View::ProjectFiles);
    app.rows = vec![json!({"name":"notes","task_id":"T1","size":2048,"source":"stored"})];
    let screen = render(&mut app, 120, 40).0;
    assert_eq!(screen.matches("2.0 KB").count(), 1, "{screen}");
}
#[test]
fn actions_preserve_files_count() {
    let mut app = ready();
    let mut row = app.selected();
    row["branch_counts"] = json!({"artifacts":3,"decisions":0,"open_decisions":0});
    row["counts"] = json!({"children":0,"decisions":0,"artifacts":3,"logs":1});
    app.open().unwrap();
    respond(&mut app, json!({"record":row}));
    assert!(render(&mut app, 80, 24).0.contains("Files 3"));
    press(&mut app, KeyCode::Char('a'));
    let screen = render(&mut app, 80, 24).0;
    assert!(screen.contains("Files 3"), "{screen}");
}
#[test]
fn project_filter_follows_archived_by_four_spaces() {
    let mut app = ready();
    let screen = render(&mut app, 80, 24).0;
    assert!(screen.contains("Archived    f filter"), "{screen}");
}
#[test]
fn timeline_logs_keep_category_names() {
    let mut app = ready();
    app.set_view(View::Timeline);
    app.rows.clear();
    let operations::Kind::EnumList(types) = operations::lookup("timeline")
        .unwrap()
        .field("event")
        .unwrap()
        .kind
    else {
        unreachable!()
    };
    app.loc.owner = json!({"event":types});
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("status, notes, decisions, files, flows, structure  logs on"),
        "{screen}"
    );
}
#[test]
fn empty_workspace_and_calm_headings_at_column_two() {
    for projects in [json!([]), json!([{"project":PROJECT}])] {
        let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
        overview_reply(
            &mut app,
            json!({"projects":projects,"counts":{"open_decisions":0,"blocked":0}}),
            vec![],
        );
        let screen = render(&mut app, 80, 24).0;
        assert!(
            screen.lines().any(|l| l.starts_with("  No projects yet")
                || l.starts_with("  Nothing needs you right now")),
            "{screen}"
        );
    }
}
#[test]
fn initial_expanded_branches_appear_together() {
    let mut app = App::new(PROJECT.into(), true, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0,"blocked":0}}),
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
fn recent_changes_use_timeline_actions_and_targets() {
    let mut app = ready();
    app.overview.as_mut().unwrap().status["recent"] = json!([
    {"type":"artifact_add","artifact_change":{"name":"harbour-notes"},"author":{"kind":"owner"}},
    {"type":"status","task_id":"T1","previous_status":"planned","new_status":"blocked","author":{"kind":"owner"}},
    {"type":"task_link","task_id":"T2","title":"Peer","link":{"source":"T1","target":"T2","relation":"block"},"author":{"kind":"owner"}}
    ]);
    press(&mut app, KeyCode::Char('1'));
    let screen = render(&mut app, 160, 40).0;
    assert!(
        screen.contains("You stored harbour-notes on")
            && screen.contains("Project artifact")
            && screen.contains("You ○ Planned → ■ Blocked")
            && screen.contains("T2 blocked by T1")
            && !screen.contains("T2 Peer"),
        "{screen}"
    );
}

#[test]
fn history_keeps_long_pass_keys_and_transitions() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    let key = "verify-the-last-lantern-before-sunset";
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":[
        {"type":"updated","previous_status":"planned","new_status":"blocked","author":{"agent":"harbour-reviewer"},"recorded_at":"1970-01-01T00:00:00Z"},
        {"type":"flow_pass_finish","key":key,"author":{"agent":"harbour-reviewer"},"recorded_at":"1970-01-01T00:00:00Z"}
        ]}}}),
    );
    let frame = render(&mut app, 160, 40).0;
    assert!(
        frame.contains("○ Planned → ■ Blocked")
            && frame
                .lines()
                .any(|line| line
                    .contains(&format!("harbour-reviewer just now  finished pass {key}"))),
        "{frame}"
    );
}
#[test]
fn task_timeline_missing_type_shows_error() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(&mut app, json!({"record":row,"page":{"items":[]}}));
    press(&mut app, KeyCode::BackTab);
    respond(
        &mut app,
        json!({"record":row,"page":{"items":[{"event_id":"E"}]}}),
    );
    let frame = render(&mut app, 120, 40).0;
    assert!(frame.contains("Missing timeline event type"), "{frame}");
}

#[test]
fn history_truncates_only_the_tail_of_a_pass() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":[
        {"type":"flow_pass_reserve","key":"lens-check","text":"detail ".repeat(24),"author":{"agent":"harbour-reviewer"},"recorded_at":"1970-01-01T00:00:00Z"}
        ]}}}),
    );
    let frame = render(&mut app, 160, 40).0;
    assert!(
        frame
            .lines()
            .any(|l| l.contains("started pass lens-check") && l.trim_end().ends_with('…')),
        "{frame}"
    );
}

#[test]
fn recent_actor_precedes_clipped_artifact() {
    let mut app = ready();
    app.overview.as_mut().unwrap().status["recent"] = json!([
        {"type":"artifact_add","artifact_change":{"name":"tide-tables.csv"},"author":{"kind":"agent","agent":"harbour-reviewer"},"task_id":"T1","title":"Transfer the tide tables"}
    ]);
    press(&mut app, KeyCode::Char('1'));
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
    let mut app = ready();
    app.overview.as_mut().unwrap().status["recent"] = json!([
        {"type":"status","previous_status":"planned","new_status":"closed","author":{"kind":"agent","agent":"harbour-reviewer"},"task_id":"T1","title":"Transfer the tide tables"}
    ]);
    press(&mut app, KeyCode::Char('1'));
    let frame = render(&mut app, 160, 40).0;
    assert!(
        frame.contains("harbour-reviewer")
            && frame.contains("○ Planned → ✓ Closed")
            && frame.contains("T1"),
        "{frame}"
    );
}

#[test]
fn history_actor_width_is_shared_and_preserves_pass_keys() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    let mut events = json!([
        {"type":"flow_pass_finish","key":"lantern-pass"},
        {"type":"flow_pass_reserve","key":"lantern-pass"},
        {"type":"artifact_link","artifact_change":{"name":"Light characteristic reference manual"}},
    ]);
    for event in events.as_array_mut().unwrap() {
        event["author"] = json!({"agent":"harbour-reviewer"});
        event["recorded_at"] = json!("1970-01-01T00:00:00Z");
    }
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":events}}}),
    );
    let frame = render(&mut app, 160, 40).0;
    for phrase in [
        "finished pass lantern-pass",
        "started pass lantern-pass",
        "linked artifact Light",
    ] {
        let line = frame.lines().find(|l| l.contains(phrase)).unwrap();
        assert!(line.contains("harbour-reviewer just now"), "{line}");
    }
}

#[test]
fn history_task_roles() {
    use theme::Role::*;
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":[
            {"type":"created"},
            {"type":"updated","previous_status":"planned","new_status":"in-progress","author":{"agent":"reviewer"},"recorded_at":"1970-01-01T00:00:00Z"},
            {"type":"status","previous_status":"blocked","new_status":"closed"},
            {"type":"updated","author":{"agent":"reviewer"}}
        ]}}}),
    );
    assert_history_roles(
        &mut app,
        &[
            ("reviewer", Text, true),
            ("just now", Muted, false),
            ("edited", Muted, false),
            ("Planned", Muted, false),
            ("In progress", Accent, false),
            ("Blocked", Failure, false),
            ("Closed", Success, false),
        ],
    );
}

fn assert_history_roles(app: &mut App, checks: &[(&str, theme::Role, bool)]) {
    let frame = render(app, 160, 40).0;
    let theme = THEMES[1];
    let (buffer, _) = render_buffer_with_theme(app, 160, 40, jiff::Timestamp::UNIX_EPOCH, theme);
    for &(label, role, bold) in checks {
        let (y, line) = frame
            .lines()
            .enumerate()
            .find(|(_, l)| l.contains(label))
            .unwrap();
        let x = line[..line.find(label).unwrap()].chars().count();
        let cell = &buffer[(x as u16, y as u16)];
        assert_eq!(Some(cell.fg), theme.palette().style(role).fg, "{label}");
        assert_eq!(
            cell.modifier.contains(ratatui::style::Modifier::BOLD),
            bold,
            "{label}"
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
            ("reviewer", theme::Role::Text, true),
            ("answered", theme::Role::Muted, false),
        ],
    );
    for (count, allowed) in [
        (
            2,
            "enter view event · i details · ↑↓ move · esc back · ? keys",
        ),
        (1, "enter view event · i details · esc back · ? keys"),
        (0, "esc back · ? keys"),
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
fn history_wait_agrees_with_actor() {
    let mut app = ready();
    app.overview.as_mut().unwrap().status["recent"] = json!([
        {"type":"flow_await","author":{"kind":"owner"},"task_id":"T1","title":"Inspect lamp"}
    ]);
    press(&mut app, KeyCode::Char('1'));
    let frame = render(&mut app, 160, 40).0;
    assert!(frame.contains("You are waiting for a reply on"), "{frame}");

    for (author, verb) in [
        (json!({"kind":"owner"}), "are"),
        (json!({"agent":"pilot"}), "is"),
    ] {
        let event = json!({"type":"flow_await","author":author});
        assert_eq!(
            app::history_row(&event, &Value::Null, jiff::Timestamp::UNIX_EPOCH).action,
            format!("{verb} waiting for a reply")
        );
        assert_eq!(
            app::timeline_action(&event),
            format!("{verb} waiting for a reply on")
        );
    }
}

fn page_change(app: &mut App, generation: u64) {
    app.changed(changes::Update::Changed {
        project: PROJECT.into(),
        generation: Some(generation),
    });
    app.refresh_if_changed();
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
#[test]
fn regression_enter_during_build() {
    during_build(KeyCode::Enter)
}
#[test]
fn regression_right_during_build() {
    during_build(KeyCode::Right)
}

fn idle_pages() -> (App, Value, Value) {
    let (mut app, id, roots, children) = start_tree_refresh(true);
    app.accept(id, Ok(Reply::Data(roots.clone())));
    respond(&mut app, children.clone());
    app.move_by(30);
    press(&mut app, KeyCode::Enter);
    (app, roots, children)
}
fn refuse_page(app: &mut App) {
    let (id, args) = take_tool(app, "task_list");
    assert!(args.get("cursor").is_some());
    app.accept(id, Err(service_failure("cursor_stale", "project changed")));
}
#[test]
fn tree_resume_after_inspector() {
    interrupted_tree(false, inspect_parent);
}

fn inspect_parent(app: &mut App) {
    press(app, KeyCode::Enter);
    assert!(app.inspector.is_some());
    press(app, KeyCode::Esc);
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

fn interrupted_tree(clear_filter: bool, action: fn(&mut App)) {
    let mut app = App::new(PROJECT.into(), true, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0,"blocked":0}}),
        vec![],
    );
    let roots = json!({"items":[{"id":"A","title":"Parent","has_children":true},
        {"id":"B","title":"Closed","has_children":true,"status":"closed"}]});
    respond(&mut app, roots.clone());
    let children = json!({"items":[{"id":"C","parent":"A","title":"Child"}],"next_cursor":"next"});
    if clear_filter {
        respond(&mut app, children.clone());
        app.filter_tree("Parent".into());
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

fn assert_no_tree_action(app: &App) {
    assert_eq!(app.top_layer(), Layer::Browse);
    assert!(app.inspector.is_none());
    assert!(app.requests.is_empty());
    assert!(app.rows.is_empty(), "hidden selection: {}", app.selected());
    assert!(app.selected().is_null());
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
    app.filter_tree("other".into());
    let (read, _) = take_tool(&mut app, "task_list");
    press(&mut app, KeyCode::Enter);
    assert_no_tree_action(&app);
    app.accept(read, Ok(Reply::Data(json!({"items":[{"id":"B"}]}))));

    press(&mut app, KeyCode::Char('X'));
    respond(&mut app, json!({"items":[{"id":"Z","archived":true}]}));
    app.filter_tree(String::new());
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
    app.filter_tree("other".into());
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
    app.filter_tree("next".into());
    assert_tree_loading(&mut app, "Another archive");
}

fn assert_tree_loading(app: &mut App, old: &str) {
    let frame = render(app, 120, 40).0;
    assert!(!frame.contains(old), "still showing {old}");
    assert!(frame.contains("Loading tasks…"), "{frame}");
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
        json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0,"blocked":0}}),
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
    app.filter_tree("Parent".into());
    respond(&mut app, roots.clone());
    page_change(&mut app, 4);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0,"blocked":0}}),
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
            && frame.contains("revision    42")
            && frame.contains("Technical details"),
        "{frame}"
    );
}
#[test]
fn regression_reopen_reason() {
    let mut app = ready();
    app.set_view(View::History);
    app.loc.owner = json!({"type":"decision","id":"Q1"});
    app.rows = vec![json!({"type":"task_reopen","reason":"New evidence"})];
    let frame = render(&mut app, 120, 40).0;
    assert!(
        frame
            .lines()
            .any(|l| l.contains("New evidence") && !l.contains("reopened")),
        "{frame}"
    );
}
fn timeline_reply(row: Value) -> App {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::Timeline))
        .unwrap();
    respond(&mut app, json!({"items":[row]}));
    app
}
#[test]
fn timeline_details_and_filters() {
    let mut app = ready();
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
    assert!(frame.contains("] load older"));
    press(&mut app, KeyCode::Char('f'));
    let frame = render(&mut app, 80, 24).0;
    assert!(!frame.contains("Task ID") && frame.contains("[x]") && frame.contains("Period to"));
    press(&mut app, KeyCode::Char(' '));
    control(&mut app, 's');
    respond(&mut app, json!({"items":[]}));
    let frame = render(&mut app, 120, 40).0;
    assert!(
        frame.contains("x clear filters") && frame.contains("f change · x clear"),
        "{frame}"
    );
}
#[test]
fn regression_missing_event_id() {
    let mut app = timeline_reply(json!({"type":"created","task_id":"T1"}));
    press(&mut app, KeyCode::Char('i'));
    let frame = render(&mut app, 80, 24).0;
    assert!(app.error && frame.contains("timeline event ID"), "{frame}");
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
        assert!(app.error, "{}", render(&mut app, 80, 24).0);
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
fn regression_budget() {
    for (cap, deadline, body) in [
        (
            Some(8),
            Some("2026-12-20T00:00:00Z"),
            "8 rounds, due 20 Dec 2026",
        ),
        (None, Some("2026-12-20T00:00:00Z"), "Due 20 Dec 2026"),
        (Some(8), None, "8 rounds"),
    ] {
        let mut app = timeline_reply(
            json!({"type":"flow_budget_adopt","event_id":"E","cap":cap,"deadline":deadline}),
        );
        for _ in 0..2 {
            let frame = render(&mut app, 80, 24).0;
            assert!(frame.contains(body), "{frame}");
            press(&mut app, KeyCode::Char('i'));
        }
    }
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
fn regression_invalid_history_link() {
    let mut app = ready();
    app.set_view(View::History);
    app.loc.owner = json!({"type":"decision","id":"Q1"});
    app.rows = vec![json!({"type":"task_link","link":{"source":"Q1"}})];
    assert!(render(&mut app, 120, 40).0.contains("Invalid task link"));
}

#[test]
fn regression_invalid_dates() {
    for field in ["recorded_at", "recorded_date", "deadline"] {
        let mut app =
            timeline_reply(json!({"event_id":"E","type":"flow_budget_adopt",field:"invalid"}));
        let frame = render(&mut app, 80, 24).0;
        assert!(app.error && frame.contains(field), "{field}: {frame}");
    }
}
#[test]
fn regression_budget_detail() {
    let mut app = ready();
    app.set_view(View::History);
    app.rows = vec![json!({"type":"flow_budget_adopt","cap":8,"deadline":"2026-12-20T00:00:00Z"})];
    press(&mut app, KeyCode::Enter);
    let frame = render(&mut app, 120, 40).0;
    assert!(frame.contains("8 rounds, due 20 Dec 2026"), "{frame}");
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
                json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0,"blocked":0}}),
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
        json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0,"blocked":0}}),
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
        for x in width - 2..width {
            assert!(
                buffer[(x, selected)]
                    .modifier
                    .contains(ratatui::style::Modifier::REVERSED),
                "selection at {x}"
            );
        }
        for chip in ["◐ In progress", "■ Blocked"] {
            let row = screen
                .lines()
                .find(|line| line.contains(chip))
                .unwrap_or_else(|| panic!("{screen}"));
            let (before, _) = row.split_once(chip).unwrap();
            assert_eq!(before.chars().count(), usize::from(width) - 15, "{row}");
            assert!(row.ends_with("  "), "{row}");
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
    assert_ne!(colour("✕ Rejected"), colour("✓ Closed"));
    assert!(
        screen.contains("T2 Second") && screen.contains("T3 Third"),
        "{screen}"
    );
}

#[test]
fn overview_rail_leaves_two_columns() {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({
            "projects":[{"project":PROJECT}],
            "counts":{"open_decisions":0,"blocked":0},
            "recent":[{"event_id":"E","recorded_at":"2026-12-17T12:34:00Z","author":{"kind":"owner"},"task_id":"T1","title":"Long title ".repeat(8),"type":"updated"}]
        }),
        vec![
            json!({"project":PROJECT,"task_id":"T1","title":"Long title ".repeat(8),"state":"paused"}),
        ],
    );
    let screen = render(&mut app, 160, 40).0;
    for label in ["3 Timeline", "1 active", "T1 Long"] {
        let row = screen
            .lines()
            .skip(1)
            .find(|line| line.contains(label))
            .unwrap_or_else(|| panic!("{screen}"));
        assert_eq!(row.trim_end().chars().count(), 158, "{row}");
    }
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
        let footer = screen.lines().last().unwrap();
        assert!(footer.contains("o open BCN-M-4"), "{footer}");
    }
}

#[test]
fn work_keeps_styled_details_hint_above_history_overflow() {
    for count in [1, 50] {
        let mut app = ready();
        let row = app.selected();
        app.open().unwrap();
        let history = vec![json!({"type":"created","author":{"kind":"owner"}}); count];
        respond(
            &mut app,
            json!({"record":row,"work":{"history":{"events":history}}}),
        );
        let screen = render(&mut app, 160, 40).0;
        let hint = screen.find("i details").expect("missing i details");
        if count == 50 {
            assert!(hint < screen.find("↓ more: History").unwrap());
        }
        assert_history_roles(
            &mut app,
            &[
                ("i details", theme::Role::Text, true),
                ("details", theme::Role::Muted, false),
            ],
        );
    }
}

#[test]
fn decision_fill_stops_at_options_column() {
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
        assert_eq!(row.iter().rposition(selected), Some(61));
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
fn check_card_attribution(answer: &str) {
    let mut app = written_card(Some(answer));
    app.loc.owner["answerer"] = json!({"kind":"owner"});
    app.loc.owner["answered_at"] = json!("2026-12-17T12:00:00Z");
    let screen = render_at(&mut app, 80, 24, "2026-12-17T12:01:00Z".parse().unwrap()).0;
    let mut lines = screen.lines();
    assert!(
        lines.any(|l| l.trim().ends_with("Radio"))
            && lines
                .next()
                .unwrap()
                .trim()
                .starts_with("written answer · by You today"),
        "{screen}"
    );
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
    assert!(
        screen.lines().last().unwrap().contains("+ whole context"),
        "{screen}"
    );
    press(&mut app, KeyCode::Char('+'));
    assert!(app.decision_expanded, "answered card ignored +");
    respond(&mut app, json!("Full context"));
    let screen = render(&mut app, 120, 24).0;
    assert!(
        screen.lines().last().unwrap().contains("+ whole context"),
        "{screen}"
    );
    press(&mut app, KeyCode::Char('+'));
    assert!(!app.decision_expanded);
    let screen = render(&mut app, 120, 24).0;
    assert!(screen.contains("Lamp 12   chosen"));
    assert!(
        screen.lines().last().unwrap().contains("+ whole context"),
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

#[test]
fn small_conflict_card_chosen_option() {
    let mut app = small_conflict_card();
    let screen = render(&mut app, 60, 20).0;
    assert!(screen.contains("Second   chosen"), "{screen}");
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
    handle_hit(&mut app, Hit::Open(0), 120).unwrap();
    burst_inspector(&mut app, 0);
    press(&mut app, KeyCode::Esc);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    burst_list(&mut app, 1);
    assert_eq!(app.selected()["event_id"], "1");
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
        (62, 3, 62),
        "{row}"
    );
    assert!(row.contains("…   Recommended"));
}

#[test]
fn work_right_last_row() {
    let mut app = ready();
    app.open().unwrap();
    let mut events = vec![json!({"type":"note"}); 40];
    events.push(json!({"type":"import","desc":"Oldest entry"}));
    respond(
        &mut app,
        json!({"record":{"id":"T1","title":"Inspect source"},"work":{"history":{"events":events}}}),
    );
    let screen = render(&mut app, 160, 40).0;
    assert!(screen.contains("↓ more: History"), "{screen}");
    press(&mut app, KeyCode::End);
    let screen = render(&mut app, 160, 40).0;
    assert!(screen.contains("Oldest entry"), "{screen}");
    assert!(screen.contains("i details"));
    assert!(!screen.contains("↓ more"));
}

#[test]
fn work_left_last_row() {
    let mut app = ready();
    let mut row = app.selected();
    row["desc"] = json!("Lamp\n".repeat(40));
    app.open().unwrap();
    let history = vec![json!({"type":"created","author":{"kind":"owner"}}); 50];
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":history}}}),
    );
    let screen = render(&mut app, 160, 40).0;
    let hint = screen.lines().find(|l| l.contains("i details")).unwrap();
    assert!(hint.contains("History"), "{hint}");
}

fn refreshing_timeline() -> App {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let events = burst_events(0);
    respond(&mut app, json!({"items":&events[..3],"next_cursor":"more"}));
    press(&mut app, KeyCode::Char(']'));
    respond(&mut app, json!({"items":&events[3..6]}));
    app.select_row(5);
    page_change(&mut app, 30);
    burst_overview(&mut app, 30);
    app
}

#[test]
fn answered_refresh_keeps_up_presses() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Tab);
    assert!(app.loc.view == View::Inbox(app::DecisionFilter::Answered));
    check_refresh_keeps_up_presses(app, "id");
}

#[test]
fn files_refresh_keeps_up_presses() {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::ProjectFiles))
        .unwrap();
    check_refresh_keeps_up_presses(app, "name");
}

#[test]
fn history_refresh_keeps_up_presses() {
    let mut app = ready();
    app.loc.owner = app.selected();
    app.activate(Command::Navigate(Navigation::History))
        .unwrap();
    check_refresh_keeps_up_presses(app, "event_id");
}

fn check_refresh_keeps_up_presses(mut app: App, key: &str) {
    let rows = (0..100)
        .map(|i| match app.loc.view {
            View::ProjectFiles => json!({"name":format!("file-{i}")}),
            View::History => json!({"type":"note","event_id":i.to_string(),"task_id":"T1"}),
            View::Inbox(_) => {
                json!({"project":PROJECT,"id":format!("Q{i}"),"resolution":"answered",
                "answered_at":format!("2026-12-17T12:{:02}:{:02}Z", (99-i)/60, (99-i)%60)})
            }
            _ => unreachable!(),
        })
        .collect::<Vec<_>>();
    let first = json!({"items":&rows[..50],"next_cursor":"more"});
    let second = json!({"items":&rows[50..]});
    respond(&mut app, first.clone());
    press(&mut app, KeyCode::Char(']'));
    respond(&mut app, second);
    press(&mut app, KeyCode::End);
    assert_eq!(app.selected()[key], rows[99][key]);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(&mut app, first);
    assert_eq!(app.requests.len(), 1);
    press(&mut app, KeyCode::Up);
    press(&mut app, KeyCode::Up);
    assert_eq!(app.selected()[key], rows[97][key]);
    respond(&mut app, json!({"items":&rows[51..]}));
    assert_eq!(app.selected()[key], rows[97][key]);
}

#[test]
fn timeline_file_back_during_refresh_allows_more() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let first = json!({"items":[{"event_id":"E","type":"artifact_add","project":PROJECT,
        "artifact_change":{"name":"log.txt","revision":7}}],"next_cursor":"more"});
    respond(&mut app, first.clone());
    press(&mut app, KeyCode::Char(']'));
    respond(
        &mut app,
        json!({"items":&burst_events(0)[..3],"next_cursor":"old"}),
    );
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(&mut app, first);
    let (refresh, _) = take_tool(&mut app, "timeline");
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"project":PROJECT,"name":"log.txt","revision":7}),
    );
    assert!(app.loc.view == View::File);
    app.back();
    assert!(app.loc.view == View::Timeline);
    press(&mut app, KeyCode::Char(']'));
    let (more, args) = take_tool(&mut app, "timeline");
    assert_eq!(args["cursor"], "old");
    app.accept(refresh, Ok(Reply::Data(json!({"items":[]}))));
    app.accept(
        more,
        Ok(Reply::Data(json!({"items":&burst_events(0)[..3]}))),
    );
    assert_eq!(app.rows.len(), 7);
    assert_eq!(app.selected()["event_id"], "E");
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
    press(&mut app, KeyCode::Tab);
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
fn timeline_refresh_more_keeps_selection() {
    let mut app = refreshing_timeline();
    app.next = json!("old");
    let selected = app.selected();
    let events = burst_events(30);
    respond(&mut app, json!({"items":&events[..3],"next_cursor":"more"}));
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.requests.len(), 1);
    respond(&mut app, json!({"items":&events[3..],"next_cursor":"new"}));
    assert_eq!(app.selected(), selected);
    assert_eq!(app.requests.len(), 1, "missing queued page");
    let (id, args) = take_tool(&mut app, "timeline");
    assert_eq!(args["cursor"], "new");
    app.accept(id, Ok(Reply::Data(json!({"items":[]}))));
    assert_eq!(app.selected(), selected);
}

#[test]
fn timeline_refresh_keeps_details_for_event_on_second_page() {
    let mut app = refreshing_timeline();
    app.toggle_timeline_details();
    let selected = app.selected();
    let rows = app.rows.clone();
    app.scroll = 2;
    respond(
        &mut app,
        json!({"items":&burst_events(30)[..3],"next_cursor":"more"}),
    );
    assert_eq!(app.rows, rows);
    assert_eq!(app.scroll, 2);
    assert!(app.next.is_null());
    assert!(app.timeline_details(&selected));
    respond(&mut app, json!({"items":&burst_events(30)[3..]}));
    assert!(app.timeline_details(&selected));
    assert_eq!(app.selected(), selected);
    assert_eq!(app.loc.index, 35);
}

#[test]
fn timeline_refresh_error_restores_valid_selection() {
    let mut app = refreshing_timeline();
    respond(
        &mut app,
        json!({"items":&burst_events(30)[..25],"next_cursor":"more"}),
    );
    app.move_by(15);
    assert_eq!(app.loc.index, 5);
    app.toggle_timeline_details();
    let selected = app.selected();
    let (id, _) = take_tool(&mut app, "timeline");
    app.accept(id, Err(anyhow::anyhow!("read failed")));
    assert_eq!(app.rows.len(), 6);
    assert!(app.loc.index < app.rows.len(), "index {}", app.loc.index);
    assert!(app.timeline_details(&selected));
    render(&mut app, 80, 24);
}

#[test]
fn timeline_second_page_navigation() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let page = |n| json!({"items":&burst_events(n)[..10],"next_cursor":{"after":10}});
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
fn all_tasks_hit_margin() {
    let mut app = ready();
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
        118
    );
}

fn duplicate_link() -> Value {
    json!({"type":"task_link","task_id":"BCN-T-33","link":{"source":"BCN-T-8","target":"BCN-T-33","relation":"duplicate"},"author":{"kind":"owner"},"recorded_at":"2026-12-17T12:00:00Z"})
}

#[test]
fn rail_link_tail() {
    let mut app = ready();
    app.overview.as_mut().unwrap().status["recent"] = json!([duplicate_link()]);
    press(&mut app, KeyCode::Char('1'));
    let screen = render(&mut app, 160, 40).0;
    let row = screen.lines().find(|l| l.contains("BCN-T-33")).unwrap();
    assert!(
        row.contains("BCN-T-33 duplicated by") && row.trim_end().ends_with("..."),
        "{row}"
    );
}

#[test]
fn history_link_peer() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":[duplicate_link()]}}}),
    );
    let screen = render_at(&mut app, 160, 40, "2026-12-17T12:01:00Z".parse().unwrap()).0;
    let row = screen.lines().find(|l| l.contains("BCN-T-33")).unwrap();
    assert!(row.contains("BCN-T-33 duplicated by BCN-T-8"), "{row}");
}

#[test]
fn regression_project_layer_retry() {
    for width in [80, 160] {
        let mut app = ready();
        app.overview.as_mut().unwrap().status["projects"][0]["error"] = json!({"code":"project_unavailable","message":"Cannot read Alpha.","fix":"Restore access."});
        app.toggle_projects(width);
        let screen = render(&mut app, width, 24).0;
        assert!(
            screen.lines().last().unwrap().contains("r retry"),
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

#[test]
fn regression_answer_with_no_space() {
    let mut app = compact_card(&"Z".repeat(45));
    app.deferred = Some("Changed while editing\nReview changes".into());
    let screen = render(&mut app, 60, 14).0;
    assert!(
        !screen.lines().last().unwrap().contains("ZZ"),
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
fn regression_shorter_work_column() {
    let mut app = ready();
    let mut row = app.selected();
    row["desc"] = json!("Lamp\n".repeat(70));
    app.open().unwrap();
    let mut events = vec![json!({"type":"import","desc":"Earlier"}); 40];
    events.push(json!({"type":"import","desc":"Oldest entry"}));
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":events}}}),
    );
    render(&mut app, 160, 40);
    for _ in 0..41 {
        press(&mut app, KeyCode::Down);
        render(&mut app, 160, 40);
    }
    let screen = render(&mut app, 160, 40).0;
    assert!(screen.contains("Oldest entry"));
    assert!(
        screen
            .lines()
            .any(|l| l.contains("History") && l.contains("i details")),
        "{screen}"
    );
}

#[test]
fn regression_displaced_move() {
    let mut app = refreshing_timeline();
    app.select_row(2);
    let events = burst_events(1);
    respond(&mut app, json!({"items":&events[..3],"next_cursor":"next"}));
    press(&mut app, KeyCode::Down);
    respond(&mut app, json!({"items":&events[3..]}));
    assert_eq!(app.selected()["event_id"], "-3");
}

#[test]
fn regression_open_before_first_refresh_page() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    let first = json!({"items":[{"project":PROJECT,"id":"Q1","type":"decision","resolution":"open"}],"next_cursor":"more"});
    let decision = json!({"project":PROJECT,"id":"Q2","type":"decision","resolution":"open"});
    let second = json!({"items":[decision]});
    respond(&mut app, first.clone());
    press(&mut app, KeyCode::Char(']'));
    respond(&mut app, second.clone());
    app.select_row(1);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    let (refresh, _) = app.requests.pop().unwrap();
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.loc.owner["id"], "Q2");
    respond(&mut app, decision.clone());
    press(&mut app, KeyCode::Esc);
    respond(&mut app, first.clone());
    assert_eq!(app.requests.len(), 1, "missing second page on return");
    respond(&mut app, second);
    app.accept(refresh, Ok(Reply::Data(first)));
    assert_eq!(app.selected(), decision);
}

#[test]
fn regression_stale_refresh_waits_for_tick() {
    let mut app = refreshing_timeline();
    let rows = app.rows.clone();
    for attempt in 0..4 {
        app.refresh_if_changed();
        assert_eq!(app.requests.len(), 1);
        respond(
            &mut app,
            json!({"items":&burst_events(1)[..3],"next_cursor":"next"}),
        );
        let (id, _) = take_tool(&mut app, "timeline");
        if attempt == 3 {
            page_change(&mut app, 31);
            assert!(app.requests.is_empty());
        }
        app.accept(id, Err(service_failure("cursor_stale", "History changed")));
        assert_eq!(app.rows.len(), rows.len(), "stale refresh cleared Timeline");
        assert_eq!(app.rows, rows);
        assert!(!app.error, "{}", app.status);
        if attempt < 3 {
            assert!(app.requests.is_empty(), "same-turn stale retry");
            app.refresh_if_changed();
            assert!(app.requests.is_empty());
            app.idle_tick();
        }
    }
    app.refresh_if_changed();
    burst_overview(&mut app, 31);
    burst_list(&mut app, 31);
    assert_eq!(app.rows, burst_events(31));
    app.refresh_if_changed();
    assert!(app.requests.is_empty());
}

#[test]
fn stale_explicit_retry_reports_second_failure() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    for page in burst_events(0).chunks(3).take(2) {
        respond(&mut app, json!({"items":page,"next_cursor":"more"}));
        press(&mut app, KeyCode::Char(']'));
    }
    let (id, _) = take_tool(&mut app, "timeline");
    app.accept(id, Err(anyhow::anyhow!("Read failed")));
    check_read_retry(&mut app);
    burst_overview(&mut app, 31);
    for _ in 0..2 {
        respond(
            &mut app,
            json!({"items":&burst_events(1)[..3],"next_cursor":"next"}),
        );
        let (id, _) = take_tool(&mut app, "timeline");
        app.accept(id, Err(service_failure("cursor_stale", "History changed")));
    }
    assert!(app.error && app.status.contains("History changed"));
    assert!(app.requests.is_empty());
}

#[test]
fn regression_failed_second_page_preserves_move() {
    let mut app = refreshing_timeline();
    app.select_row(2);
    let rows = app.rows.clone();
    respond(
        &mut app,
        json!({"items":&burst_events(30)[..25],"next_cursor":"next"}),
    );
    press(&mut app, KeyCode::Up);
    let selected = app.selected();
    let (id, _) = take_tool(&mut app, "timeline");
    app.accept(id, Err(anyhow::anyhow!("read failed")));
    assert_eq!(app.rows, rows);
    assert_eq!(app.selected()["event_id"], selected["event_id"]);
    assert_eq!(app.selected(), rows[1]);
}

#[test]
fn regression_more_after_refresh() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":&burst_events(0)[..3],"next_cursor":"old"}),
    );
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    press(&mut app, KeyCode::Char(']'));
    respond(
        &mut app,
        json!({"items":&burst_events(1)[..3],"next_cursor":"new"}),
    );
    assert_eq!(app.requests.len(), 1, "missing queued page");
    let (id, args) = take_tool(&mut app, "timeline");
    assert_eq!(args["cursor"], "new");
    app.accept(id, Ok(Reply::Data(json!({"items":&burst_events(1)[3..]}))));
    assert_eq!(app.rows, burst_events(1));
}

#[test]
fn timeline_follow_uses_visible_layer_at_swap() {
    for covered in [false, true] {
        let mut app = refreshing_timeline();
        let events = burst_events(1);
        respond(&mut app, json!({"items":&events[..3],"next_cursor":"next"}));
        press(&mut app, KeyCode::Home);
        assert_eq!(app.selected()["event_id"], "0");
        if covered {
            app.toggle_projects(80);
        }
        respond(&mut app, json!({"items":&events[3..]}));
        assert_eq!(app.selected()["event_id"], if covered { "0" } else { "1" });
    }
}

#[test]
fn stale_refresh_discards_first_attempt() {
    let mut app = refreshing_timeline();
    let selected = app.selected();
    respond(
        &mut app,
        json!({"items":&burst_events(30)[..3],"next_cursor":"old"}),
    );
    let (id, _) = take_tool(&mut app, "timeline");
    app.accept(id, Err(service_failure("cursor_stale", "History changed")));
    app.idle_tick();
    app.refresh_if_changed();
    let (id, args) = take_tool(&mut app, "timeline");
    assert!(args.get("cursor").is_none());
    let events = burst_events(1);
    app.accept(
        id,
        Ok(Reply::Data(
            json!({"items":&events[..3],"next_cursor":"new"}),
        )),
    );
    let (id, args) = take_tool(&mut app, "timeline");
    assert_eq!(args["cursor"], "new");
    app.accept(id, Ok(Reply::Data(json!({"items":&events[3..]}))));
    assert_eq!(app.rows, events);
    assert_eq!(app.selected(), selected);
}

#[test]
fn closing_returned_task_restarts_list_reload() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('4'));
    let tasks = json!({"items":[burst_task(1)]});
    respond(&mut app, tasks.clone());
    press(&mut app, KeyCode::Enter);
    burst_inspector(&mut app, 1);
    let question = json!({"project":PROJECT,"id":"Q1","type":"decision","resolution":"open"});
    app.inspector_action(app::InspectorAction::Decision(question.clone()))
        .unwrap();
    respond(&mut app, question);
    press(&mut app, KeyCode::Esc);
    assert!(app.inspector.is_some());
    let (old, _) = app.requests.pop().unwrap();
    press(&mut app, KeyCode::Esc);
    app.accept(old, Ok(Reply::Data(json!({"items":[]}))));
    app.refresh_if_changed();
    assert_eq!(app.requests.len(), 1, "{}", app.status);
    respond(&mut app, tasks);
    assert_eq!(app.selected()["id"], "T1");
}

#[test]
fn timeline_retries_refresh_discarded_while_reading_file() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[{"event_id":"E","type":"artifact_add","project":PROJECT,
        "artifact_change":{"name":"log.txt","revision":7}}]}),
    );
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"project":PROJECT,"name":"log.txt","revision":7}),
    );
    assert!(app.loc.view == View::File);
    let updated = json!({"items":burst_events(1)});
    respond(&mut app, updated.clone());
    assert!(app.requests.is_empty());
    press(&mut app, KeyCode::Esc);
    app.refresh_if_changed();
    assert_eq!(app.requests.len(), 1, "stale row {}", app.selected());
    respond(&mut app, updated);
    assert_eq!(app.rows, burst_events(1));
}

fn check_read_retry(app: &mut App) {
    let screen = render(app, 120, 24).0;
    assert!(
        screen.lines().last().unwrap().contains("r retry"),
        "{screen}"
    );
    press(app, KeyCode::Char('r'));
    app.refresh_if_changed();
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::Overview { .. })]
    ));
}

#[test]
fn healthy_browse_lists_refresh_without_retry_hint() {
    for key in ['4', '3', '2'] {
        let mut app = ready();
        press(&mut app, KeyCode::Char(key));
        respond(&mut app, json!({"items":[]}));
        let screen = render(&mut app, 120, 24).0;
        assert!(
            !screen.lines().last().unwrap().contains("r retry"),
            "{screen}"
        );
        press(&mut app, KeyCode::Char('r'));
        app.refresh_if_changed();
        assert!(
            matches!(app.requests.as_slice(), [(_, Query::Overview { .. })]),
            "expected refresh after pressing {key} then r"
        );
    }
}

#[test]
fn browse_read_error_offers_retry() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(anyhow::anyhow!("Cannot read timeline")));
    check_read_retry(&mut app);
}

#[test]
fn projects_overview_error_offers_retry() {
    let mut app = ready();
    app.overview_error = Some("Cannot read overview".into());
    app.toggle_projects(120);
    check_read_retry(&mut app);
}

#[test]
fn empty_filtered_tasks_refresh_selects_first_match() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('4'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('f'));
    press(&mut app, KeyCode::Right);
    control(&mut app, 's');
    assert!(
        matches!(&app.requests.last().unwrap().1, Query::WorkspaceTasks(args) if args["tree_context"] == true)
    );
    respond(&mut app, json!({"items":[]}));
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"T1","context":true},{"project":PROJECT,"id":"T2","parent":"T1","context":false}]}),
    );
    assert_eq!(app.selected()["id"], "T2");
}

#[test]
fn more_during_return_preserves_loading_status() {
    let mut app = written_card(None);
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.status, "Loading…");
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.status, "Loading…");
}

#[test]
fn list_refresh_flag_stays_scoped_to_its_view() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[{"event_id":"E","type":"artifact_add","project":PROJECT,
        "artifact_change":{"name":"log.txt","revision":7}}]}),
    );
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    let (refresh, _) = take_tool(&mut app, "timeline");
    press(&mut app, KeyCode::Char('1'));
    app.accept(refresh, Ok(Reply::Data(json!({"items":burst_events(1)}))));
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0,"blocked":0}}),
        vec![],
    );
    press(&mut app, KeyCode::Char('4'));
    respond(&mut app, json!({"items":[burst_task(1)]}));
    app.refresh_if_changed();
    assert!(app.requests.is_empty(), "spurious refresh on All tasks");

    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[{"event_id":"E","type":"artifact_add","project":PROJECT,
        "artifact_change":{"name":"log.txt","revision":7}}]}),
    );
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"project":PROJECT,"name":"log.txt","revision":7,"task_id":"T1"}),
    );
    assert!(app.loc.view == View::File);
    let updated = json!({"items":burst_events(1)});
    respond(&mut app, updated.clone());
    press(&mut app, KeyCode::Char('o'));
    burst_inspector(&mut app, 1);
    let question = json!({"project":PROJECT,"id":"Q1","type":"decision","resolution":"open"});
    app.inspector_action(app::InspectorAction::Decision(question.clone()))
        .unwrap();
    respond(&mut app, question);
    app.refresh_if_changed();
    assert!(app.requests.is_empty(), "Decision stole Timeline refresh");
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Esc);
    assert!(app.loc.view == View::Timeline);
    app.refresh_if_changed();
    assert_eq!(app.requests.len(), 1, "restored Timeline did not refresh");
    respond(&mut app, updated.clone());
    assert_eq!(app.rows, burst_events(1));

    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[{"event_id":"E","type":"artifact_add","project":PROJECT,
        "artifact_change":{"name":"log.txt","revision":7}}]}),
    );
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"project":PROJECT,"name":"log.txt","revision":7}),
    );
    respond(&mut app, updated.clone());
    app.activate(Command::Navigate(Navigation::WorkspaceTimeline))
        .unwrap();
    respond(&mut app, updated);
    app.refresh_if_changed();
    assert!(app.requests.is_empty(), "direct reload did not clear flag");
}

#[test]
fn retry_hidden_on_detail_views_and_clears_workspace_error() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[{"event_id":"E","type":"artifact_add","project":PROJECT,
        "artifact_change":{"name":"log.txt","revision":7}}]}),
    );
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"project":PROJECT,"name":"log.txt","revision":7}),
    );
    assert!(app.loc.view == View::File);
    app.error("Could not save copy");
    let screen = render(&mut app, 120, 24).0;
    assert!(
        !screen.lines().last().unwrap().contains("r retry"),
        "{screen}"
    );
    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    assert!(app.requests.is_empty(), "File view retried");

    let mut app = written_card(Some("Lamp"));
    press(&mut app, KeyCode::Char('h'));
    respond(
        &mut app,
        json!({"events":[{"event_id":"E1","type":"note","text":"Note","recorded_at":"2026-12-17T12:00:00Z"}]}),
    );
    press(&mut app, KeyCode::Enter);
    assert!(app.loc.view == View::HistoryEvent);
    app.error("Detail error");
    let screen = render(&mut app, 120, 24).0;
    assert!(
        !screen.lines().last().unwrap().contains("r retry"),
        "{screen}"
    );
    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    assert!(app.requests.is_empty(), "HistoryEvent retried");

    let mut app = ready();
    press(&mut app, KeyCode::Char('1'));
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0,"blocked":0}}),
        vec![],
    );
    app.error("Cannot read workspace");
    check_read_retry(&mut app);
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0,"blocked":0}}),
        vec![],
    );
    app.refresh_if_changed();
    assert!(!app.error && app.status.is_empty());
    let screen = render(&mut app, 120, 24).0;
    assert!(
        !screen.lines().last().unwrap().contains("r retry"),
        "{screen}"
    );
    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::Overview { needs_you: true })]
    ));
}

#[test]
fn list_read_error_offers_retry_under_task_and_projects_layers() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('4'));
    let tasks = json!({"items":[burst_task(1)]});
    respond(&mut app, tasks.clone());
    press(&mut app, KeyCode::Enter);
    burst_inspector(&mut app, 1);
    app.activate(Command::Refresh).unwrap();
    app.refresh_if_changed();
    burst_overview(&mut app, 1);
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(anyhow::anyhow!("Cannot read tasks")));
    burst_inspector(&mut app, 1);
    assert_eq!(app.top_layer(), Layer::Task);
    assert!(app.inspector.as_ref().unwrap().error.is_empty());
    assert!(app.error);
    check_read_retry(&mut app);
    burst_overview(&mut app, 2);
    respond(&mut app, tasks);
    burst_inspector(&mut app, 2);
    app.refresh_if_changed();
    assert!(!app.error);
    let screen = render(&mut app, 120, 24).0;
    assert!(
        !screen.lines().last().unwrap().contains("r retry"),
        "{screen}"
    );

    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(anyhow::anyhow!("Cannot read timeline")));
    app.toggle_projects(120);
    assert_eq!(app.top_layer(), Layer::Projects);
    check_read_retry(&mut app);
    burst_overview(&mut app, 1);
    respond(&mut app, json!({"items":burst_events(1)}));
    app.refresh_if_changed();
    assert!(!app.error);
    let screen = render(&mut app, 120, 24).0;
    assert!(
        !screen.lines().last().unwrap().contains("r retry"),
        "{screen}"
    );
}

#[test]
fn more_during_foreground_read_preserves_status_and_request() {
    for key in [
        KeyCode::Char('3'),
        KeyCode::Char('2'),
        KeyCode::Char('4'),
        KeyCode::Char('A'),
    ] {
        let mut app = ready();
        press(&mut app, key);
        assert_eq!(app.status, "Loading…");
        assert_eq!(app.requests.len(), 1);
        let id = app.requests[0].0;
        press(&mut app, KeyCode::Char(']'));
        assert_eq!(app.status, "Loading…", "clobbered status for {key:?}");
        assert_eq!(app.requests.len(), 1, "duplicated request for {key:?}");
        assert_eq!(app.requests[0].0, id, "cancelled request for {key:?}");
    }

    let mut app = ready();
    press(&mut app, KeyCode::Char('t'));
    assert_eq!(app.status, "Loading…");
    let id = app.requests[0].0;
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.status, "Loading…");
    assert_eq!(app.requests.len(), 1);
    assert_eq!(app.requests[0].0, id);

    let mut app = written_card(Some("Lamp"));
    press(&mut app, KeyCode::Char('h'));
    assert_eq!(app.status, "Loading…");
    let id = app.requests[0].0;
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.status, "Loading…");
    assert_eq!(app.requests.len(), 1);
    assert_eq!(app.requests[0].0, id);
    let event =
        |id| json!({"event_id":id,"type":"note","text":id,"recorded_at":"2026-12-17T12:00:00Z"});
    respond(
        &mut app,
        json!({"events":[event("E1")],"next_cursor":"more"}),
    );
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.requests.len(), 1);
    let second = app.requests[0].0;
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.status, "Loading…");
    assert_eq!(app.requests.len(), 1);
    assert_eq!(app.requests[0].0, second);
    respond(&mut app, json!({"events":[event("E2")]}));
    assert_eq!(app.rows.len(), 2);

    for (key, page1, page2) in [
        (
            KeyCode::Char('2'),
            json!({"items":[{"project":PROJECT,"id":"Q1","resolution":"open"}],"next_cursor":"more"}),
            json!({"items":[{"project":PROJECT,"id":"Q2","resolution":"open"}]}),
        ),
        (
            KeyCode::Char('A'),
            json!({"items":[{"project":PROJECT,"name":"a.txt"}],"next_cursor":"more"}),
            json!({"items":[{"project":PROJECT,"name":"b.txt"}]}),
        ),
    ] {
        let mut app = ready();
        press(&mut app, key);
        respond(&mut app, page1);
        press(&mut app, KeyCode::Char(']'));
        assert_eq!(app.requests.len(), 1);
        let second = app.requests[0].0;
        press(&mut app, KeyCode::Char(']'));
        assert_eq!(app.status, "Loading…");
        assert_eq!(app.requests.len(), 1, "duplicated next page for {key:?}");
        assert_eq!(app.requests[0].0, second, "cancelled next page for {key:?}");
        respond(&mut app, page2);
        assert_eq!(app.rows.len(), 2);
    }

    let mut app = ready();
    press(&mut app, KeyCode::Enter);
    let task = json!({"record":{"id":"T1","title":"Beacon","project":PROJECT},"page":{"items":[]}});
    respond(&mut app, task);
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Timeline))
        .unwrap();
    respond(
        &mut app,
        json!({"record":{"id":"T1","title":"Beacon","project":PROJECT},
            "page":{"items":[event("E1")],"next_cursor":"more"}}),
    );
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.requests.len(), 1);
    let second = app.requests[0].0;
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.requests.len(), 1, "duplicated task timeline page");
    assert_eq!(app.requests[0].0, second, "cancelled task timeline page");
    respond(&mut app, json!({"items":[event("E2")]}));
    assert_eq!(app.inspector.as_ref().unwrap().questions.len(), 2);
}

#[test]
fn filtered_all_tasks_missing_selection_picks_first_match() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('4'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('f'));
    press(&mut app, KeyCode::Right);
    control(&mut app, 's');
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('6'));
    press(&mut app, KeyCode::Esc);
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"T1","context":true},{"project":PROJECT,"id":"T2","parent":"T1","context":false}]}),
    );
    assert_eq!(app.selected()["id"], "T2");

    let mut app = ready();
    press(&mut app, KeyCode::Char('4'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('f'));
    press(&mut app, KeyCode::Right);
    control(&mut app, 's');
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"T0","context":false}]}),
    );
    assert_eq!(app.selected()["id"], "T0");
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"T1","context":true},{"project":PROJECT,"id":"T2","parent":"T1","context":false},{"project":PROJECT,"id":"T3","parent":"T1","context":false}]}),
    );
    assert_eq!(app.selected()["id"], "T2");

    app.select_row(2);
    assert_eq!(app.selected()["id"], "T3");
    page_change(&mut app, 2);
    burst_overview(&mut app, 2);
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"T1","context":true},{"project":PROJECT,"id":"T2","parent":"T1","context":false},{"project":PROJECT,"id":"T4","parent":"T1","context":false}]}),
    );
    assert_eq!(app.selected()["id"], "T2");
}

#[test]
fn interrupted_list_waits_for_browse_layer_and_shows_errors() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('4'));
    let tasks = json!({"items":[burst_task(1)]});
    respond(&mut app, tasks);
    press(&mut app, KeyCode::Enter);
    burst_inspector(&mut app, 1);
    let question = json!({"project":PROJECT,"id":"Q1","type":"decision","resolution":"open"});
    app.inspector_action(app::InspectorAction::Decision(question.clone()))
        .unwrap();
    respond(&mut app, question);
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Task);
    let _ = app.requests.pop().unwrap();
    press(&mut app, KeyCode::Char('e'));
    respond_to_edit(&mut app, burst_task(1));
    assert_eq!(app.top_layer(), Layer::Form);
    app.refresh_if_changed();
    assert!(
        !app.busy() && app.requests.is_empty(),
        "restarted under form"
    );
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Task);
    app.refresh_if_changed();
    assert!(
        !app.busy() && app.requests.is_empty(),
        "restarted under task"
    );
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.top_layer(), Layer::Browse);
    app.refresh_if_changed();
    assert_eq!(app.requests.len(), 1);
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(anyhow::anyhow!("Cannot read tasks")));
    assert!(app.error);
    let screen = render(&mut app, 120, 24).0;
    assert!(
        screen.contains("Cannot read tasks") && screen.lines().last().unwrap().contains("r retry"),
        "{screen}"
    );
}

#[test]
fn interrupted_list_reload_keeps_stale_cursor_retry() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let mut events = burst_events(0);
    events[0]["task_id"] = json!("T1");
    respond(&mut app, json!({"items":&events[..3],"next_cursor":"more"}));
    press(&mut app, KeyCode::Char(']'));
    respond(&mut app, json!({"items":&events[3..]}));
    press(&mut app, KeyCode::Enter);
    burst_inspector(&mut app, 1);
    let question = json!({"project":PROJECT,"id":"Q1","type":"decision","resolution":"open"});
    app.inspector_action(app::InspectorAction::Decision(question.clone()))
        .unwrap();
    respond(&mut app, question);
    press(&mut app, KeyCode::Esc);
    respond(&mut app, json!({"items":&events[..3],"next_cursor":"old"}));
    let (page2, _) = take_tool(&mut app, "timeline");
    app.accept(
        page2,
        Err(service_failure("cursor_stale", "History changed")),
    );
    let _ = take_tool(&mut app, "timeline");
    press(&mut app, KeyCode::Esc);
    app.refresh_if_changed();
    respond(
        &mut app,
        json!({"items":&events[..3],"next_cursor":"stale"}),
    );
    let (page2, _) = take_tool(&mut app, "timeline");
    app.accept(
        page2,
        Err(service_failure("cursor_stale", "History changed")),
    );
    assert!(!app.error, "{}", app.status);
    let (retry1, args) = take_tool(&mut app, "timeline");
    assert!(args.get("cursor").is_none());
    app.accept(
        retry1,
        Ok(Reply::Data(
            json!({"items":&events[..3],"next_cursor":"fresh"}),
        )),
    );
    let (retry2, args) = take_tool(&mut app, "timeline");
    assert_eq!(args["cursor"], "fresh");
    app.accept(retry2, Ok(Reply::Data(json!({"items":&events[3..]}))));
    assert!(!app.error);
    assert_eq!(app.rows, events);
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

#[test]
fn card_fitting_context() {
    for mut app in [small_conflict_card(), answered_options(), crowded_card()] {
        app.loc.owner["desc"] = json!("Compare delivery times.");
        app.loc.owner["parent"] = json!("BCN-T-3");
        let screen = render(&mut app, 160, 40).0;
        let footer = screen.lines().last().unwrap().trim();
        assert!(!screen.contains("whole context"), "{screen}");
        if app.loc.owner["resolution"] == "answered" {
            assert_eq!(footer, "h history · o open BCN-T-3 · esc back · ? keys");
        } else {
            assert!(
                footer.starts_with(
                    "enter choose · ↑↓ move · w write an answer · h history · esc back · ? keys"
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
        assert!(screen.lines().last().unwrap().contains("+ whole context"));
        press(&mut app, KeyCode::Char('+'));
        assert!(app.decision_expanded);
    }
}

#[test]
fn card_narrow_asker() {
    let mut app = crowded_card();
    app.loc.owner["id"] = json!("BCN-D-3");
    app.loc.owner["asker"] = json!({"kind":"agent","agent":"tide-reviewer"});
    let screen = render(&mut app, 28, 9).0;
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
        let screen = render(&mut app, 28, 9).0;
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
    let screen = render(&mut app, 60, 9).0;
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
    let screen = render(&mut app, 28, 9).0;
    assert!(
        screen.lines().nth(6).unwrap().trim_end().ends_with('…'),
        "{screen}"
    );
    assert!(
        screen.contains("Your choice: “First”") && screen.contains("Second   chosen +1"),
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
        screen.contains("Your choice: “First”") && screen.contains("chosen"),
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
        first.contains("asked by") && !first.contains('─'),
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
        screen.contains("Options") && screen.contains("chosen") && screen.contains("more options"),
        "{screen}"
    );
}

#[test]
fn all_tasks_background_failure() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('4'));
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"T1","title":"Pier"}]}),
    );
    let rows = app.rows.clone();
    assert!(!rows.is_empty());
    for (generation, code) in [(1, "internal"), (2, "cursor_stale")] {
        page_change(&mut app, generation);
        burst_overview(&mut app, generation);
        let (id, query) = app.requests.pop().unwrap();
        assert!(matches!(query, Query::WorkspaceTasks(_)));
        app.accept(id, Err(service_failure(code, "Read failed")));
        assert_eq!(app.rows, rows);
        assert!(!app.error && app.requests.is_empty(), "{}", app.status);
        app.refresh_if_changed();
        assert!(app.requests.is_empty());
        app.idle_tick();
        app.refresh_if_changed();
        assert!(matches!(
            app.requests.last().unwrap().1,
            Query::WorkspaceTasks(_)
        ));
        respond(
            &mut app,
            json!({"items":[{"project":PROJECT,"id":"T1","title":"Pier"}]}),
        );
    }
}

#[test]
fn stepped_list_failures() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('4'));
    burst_list(&mut app, 0);
    app.open().unwrap();
    burst_inspector(&mut app, 0);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    for generation in 1..=4 {
        let (id, query) = app.requests.pop().unwrap();
        assert!(matches!(query, Query::WorkspaceTasks(_)));
        app.accept(id, Err(anyhow::anyhow!("read failed")));
        app.refresh_if_changed();
        assert!(
            matches!(app.requests.as_slice(), [(_, Query::Task { .. })]),
            "list retry displaced inspector"
        );
        burst_inspector(&mut app, generation);
        for _ in 0..3 {
            app.refresh_if_changed();
            assert!(app.requests.is_empty(), "retry before tick or change");
        }
        page_change(&mut app, generation + 1);
        burst_overview(&mut app, generation + 1);
    }
}

#[test]
fn preview_retry() {
    for all in [true, false] {
        let mut app = ready();
        if all {
            press(&mut app, KeyCode::Char('4'));
            burst_list(&mut app, 0);
        }
        app.request_page_details();
        let (id, query) = app.requests.pop().unwrap();
        assert!(matches!(query, Query::RowPreview { .. }));
        app.accept(id, Err(anyhow::anyhow!("read failed")));
        app.requests.clear();
        assert!(
            render(&mut app, 120, 24).0.contains("r retry"),
            "missing preview retry"
        );
        press(&mut app, KeyCode::Char('r'));
        app.refresh_if_changed();
        app.request_page_details();
        assert!(
            app.requests
                .iter()
                .any(|(_, q)| matches!(q, Query::RowPreview { .. }))
        );
    }
}

#[test]
fn ordinary_background_read_failure() {
    for route in [
        Navigation::WorkspaceTimeline,
        Navigation::WorkspaceDecisions,
        Navigation::History,
        Navigation::ProjectFiles,
    ] {
        let mut app = ready();
        app.loc.owner = app.selected();
        app.activate(Command::Navigate(route)).unwrap();
        if app.loc.view == View::History {
            respond(&mut app, json!({"events":[{"event_id":"1","type":"note"}]}));
        } else {
            burst_list(&mut app, 0);
        }
        let rows = app.rows.clone();
        assert!(!rows.is_empty());
        page_change(&mut app, 1);
        burst_overview(&mut app, 1);
        let (id, _) = app.requests.pop().unwrap();
        app.accept(id, Err(anyhow::anyhow!("read failed")));
        assert_eq!(app.rows, rows);
        assert!(!app.error, "{}", app.status);
        app.refresh_if_changed();
        assert!(app.requests.is_empty());
        app.idle_tick();
        app.refresh_if_changed();
        assert_eq!(app.requests.len(), 1);
    }
}

#[test]
fn more_preserves_error() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let (id, _) = take_tool(&mut app, "timeline");
    app.accept(id, Err(anyhow::anyhow!("read failed")));
    assert!(app.error);
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.status, "read failed");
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
fn answered_after_history() {
    let mut app = answered_options();
    let question = app.loc.owner.clone();
    press(&mut app, KeyCode::Char('h'));
    respond(&mut app, json!({"events":[]}));
    press(&mut app, KeyCode::Esc);
    respond(&mut app, question);
    assert!(render(&mut app, 60, 14).0.contains("Lamp 12   chosen"));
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

#[tokio::test]
async fn idle_tick_during_frequent_events() {
    use tokio::time::{Duration, sleep, timeout};

    let mut next_tick = tokio::time::Instant::now() + IDLE_REDRAW;
    let mut events = 0;
    timeout(Duration::from_millis(1800), async {
        loop {
            tokio::select! {
                tick = wait_for_redraw(&mut next_tick, None) => if tick { break; },
                _ = sleep(Duration::from_millis(100)) => events += 1,
            }
        }
    })
    .await
    .expect("frequent events prevented the idle tick");
    assert!(events > 1);
}

#[test]
fn single_option_row() {
    let mut app = small_conflict_card();
    app.loc.owner["answered_at"] = Value::Null;
    app.loc.owner["reason"] = Value::Null;
    app.loc.owner["answerer"] = json!({"kind":"owner"});
    let screen = render(&mut app, 28, 9).0;
    assert!(
        screen.contains("chosen") && screen.contains("+1"),
        "{screen}"
    );
    app.loc.owner["options"][1] = json!("A long chosen option that needs truncation");
    let screen = render(&mut app, 28, 9).0;
    assert!(screen.contains("chosen +1"), "{screen}");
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
    assert!(screen.contains("Lamp 12   chosen"), "{screen}");
}

#[test]
fn confirm_context_uses_full_width() {
    let mut app = crowded_card();
    app.loc.owner["desc"] = json!("Compare delivery times. More details");
    press(&mut app, KeyCode::Enter);
    let screen = render(&mut app, 28, 9).0;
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
    for height in [9, 40] {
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
                .find_map(|l| l.split_whitespace().next()?.parse::<u16>().ok())
                .unwrap()
        };
        assert!(render(&mut app, 60, 18).0.contains("Lamp 12   chosen"));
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

fn fail_preview(app: &mut App) {
    app.request_page_details();
    let (id, q) = app.requests.pop().unwrap();
    assert!(matches!(q, Query::RowPreview { .. }));
    app.accept(id, Err(anyhow::anyhow!("preview unavailable")));
}

#[test]
fn regression_file_preview() {
    let mut app = selection_views()
        .into_iter()
        .find(|(name, _)| *name == "A")
        .unwrap()
        .1;
    fail_preview(&mut app);
    let screen = render(&mut app, 120, 24).0;
    assert!(
        screen.contains("Could not read the selected row") && screen.contains("r retry"),
        "{screen}"
    );
    press(&mut app, KeyCode::Char('r'));
    assert!(matches!(
        app.requests.last(),
        Some((_, Query::RowPreview { file: true, .. }))
    ));
}

#[test]
fn regression_recovered_preview() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('4'));
    burst_list(&mut app, 0);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(anyhow::anyhow!("list unavailable")));
    fail_preview(&mut app);
    assert!(app.preview_failed());
    app.idle_tick();
    app.refresh_if_changed();
    burst_list(&mut app, 0);
    app.request_page_details();
    assert!(matches!(
        app.requests.last(),
        Some((_, Query::RowPreview { .. }))
    ));
}

fn retry_task_detail(file: bool) {
    let mut app = ready();
    let task = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":task,"page":{"items":[]},"work":{"history":{"events":[{"id":1,"type":"created","revision":42}]}}}),
    );
    if file {
        app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Files))
            .unwrap();
        respond(
            &mut app,
            json!({"record":task,"page":{"items":[{"name":"lamp.pdf","task_id":"T1","source":"linked","revision":7}]}}),
        );
        press(&mut app, KeyCode::Enter);
    } else {
        press(&mut app, KeyCode::Home);
        press(&mut app, KeyCode::Char('i'));
    }
    let expected = |q: &Query| {
        if file {
            matches!(q, Query::FileDetails(_))
        } else {
            matches!(q, Query::History { .. })
        }
    };
    let (id, q) = app.requests.pop().unwrap();
    assert!(expected(&q));
    app.accept(id, Err(anyhow::anyhow!("detail unavailable")));
    assert!(bindings::can_retry(&app));
    press(&mut app, KeyCode::Char('r'));
    assert!(app.requests.iter().any(|(_, q)| expected(q)));
    respond(&mut app, json!({}));
    assert!(!bindings::can_retry(&app));
}
#[test]
fn regression_history_retry() {
    retry_task_detail(false);
}
#[test]
fn regression_file_retry() {
    retry_task_detail(true);
}

fn history_screen(events: Value) -> String {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":events},"links":{"items":[{"source":"T1","target":"T2","relation":"relate"}]}}}),
    );
    render(&mut app, 160, 40).0
}

#[test]
fn regression_history_ages() {
    let screen = history_screen(
        json!([{"type":"flow_pass_finish","key":"one","recorded_at":"1970-01-01T00:00:00Z"},{"type":"flow_pass_finish","key":"two","recorded_at":"1969-12-31T22:00:00Z"}]),
    );
    let columns = screen
        .lines()
        .filter_map(|l| l.find("finished pass").map(|i| l[..i].chars().count()))
        .collect::<Vec<_>>();
    assert_eq!(columns.len(), 2, "{screen}");
    assert_eq!(columns[0], columns[1]);
}

#[test]
fn regression_link_case() {
    let screen = history_screen(json!([]));
    assert!(screen.contains("Relates to T2"), "{screen}");
}

#[test]
fn regression_rail_width() {
    let column = |s: String| {
        s.lines()
            .find_map(|l| l.find("History").map(|i| l[..i].chars().count()))
            .unwrap()
    };
    let short = history_screen(json!([{"type":"created"}]));
    let long = history_screen(
        json!([{"type":"task_link","link":{"source":"T1","target":"T2222222222222222222222222222222222222","relation":"block"}}]),
    );
    assert_eq!(column(short), column(long));
}

#[test]
fn regression_selection_edge() {
    let mut missing = vec![];
    let mut views = selection_views();
    let mut search = ready();
    find(&mut search, "lamp");
    respond(
        &mut search,
        json!({"items":[{"project":PROJECT,"task_id":"T1","task_title":"Lamp","task_status":"planned","field":"description","snippet":"lamp"}]}),
    );
    views.push(("Search", search));
    for (name, mut app) in views {
        if name == "Decision card" {
            continue;
        }
        for width in [80, 120, 160] {
            let (buffer, _) = render_buffer_with_theme(
                &mut app,
                width,
                24,
                jiff::Timestamp::UNIX_EPOCH,
                theme::Theme::Dark,
            );
            for y in 0..24 {
                for x in 0..width - 2 {
                    if buffer[(x, y)].symbol() == "▌"
                        && buffer[(x + 1, y)].bg
                            != buffer[(
                                if name == "2" && width == 160 {
                                    139
                                } else {
                                    width - 1
                                },
                                y,
                            )]
                                .bg
                    {
                        missing.push((name, width));
                    }
                }
            }
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn regression_timeline_margin() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[{"event_id":"E","type":"created","task_id":"T1","title":"X".repeat(100),"recorded_at":"2026-12-17T13:45:00Z","text":"Y".repeat(100)}]}),
    );
    let screen = render(&mut app, 80, 24).0;
    assert!(
        screen.contains("XXX")
            && screen.contains("YYY")
            && screen
                .lines()
                .filter(|l| l.contains("XXX") || l.contains("YYY"))
                .all(|l| l.ends_with(' ')),
        "{screen}"
    );
}

#[test]
fn project_decision_segments_preserve_scope() {
    let mut app = ready();
    app.project(PROJECT.into());
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Tab);
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('v'));
    assert!(app.loc.view == View::Inbox(app::DecisionFilter::Answered));
    respond(&mut app, json!({"items":[]}));
    assert_eq!(app.loc.project.as_deref(), Some(PROJECT));
    let screen = render(&mut app, 120, 40).0;
    assert!(screen.lines().last().unwrap().contains("next segment"));
    key(
        &mut app,
        KeyEvent::new(KeyCode::Char('V'), KeyModifiers::SHIFT),
        120,
    )
    .unwrap();
    assert!(app.loc.view == View::Inbox(app::DecisionFilter::Open));
    press(&mut app, KeyCode::Char('?'));
    assert!(
        render(&mut app, 120, 40)
            .0
            .contains("next segment / previous (project)")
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
fn note_and_description_follow_the_cursor() {
    let mut description = ready();
    press(&mut description, KeyCode::Char('N'));
    press(&mut description, KeyCode::Tab);
    press(&mut description, KeyCode::Tab);
    let mut note = ready();
    let record = note.selected();
    note.open().unwrap();
    respond(&mut note, json!({"record":record,"page":{"items":[]}}));
    note.write_on_task(form::TaskWrite::Note).unwrap();
    respond_to_task_write(
        &mut note,
        form::TaskWrite::Note,
        TaskWriteDetails {
            record,
            ..Default::default()
        },
    );
    for mut app in [description, note] {
        paste(&mut app, "first\nsecond\nthird\nlast");
        let screen = render(&mut app, 80, 24).0;
        assert!(
            screen.contains("last▏") && !screen.contains("first"),
            "{screen}"
        );
        press(&mut app, KeyCode::Home);
        assert!(render(&mut app, 80, 24).0.contains("▏first"));
    }
}

fn page_row(n: u64) -> Value {
    let mut row = burst_events(n).remove(0);
    row["name"] = json!(format!("file{n}"));
    row["id"] = json!(format!("Q{n}"));
    row
}

fn batch_list(view: View) -> App {
    let mut app = ready();
    app.loc.owner = app.selected();
    app.set_view(view);
    app.load(false);
    assert!(
        matches!(app.requests.last(), Some((_, Query::Operation { args, .. })) if !args.contains_key("cursor"))
    );
    respond(&mut app, json!({"items":[page_row(0)],"next_cursor":"old"}));
    app
}

#[test]
fn paging_pending_overview() {
    for view in [
        View::ProjectFiles,
        View::Timeline,
        View::History,
        View::Inbox(app::DecisionFilter::Open),
        View::Inbox(app::DecisionFilter::Answered),
        View::Inbox(app::DecisionFilter::All),
    ] {
        let mut app = batch_list(view);
        page_change(&mut app, 1);
        app.load(true);
        assert_eq!(app.requests.len(), 1, "sent old cursor during overview");
        burst_overview(&mut app, 1);
        assert!(
            matches!(app.requests.last(), Some((_, Query::Operation { args, .. })) if !args.contains_key("cursor"))
        );
        respond(
            &mut app,
            json!({"items":[page_row(1)],"next_cursor":"fresh"}),
        );
        assert_eq!(app.requests.len(), 1);
        respond(&mut app, json!({"items":[page_row(0)]}));
        assert_eq!(app.rows.len(), 2);
    }
}

#[test]
fn paging_stale_more() {
    for view in [
        View::ProjectFiles,
        View::Timeline,
        View::History,
        View::Inbox(app::DecisionFilter::Answered),
    ] {
        let mut app = batch_list(view);
        app.load(true);
        let (id, _) = app.requests.pop().unwrap();
        app.accept(id, Err(service_failure("cursor_stale", "changed")));
        assert!(!app.error, "stale first attempt");
        assert!(
            matches!(app.requests.last(), Some((_, Query::Operation { args, .. })) if !args.contains_key("cursor"))
        );
        respond(
            &mut app,
            json!({"items":[page_row(1)],"next_cursor":"fresh"}),
        );
        let (id, Query::Operation { args, .. }) = app.requests.pop().expect("missing extra page")
        else {
            panic!()
        };
        assert_eq!(args["cursor"], "fresh");
        app.accept(id, Err(service_failure("cursor_stale", "changed again")));
        assert!(app.error && app.requests.is_empty());
        app.load(true);
        assert!(
            app.requests.iter().all(
                |(_, q)| matches!(q, Query::Operation{args,..} if !args.contains_key("cursor"))
            )
        );
    }
}

#[test]
fn paging_burst_selection() {
    let mut app = refreshing_timeline();
    let selected = app.selected();
    let events = burst_events(4);
    for page in events.chunks(3).take(4) {
        assert_eq!(
            app.requests.len(),
            1,
            "selected event still beyond loaded pages"
        );
        respond(&mut app, json!({"items":page,"next_cursor":"next"}));
    }
    assert_eq!(app.selected(), selected);
    assert!(app.requests.is_empty());
}

#[test]
fn paging_new_marker() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(&mut app, json!({"items":burst_events(30)}));
    app.select_row(34);
    render(&mut app, 120, 20);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(&mut app, json!({"items":burst_events(33)}));
    assert!(render(&mut app, 120, 20).0.contains("↑ 3 new"));
    app.select_row(0);
    assert!(!render(&mut app, 120, 20).0.contains("↑ 3 new"));
    app.select_row(34);
    assert!(!render(&mut app, 120, 20).0.contains("↑ 3 new"));
}

#[test]
fn paging_answer_time() {
    let mut app = batch_list(View::Inbox(app::DecisionFilter::Answered));
    app.load(true);
    respond(&mut app, json!({"items":[]}));
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(
        &mut app,
        json!({"items":[{"id":"A","answered_at":"2026-12-17T12:00:00Z"}],"next_cursor":"next"}),
    );
    respond(
        &mut app,
        json!({"items":[{"id":"B","answered_at":"2026-12-17T12:00:00.001Z"}]}),
    );
    assert_eq!(app.rows[0]["id"], "B");
}

#[test]
fn paging_malformed_replies() {
    for (view, row) in [
        (
            View::AllTasks(app::TaskFilter::Current),
            json!({"project":PROJECT,"id":"T1"}),
        ),
        (View::ProjectFiles, json!({"name":"file"})),
        (View::Inbox(app::DecisionFilter::Open), json!({"id":"Q1"})),
        (View::Timeline, json!({"event_id":"1","type":"note"})),
        (View::History, json!({"event_id":"1","type":"note"})),
    ] {
        for key in row.as_object().unwrap().keys() {
            for invalid in [None, Some(json!([]))] {
                let mut app = ready();
                app.set_view(view.clone());
                app.load(false);
                let mut item = row.clone();
                item.as_object_mut().unwrap().remove(key);
                if let Some(value) = invalid {
                    item[key] = value;
                }
                respond(&mut app, json!({"items":[item]}));
                assert!(app.error, "accepted invalid {key}");
                render(&mut app, 120, 30);
            }
        }
    }
}

#[test]
fn paging_project_order() {
    let app = batch_list(View::Inbox(app::DecisionFilter::Answered));
    let rows = [
        json!({"project":"a"}),
        json!({"project":"b"}),
        json!({"project":"a"}),
    ];
    let indices = app
        .grouped_decisions(&rows)
        .into_iter()
        .flat_map(|(_, indices)| indices)
        .collect::<Vec<_>>();
    assert_eq!(indices, [0, 1, 2]);
}

#[test]
fn paging_invalid_project() {
    let mut app = ready();
    app.set_view(View::AllTasks(app::TaskFilter::Current));
    app.load(false);
    respond(&mut app, json!({"items":[{"id":"T1"}]}));
    assert!(app.error);
}

#[test]
fn paging_log_burst() {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    burst_overview(&mut app, 0);
    app.open().unwrap();
    burst_inspector(&mut app, 0);
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Log))
        .unwrap();
    let events = burst_events(2);
    respond(
        &mut app,
        json!({"record":burst_task(0),"page":{"items":&events[2..5]}}),
    );
    app.inspector.as_mut().unwrap().index = 2;
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(
        &mut app,
        json!({"record":burst_task(2),"page":{"items":&events[..3],"next_cursor":"more"}}),
    );
    assert!(
        matches!(app.requests.last(), Some((_, Query::TaskPage { .. }))),
        "lost selected log entry"
    );
    respond(&mut app, json!({"items":&events[3..]}));
    assert_eq!(app.inspector.as_ref().unwrap().index, 4);
}

#[test]
fn paging_bad_overview() {
    for field in ["projects", "counts"] {
        let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
        let mut status = json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":0}});
        status.as_object_mut().unwrap().remove(field);
        overview_reply(&mut app, status, vec![]);
        render(&mut app, 120, 30);
        assert!(app.overview_error.is_some());
    }
}

#[test]
fn paging_bad_background() {
    let mut app = batch_list(View::ProjectFiles);
    let old = app.rows.clone();
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(&mut app, json!({"items":false}));
    assert_eq!(app.rows, old);
    assert!(!app.error);
}

#[test]
fn paging_history_during_overview() {
    use service::TaskList;
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    burst_overview(&mut app, 0);
    app.open().unwrap();
    let task = |cursor: &str| json!({"record":burst_task(0),"page":{"items":[]},"work":{"history":{"events":[{"id":2,"type":"note"}],"next_cursor":cursor}}});
    respond(&mut app, task("old"));
    page_change(&mut app, 1);
    app.inspector_action(app::InspectorAction::More(TaskList::History, json!("old")))
        .unwrap();
    assert_eq!(app.requests.len(), 1, "sent old task history cursor");
    burst_overview(&mut app, 1);
    respond(&mut app, task("fresh"));
    let (id, Query::TaskPage { cursor, .. }) = app.requests.pop().unwrap() else {
        panic!()
    };
    assert_eq!(cursor, "fresh");
    app.accept(id, Err(service_failure("cursor_stale", "changed")));
    app.refresh_if_changed();
    respond(&mut app, task("restart"));
    let (id, Query::TaskPage { cursor, .. }) = app.requests.pop().unwrap() else {
        panic!()
    };
    assert_eq!(cursor, "restart");
    app.accept(id, Err(service_failure("cursor_stale", "changed again")));
    let task = app.inspector.as_ref().unwrap();
    assert!(task.error.contains("changed again"));
    assert!(task.work["history"]["next_cursor"].is_null());
}

#[test]
fn paging_bad_task_replies() {
    for (tab, row) in [
        (
            app::TaskTab::Timeline,
            json!({"event_id":"1","type":"note"}),
        ),
        (app::TaskTab::Log, json!({"event_id":"1","type":"log"})),
        (app::TaskTab::Files, json!({"name":"note"})),
        (app::TaskTab::Decisions, json!({"id":"Q1"})),
    ] {
        for key in row.as_object().unwrap().keys() {
            let mut app = ready();
            app.open().unwrap();
            burst_inspector(&mut app, 0);
            app.inspector_action(app::InspectorAction::Tab(tab))
                .unwrap();
            let mut invalid = row.clone();
            invalid.as_object_mut().unwrap().remove(key);
            respond(
                &mut app,
                json!({"record":burst_task(0),"page":{"items":[invalid]}}),
            );
            assert!(
                !app.inspector.as_ref().unwrap().error.is_empty(),
                "accepted {tab:?} without {key}"
            );
            render(&mut app, 120, 30);
        }
    }
}

#[test]
fn paging_removed_selection_stays_at_index() {
    let mut app = refreshing_timeline();
    let events = burst_events(30);
    respond(&mut app, json!({"items":&events[..3],"next_cursor":"more"}));
    respond(&mut app, json!({"items":&events[3..6]}));
    assert_eq!(app.loc.index, 5);
    page_change(&mut app, 31);
    burst_overview(&mut app, 31);
    let events = burst_events(31);
    respond(&mut app, json!({"items":&events[..3],"next_cursor":"more"}));
    respond(&mut app, json!({"items":&events[3..8]}));
    assert_eq!(app.loc.index, 5, "followed neighbouring event");
}

#[test]
fn paging_reply_fields() {
    for row in [
        json!({"id":"T1"}),
        json!({"source":"T1","target":"T2","relation":"relate"}),
    ] {
        for key in row.as_object().unwrap().keys() {
            let mut invalid = row.clone();
            invalid.as_object_mut().unwrap().remove(key);
            let mut details = TaskWriteDetails {
                record: burst_task(1),
                ..Default::default()
            };
            if key == "id" {
                assert!(
                    app::validate_reply(Reply::EditLatest(EditLatest {
                        record: invalid.clone(),
                        author: json!({})
                    }))
                    .is_err()
                );
                details.record = invalid;
            } else {
                details.links.push(invalid);
            }
            assert!(
                app::validate_reply(Reply::TaskWriteDetails(details)).is_err(),
                "accepted missing {key}"
            );
        }
    }
    assert!(
        app::validate_reply(Reply::Settings(service::Settings {
            semantic_search: false,
            semantic_fix: None
        }))
        .is_err()
    );
}

#[tokio::test]
async fn paging_bad_candidate() {
    struct Client;
    impl crate::native_client::OperationClient for Client {
        async fn operation(&self, name: &str, _: serde_json::Map<String, Value>) -> Result<Value> {
            Ok(match name {
                "task_show" => burst_task(1),
                "task_list" => json!({"items":[false]}),
                _ => unreachable!(),
            })
        }
    }
    let response = service::task_write_details(
        &Client,
        TaskWriteRequest::Form(form::TaskWrite::Link),
        operations::into_arguments(json!({"project":PROJECT,"task":"T1"})),
        vec![PROJECT.into()],
    )
    .await;
    assert!(response.is_err());
}

#[test]
fn paging_log_marker() {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    burst_overview(&mut app, 0);
    app.open().unwrap();
    burst_inspector(&mut app, 0);
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Log))
        .unwrap();
    let task = |n| json!({"record":burst_task(n),"page":{"items":burst_events(n)}});
    respond(&mut app, task(0));
    app.inspector.as_mut().unwrap().step(11);
    let (_, hits) = render(&mut app, 120, 24);
    assert!(
        !hits
            .iter()
            .any(|(_, h)| matches!(h, Hit::InspectorIndex(0)))
    );
    page_change(&mut app, 2);
    burst_overview(&mut app, 2);
    respond(&mut app, task(2));
    assert!(render(&mut app, 120, 24).0.contains("↑ 2 new"));
    app.inspector.as_mut().unwrap().step(-13);
    assert!(!render(&mut app, 120, 24).0.contains("↑ 2 new"));
}

#[test]
fn paging_recovery_cap() {
    let mut app = refreshing_timeline();
    let events = burst_events(80);
    for row in events.iter().take(2 + app::MAX_SELECTION_PAGES) {
        respond(&mut app, json!({"items":[row],"next_cursor":"more"}));
    }
    assert!(app.requests.is_empty());
    assert_eq!(app.loc.index, 5);
}

#[test]
fn paging_more_when_previous_page_was_last() {
    let mut app = refreshing_timeline();
    assert!(app.next.is_null());
    app.select_row(0);
    app.load(true);
    for page in burst_events(30).chunks(3).take(2) {
        respond(&mut app, json!({"items":page,"next_cursor":"more"}));
    }
    assert_eq!(app.requests.len(), 1, "ignored load more during refresh");
}

#[test]
fn paging_wrong_fields() {
    for (view, row) in [
        (View::History, json!({"type":"note","id":1})),
        (View::ProjectFiles, json!({"name":"note","revision":1})),
        (
            View::Inbox(app::DecisionFilter::Answered),
            json!({"id":"Q1","answered_at":"2026-12-17T12:00:00Z","revision":1}),
        ),
        (
            View::AllTasks(app::TaskFilter::Current),
            json!({"id":"T1","project":PROJECT,"status":"blocked","title":"Task","revision":1}),
        ),
    ] {
        for key in row.as_object().unwrap().keys() {
            let mut app = ready();
            app.set_view(view.clone());
            app.load(false);
            let mut invalid = row.clone();
            invalid[key] = json!([]);
            let field = if view == View::History {
                "events"
            } else {
                "items"
            };
            respond(&mut app, json!({field:[invalid]}));
            assert!(app.error, "accepted invalid {key}");
            render(&mut app, 120, 24);
        }
    }
}

#[test]
fn paging_work_history_marker() {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    burst_overview(&mut app, 0);
    app.open().unwrap();
    let task = |n| json!({"record":burst_task(n),"page":{"items":[]},"work":{"history":{"events":burst_events(n)}}});
    respond(&mut app, task(0));
    let inspector = app.inspector.as_mut().unwrap();
    inspector.work_selected = true;
    inspector.step(12);
    render(&mut app, 120, 24);
    page_change(&mut app, 2);
    burst_overview(&mut app, 2);
    respond(&mut app, task(2));
    assert!(render(&mut app, 120, 24).0.contains("↑ 2 new"));
}

#[test]
fn paging_wrong_task_record() {
    for (key, value) in [
        ("title", json!(true)),
        ("revision", json!("bad")),
        ("status", json!({})),
    ] {
        let mut app = ready();
        app.open().unwrap();
        let mut record = burst_task(1);
        record[key] = value;
        respond(&mut app, json!({"record":record,"page":{"items":[]}}));
        assert!(
            !app.inspector.as_ref().unwrap().error.is_empty(),
            "accepted invalid {key}"
        );
    }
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
    press(&mut app, KeyCode::Char('3'));
    let (id, args) = take_tool(&mut app, op.name);
    assert_eq!(args, json!({"all":true,"limit":25}));
    let page = store
        .call_operation(op, operations::into_arguments(args))
        .await?;
    assert!(page["next_cursor"].is_string());
    let next = page["next_cursor"].clone();
    service::validate_operation(op.name, &page)?;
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
    app.accept(id, Ok(Reply::Data(last)));
    assert!(!app.error && app.next.is_null());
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
            press(&mut app, KeyCode::Char('3'));
            respond(&mut app, page.clone());
            assert!(!app.error);
            assert_eq!(app.rows.is_empty(), empty);
        }
    }
    Ok(())
}

fn refresh_roots(ids: &[&str], cursor: Option<&str>) -> Value {
    let items = ids
        .iter()
        .map(|id| {
            json!({
                "project":PROJECT,"id":id,"parent":null,"type":"task","has_children":false,
                "archived":false,"revision":1,"title":format!("Task {id}"),"status":"planned",
                "desc":"","needs_input":false,"finding_kind":null,"blocking":null,"affected":null,
                "severity":null,"assignee":null,"blocks":[],"blocks_count":0
            })
        })
        .collect::<Vec<_>>();
    json!({"generation":1,"items":items,"next_cursor":cursor})
}

fn refreshing_tree(filter: bool) -> App {
    let mut app = ready();
    if filter {
        app.filter_tree("Task".into());
    } else {
        app.refresh_tree();
    }
    respond(&mut app, refresh_roots(&["A", "B"], Some("old")));
    app.move_by(1);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    app
}

fn refresh_retries(app: &mut App, stale: bool) {
    for tick in 0..4 {
        assert_eq!(app.requests.len(), 1, "tick {tick}");
        let (id, _) = app.requests.pop().unwrap();
        let error = if stale {
            service_failure("cursor_stale", "changed")
        } else {
            anyhow::anyhow!("HTTP 500")
        };
        app.accept(id, Err(error));
        for _ in 0..3 {
            app.refresh_if_changed();
        }
        assert!(app.requests.is_empty(), "retry before tick");
        if let Some(task) = &app.inspector {
            assert!(task.error.is_empty(), "{}", task.error);
        } else {
            assert!(!app.error, "{}", app.status);
        }
        app.idle_tick();
        app.refresh_if_changed();
    }
    assert_eq!(app.requests.len(), 1);
}

fn refreshed_log(index: isize, n: u64) -> App {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    burst_overview(&mut app, 0);
    app.open().unwrap();
    burst_inspector(&mut app, 0);
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Log))
        .unwrap();
    let task =
        |n| json!({"record":burst_task(n),"page":{"items":burst_events(n),"next_cursor":null}});
    respond(&mut app, task(0));
    app.inspector.as_mut().unwrap().step(index);
    render(&mut app, 120, 24);
    page_change(&mut app, n);
    burst_overview(&mut app, n);
    respond(&mut app, task(n));
    app
}

#[test]
fn refresh_log_top() {
    let mut app = refreshed_log(0, 1);
    let (screen, hits) = render(&mut app, 120, 24);
    assert!(
        hits.iter()
            .any(|(_, hit)| matches!(hit, Hit::InspectorIndex(0)))
    );
    assert!(screen.contains("tl 1") && !screen.contains("↑ 1 new"));
}

#[test]
fn refresh_log_hidden_count() {
    for index in [1, 11] {
        for n in [1, 2, 35] {
            let mut app = refreshed_log(index, n);
            let screen = render(&mut app, 120, 24).0;
            assert!(screen.contains(&format!("↑ {n} new")), "{index} {n}");
        }
    }
}

#[test]
fn refresh_tree_preserves_error_until_swap() {
    for filter in [false, true] {
        let mut app = ready();
        if filter {
            app.filter_tree("Task".into());
        } else {
            app.refresh_tree();
        }
        respond(&mut app, refresh_roots(&["A"], Some("old")));
        app.load(true);
        let (id, _) = take_tool(&mut app, "task_list");
        app.accept(id, Err(anyhow::anyhow!("read failed")));
        let status = app.status.clone();
        assert!(app.error && status.contains("read failed"));
        page_change(&mut app, 1);
        burst_overview(&mut app, 1);
        for attempt in 0..2 {
            respond(&mut app, refresh_roots(&["A"], Some("fresh")));
            assert!(
                app.error && app.status == status,
                "before swap {}",
                app.status
            );
            let (id, _) = take_tool(&mut app, "task_list");
            if attempt == 0 {
                app.accept(id, Err(anyhow::anyhow!("background failure")));
                assert!(app.error && app.status == status);
                assert!(render(&mut app, 120, 24).0.contains("r retry"));
                app.idle_tick();
                app.refresh_if_changed();
            } else {
                app.accept(id, Ok(Reply::Data(refresh_roots(&["B"], None))));
                assert!(!app.error && app.status.is_empty());
            }
        }
    }
}

#[test]
fn refresh_tree_after_initial_child_failure() {
    let mut app = App::new(PROJECT.into(), true, jiff::tz::TimeZone::UTC);
    burst_overview(&mut app, 0);
    let mut roots = refresh_roots(&["A"], Some("next"));
    roots["items"][0]["has_children"] = true.into();
    respond(&mut app, roots.clone());
    let (id, _) = take_tool(&mut app, "task_list");
    app.accept(id, Err(anyhow::anyhow!("child failed")));
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(&mut app, roots);
    assert!(app.error && app.status.contains("child failed"));
    respond(&mut app, refresh_roots(&[], None));
    assert!(!app.error && app.requests.is_empty());
}

#[test]
fn refresh_tree_unavailable_at_swap() {
    let mut app = refreshing_tree(false);
    let mut roots = refresh_roots(&["X", "A"], Some("fresh"));
    roots["unavailable"] = json!([{"project":PROJECT,"error":"read failed"}]);
    respond(&mut app, roots);
    assert!(app.status.is_empty(), "{}", app.status);
    respond(&mut app, refresh_roots(&["B"], None));
    assert!(app.status.contains("1 unavailable"));
}

#[test]
fn refresh_tree_requested_more_failure() {
    for filter in [false, true] {
        let mut app = refreshing_tree(filter);
        press(&mut app, KeyCode::Char(']'));
        let (id, _) = take_tool(&mut app, "task_list");
        app.accept(id, Err(anyhow::anyhow!("more failed")));
        assert!(app.error && app.status.contains("more failed"));
    }
}

#[test]
fn refresh_tree_recovery_does_not_raise_demand() {
    for filter in [false, true] {
        let mut app = refreshing_tree(filter);
        respond(&mut app, refresh_roots(&["X", "A"], Some("fresh")));
        respond(&mut app, refresh_roots(&["B", "C"], Some("next")));
        assert_eq!(app.selected()["id"], "B");
        page_change(&mut app, 2);
        burst_overview(&mut app, 2);
        respond(&mut app, refresh_roots(&["A", "B"], Some("again")));
        assert!(app.requests.is_empty(), "redundant recovery page");
        assert_eq!(app.selected()["id"], "B");
    }
}

#[test]
fn refresh_tree_recovery_limit_does_not_grow() {
    for filter in [false, true] {
        let mut app = refreshing_tree(filter);
        for generation in 1..=2 {
            if generation == 2 {
                page_change(&mut app, generation);
                burst_overview(&mut app, generation);
            }
            for page in 0..=app::MAX_SELECTION_PAGES {
                let id = format!("T{generation}-{page}");
                respond(&mut app, refresh_roots(&[&id], Some(&id)));
            }
            assert!(app.requests.is_empty(), "generation {generation}");
        }
    }
}

#[test]
fn refresh_task_stale_already_queued() {
    let mut app = ready();
    let data = work_reply();
    app.rows[0] = data["record"].clone();
    app.open().unwrap();
    app.queue_current_task_for_test();
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(service_failure("cursor_stale", "changed")));
    app.refresh_if_changed();
    respond(&mut app, data);
    app.refresh_if_changed();
    assert!(app.requests.is_empty(), "duplicate task restart");
}

#[test]
fn buffered_tree_failure() {
    let mut app = refreshing_tree(false);
    let old = app.rows.clone();
    refresh_retries(&mut app, false);
    assert_eq!(app.rows, old);
}

#[test]
fn buffered_tree_stale_continuation() {
    let mut app = refreshing_tree(false);
    respond(&mut app, refresh_roots(&["X", "A"], Some("fresh")));
    let (id, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], "fresh");
    app.accept(id, Err(service_failure("cursor_stale", "changed")));
    assert!(app.requests.is_empty() && !app.error);
    assert_eq!(app.selected()["id"], "B");
    app.idle_tick();
    app.refresh_if_changed();
    refresh_retries(&mut app, true);
    respond(&mut app, refresh_roots(&["X", "A"], Some("again")));
    respond(&mut app, refresh_roots(&["B", "C"], None));
    assert_eq!(app.selected()["id"], "B");
}

#[test]
fn buffered_tree_filter_more() {
    let mut app = refreshing_tree(true);
    let before = app.rows.clone();
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.requests.len(), 1);
    respond(&mut app, refresh_roots(&["X", "A"], Some("fresh")));
    assert_eq!(app.rows, before);
    let (id, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], "fresh");
    app.accept(id, Ok(Reply::Data(refresh_roots(&["B", "C"], None))));
    assert_eq!(app.selected()["id"], "B");
}

#[test]
fn buffered_tree_superseded() {
    let mut app = refreshing_tree(false);
    let (old, _) = take_tool(&mut app, "task_list");
    app.refresh_tree();
    let (new, _) = take_tool(&mut app, "task_list");
    let mut page = refresh_roots(&["B"], None);
    page["items"][0]["has_children"] = true.into();
    app.accept(new, Ok(Reply::Data(page)));
    app.accept(old, Err(anyhow::anyhow!("late")));
    respond(&mut app, refresh_roots(&[], None));
    app.refresh_if_changed();
    assert!(app.requests.is_empty());
    assert_eq!(app.selected()["id"], "B");
}

#[test]
fn buffered_tree_diagnostic() {
    let mut app = ready();
    app.refresh_tree();
    let (id, _) = take_tool(&mut app, "task_list");
    app.accept(id, Err(anyhow::anyhow!("read failed")));
    app.load(true);
    assert!(
        app.error && app.status.contains("read failed"),
        "{}",
        app.status
    );
}

#[test]
fn buffered_tree_segment() {
    let mut app = ready();
    app.refresh_tree();
    respond(&mut app, refresh_roots(&["A", "B"], None));
    app.move_by(1);
    app.activate(Command::Navigate(Navigation::Tasks(app::TaskFilter::All)))
        .unwrap();
    respond(&mut app, refresh_roots(&["C", "D"], None));
    app.project(PROJECT.into());
    respond(&mut app, refresh_roots(&["X", "A", "B"], None));
    assert_eq!(app.selected()["id"], "B");
}

#[test]
fn buffered_tree_position() {
    let mut app = ready();
    app.refresh_tree();
    let mut roots = refresh_roots(&["A", "B"], None);
    roots["items"][1]["has_children"] = true.into();
    let mut children = refresh_roots(&["C"], None);
    children["items"][0]["parent"] = "B".into();
    children["items"][0]["type"] = "sub_task".into();
    respond(&mut app, roots.clone());
    respond(&mut app, children.clone());
    app.move_by(2);
    app.scroll = 1;
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    roots["items"]
        .as_array_mut()
        .unwrap()
        .insert(0, refresh_roots(&["X"], None)["items"][0].take());
    respond(&mut app, roots);
    assert_eq!(app.rows[0]["id"], "A");
    respond(&mut app, children);
    assert_eq!(app.selected()["id"], "C");
    assert_eq!(app.rows[2]["expanded"], true);
    assert_eq!(app.scroll, 2);
}

fn work_reply() -> Value {
    let tmp = tempfile::tempdir().unwrap();
    let ledger = crate::ledger::Ledger::open(tmp.path().join("home")).unwrap();
    let dir = tmp.path().join("project");
    std::fs::create_dir(&dir).unwrap();
    let project = ledger.register(dir.to_str().unwrap()).unwrap();
    let call = |op, args: Value| ledger.native_call(&project, op, &args).unwrap();
    let id = call(
        "task_add",
        json!({"type":"task","title":"Task","author":{"kind":"owner"}}),
    )["id"]
        .take();
    let read = |op| call(op, json!({"task":id}));
    let data = json!({"record":read("task_show"),"flow":read("flow_status"),
        "page":call("task_decisions",json!({"task":id,"state":"open"})),
        "work":{"history":read("task_history"),"links":read("task_links"),
        "children":call("task_list",json!({"parent":id}))}});
    serde_json::from_str(&data.to_string().replace(&project, PROJECT)).unwrap()
}

fn refreshing_work() -> (App, Value) {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    burst_overview(&mut app, 0);
    let mut data = work_reply();
    data["work"]["history"]["next_cursor"] = "old".into();
    app.rows[0] = data["record"].clone();
    app.open().unwrap();
    respond(&mut app, data.clone());
    assert!(app.inspector.as_ref().unwrap().loaded);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    (app, data)
}

#[test]
fn buffered_task_failure() {
    let (mut app, data) = refreshing_work();
    refresh_retries(&mut app, false);
    let i = app.inspector.unwrap();
    assert_eq!(i.record, data["record"]);
    assert_eq!(i.work, data["work"]);
}

#[test]
fn buffered_task_stale() {
    let (mut app, _) = refreshing_work();
    refresh_retries(&mut app, true);
}

#[test]
fn buffered_task_superseded() {
    let (mut app, data) = refreshing_work();
    let (old, _) = app.requests.pop().unwrap();
    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    assert_eq!(app.requests.len(), 1);
    burst_overview(&mut app, 2);
    respond(&mut app, data.clone());
    app.accept(old, Err(anyhow::anyhow!("late")));
    app.refresh_if_changed();
    assert!(app.requests.is_empty());
    assert!(app.inspector.unwrap().error.is_empty());
}

#[test]
fn buffered_task_more_atomic() {
    let (mut app, old) = refreshing_work();
    press(&mut app, KeyCode::Char(']'));
    let mut data = old.clone();
    data["record"]["title"] = "Updated".into();
    data["record"]["counts"]["logs"] = 1.into();
    let mut event = data["work"]["history"]["events"][0].clone();
    event["id"] = 100.into();
    data["work"]["history"]["events"] = json!([event]);
    data["work"]["history"]["next_cursor"] = "fresh".into();
    respond(&mut app, data.clone());
    let i = app.inspector.as_ref().unwrap();
    assert_eq!(i.record, old["record"]);
    assert_eq!(i.work, old["work"]);
    let (id, Query::TaskPage { cursor, .. }) = app.requests.pop().unwrap() else {
        panic!()
    };
    assert_eq!(cursor, "fresh");
    let mut tail = old["work"]["history"].clone();
    tail["next_cursor"] = Value::Null;
    app.accept(id, Ok(Reply::Data(tail)));
    let i = app.inspector.unwrap();
    assert_eq!(i.record, data["record"]);
    assert_eq!(i.work["history"]["events"][0], event);
    assert_eq!(
        i.work["history"]["events"][1],
        old["work"]["history"]["events"][0]
    );
}

#[test]
fn buffered_task_position() {
    let (mut app, mut data) = refreshing_work();
    let mut event = data["work"]["history"]["events"][0].clone();
    let events = (1..=30)
        .rev()
        .map(|id| {
            event["id"] = id.into();
            event.clone()
        })
        .collect::<Vec<_>>();
    data["work"]["history"]["events"] = json!(events);
    respond(&mut app, data.clone());
    let i = app.inspector.as_mut().unwrap();
    i.work_selected = true;
    i.step(18);
    let first = |app: &mut App| {
        render(app, 120, 24)
            .1
            .into_iter()
            .find_map(|(_, hit)| match hit {
                Hit::InspectorIndex(index) => Some(index),
                _ => None,
            })
            .unwrap()
    };
    let before = first(&mut app);
    let selected = app.inspector.as_ref().unwrap().index;
    assert!(before > 0);
    page_change(&mut app, 2);
    burst_overview(&mut app, 2);
    event["id"] = 31.into();
    data["work"]["history"]["events"]
        .as_array_mut()
        .unwrap()
        .insert(0, event);
    respond(&mut app, data);
    assert_eq!(app.inspector.as_ref().unwrap().index, selected + 1);
    assert_eq!(first(&mut app), before + 1);
}

#[test]
fn buffered_task_incomplete() {
    for path in [
        "/record/status",
        "/record/counts",
        "/work/history",
        "/page",
        "/flow",
    ] {
        let (mut app, old) = refreshing_work();
        let mut data = old.clone();
        data["record"]["title"] = "Incomplete".into();
        *data.pointer_mut(path).unwrap() = Value::Null;
        respond(&mut app, data);
        let task = app.inspector.unwrap();
        assert!(task.error.is_empty());
        assert_eq!(task.record["title"], old["record"]["title"], "{path}");
        assert_eq!(task.work, old["work"]);
    }
}

#[test]
fn buffered_task_open_stale_once() {
    let mut app = ready();
    app.open().unwrap();
    for n in 0..2 {
        let (id, Query::Task { .. }) = app.requests.pop().expect("missing restart") else {
            panic!()
        };
        app.accept(id, Err(service_failure("cursor_stale", "changed")));
        app.refresh_if_changed();
        assert_eq!(app.inspector.as_ref().unwrap().error.is_empty(), n == 0);
    }
    assert!(app.requests.is_empty());
}

#[test]
fn buffered_tree_foreground_stale_once() {
    let mut app = ready();
    app.refresh_tree();
    let data = refresh_roots(&["A"], Some("cursor"));
    respond(&mut app, data.clone());
    app.load(true);
    refuse_page(&mut app);
    respond(&mut app, data);
    refuse_page(&mut app);
    assert!(app.error && app.requests.is_empty());
}

fn count_refresh_requests(mut app: App) {
    for tick in 0..5 {
        assert_eq!(app.requests.len(), 1, "tick {tick}");
        let (id, _) = app.requests.pop().unwrap();
        app.accept(id, Err(anyhow::anyhow!("HTTP 500")));
        for _ in 0..4 {
            app.refresh_if_changed();
        }
        assert!(app.requests.is_empty());
        app.idle_tick();
        app.refresh_if_changed();
    }
}
#[test]
fn buffered_tree_rate() {
    count_refresh_requests(refreshing_tree(false));
}
#[test]
fn buffered_task_rate() {
    count_refresh_requests(refreshing_work().0);
}

#[test]
fn buffered_tree_viewport() {
    let mut app = ready();
    app.refresh_tree();
    let mut data = refresh_roots(
        &[
            "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N",
        ],
        None,
    );
    respond(&mut app, data.clone());
    app.move_by(11);
    let first = |app: &mut App| {
        render(app, 80, 12)
            .1
            .into_iter()
            .find_map(|(_, hit)| match hit {
                Hit::Open(index) => Some(index),
                _ => None,
            })
            .unwrap()
    };
    let before = first(&mut app);
    assert!(before > 0);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    data["items"]
        .as_array_mut()
        .unwrap()
        .insert(0, refresh_roots(&["X"], None)["items"][0].take());
    respond(&mut app, data);
    assert_eq!(usize::from(app.scroll), before + 1);
    assert_eq!(first(&mut app), before + 1);
}

#[test]
fn buffered_tree_boundary() {
    let mut app = refreshing_tree(false);
    respond(&mut app, refresh_roots(&["X", "A"], Some("next")));
    let (id, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], "next");
    app.accept(id, Ok(Reply::Data(refresh_roots(&["B"], None))));
    assert_eq!(app.selected()["id"], "B");
}

#[test]
fn buffered_filter_after_failed_more() {
    let mut app = refreshing_tree(true);
    app.move_by(1);
    app.open().unwrap();
    assert_eq!(app.requests.len(), 1);
    respond(&mut app, refresh_roots(&["X", "A"], Some("next")));
    refuse_page(&mut app);
    assert!(!app.error && app.requests.len() == 1);
    respond(&mut app, refresh_roots(&["X", "A"], Some("retry")));
    respond(&mut app, refresh_roots(&["B"], None));
    assert_eq!(app.rows.len(), 3);
}

#[test]
fn buffered_tree_overview_more() {
    let mut app = ready();
    app.refresh_tree();
    respond(&mut app, refresh_roots(&["A", "B"], Some("old")));
    page_change(&mut app, 1);
    app.load(true);
    assert_eq!(app.requests.len(), 1);
    burst_overview(&mut app, 1);
    respond(&mut app, refresh_roots(&["A", "B"], Some("fresh")));
    let (id, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["cursor"], "fresh");
    app.accept(id, Ok(Reply::Data(refresh_roots(&["C"], None))));
    assert_eq!(app.rows.len(), 3);
}

#[test]
fn buffered_task_background_recovery_failure() {
    let (mut app, old) = refreshing_work();
    let i = app.inspector.as_mut().unwrap();
    i.work_selected = true;
    let mut data = old.clone();
    data["record"]["title"] = "Updated".into();
    data["work"]["history"]["events"][0]["id"] = 100.into();
    data["work"]["history"]["next_cursor"] = "new".into();
    respond(&mut app, data);
    let (id, Query::TaskPage { cursor, .. }) = app.requests.pop().expect("identity recovery")
    else {
        panic!()
    };
    assert_eq!(cursor, "new");
    app.accept(id, Err(service_failure("cursor_stale", "changed")));
    app.refresh_if_changed();
    let i = app.inspector.as_ref().unwrap();
    assert_eq!(i.record, old["record"]);
    assert_eq!(i.work, old["work"]);
    assert!(i.error.is_empty() && app.requests.is_empty());
    app.idle_tick();
    app.refresh_if_changed();
    assert_eq!(app.requests.len(), 1);
}

#[test]
fn project_shift_tab_reverses_tab() {
    let mut app = ready();
    for index in [1, 2, 3, 0, 3, 2, 1, 0] {
        let code = if (app.project_tab().unwrap() + 1) % 4 == index {
            KeyCode::Tab
        } else {
            KeyCode::BackTab
        };
        press(&mut app, code);
        assert_eq!(app.project_tab(), Some(index));
        respond(&mut app, json!({"items":[],"next_cursor":null}));
    }
}

#[test]
fn project_segments_and_workspace_segments() {
    for project in [true, false] {
        let mut app = ready();
        if !project {
            press(&mut app, KeyCode::Char('4'));
            respond(&mut app, json!({"items":[]}));
        }
        let next = if project {
            KeyCode::Char('v')
        } else {
            KeyCode::Tab
        };
        let prev = if project {
            KeyCode::Char('V')
        } else {
            KeyCode::BackTab
        };
        for (key, index) in [
            (next, 1),
            (next, 2),
            (next, 0),
            (prev, 2),
            (prev, 1),
            (prev, 0),
        ] {
            press(&mut app, key);
            let f = app::TASK_SEGMENTS[index].1;
            assert!(
                app.loc.view
                    == if project {
                        View::Tree(f)
                    } else {
                        View::AllTasks(f)
                    }
            );
            respond(&mut app, json!({"items":[]}));
        }
        press(
            &mut app,
            if project {
                KeyCode::Tab
            } else {
                KeyCode::Char('2')
            },
        );
        for (key, index) in [
            (next, 1),
            (next, 2),
            (next, 0),
            (prev, 2),
            (prev, 1),
            (prev, 0),
        ] {
            respond(&mut app, json!({"items":[]}));
            let text = render(&mut app, 120, 40).0;
            assert!(text.contains(if project {
                "v next segment"
            } else {
                "tab next segment"
            }));
            press(&mut app, key);
            assert!(app.loc.view == View::Inbox(app::DECISION_SEGMENTS[index].1));
        }
    }
}

#[test]
fn overlay_edges() {
    for theme in [
        theme::Theme::Terminal,
        theme::Theme::Light,
        theme::Theme::Dark,
    ] {
        for (w, h) in [(28, 9), (80, 24), (120, 40), (160, 40)] {
            let mut app = ready();
            key(&mut app, KeyEvent::from(KeyCode::Char('p')), 80).unwrap();
            let (b, _) =
                render_buffer_with_theme(&mut app, w, h, jiff::Timestamp::UNIX_EPOCH, theme);
            assert_eq!(b[(w.min(32) - 1, 3)].symbol(), "│");
            assert_eq!(
                b[(0, 3)].bg,
                theme
                    .palette()
                    .style(theme::Role::Surface)
                    .bg
                    .unwrap_or_default()
            );
            assert!(
                !b[(0, 3)]
                    .modifier
                    .contains(ratatui::style::Modifier::UNDERLINED)
            );
        }
    }
}

#[test]
fn project_navigation_chrome() {
    let mut app = ready();
    app.project_keys.insert(PROJECT.into(), "Alpha".into());
    let text = render(&mut app, 120, 40).0;
    assert!(text.contains("1 Needs you") && text.contains("6 All projects"));
    assert!(!text.contains("Alpha  Alpha") && !text.contains("Alpha Alpha"));
    let footer = render(&mut app, 80, 24).0;
    assert!(footer.contains("tab next tab") && footer.contains("v next segment"));
}

#[test]
fn terminal_badge() {
    let mut app = ready();
    app.overview.as_mut().unwrap().status["counts"]["open_decisions"] = json!(16);
    let (b, _) = render_buffer(&mut app, 120, 40, jiff::Timestamp::UNIX_EPOCH);
    let badge = b
        .content
        .iter()
        .find(|c| c.fg == ratatui::style::Color::Magenta)
        .unwrap();
    assert!(badge.modifier.contains(ratatui::style::Modifier::BOLD));
    assert!(!badge.modifier.contains(ratatui::style::Modifier::DIM));
    assert_eq!(b[(2, 1)].symbol(), "─");
}

#[test]
fn deep_timeline_refresh_seeks_beyond_loaded_pages() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let events = burst_events(15);
    for (i, row) in events[1..].iter().enumerate() {
        if i > 0 {
            press(&mut app, KeyCode::Char(']'));
        }
        respond(
            &mut app,
            json!({"items":[row],"next_cursor":(i<27).then(||format!("old-{i}"))}),
        );
    }
    app.select_row(27);
    let selected = app.selected();
    page_change(&mut app, 15);
    burst_overview(&mut app, 15);
    for (i, row) in events.iter().take(28).enumerate() {
        respond(
            &mut app,
            json!({"items":[row],"next_cursor":format!("new-{i}")}),
        );
    }
    assert_eq!(
        app.requests.len(),
        1,
        "selected {} instead of {}",
        app.selected()["event_id"],
        selected["event_id"]
    );
    respond(&mut app, json!({"items":[events[28]],"next_cursor":null}));
    assert_eq!(app.selected(), selected);
}

#[test]
fn log_refresh_keeps_selected_line() {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    burst_overview(&mut app, 0);
    app.open().unwrap();
    burst_inspector(&mut app, 0);
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Log))
        .unwrap();
    let task = |items: Vec<Value>| json!({"record":burst_task(0),"page":{"items":items,"next_cursor":null}});
    let mut events = burst_events(0);
    respond(&mut app, task(events.clone()));
    app.inspector.as_mut().unwrap().step(11);
    let line = |app: &mut App, index| {
        render(app, 120, 24).1.into_iter().find_map(|(rect, hit)| {
            matches!(hit, Hit::InspectorIndex(i) if i == index).then_some(rect.y)
        })
    };
    let before = line(&mut app, 11);
    assert!(before.is_some());
    page_change(&mut app, 2);
    burst_overview(&mut app, 2);
    events.insert(10, burst_events(1).remove(0));
    events.insert(0, burst_events(2).remove(0));
    respond(&mut app, task(events));
    assert_eq!(app.inspector.as_ref().unwrap().index, 13);
    assert_eq!(line(&mut app, 13), before);
    assert!(render(&mut app, 120, 24).0.contains("↑ 1 new"));
}

#[test]
fn answered_order_hint_requires_last_page() {
    let mut app = ready();
    press(&mut app, KeyCode::Tab);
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
        let heading = screen
            .lines()
            .find(|line| line.contains("Answered"))
            .unwrap();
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
            render(&mut app, 60, height).0.contains("Lamp 12   chosen"),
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
fn resized_views_keep_hits_inside_the_terminal() {
    let mut views = selection_views();
    let mut filters = ready();
    press(&mut filters, KeyCode::Char('3'));
    respond(&mut filters, json!({"items":[]}));
    press(&mut filters, KeyCode::Char('f'));
    views.push(("timeline filters", filters));
    let mut app = ready();
    review_first_option(&mut app);
    views.push(("confirmation", app));
    let mut app = ready();
    press(&mut app, KeyCode::Char('?'));
    views.push(("keys", app));
    let mut app = ready();
    app.set_view(View::History);
    app.loc.owner = json!({"id":"Q1","title":"Which light?"});
    app.rows = vec![json!({"type":"created","event_id":"E1"})];
    press(&mut app, KeyCode::Char('i'));
    views.push(("history details", app));
    let mut app = ready();
    key(&mut app, KeyEvent::from(KeyCode::Char('p')), 80).unwrap();
    views.push(("picker", app));
    let mut app = ready();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":{"id":"T1","project":PROJECT,"title":"Task"}}),
    );
    press(&mut app, KeyCode::Char('a'));
    views.push(("actions", app));
    let mut app = ready();
    let record = app.selected();
    edit_selected(&mut app);
    respond_to_edit(&mut app, record);
    views.push(("edit", app));
    for (name, mut app) in views {
        for w in [
            28, 29, 32, 40, 79, 80, 99, 100, 109, 110, 120, 139, 140, 150, 160,
        ] {
            for h in [9, 10, 12, 16, 24, 40] {
                let (_, hits) = render(&mut app, w, h);
                for (area, _) in hits {
                    assert!(
                        !area.is_empty() && area.right() <= w && area.bottom() <= h,
                        "{name} {w}x{h} {area:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn shell_roles_and_badge() {
    use ratatui::style::Modifier;
    for theme in THEMES {
        let mut app = ready();
        app.overview.as_mut().unwrap().status["counts"]["open_decisions"] = json!(16);
        for (view, label) in [
            (View::Tree(app::TaskFilter::Current), "Alpha"),
            (View::AllTasks(app::TaskFilter::Current), "All tasks"),
            (View::AllFlows(app::FlowSegment::Active), "All flows"),
            (View::Projects, "All projects"),
        ] {
            app.set_view(view);
            app.rows.clear();
            let (buf, _) =
                render_buffer_with_theme(&mut app, 120, 40, jiff::Timestamp::UNIX_EPOCH, theme);
            let first = buf
                .content
                .chunks(120)
                .skip(1)
                .find_map(|line| {
                    let text = line[..23].iter().map(|c| c.symbol()).collect::<String>();
                    text.find(label).map(|x| &line[x])
                })
                .unwrap();
            assert!(
                first
                    .modifier
                    .contains(Modifier::BOLD | Modifier::UNDERLINED)
            );
            if let Some(accent) = theme.palette().style(theme::Role::Accent).fg {
                assert_eq!(first.fg, accent);
            }
        }
    }
}

#[test]
fn compact_overlay_keeps_selected_item() {
    let mut app = ready();
    key(&mut app, KeyEvent::from(KeyCode::Char('p')), 28).unwrap();
    assert!(render(&mut app, 28, 9).0.contains("▌Alpha"));
}

#[test]
fn branch_counts_and_work_order() {
    for (w, h) in [(80, 24), (120, 40), (160, 40)] {
        let mut app = ready();
        app.open().unwrap();
        let record = json!({"id":"T1","project":PROJECT,"title":"Lamp","branch_counts":{"decisions":3,"open_decisions":2,"artifacts":2},"counts":{"decisions":1,"artifacts":1,"children":2}});
        let decisions = json!([{"id":"Q1","title":"Choose","resolution":"open","parent":"T1"},{"id":"Q2","title":"Review","resolution":"open","parent":"T2"}]);
        respond(
            &mut app,
            json!({"record":record,"page":{"items":decisions},"work":{"children":{"items":[{"id":"T2","title":"Child"}]}}}),
        );
        let text = render(&mut app, w, h).0;
        assert!(
            text.contains("Decisions 3")
                && text.contains("Files 2")
                && text.contains("2 in this branch")
                && text.find("Open decisions").unwrap() < text.find("Subtasks").unwrap(),
            "{text}"
        );
        app.inspector.as_mut().unwrap().next = json!("cursor");
        let text = render(&mut app, w, h).0;
        assert!(text.contains("2 in this branch") && !text.contains("Decisions 3+"));
        app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Decisions))
            .unwrap();
        respond(
            &mut app,
            json!({"record":record,"page":{"items":[decisions[0], decisions[1], {"id":"Q3","title":"Done","resolution":"answered","parent":"T1"}]}}),
        );
        let text = render(&mut app, w, h).0;
        assert!(
            text.contains("Decisions 3") && text.contains("Answered"),
            "{text}"
        );
        app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Files))
            .unwrap();
        respond(
            &mut app,
            json!({"record":record,"page":{"items":[{"name":"child","task_id":"T2","source":"stored"},{"name":"own","task_id":"T1","source":"stored"}]}}),
        );
        let text = render(&mut app, w, h).0;
        assert!(
            text.contains("Decisions 3")
                && text.contains("Files 2")
                && text.contains("2 in this branch · 1 on this task"),
            "{text}"
        );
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
                && frame.contains("Event E1 · revision"),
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
        frame.contains("Revision 2") && !frame.contains("Event —"),
        "{frame}"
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
                .any(|l| l.contains("Parent") && l.contains("Needs input"))
                && screen.lines().any(|l| l.contains("Which light?")
                    && l.contains("? Open")
                    && !l.contains("Needs input")),
            "{screen}"
        );
    }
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
fn overview_resize_keeps_waiting_selection() {
    let mut app = App::new(String::new(), false, jiff::tz::TimeZone::UTC);
    let questions = (0..15)
        .map(|n| json!({"id":format!("Q{n}"),"project":PROJECT,"type":"decision","title":"Which?"}))
        .collect::<Vec<_>>();
    let blocked=(0..3).map(|n|json!({"id":format!("T{n}"),"project":PROJECT,"status":"blocked","title":"Blocked work"})).collect::<Vec<_>>();
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":15,"blocked":3},"decisions_open":questions,"blocked":blocked}),
        vec![json!({"project":PROJECT,"task_id":"W1","state":"waiting","title":"Waiting task"})],
    );
    let frame = render(&mut app, 80, 24).0;
    assert!(
        frame.contains("15 decisions · 1 waiting on a reply · 3 blocked")
            && frame.contains("Waiting task"),
        "{frame}"
    );
    press(&mut app, KeyCode::End);
    for (w, h) in [(120, 40), (80, 24), (160, 40)] {
        let frame = render(&mut app, w, h).0;
        assert_eq!(app.selected()["task_id"], "W1", "{frame}");
        assert!(frame.lines().any(|l| l.contains("▌W1")));
    }
}

#[test]
fn history_wait_key_and_age_alignment() {
    let mut app = ready();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":{"id":"T1","project":PROJECT,"title":"Check"},"work":{"history":{"events":[
 {"type":"flow_await","wait_key":"pilot","reason":"Confirm visibility.","recorded_at":"1970-01-01T00:00:00Z","author":{"kind":"owner"}},
 {"type":"flow_await","wait_key":"pilot","recorded_at":"1969-12-31T23:54:00Z","author":{"agent":"reviewer"}}]}}}),
    );
    let frame = render(&mut app, 120, 40).0;
    assert!(frame.contains("pilot: Confirm visibility."));
    let rows = frame
        .lines()
        .filter(|line| line.contains("waiting for a reply"))
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].find("are waiting"), rows[1].find("is waiting"));
}

#[test]
fn project_rail_names_destinations() {
    let mut app = ready();
    app.overview.as_mut().unwrap().status["decisions_open"] = json!([{"project":PROJECT,"id":"Q1","title":"Which lamp?","parent_title":"The harbour beacon","created_at":"1970-01-01T00:00:00Z"}]);
    app.overview.as_mut().unwrap().flows =
        vec![json!({"task_id":"T1","project":PROJECT,"state":"running","title":"Inspect"})];
    let frame = render(&mut app, 160, 40).0;
    assert!(
        frame.contains("tab Waiting for your answer")
            && frame.contains("5 Flows")
            && frame.contains("Q1 · just now"),
        "{frame}"
    );
}
#[test]
fn single_view_segments_are_reversible() {
    for digit in ['5', '6'] {
        let mut app = ready();
        press(&mut app, KeyCode::Char(digit));
        let initial = app.loc.view.clone();
        press(&mut app, KeyCode::Tab);
        assert!(initial != app.loc.view);
        press(&mut app, KeyCode::BackTab);
        assert!(initial == app.loc.view);
    }
}

#[test]
fn project_columns_share_the_same_right_edge() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('6'));
    app.rows = vec![
        json!({"project":"/work/Alpha","open_decisions":2,"last_activity_at":"1970-01-01T00:00:00Z"}),
        json!({"project":"/work/Beta","open_decisions":0}),
        json!({"project":"/work/Gamma","open_decisions":3}),
    ];
    for w in [80, 120, 160] {
        let screen = render(&mut app, w, 24).0;
        let rows = screen
            .lines()
            .filter(|l| l.contains("/work/"))
            .collect::<Vec<_>>();
        let column = |row: &str, s: &str| row[..row.find(s).unwrap()].chars().count();
        assert_eq!(rows.len(), 3);
        assert_eq!(
            column(rows[0], "2 decisions"),
            column(rows[2], "3 decisions")
        );
        assert_eq!(
            column(rows[0], "last change"),
            column(rows[1], "No changes yet")
        );
        assert_eq!(column(rows[0], "/work/"), column(rows[1], "/work/"));
    }
}
#[test]
fn picker_number_keys_match_sidebar() {
    let mut app = ready();
    key(&mut app, KeyEvent::from(KeyCode::Char('p')), 80).unwrap();
    press(&mut app, KeyCode::Char('5'));
    assert!(matches!(app.loc.view, View::AllFlows(_)));
    assert!(!app.project_popup());
}

#[test]
fn work_down_follows_columns_and_highlights_each_action() {
    let mut app = ready();
    app.open().unwrap();
    let events = (1..=32)
        .map(|n| json!({"type":"flow_pass_finish","key":format!("round-{n}"),"author":{"kind":"owner"}}))
        .collect::<Vec<_>>();
    respond(
        &mut app,
        json!({"record":{"id":"T1","project":PROJECT,"title":"Lamp","desc":"Check light"},
            "page":{"items":[{"id":"Q1","title":"Choose","parent":"T1"}]},
            "work":{"history":{"events":events},
                "children":{"items":[{"id":"T2","title":"Child"}]},
                "links":{"items":[{"source":"T1","target":"T3","relation":"relate","title":"Signal"}]}}}),
    );
    let screen = render(&mut app, 160, 40).0;
    assert!(
        screen.lines().any(|line| line
            .split_once('│')
            .is_some_and(|(_, right)| right.contains("History"))),
        "{screen}"
    );
    for label in ["▌Choose", "▌T2", "▌Relates to T3"] {
        press(&mut app, KeyCode::Down);
        let screen = render(&mut app, 160, 40).0;
        assert!(
            screen.lines().any(|line| line
                .split_once('│')
                .is_some_and(|(left, _)| left.contains(label))),
            "{screen}"
        );
    }
    for n in 1..=32 {
        press(&mut app, KeyCode::Down);
        let screen = render(&mut app, 160, 40).0;
        let selected = screen.lines().find(|line| line.contains('▌')).unwrap();
        assert!(
            selected.contains("│▌You")
                && selected
                    .split('│')
                    .nth(1)
                    .unwrap()
                    .trim_end()
                    .ends_with(&format!("round-{n}")),
            "{screen}"
        );
    }
    press(&mut app, KeyCode::Home);
    assert!(render(&mut app, 160, 40).0.contains("▌Choose"));
    press(&mut app, KeyCode::End);
    assert!(render(&mut app, 160, 40).0.contains("│▌You"));
    press(&mut app, KeyCode::Home);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Char('x'));
    assert!(render(&mut app, 160, 40).0.contains("Remove this link?"));
}

#[test]
fn task_counts_survive_tab_changes() {
    use app::TaskTab::*;
    let mut app = ready();
    app.open().unwrap();
    let record = json!({"id":"T1","project":PROJECT,"title":"Lamp","branch_counts":{"decisions":1,"open_decisions":1,"artifacts":5},"counts":{"artifacts":1,"logs":4}});
    for (tab, page) in [
        (Work, json!({"items":[{"id":"Q1","title":"Choose"}]})),
        (
            Files,
            json!({"items":[{"name":"file","source":"stored"}],"next_cursor":"more"}),
        ),
        (Log, json!({"items":[]})),
        (Flow, json!({"items":[]})),
        (Timeline, json!({"items":[]})),
        (Decisions, json!({"items":[{"id":"Q1","title":"Choose"}]})),
    ] {
        if tab != Work {
            app.inspector_action(app::InspectorAction::Tab(tab))
                .unwrap();
        }
        respond(
            &mut app,
            json!({"record":record,"page":page,"flow":{"state":"running"}}),
        );
        let task = app.inspector.as_ref().unwrap();
        assert_eq!(task.tab, tab);
        assert_eq!(task.tab_label(Decisions), "Decisions 1");
        assert_eq!(task.tab_label(Files), "Files 5");
        assert_eq!(task.tab_label(Log), "Log 4");
        if tab == Files {
            let screen = render(&mut app, 120, 40).0;
            let footer = screen.lines().last().unwrap();
            assert!(
                footer.contains("enter details") && !footer.contains("i details"),
                "{footer}"
            );
        }
    }
}

#[test]
fn filtered_timeline_aligns_controls_and_separates_rows() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('f'));
    select_timeline_notes(&mut app);
    control(&mut app, 's');
    respond(
        &mut app,
        json!({"items":[{"event_id":"note","task_id":"T1","type":"note","text":"Keep this note."}]}),
    );
    let screen = render(&mut app, 120, 40).0;
    let lines: Vec<_> = screen.lines().collect();
    let i = lines.iter().position(|l| l.contains("f change")).unwrap();
    assert_eq!(
        lines[i].find("f change"),
        lines[i - 1].find("Showing"),
        "{screen}"
    );
    assert!(
        lines[i + 1]
            .split('│')
            .next_back()
            .unwrap()
            .trim()
            .is_empty(),
        "{screen}"
    );
}

#[test]
fn narrow_footer_keeps_primary_action_and_modal_escape() {
    let mut app = ready();
    press(&mut app, KeyCode::Tab);
    let question = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Which supplier?",
        "resolution":"open","revision":7,"options":["First","Second"]});
    respond(&mut app, json!({"items":[question]}));
    press(&mut app, KeyCode::Enter);
    respond(&mut app, question);
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.top_layer(), Layer::Review);
    let screen = render(&mut app, 40, 12).0;
    let footer = screen.lines().last().unwrap();
    assert!(
        footer.contains("enter record answer") && footer.contains("esc"),
        "{footer}"
    );
    paste(&mut app, "Fastest delivery");
    press(&mut app, KeyCode::Esc);
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("Discard changes?")
            && screen.contains("Fastest delivery")
            && !screen.contains('▏'),
        "{screen}"
    );
}

#[test]
fn empty_workspace_search_omits_result_actions() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('1'));
    press(&mut app, KeyCode::Char('/'));
    settings(&mut app, true, None);
    let screen = render(&mut app, 120, 40).0;
    let footer = screen.lines().last().unwrap();
    assert!(
        !footer.contains("enter open") && !footer.contains("↑↓ results"),
        "{footer}"
    );
    press(&mut app, KeyCode::Tab);
    let buffer = render_buffer(&mut app, 120, 40, jiff::Timestamp::UNIX_EPOCH).0;
    let screen = render(&mut app, 120, 40).0;
    let (y, line) = screen
        .lines()
        .enumerate()
        .find(|(_, line)| line.contains("All projects") && line.contains("closed hidden"))
        .unwrap();
    let x = line.find("All projects").unwrap();
    assert!(
        !buffer[(x as u16, y as u16)]
            .modifier
            .intersects(ratatui::style::Modifier::UNDERLINED | ratatui::style::Modifier::BOLD)
    );
}

#[test]
fn project_decisions_restore_answered_segment() {
    let mut app = ready();
    for code in [
        KeyCode::Tab,
        KeyCode::Char('v'),
        KeyCode::Tab,
        KeyCode::BackTab,
    ] {
        press(&mut app, code);
        respond(&mut app, json!({"items":[]}));
    }
    assert!(app.loc.view == View::Inbox(app::DecisionFilter::Answered));
}

#[test]
fn work_starts_with_decisions_when_older_notes_exist() {
    let mut app = ready();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":{"id":"T1","title":"Lamp","notes":[{"text":"Earlier"},{"text":"Latest"}]},
        "page":{"items":[{"id":"Q1","title":"Choose"}]}}),
    );
    for width in [80, 120, 160] {
        press(&mut app, KeyCode::Home);
        let screen = render(&mut app, width, 40).0;
        assert!(screen.contains("▌Choose"), "{screen}");
    }
}

#[test]
fn compact_picker_reports_hidden_projects() {
    let mut app = ready();
    app.projects.extend((1..=8).map(|n| format!("/work/P{n}")));
    key(&mut app, KeyEvent::from(KeyCode::Char('p')), 40).unwrap();
    let screen = render(&mut app, 40, 12).0;
    assert!(
        screen
            .lines()
            .any(|line| line.contains("Projects") && line.contains("more")),
        "{screen}"
    );
}

#[test]
fn live_tab_totals() {
    let mut app = ready();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":{"id":"T1","branch_counts":{"decisions":7,"open_decisions":7,"artifacts":8}},"page":{"items":[],"next_cursor":"more"}}),
    );
    let task = app.inspector.as_ref().unwrap();
    assert_eq!(task.tab_label(app::TaskTab::Decisions), "Decisions 7");
    assert_eq!(task.tab_label(app::TaskTab::Files), "Files 8");
}

#[test]
fn live_unchanged_draft() {
    let mut app = written_card(None);
    paste(&mut app, "Green");
    app.retry();
    app.refresh_if_changed();
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":1}}),
        vec![],
    );
    let (id, args) = take_tool(&mut app, "task_show");
    assert_eq!(args, json!({"project":PROJECT,"task":"Q1"}));
    app.accept(id, Ok(Reply::Data(app.loc.owner.clone())));
    assert!(app.requests.is_empty());
    assert_eq!(app.deferred, None);
    for (field, value) in [("title", json!("New wording")), ("revision", json!(8))] {
        app.retry();
        app.refresh_if_changed();
        overview_reply(
            &mut app,
            json!({"projects":[{"project":PROJECT}],"counts":{"open_decisions":1}}),
            vec![],
        );
        let (id, _) = take_tool(&mut app, "task_show");
        let mut latest = app.loc.owner.clone();
        latest[field] = value;
        app.accept(id, Ok(Reply::Data(latest)));
        let (history, _) = take_tool(&mut app, "task_history");
        app.accept(
            history,
            Ok(Reply::Data(json!({"events":[{"author":{"kind":"owner"}}]}))),
        );
        assert_eq!(
            app.deferred.take().as_deref(),
            Some("You changed this task. Your draft is kept.")
        );
    }
}

#[test]
fn live_offline_answer() {
    let mut app = written_card(None);
    paste(&mut app, "Green");
    app.changed(changes::Update::Offline("Disconnected".into()));
    control(&mut app, 's');
    let (id, _) = take_tool(&mut app, "task_answer");
    app.accept(id, Err(service::Unreachable.into()));
    let small = render(&mut app, 28, 9).0;
    assert!(
        small.contains("answer not saved") && small.contains("Green"),
        "{small}"
    );
    for (w, h) in [(120, 40), (80, 24), (80, 16), (80, 12)] {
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
fn live_tree_totals() {
    let mut app = ready();
    app.project(PROJECT.into());
    respond(
        &mut app,
        json!({"items":(1..=46).map(|i|json!({"id":format!("T{i}"),"title":"Item","status":"planned"})).collect::<Vec<_>>()}),
    );
    for (w, h) in [(80, 24), (120, 40)] {
        let s = render(&mut app, w, h).0;
        assert!(s.lines().last().unwrap().contains("46 shown"), "{s}");
    }
}

#[test]
fn live_subtask_link() {
    let mut app = ready();
    let record = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":record,"work":{"children":{"items":[{"id":"T2","title":"Child"}]},"links":{"items":[{"source":"T1","target":"T2","relation":"block"}]}}}),
    );
    let s = render(&mut app, 160, 40).0;
    assert!(s.contains("Subtasks  1") && s.contains("Links  1"), "{s}");
}

#[test]
fn live_form_toast() {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::Timeline))
        .unwrap();
    respond(&mut app, json!({"items":[]}));
    app.toast("Draft discarded");
    press(&mut app, KeyCode::Char('f'));
    let s = render(&mut app, 120, 40).0;
    assert!(s.lines().last().unwrap().contains("ctrl-s"), "{s}");
}

#[test]
fn live_status_advice() {
    use crate::error::{ErrorCode::*, OriError};
    assert!(
        OriError::revision(2, None)
            .fix
            .starts_with("Reload the current data")
    );
    for (code, message, advice) in [
        (
            Conflict,
            "an open decision in the active subtree requires an answer",
            "Answer or close",
        ),
        (Conflict, "task archived", "Restore"),
        (Conflict, "unfinished descendants", "Close the unfinished"),
        (
            InvalidArgument,
            "use task_answer or task_reopen to change question resolution",
            "Answer or reopen",
        ),
        (OpenPasses, "unfinished pass", "Finish"),
        (InvalidTransition, "nonterminal flow", "Close"),
        (
            InvalidArgument,
            "archive and restore require a top-level task",
            "Select",
        ),
        (
            InvalidArgument,
            "choose a disposition of completed, cancelled, or superseded",
            "Choose an archive",
        ),
        (
            InvalidArgument,
            "unknown close disposition",
            "Choose a listed close disposition",
        ),
        (
            InvalidArgument,
            "status must be planned, in-progress, blocked, paused or closed",
            "Choose a listed task status",
        ),
    ] {
        let error = OriError::new(code, message);
        assert!(error.fix.starts_with(advice), "{error}");
    }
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
    assert!(s.contains("enter view event"), "{s}");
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
fn live_history_hint() {
    let mut app = ready();
    let record = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":record,"work":{"history":{"events":[{"type":"created","author":{"kind":"owner"}}]}}}),
    );
    let s = render(&mut app, 160, 40).0;
    assert!(
        s.lines()
            .any(|line| line.contains("History") && line.contains("i details")),
        "{s}"
    );
}

#[test]
fn live_minimum_status() {
    let mut app = refused_status();
    let s = render(&mut app, 28, 9).0;
    assert!(s.contains("Status") && s.contains("Closed"), "{s}");
}

#[test]
fn live_minimum_flow() {
    let mut app = ready();
    app.loc.project = None;
    app.set_view(View::AllFlows(app::FlowSegment::Active));
    app.rows = vec![
        json!({"project":PROJECT,"task_id":"BCN-T-123","title":"Beacon","state":"running","since":"1970-01-01T00:00:00Z"}),
    ];
    let s = render(&mut app, 28, 9).0;
    assert!(s.contains("BCN-T-123") && s.contains("Beacon"), "{s}");
}

#[test]
fn live_minimum_search() {
    let mut app = ready();
    app.open_search();
    let s = render(&mut app, 28, 9).0;
    assert!(s.contains("Alpha") || s.contains("All projects"), "{s}");
}

#[test]
fn live_filter_grid() {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::Timeline))
        .unwrap();
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('f'));
    press(&mut app, KeyCode::Tab);
    for (key, label) in [
        (KeyCode::Down, "Files"),
        (KeyCode::Left, "Decisions"),
        (KeyCode::Up, "Status"),
        (KeyCode::Right, "Notes"),
    ] {
        press(&mut app, key);
        let s = render(&mut app, 120, 40).0;
        assert!(s.contains(&format!("▌[x] {label}")), "{s}");
    }
}
