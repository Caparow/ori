// Keep each test with the view or state it asserts on; refresh_tests holds refresh, paging and buffering behaviour.
use super::animation::Animation;
use super::{
    app::{ProjectSegment, Start, View},
    service::{EditLatest, Overview, Query, Reply, TaskWriteDetails, TaskWriteRequest},
    *,
};
use crate::operations;
use crate::tui::form::FormKind;
use crossterm::event::{KeyEventState, MouseEvent, MouseEventKind};
use ratatui::{backend::TestBackend, layout::Rect, style::Style};
use serde_json::{Value, json};

const PROJECT: &str = "/work/Alpha";

fn project_row(project: &str) -> Value {
    json!({"project":project,"open_tasks":0,"open_decisions":0,"blocked":0,"attention":0})
}

fn overview_reply(app: &mut App, mut status: Value, flows: Vec<Value>) {
    let (id, query) = app.requests.pop().expect("overview request");
    let Query::Overview { needs_you } = query else {
        panic!("expected overview")
    };
    if needs_you && status["in_progress_roots"].is_null() {
        status["in_progress_roots"] = json!([]);
    }
    for row in status["projects"]
        .as_array_mut()
        .into_iter()
        .flatten()
        .filter(|row| row["error"].is_null())
    {
        for field in ["open_tasks", "open_decisions", "blocked", "attention"] {
            if row[field].is_null() {
                row[field] = json!(0);
            }
        }
    }
    app.accept(id, Ok(Reply::Overview(Overview { status, flows })));
}

fn ready() -> App {
    let mut app = App::new(Start::Project(PROJECT.into()), jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({
            "projects": [{"project": PROJECT,"attention":0}, {"project": "/work/Beta","attention":0}],
            "counts": {"attention":0,"open_decisions": 0, "blocked": 0},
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

fn flow_app(state: &str, status: &str) -> App {
    let mut app = ready();
    app.rows = vec![
        json!({"project":PROJECT,"id":"T0","title":"Selected row","status":"planned"}),
        json!({"project":PROJECT,"id":"T1","title":"Inspect source","status":status,"flow_state":state}),
    ];
    app
}

fn search_page(mut data: Value) -> Value {
    if data["unavailable_count"].is_null() {
        data["unavailable_count"] = json!(0);
    }
    data
}

fn respond(app: &mut App, mut data: Value) {
    let (id, query) = app.requests.pop().unwrap();
    if matches!(&query, Query::Operation { name, .. } if name == "search_query") {
        data = search_page(data);
    }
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

fn service_failure(code: &str, message: &str) -> anyhow::Error {
    serde_json::from_value::<service::ServiceError>(json!({
        "code":code,"message":message,"fix":"Check the request."
    }))
    .unwrap()
    .into()
}

fn timeline_reply(row: Value) -> App {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::Timeline))
        .unwrap();
    respond(&mut app, json!({"items":[row]}));
    app
}

fn duplicate_link() -> Value {
    json!({"type":"task_link","task_id":"BCN-T-33","link":{"source":"BCN-T-8","target":"BCN-T-33","relation":"duplicate"},"author":{"kind":"owner"},"recorded_at":"2026-12-17T12:00:00Z"})
}

const UNREADABLE: [(&str, &str); 3] = [
    ("garbage", "file is not a database"),
    ("locked", "Permission denied"),
    ("moved", "the project folder is missing"),
];

fn workspace_with_unreadable_projects(unreadable: usize) -> App {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let mut projects = vec![json!({"project":PROJECT,"key":"ALP","attention":9})];
    for (name, cause) in UNREADABLE.iter().take(unreadable) {
        let project = format!("/work/{name}");
        let error = crate::error::OriError::project_missing(&project, cause);
        projects.push(json!({"project":project,"error":error}));
    }
    let blocked = (1..=9)
        .map(|n| json!({"id":format!("ALP-T-{n}"),"project":PROJECT,"title":format!("Blocked work {n}"),"status":"blocked"}))
        .collect::<Vec<_>>();
    overview_reply(
        &mut app,
        json!({"projects":projects,"counts":{"attention":9,"open_decisions":0,"blocked":9},"blocked":blocked}),
        vec![],
    );
    app
}

struct ReviewClient;

impl crate::native_client::OperationClient for ReviewClient {
    async fn operation(
        &self,
        name: &str,
        _args: serde_json::Map<String, Value>,
    ) -> anyhow::Result<Value> {
        Ok(match name {
            "project_status" => {
                json!({"projects":[],"counts":{"attention":0,"open_decisions":0,"blocked":0}})
            }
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

fn press(app: &mut App, code: KeyCode) {
    key(app, KeyEvent::new(code, KeyModifiers::NONE)).unwrap();
}

fn control(app: &mut App, c: char) {
    key(app, KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)).unwrap();
}

fn paste(app: &mut App, value: &str) {
    event(app, Event::Paste(value.into()), &vec![]).unwrap();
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
    )
    .unwrap();
}

fn find(app: &mut App, query: &str) {
    press(app, KeyCode::Char('/'));
    settings(app, true, None);
    respond(app, json!({"items":[]}));
    paste(app, query);
    app.request_search();
}

fn edit_selected(app: &mut App) {
    let record = app.selected();
    press(app, KeyCode::Enter);
    respond(app, json!({"record":record,"page":{"items":[]}}));
    press(app, KeyCode::Char('e'));
}

fn files_tab(app: &mut App, reply: Value) {
    app.open().unwrap();
    respond(app, reply);
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Files))
        .unwrap();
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

const THEMES: [theme::Theme; 3] = [
    theme::Theme::Terminal,
    theme::Theme::Light,
    theme::Theme::Dark,
];

fn list_part(screen: &str, needle: &str) -> String {
    let line = screen
        .lines()
        .find(|line| line.contains(needle))
        .unwrap_or_else(|| panic!("{needle} not in\n{screen}"));
    line.split('│').next().unwrap().trim_end().to_owned()
}

/// The cell of the task row `T1` that holds `text` (searched by its first character).
fn row_cell(
    app: &mut App,
    theme: theme::Theme,
    anchor: &str,
    offset: isize,
) -> (String, ratatui::style::Style) {
    let (buffer, _) = render_buffer_with_theme(app, 100, 30, jiff::Timestamp::UNIX_EPOCH, theme);
    for y in 0..30 {
        let line = (0..100)
            .map(|x| buffer[(x, y)].symbol())
            .collect::<String>();
        if line.contains("Inspect source")
            && let Some(at) = line.find(anchor)
        {
            let x = (line[..at].chars().count() as isize + offset) as u16;
            return (buffer[(x, y)].symbol().to_owned(), buffer[(x, y)].style());
        }
    }
    panic!("no task row with {anchor}");
}

fn mark_at_frame(state: &str, frame: u64, theme: theme::Theme) -> (String, ratatui::style::Style) {
    let mut app = flow_app(state, "in-progress");
    app.animation = Animation::at_frame(frame);
    row_cell(&mut app, theme, " Inspect source", -1)
}

fn footer_row(screen: &str) -> &str {
    screen.lines().last().expect("rendered screen has rows")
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

fn panel_text(screen: &str, title: &str) -> String {
    let mut lines = screen.lines();
    let Some(top) = lines.find(|row| row.contains(&format!("┌ {title} "))) else {
        return screen.to_owned();
    };
    let x = top
        .find(&format!("┌ {title} "))
        .map(|offset| top[..offset].chars().count())
        .unwrap();
    let width = top.chars().skip(x).position(|c| c == '┐').unwrap();
    lines
        .take_while(|row| row.chars().nth(x) != Some('└'))
        .map(|row| row.chars().skip(x + 1).take(width - 1).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

fn assert_selection_is_inside_overlay(buffer: &ratatui::buffer::Buffer, overlay: Rect) {
    use ratatui::style::Modifier;

    let mut overlay_has_fill = false;
    let mut overlay_has_bar = false;
    for y in 3..buffer.area.bottom() {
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
        (
            "6",
            View::Projects(ProjectSegment::Registered),
            None,
            vec![project_row(PROJECT)],
        ),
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
    if y < 3 {
        assert_eq!(actual, original, "{position}");
    } else if original.modifier.contains(Modifier::REVERSED) {
        assert_eq!(actual.symbol(), original.symbol(), "{position}");
        assert!(!actual.modifier.contains(Modifier::REVERSED), "{position}");
    } else if original.symbol() == theme::SELECTION_BAR {
        assert_eq!(actual.symbol(), " ", "{position}");
        assert!(!actual.modifier.contains(Modifier::REVERSED), "{position}");
    } else {
        assert_eq!(actual, original, "{position}");
    }
}

fn page_change(app: &mut App, generation: u64) {
    app.changed(changes::Update::Changed {
        project: PROJECT.into(),
        generation: Some(generation),
    });
    app.refresh_if_changed();
}

fn refuse_page(app: &mut App) {
    let (id, args) = take_tool(app, "task_list");
    assert!(args.get("cursor").is_some());
    app.accept(id, Err(service_failure("cursor_stale", "project changed")));
}

fn check_second_page_refresh(mut app: App) {
    let page = |start| {
        let items = (start..start + 50)
            .map(|i| match app.loc.view {
                View::ProjectFiles => json!({"name":format!("file-{i}")}),
                View::Inbox(app::DecisionFilter::Answered) => json!({
                    "project":PROJECT,"id":format!("Q{i}"),"resolution":"answered",
                    "answered_at":format!("2026-12-17T12:{:02}:{:02}Z", (99 - i) / 60, (99 - i) % 60)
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
    app.loc.index = 50;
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

fn check_read_retry(app: &mut App) {
    let screen = render(app, 120, 24).0;
    assert!(footer_row(&screen).contains("r retry"), "{screen}");
    press(app, KeyCode::Char('r'));
    app.refresh_if_changed();
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::Overview { .. })]
    ));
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
        json!({"projects":[{"project":PROJECT,"open_tasks":generation,"attention":0}],
            "counts":{"blocked":1,"attention":1,"open_decisions":0},"blocked":[burst_task(generation)],
            "recent":[recent]}),
        vec![json!({"project":PROJECT,"task_id":"T1","state":"running","revision":generation})],
    );
    app.refresh_if_changed();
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

mod decision_tests;
mod flows_tests;
mod form_tests;
mod needs_you_tests;
mod projects_tests;
mod refresh_tests;
mod search_tests;
mod shell_tests;
mod task_tests;
mod theme_tests;
mod timeline_tests;
mod tree_tests;
