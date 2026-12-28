use super::*;

fn file_view(layered: bool) -> App {
    if layered {
        return inspector_with_versions();
    }
    let mut app = ready();
    let (mut file, versions) = file_versions();
    press(&mut app, KeyCode::Char('3'));
    respond(
        &mut app,
        json!({"items":[{"event_id":"E","type":"artifact_add","project":PROJECT,
        "revision":file["revision"],"artifact_change":{"name":file["name"]}}]}),
    );
    press(&mut app, KeyCode::Enter);
    fill(&mut file, versions);
    respond(&mut app, file);
    press(&mut app, KeyCode::Char('i'));
    app
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Read {
    Section(Option<&'static str>),
    Timeline,
    History,
    Branch(bool),
    Record,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    Direct,
    Queued,
    Replacing,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Event {
    Own,
    Other,
    Reconnect,
    Offline,
    OverviewFailure,
    Change,
    Search,
    Form,
    Move,
    Leave,
    Stale,
    Retry,
    Success,
}
fn unavailable(app: &mut App, id: u64) {
    app.accept(id, Err(service::Unreachable.into()));
    app.refresh_if_changed();
}
fn screen(app: &mut App) -> String {
    render(app, 140, 45).0
}
fn offline_notice(app: &mut App) {
    let text = screen(app);
    assert!(
        text.contains("not reachable") || text.contains("unreachable"),
        "{text}"
    );
}
fn disconnected(app: &mut App) {
    app.changed(changes::Update::Offline("closed".into()));
}

fn interrupted_page(read: Read) {
    let mut app = read.start();
    app.requests.clear();
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Char(']'));
    let (id, query) = app.requests.pop().unwrap();
    assert!(read.query(&query, "old"));
    let error = crate::rpc_client::ReplyInterrupted("interrupted reply".into());
    app.accept(id, Err(error.into()));
    offline_notice(&mut app);
    reconnect(&mut app);
    read.overview(&mut app);
    read.replay(&mut app);
    assert!(app.connected());
    assert!(app.view_error().is_none(), "{:?}", app.view_error());
    assert!(screen(&mut app).contains("Load more"));
}

#[test]
fn interrupted_list_page() {
    interrupted_page(Read::Timeline);
}

#[test]
fn interrupted_tree_page() {
    interrupted_page(Read::Branch(false));
}

impl Read {
    fn start(self) -> App {
        match self {
            Self::Section(None) => blocked_workspace(),
            Self::Section(Some(_)) => {
                let mut app = ready();
                press(&mut app, KeyCode::Char('1'));
                overview_reply(&mut app, blocked_status("old"), vec![]);
                app
            }
            Self::Timeline | Self::History => {
                let mut app = ready();
                app.request_page_details();
                app.requests
                    .retain(|(_, q)| matches!(q, Query::ProjectPage(_)));
                if self == Self::Timeline {
                    press(&mut app, KeyCode::Char('3'));
                } else {
                    app.loc.owner = app.selected();
                    app.activate(Command::Navigate(Navigation::History))
                        .unwrap();
                }
                respond(&mut app, json!({"items":[page_row(0)],"next_cursor":"old"}));
                app
            }
            Self::Branch(filtered) => paged_tree(filtered),
            Self::Record => paged_log(),
        }
    }
    fn overview(self, app: &mut App) {
        if matches!(self, Self::Section(_)) {
            overview_reply(app, blocked_status("fresh"), vec![]);
        } else {
            burst_overview(app, 3);
        }
    }
    fn replay(self, app: &mut App) {
        match self {
            Self::Section(_) => return,
            Self::Record => respond(
                app,
                json!({"record":burst_task(3),"page":{"items":burst_events(0),"next_cursor":"fresh"}}),
            ),
            Self::Branch(_) => respond(app, refresh_roots(&["A"], Some("fresh"))),
            _ => respond(app, json!({"items":[page_row(0)],"next_cursor":"fresh"})),
        }
        app.refresh_if_changed();
    }
    fn query(self, q: &Query, cursor: &str) -> bool {
        match (self, q) {
            (
                Self::Section(project),
                Query::Needs {
                    request,
                    section: app::NeedsQuery::Blocked,
                    cursor: c,
                },
            ) => request.project.as_deref() == project && c == cursor,
            (
                Self::Record,
                Query::TaskPage {
                    project,
                    id,
                    list: service::TaskList::Log,
                    cursor: c,
                },
            ) => project == PROJECT && id == "T1" && c == cursor,
            (
                Self::Timeline | Self::History | Self::Branch(_),
                Query::Operation { name, args, .. },
            ) if args.get("cursor").is_some_and(|c| c == cursor) && args["project"] == PROJECT => {
                match self {
                    Self::Timeline => name == "timeline",
                    Self::History => name == "task_history" && args["task"] == "T1",
                    Self::Branch(filtered) => {
                        name == "task_list"
                            && args["view"] == "current"
                            && args["exclude_decisions"] == true
                            && if filtered {
                                args["text"] == "Task" && args["tree_context"] == true
                            } else {
                                args["root"] == true
                            }
                    }
                    _ => unreachable!(),
                }
            }
            _ => false,
        }
    }
    fn check_added(self, app: &App, text: &str) {
        let expected = match self {
            Self::Record => {
                let inspector = app.inspector.as_ref().unwrap();
                assert_eq!(inspector.index, 14);
                assert_eq!(inspector.questions.len(), 15);
                assert_eq!(inspector.questions[13]["event_id"], "-13");
                assert_eq!(inspector.questions[14]["event_id"], "90");
                "15/15+"
            }
            Self::Section(_) => {
                assert_eq!(app.rows[0]["id"], "T1");
                assert_eq!(app.rows[1]["id"], "T9");
                assert_eq!(app.selected()["id"], "T9");
                "Added"
            }
            Self::Branch(_) => {
                assert_eq!(app.rows[0]["id"], "A");
                assert_eq!(app.rows[1]["id"], "B");
                assert_eq!(app.selected()["id"], "B");
                "Task B"
            }
            _ => {
                assert_eq!(app.rows[0]["event_id"], "0");
                assert_eq!(app.rows[1]["event_id"], "90");
                assert_eq!(app.selected()["event_id"], "90");
                "2/2+"
            }
        };
        assert!(text.contains(expected), "{self:?} {text}");
    }
    fn finish_page(self, app: &mut App) {
        match self {
            Self::Section(_) => respond(
                app,
                json!({"items":[{"id":"T9","project":PROJECT,"title":"Added","status":"blocked"}],"pages":2}),
            ),
            Self::Branch(_) => respond(app, refresh_roots(&["B"], Some("another"))),
            _ => respond(app, json!({"items":[page_row(90)],"next_cursor":"another"})),
        }
        app.refresh_if_changed();
    }
    fn exercise(self, stage: Stage, event: Event) {
        use self::Event::*;
        use self::Stage::*;
        let mut app = self.start();
        let other = if matches!(event, Other | Reconnect) {
            if matches!(self, Self::Branch(_)) {
                app.request_page_details();
            }
            let id = take_project_details(&mut app);
            app.requests.clear();
            Some(id)
        } else {
            None
        };
        app.requests.clear();
        if stage != Direct {
            page_change(&mut app, 2);
        }
        if stage == Replacing {
            self.overview(&mut app);
        }
        press(&mut app, KeyCode::End);
        press(&mut app, KeyCode::Enter);
        let text = screen(&mut app);
        assert!(text.contains("Loading…"), "{self:?} {stage:?} {text}");
        assert_eq!(app.requests.len(), 1, "{self:?} {stage:?}");
        match event {
            Other | Reconnect => {
                unavailable(&mut app, other.unwrap());
                offline_notice(&mut app);
                if stage == Direct {
                    assert!(screen(&mut app).contains("Loading…"));
                }
                if stage != Direct {
                    if stage == Queued {
                        self.overview(&mut app);
                    }
                    self.replay(&mut app);
                    assert!(app.requests.is_empty(), "{self:?} {stage:?}");
                    assert!(!screen(&mut app).contains("Loading…"));
                    if event == Reconnect {
                        reconnect(&mut app);
                        self.overview(&mut app);
                        self.replay(&mut app);
                        assert!(app.requests.is_empty());
                    }
                    return;
                }
            }
            OverviewFailure => {
                fail_read(&mut app);
                app.refresh_if_changed();
                let text = screen(&mut app);
                assert!(text.contains("read failed"), "{text}");
                assert_eq!(
                    app.requests.len(),
                    usize::from(matches!(self, Self::Section(_)))
                );
                assert_eq!(text.contains("Loading…"), matches!(self, Self::Section(_)));
                return;
            }
            Offline => disconnected(&mut app),
            Change => page_change(&mut app, 4),
            Search => {
                press(&mut app, KeyCode::Char('/'));
                assert_eq!(app.top_layer(), Layer::Search);
                press(&mut app, KeyCode::Esc);
                app.requests.truncate(1);
            }
            Form => {
                press(&mut app, KeyCode::Char('N'));
                assert_eq!(app.top_layer(), Layer::Form);
                press(&mut app, KeyCode::Esc);
            }
            Move => {
                press(&mut app, KeyCode::Up);
                press(&mut app, KeyCode::End);
            }
            Leave => {
                let old = app.requests.pop().unwrap().0;
                press(
                    &mut app,
                    if matches!(self, Self::Record | Self::History) {
                        KeyCode::Esc
                    } else {
                        KeyCode::Char('2')
                    },
                );
                app.accept(old, Err(anyhow::anyhow!("obsolete")));
                app.refresh_if_changed();
                assert_eq!(screen(&mut app).contains("obsolete"), stage == Queued);
                assert!(!app.requests.iter().any(|(_, q)| self.query(q, "old")));
                return;
            }
            Retry => {
                disconnected(&mut app);
                press(&mut app, KeyCode::Char('r'));
                app.refresh_if_changed();
                if stage == Replacing {
                    app.requests.remove(0);
                    self.overview(&mut app);
                }
            }
            _ => {}
        }
        if stage == Queued {
            self.overview(&mut app);
        }
        if stage != Direct {
            self.replay(&mut app);
        }
        let cursor = if stage == Direct { "old" } else { "fresh" };
        assert!(
            matches!(app.requests.as_slice(), [(_, q)] if self.query(q, cursor)),
            "{self:?} {stage:?} {event:?}"
        );
        if event == Own {
            let id = app.requests.pop().unwrap().0;
            unavailable(&mut app, id);
            offline_notice(&mut app);
            assert!(!screen(&mut app).contains("Loading…"));
        } else if event == Stale {
            stale_page(&mut app);
            app.refresh_if_changed();
            self.replay(&mut app);
            assert!(matches!(app.requests.as_slice(), [(_, q)] if self.query(q, "fresh")));
        } else if matches!(event, Success | Move | Other) {
            self.finish_page(&mut app);
            let text = screen(&mut app);
            assert!(!text.contains("Loading…"), "{self:?} {text}");
            if event == Move && !matches!(self, Self::Section(_)) {
                press(&mut app, KeyCode::Enter);
                assert!(
                    matches!(app.requests.as_slice(), [(_, q)] if self.query(q, "another")),
                    "{self:?} {text}"
                );
            } else {
                self.check_added(&app, &text);
                if matches!(self, Self::History | Self::Timeline) {
                    press(&mut app, KeyCode::Enter);
                    assert!(
                        !app.requests.iter().any(|(_, q)| self.query(q, "another")),
                        "{stage:?} {event:?} {text}"
                    );
                }
            }
        }
    }
}
#[test]
fn retry_discarded_pages() {
    for read in [
        Read::Record,
        Read::Timeline,
        Read::Branch(false),
        Read::Branch(true),
        Read::Section(None),
    ] {
        for overview in [false, true] {
            let mut app = read.start();
            app.requests.clear();
            if overview {
                page_change(&mut app, 1);
            }
            press(&mut app, KeyCode::End);
            press(&mut app, KeyCode::Enter);
            let (id, _) = app.requests.pop().unwrap();
            unavailable(&mut app, id);
            check_read_retry(&mut app);
            read.overview(&mut app);
            read.replay(&mut app);
            assert!(
                matches!(app.requests.as_slice(), [(_, q)] if read.query(q, "fresh")),
                "{read:?} overview={overview}"
            );
            read.finish_page(&mut app);
            let text = screen(&mut app);
            read.check_added(&app, &text);
        }
    }
}

#[test]
fn requested_reads_by_event() {
    use self::Event::*;
    use self::Read::*;
    use self::Stage::*;
    for read in [
        Section(None),
        Timeline,
        History,
        Branch(false),
        Branch(true),
        Record,
    ] {
        for stage in [Direct, Queued, Replacing] {
            // Needs you replays inside the worker, without a separate list replacement.
            if stage == Replacing && matches!(read, Section(_)) {
                continue;
            }
            for event in [
                Own,
                Other,
                Reconnect,
                OverviewFailure,
                Offline,
                Form,
                Search,
                Change,
                Move,
                Leave,
                Retry,
                Stale,
                Success,
            ] {
                let possible = match event {
                    OverviewFailure => stage == Queued,
                    // The project panel only requests details on a project tab.
                    Other | Reconnect => {
                        matches!(read, Timeline | History | Branch(_))
                            && (stage != Direct || event == Other)
                    }
                    Stale => stage == Direct && !matches!(read, Section(_)),
                    // New task and global search aren't available on detail layers.
                    Form | Search => matches!(read, Section(_) | Timeline | Branch(_)),
                    Retry => stage != Replacing || matches!(read, Branch(_) | Record),
                    _ => true,
                };
                if possible {
                    read.exercise(stage, event);
                }
            }
        }
    }
}

fn modal(app: &mut App) {
    app.set_mode(Mode::Form(Box::new(form::Form::register("."))));
}

#[test]
fn queued_reads_unreachable() {
    let mut other = vec![];
    let mut task = paged_tree(false);
    page_change(&mut task, 1);
    press(&mut task, KeyCode::Enter);
    let (id, Query::Overview { .. }) = task.requests.pop().unwrap() else {
        panic!("expected overview")
    };
    assert!(screen(&mut task).contains("Loading task…"));
    unavailable(&mut task, id);
    if !task.requests.is_empty() {
        other.push("task waiting for overview");
    }

    let mut task = blocked_workspace();
    page_change(&mut task, 1);
    press(&mut task, KeyCode::Enter);
    let (id, Query::Overview { .. }) = task.requests.pop().unwrap() else {
        panic!("expected overview")
    };
    task.accept(id, Err(service::Unreachable.into()));
    reconnect(&mut task);
    if !matches!(task.requests.as_slice(), [(_, Query::Overview { .. })]) {
        other.push("task sent before reconnect overview");
    } else {
        overview_reply(&mut task, blocked_status("fresh"), vec![]);
        if !task.requests.is_empty() {
            other.push("unloaded task reopened without a key");
        } else {
            check_read_retry(&mut task);
            overview_reply(&mut task, blocked_status("fresh"), vec![]);
            assert!(matches!(
                task.requests.as_slice(),
                [(_, Query::Task { .. })]
            ));
        }
    }
    for source in [
        "settings",
        "tags",
        "results",
        "choices",
        "queued file",
        "queued results",
        "interrupted list",
    ] {
        let mut app = ready();
        match source {
            "settings" | "tags" => {
                press(&mut app, KeyCode::Char('/'));
                let mut matches = app.requests.iter().enumerate().filter(|(_, (_, q))| {
                    matches!(
                        (source, q),
                        ("settings", Query::Settings) | ("tags", Query::TaskTags(_))
                    )
                });
                let (index, _) = matches.next().expect("missing search read");
                assert!(matches.next().is_none(), "duplicate {source} read");
                let id = app.requests.remove(index).0;
                unavailable(&mut app, id);
            }
            "results" => {
                find(&mut app, "lantern");
                let id = app.requests.pop().unwrap().0;
                unavailable(&mut app, id);
            }
            "choices" => {
                press(&mut app, KeyCode::Char(':'));
                paste(&mut app, "lantern");
                app.request_choices(app.picker_deadline().unwrap());
                let id = app.requests.pop().unwrap().0;
                unavailable(&mut app, id);
            }
            "queued file" | "queued results" => {
                app = paged_tree(false);
                press(&mut app, KeyCode::Char(']'));
                let (id, _) = take_tool(&mut app, "task_list");
                find(&mut app, "lantern");
                respond(
                    &mut app,
                    json!({"items":[lantern_hit()],"next_cursor":"next"}),
                );
                if source == "queued file" {
                    press(&mut app, KeyCode::Enter);
                } else {
                    app.more_search_results();
                }
                assert!(app.requests.is_empty());
                unavailable(&mut app, id);
                app.request_search();
            }
            "interrupted list" => {
                press(&mut app, KeyCode::Char('p'));
                press(&mut app, KeyCode::Char('4'));
                respond(
                    &mut app,
                    json!({"items":[burst_task(1)],"next_cursor":"old"}),
                );
                press(&mut app, KeyCode::Char(']'));
                stale_page(&mut app);
                app.refresh_if_changed();
                let status = app.overview.as_ref().unwrap().status.clone();
                overview_reply(&mut app, status, vec![]);
                take_tool(&mut app, "task_list");
                press(&mut app, KeyCode::Char('e'));
                let task = app.selected();
                respond_to_edit(&mut app, task);
                page_change(&mut app, 1);
                let id = app.requests.pop().unwrap().0;
                unavailable(&mut app, id);
                press(&mut app, KeyCode::Esc);
                app.refresh_if_changed();
            }
            _ => unreachable!(),
        }
        offline_notice(&mut app);
        match source {
            "settings" => assert!(matches!(app.requests.as_slice(), [(_, Query::TaskTags(_))])),
            "tags" => assert!(matches!(app.requests.as_slice(), [(_, Query::Settings)])),
            "choices" => assert_eq!(app.requests.len(), 1),
            _ => assert!(app.requests.is_empty(), "{source}"),
        }
    }

    for replay in [false, true] {
        let mut app = ready();
        press(&mut app, KeyCode::Char('p'));
        press(&mut app, KeyCode::Char('4'));
        respond(
            &mut app,
            json!({"items":[burst_task(1)],"next_cursor":"old"}),
        );
        press(&mut app, KeyCode::Char(']'));
        if replay {
            stale_page(&mut app);
            app.refresh_if_changed();
            let status = app.overview.as_ref().unwrap().status.clone();
            overview_reply(&mut app, status, vec![]);
        }
        take_tool(&mut app, "task_list");
        let task = app.selected();
        press(&mut app, KeyCode::Char('e'));
        respond_to_edit(&mut app, task);
        press(&mut app, KeyCode::Esc);
        if !screen(&mut app).contains("Loading…") {
            other.push("interrupted list loading");
        }
        app.refresh_if_changed();
        if app.requests.is_empty() {
            other.push("direct list lost");
            continue;
        }
        respond(
            &mut app,
            json!({"items":[burst_task(1)],"next_cursor":"fresh"}),
        );
        if !matches!(app.requests.last(), Some((_, Query::Operation { args, .. })) if args["cursor"] == "fresh")
        {
            other.push("interrupted list extension");
        }
    }
    let mut app = paged_tree(false);
    let project = pending_project_details(&mut app);
    app.requests.clear();
    press(&mut app, KeyCode::Char(']'));
    fail_read(&mut app);
    press(&mut app, KeyCode::Char('r'));
    assert!(screen(&mut app).contains("Loading…"));
    unavailable(&mut app, project);
    if screen(&mut app).contains("Loading…") || !app.requests.is_empty() {
        other.push("queued retry overview");
    }

    assert!(other.is_empty(), "{other:?}");
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Failure {
    Page,
    List,
    InspectorPage,
    InspectorDetail,
    InspectorRead,
    Versions(bool),
    Decision,
    SearchFile,
    Filter,
    Prepare,
    Action,
    Overview,
    Project,
}

impl Failure {
    const ALL: [Self; 14] = [
        Self::Page,
        Self::List,
        Self::InspectorPage,
        Self::InspectorDetail,
        Self::InspectorRead,
        Self::Versions(false),
        Self::Versions(true),
        Self::Decision,
        Self::SearchFile,
        Self::Filter,
        Self::Prepare,
        Self::Action,
        Self::Overview,
        Self::Project,
    ];
    fn setup(self) -> App {
        use Failure::*;
        let mut app = match self {
            List | Filter => batch_list(View::Timeline),
            InspectorPage => paged_log(),
            InspectorRead => log_tab_burst(),
            Versions(layered) => file_view(layered),
            Decision => written_card(Some("Blue")),
            Project => return project_workspace_with_failed_details(),
            Overview => blocked_workspace(),
            _ => paged_tree(false),
        };
        match self {
            Page | Versions(_) => press(&mut app, KeyCode::Char(']')),
            List => press(&mut app, KeyCode::Char('L')),
            InspectorPage => press(&mut app, KeyCode::Enter),
            InspectorRead => {}
            InspectorDetail => {
                let task = app.selected();
                files_tab(&mut app, json!({"record":task,"page":{"items":[]}}));
                respond(&mut app, linked_file_page(&task));
                press(&mut app, KeyCode::Enter);
            }
            Decision => app.toggle_decision_context(),
            SearchFile => {
                find(&mut app, "lantern");
                respond(&mut app, json!({"items":[lantern_hit()]}));
                press(&mut app, KeyCode::Enter);
            }
            Filter => {
                press(&mut app, KeyCode::Char('f'));
                control(&mut app, 's');
            }
            Prepare => press(&mut app, KeyCode::Char('e')),
            Action => {
                app.error("read failed");
                return app;
            }
            Overview => page_change(&mut app, 1),
            Project => unreachable!(),
        }
        fail_read(&mut app);
        app.refresh_if_changed();
        app
    }

    fn leave(self, app: &mut App) {
        use Failure::*;
        match self {
            InspectorPage | InspectorDetail | InspectorRead | Versions(true) | SearchFile
            | Filter => press(app, KeyCode::Esc),
            Decision => {
                app.set_view(View::Decision);
                app.loc.owner["id"] = json!("Q2");
            }
            _ => app.set_view(View::History),
        }
    }

    fn retry(self, app: &mut App) -> bool {
        use Failure::*;
        match self {
            Filter => control(app, 's'),
            SearchFile => press(app, KeyCode::Enter),
            Prepare => press(app, KeyCode::Char('e')),
            Decision => {
                app.toggle_decision_context();
                app.toggle_decision_context();
            }
            _ => {
                press(app, KeyCode::Char('r'));
                app.refresh_if_changed();
            }
        }
        match self {
            Versions(_) => {
                matches!(app.requests.last(), Some((_, Query::Continue { name: "artifact_show", args, .. })) if args["cursor"] == "next")
            }
            InspectorDetail | SearchFile => {
                matches!(app.requests.last(), Some((_, Query::FileDetails(_))))
            }
            Filter => {
                matches!(app.requests.last(),Some((_,Query::Operation{name,..})) if name=="timeline")
            }
            Decision => matches!(
                app.requests.last(),
                Some((_, Query::DecisionContext { .. }))
            ),
            Prepare => matches!(
                app.requests.last(),
                Some((_, Query::TaskWriteDetails { .. }))
            ),
            _ => matches!(app.requests.last(), Some((_, Query::Overview { .. }))),
        }
    }

    fn recover(self, app: &mut App) {
        use Failure::*;
        match self {
            Page => {
                burst_overview(app, 2);
                respond(app, refresh_roots(&["A"], Some("fresh")));
                respond(app, refresh_roots(&["B"], None));
            }
            List => {
                burst_overview(app, 2);
                respond(app, json!({"items":[]}));
            }
            InspectorPage | InspectorRead => {
                burst_overview(app, 2);
                respond(
                    app,
                    json!({"record":burst_task(2),"page":{"items":burst_events(0),"next_cursor":"fresh"}}),
                );
                if self == InspectorPage {
                    respond(app, json!({"items":[]}));
                }
            }
            InspectorDetail => {
                respond(app, json!({}));
                press(app, KeyCode::Esc);
            }
            Versions(_) => respond(app, json!({"versions":[{"revision":4}]})),
            Decision => respond(app, json!("context for Q1")),
            SearchFile => respond(app, json!({"name":"plan.md","project":PROJECT})),
            Filter => respond(app, json!({"items":[]})),
            Prepare => {
                let task = app.selected();
                respond_to_edit(app, task);
                press(app, KeyCode::Esc);
            }
            Action | Overview => burst_overview(app, 2),
            Project => {
                overview_reply(app, blocked_status("fresh"), vec![]);
                app.request_page_details();
                respond(app, json!({"project":PROJECT}));
            }
        }
    }
}

#[test]
fn failure_ownership_by_surface() {
    use Failure::*;
    let mut issues = Vec::new();
    for write in [
        form::TaskWrite::Edit,
        form::TaskWrite::Move,
        form::TaskWrite::Archive,
    ] {
        let mut app = paged_tree(false);
        app.write_on_task(write).unwrap();
        fail_read(&mut app);
        assert_eq!(app.view_error().as_deref(), Some("read failed"));
        app.write_on_task(write).unwrap();
        if app.view_error().is_some() {
            issues.push("preflight remained".into());
        }
    }
    let mut edit = paged_tree(false);
    let mut archived = edit.selected();
    archived["archived"] = json!(true);
    press(&mut edit, KeyCode::Char('e'));
    respond_to_edit(&mut edit, archived);
    assert!(edit.view_error().unwrap().contains("read-only"));
    press(&mut edit, KeyCode::Char('e'));
    if edit.view_error().is_some() {
        issues.push("eligibility preflight remained".into());
    }
    let mut edit = Failure::Prepare.setup();
    edit.write_on_task(form::TaskWrite::Move).unwrap();
    assert_eq!(edit.view_error().as_deref(), Some("read failed"));
    for owner in Failure::ALL {
        let mut app = owner.setup();
        if matches!(
            owner,
            InspectorDetail | SearchFile | Decision | Versions(_) | Page
        ) {
            if matches!(owner, Versions(_)) {
                press(&mut app, KeyCode::Char(']'));
            } else {
                assert!(owner.retry(&mut app));
            }
            if owner == Page {
                burst_overview(&mut app, 2);
            }
            let (id, _) = app.requests.pop().unwrap();
            unavailable(&mut app, id);
            let retained = match owner {
                InspectorDetail => app
                    .inspector
                    .as_ref()
                    .unwrap()
                    .visible_error(&app)
                    .is_some_and(|message| message.contains("read failed")),
                SearchFile => app
                    .search
                    .as_ref()
                    .unwrap()
                    .message()
                    .is_some_and(|(text, _)| text.contains("read failed")),
                _ => app.view_error().is_some(),
            };
            if !retained {
                issues.push(format!("{owner:?}: lost on unreachable"));
            }
            app = owner.setup();
        }
        let screen = render(&mut app, 140, 40).0;
        let retry = !matches!(owner, SearchFile | Filter);
        if screen.matches("read failed").count() != 1 {
            issues.push(format!(
                "{owner:?}: drawn {}",
                screen.matches("read failed").count()
            ));
        }
        if footer_row(&screen).contains("r retry") != retry {
            issues.push(format!("{owner:?}: footer {}", footer_row(&screen).trim()));
        }
        if matches!(owner, Versions(_)) {
            press(&mut app, KeyCode::Char('i'));
            let hidden = render(&mut app, 140, 40).0;
            if hidden.contains("read failed") {
                let mut collapsed = owner.setup();
                press(&mut collapsed, KeyCode::Char('i'));
                if !footer_row(&hidden).contains("r retry") || !owner.retry(&mut collapsed) {
                    issues.push(format!("{owner:?}: hidden details cannot retry"));
                }
            }
            press(&mut app, KeyCode::Char('i'));
        }
        if retry {
            modal(&mut app);
            let behind = render(&mut app, 140, 40).0;
            if behind.matches("read failed").count() != usize::from(owner == Overview) {
                issues.push(format!("{owner:?}: modal"));
            }
            app.discard_form();
        }
        owner.leave(&mut app);
        if render(&mut app, 140, 40).0.contains("read failed") != (owner == Overview) {
            issues.push(format!("{owner:?}: leave"));
        }
        let mut app = owner.setup();
        if !owner.retry(&mut app) {
            issues.push(format!("{owner:?}: retry"));
            continue;
        }
        if matches!(
            owner,
            Page | InspectorPage
                | InspectorDetail
                | Versions(_)
                | Decision
                | SearchFile
                | Prepare
                | Action
        ) && render(&mut app, 140, 40).0.contains("read failed")
        {
            issues.push(format!("{owner:?}: loading"));
        }
        owner.recover(&mut app);
        if render(&mut app, 140, 40).0.contains("read failed") {
            issues.push(format!("{owner:?}: success"));
        }
        if owner == SearchFile {
            press(&mut app, KeyCode::Esc);
            if render(&mut app, 140, 40).0.contains("read failed") {
                issues.push("file failure returned with search".into());
            }
        }
        if owner == Decision {
            let mut failed = owner.setup();
            press(&mut failed, KeyCode::Char('r'));
            failed.refresh_if_changed();
            if matches!(failed.requests.last(), Some((_, Query::Overview { .. }))) {
                let record = failed.loc.owner.clone();
                burst_overview(&mut failed, 2);
                respond(&mut failed, record);
            }
            if !matches!(
                failed.requests.last(),
                Some((_, Query::DecisionContext { .. }))
            ) {
                issues.push("context: r".into());
            }
            owner.leave(&mut app);
            if app.decision_context().is_some() {
                issues.push("D2 inherited context".into());
            }
        }
    }

    for view in [
        View::Tree(app::TaskFilter::Current),
        View::AllTasks(app::TaskFilter::Current),
        View::Workspace,
        View::Timeline,
        View::Inbox(app::DecisionFilter::Open),
        View::AllFlows(app::FlowSegment::Active),
        View::ProjectFiles,
        View::Projects(app::ProjectSegment::Registered),
        View::History,
        View::HistoryEvent,
        View::Task,
        View::File,
        View::Decision,
    ] {
        let mut app = ready();
        app.loc.owner = app.selected();
        app.set_view(view.clone());
        app.rows.clear();
        app.next = Value::Null;
        modal(&mut app);
        let before = render(&mut app, 140, 40).0;
        let Mode::Form(form) = &mut app.mode else {
            unreachable!()
        };
        form.refuse(&anyhow::anyhow!("form refusal"));
        let after = render(&mut app, 140, 40).0;
        if after.matches("form refusal").count() != 1
            || app.view_error().as_deref() != Some("form refusal")
        {
            issues.push(format!(
                "{}: refusal {}",
                view.title(),
                after.matches("form refusal").count()
            ));
        }
        for label in [
            "No open tasks",
            "No matching events",
            "No decisions",
            "No history",
            "Nothing needs",
        ] {
            if before.contains(label) && !after.contains(label) {
                issues.push(format!("{}: lost {label}", view.title()));
            }
        }
    }
    for view in [
        View::History,
        View::Timeline,
        View::Tree(app::TaskFilter::Current),
    ] {
        let mut app = ready();
        app.loc.owner = app.selected();
        app.set_view(view.clone());
        app.rows.clear();
        app.error("empty error");
        if render(&mut app, 140, 40).0.matches("empty error").count() != 1 {
            issues.push(format!("{} duplicate error", view.title()));
        }
        modal(&mut app);
        if render(&mut app, 140, 40).0.contains("empty error") {
            issues.push(format!("{} error behind form", view.title()));
        }
    }
    assert!(issues.is_empty(), "{issues:#?}");
}

#[test]
fn retry_prioritizes_overview() {
    for owner in [
        Failure::Versions(true),
        Failure::Versions(false),
        Failure::InspectorDetail,
    ] {
        for offline in [true, false] {
            let mut app = owner.setup();
            if offline {
                app.changed(changes::Update::Offline("closed".into()));
            } else {
                page_change(&mut app, 5);
                fail_read(&mut app);
            }
            assert!(footer_row(&render(&mut app, 140, 40).0).contains("r retry"));
            press(&mut app, KeyCode::Char('r'));
            app.refresh_if_changed();
            assert!(
                matches!(app.requests.as_slice(), [(_, Query::Overview { .. })]),
                "{owner:?} {offline}"
            );
        }
    }
}

#[test]
fn unloaded_task_unreachable_waits_for_retry() {
    let mut app = blocked_workspace();
    press(&mut app, KeyCode::Enter);
    let (id, Query::Task { .. }) = app.requests.pop().unwrap() else {
        panic!()
    };
    unavailable(&mut app, id);
    let screen = render(&mut app, 100, 30).0;
    assert!(screen.contains("Task not loaded."), "{screen}");
    assert!(screen.contains("No data loaded yet."), "{screen}");
    reconnect(&mut app);
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    assert!(app.requests.is_empty());
    check_read_retry(&mut app);
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    assert!(matches!(app.requests.as_slice(), [(_, Query::Task { .. })]));
}

#[test]
fn inspector_page_survives_edit() {
    let mut app = paged_log();
    press(&mut app, KeyCode::Char(']'));
    assert!(matches!(
        app.requests.pop(),
        Some((_, Query::TaskPage { .. }))
    ));
    press(&mut app, KeyCode::Char('e'));
    respond_to_edit(&mut app, burst_task(0));
    press(&mut app, KeyCode::Esc);
    app.refresh_if_changed();
    assert!(matches!(app.requests.as_slice(), [(_, Query::Task { .. })]));
    respond(
        &mut app,
        json!({"record":burst_task(1),"page":{"items":burst_events(0),"next_cursor":"fresh"}}),
    );
    assert!(matches!(app.requests.as_slice(),[(_,Query::TaskPage{cursor,..})] if cursor=="fresh"));
}

#[test]
fn section_page_survives_edit() {
    let read = Read::Section(None);
    let mut app = read.start();
    let task = app.selected();
    extend_blocked(&mut app);
    assert!(matches!(app.requests.pop(), Some((_, q)) if read.query(&q, "old")));
    press(&mut app, KeyCode::Up);
    press(&mut app, KeyCode::Char('e'));
    respond_to_edit(&mut app, task);
    press(&mut app, KeyCode::Esc);
    app.refresh_if_changed();
    assert!(matches!(app.requests.as_slice(), [(_, q)] if read.query(q, "old")));
    deliver_blocked_extension(&mut app);
    assert_eq!(app.selected()["id"], "T1");
    assert_eq!(app.rows[0]["id"], "T1");
    assert_eq!(app.rows[1]["id"], "T2");
    assert!(app.requests.is_empty());
}

fn interrupt_with_palette_task(app: &mut App) {
    press(app, KeyCode::Char(':'));
    app.requests.pop().unwrap();
    paste(app, "T123");
    app.request_choices(app.picker_deadline().unwrap());
    respond(
        app,
        json!({"items":[{"project":PROJECT,"type":"task","id":"T123","title":"Lamp"}]}),
    );
    press(app, KeyCode::Enter);
    assert_eq!(app.top_layer(), Layer::Task, "{}", render(app, 100, 20).0);
    if app.loc.view == View::History {
        app.inspector_action(app::InspectorAction::Artifact(
            json!({"task_id":"T123","name":"plan.md","revision":1}),
        ))
        .unwrap();
        assert!(matches!(
            app.requests.pop(),
            Some((_, Query::FileDetails(_)))
        ));
    }
    press(app, KeyCode::Esc);
    app.refresh_if_changed();
}
#[test]
fn first_timeline_read_resumes_after_task() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let (_, args) = take_tool(&mut app, "timeline");
    assert_eq!(args, json!({"project":PROJECT,"limit":25}));
    interrupt_with_palette_task(&mut app);
    assert_eq!(
        pending_operation(&app, "timeline"),
        args.as_object().unwrap()
    );
    respond(
        &mut app,
        json!({"items":[page_row(1)],"next_cursor":"next"}),
    );
    assert_eq!(app.selected()["event_id"], "1");
    assert_eq!(app.next, "next");
    assert!(app.requests.is_empty());
}

#[test]
fn history_extension_resumes_after_task() {
    let read = Read::History;
    let mut app = ready();
    app.loc.owner = app.selected();
    app.activate(Command::Navigate(Navigation::History))
        .unwrap();
    let initial = json!({"project":PROJECT,"task":"T1","limit":50});
    assert_eq!(
        pending_operation(&app, "task_history"),
        initial.as_object().unwrap()
    );
    let page = |id: u64, cursor: &str| json!({"events":[{"id":id,"type":"note","text":format!("Event {id}")}],"next_cursor":cursor});
    respond(&mut app, page(12, "old"));
    press(&mut app, KeyCode::Char(']'));
    let (_, args) = take_tool(&mut app, "task_history");
    assert_eq!(
        args,
        json!({"project":PROJECT,"task":"T1","cursor":"old","limit":50})
    );
    interrupt_with_palette_task(&mut app);
    assert_eq!(
        pending_operation(&app, "task_history"),
        initial.as_object().unwrap()
    );
    respond(&mut app, page(12, "fresh"));
    assert!(matches!(app.requests.as_slice(), [(_, q)] if read.query(q, "fresh")));
    respond(&mut app, page(11, "another"));
    assert_eq!(app.rows.len(), 2);
    assert_eq!(app.rows[0]["id"], 12);
    assert_eq!(app.rows[1]["id"], 11);
    assert_eq!(app.selected()["id"], 12);
    assert_eq!(app.next, "another");
    assert!(app.requests.is_empty());
}

fn check_tree_request(stage: &str) {
    for filtered in [false, true] {
        let mut app = if stage == "build" {
            refreshing_tree(filtered)
        } else {
            paged_tree(filtered)
        };
        press(&mut app, KeyCode::Char(']'));
        if stage != "build" {
            if stage == "interrupted" {
                stale_page(&mut app);
            }
            take_tool(&mut app, "task_list");
            let task = app.selected();
            press(&mut app, KeyCode::Char('e'));
            respond_to_edit(&mut app, task);
            press(&mut app, KeyCode::Esc);
            app.refresh_if_changed();
        }
        let screen = render(&mut app, 120, 32).0;
        assert!(screen.contains("Loading…"), "{stage} {screen}");
        respond(&mut app, refresh_roots(&["A", "B"], Some("fresh")));
        assert!(
            matches!(app.requests.as_slice(),[(_,Query::Operation{args,..})] if args["cursor"]=="fresh"),
            "{stage}"
        );
        respond(&mut app, refresh_roots(&["C"], None));
        assert!(render(&mut app, 120, 32).0.contains("Task C"));
    }
}
#[test]
fn tree_request_build() {
    check_tree_request("build");
}
#[test]
fn tree_request_direct() {
    check_tree_request("direct");
}
#[test]
fn tree_request_interrupted() {
    check_tree_request("interrupted");
}

#[test]
fn palette_due_unreachable() {
    let mut app = ready();
    page_change(&mut app, 2);
    let id = app.requests.pop().unwrap().0;
    press(&mut app, KeyCode::Char(':'));
    respond(&mut app, json!({"items":[]}));
    paste(&mut app, "Lamp");
    let due = app.picker_deadline().unwrap();
    unavailable(&mut app, id);
    app.request_choices(due);
    assert!(app.requests.is_empty());
    assert!(render(&mut app, 120, 32).0.contains("not reachable"));
}

#[test]
fn queued_task_retry_unreachable() {
    let mut app = paged_log();
    page_change(&mut app, 2);
    let id = app.requests.pop().unwrap().0;
    app.changed(changes::Update::Offline("closed".into()));
    assert!(footer_row(&render(&mut app, 140, 32).0).contains("r retry"));
    press(&mut app, KeyCode::Char('r'));
    unavailable(&mut app, id);
    reconnect(&mut app);
    burst_overview(&mut app, 3);
    assert!(matches!(app.requests.as_slice(), [(_, Query::Task { .. })]));
    fail_read(&mut app);
    app.refresh_if_changed();
    assert!(!render(&mut app, 140, 32).0.contains("read failed"));
}
fn dirty_history() -> (App, u64) {
    let mut app = blocked_workspace();
    let task = app.selected();
    press(&mut app, KeyCode::Enter);
    respond(&mut app, json!({"record":task,"page":{"items":[]}}));
    press(&mut app, KeyCode::Char('e'));
    respond_to_edit(&mut app, task);
    paste(&mut app, "draft");
    page_change(&mut app, 2);
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    respond(&mut app, burst_task(2));
    let id = take_tool(&mut app, "task_history").0;
    (app, id)
}
#[test]
fn draft_history_unreachable() {
    let (mut app, id) = dirty_history();
    unavailable(&mut app, id);
    let screen = render(&mut app, 140, 40).0;
    assert!(
        screen.contains("not reachable") && !screen.contains("Could not read the latest change"),
        "{screen}"
    );
}

fn paged_task_files() -> (App, Value) {
    let mut app = blocked_workspace();
    let task = app.selected();
    files_tab(&mut app, json!({"record":task,"page":{"items":[]}}));
    let mut data = linked_file_page(&task);
    data["page"]["next_cursor"] = "more".into();
    respond(&mut app, data.clone());
    (app, data)
}

#[test]
fn detail_failure_survives_success() {
    for page in [false, true] {
        let (mut app, data) = paged_task_files();
        press(&mut app, KeyCode::Enter);
        fail_read(&mut app);
        if page {
            press(&mut app, KeyCode::Char(']'));
            respond(&mut app, json!({"items":[]}));
        } else {
            page_change(&mut app, 2);
            overview_reply(&mut app, blocked_status("fresh"), vec![]);
            respond(&mut app, data);
            app.refresh_if_changed();
        }
        let screen = render(&mut app, 140, 40).0;
        assert!(
            screen.contains("read failed") && footer_row(&screen).contains("r retry"),
            "{page} {screen}"
        );
        press(&mut app, KeyCode::Char('r'));
        assert!(matches!(
            app.requests.as_slice(),
            [(_, Query::FileDetails(_))]
        ));
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Single {
    First,
    File,
    History,
    SearchFile,
    Logs,
    Filter,
    Versions,
    Context,
    Prepare,
    Search,
    Palette,
    Parent,
    Links,
    Project,
    Selection,
    Settings,
    Tags,
}
impl Single {
    fn start(self, concurrent: bool) -> (App, Option<u64>) {
        use Single::*;
        let mut app = match self {
            File | History => {
                let mut app = ready();
                let task = app.selected();
                press(&mut app, KeyCode::Enter);
                respond(
                    &mut app,
                    json!({"record":task,"work":{"history":{"events":[{"type":"created","revision":3,"id":1}]}}}),
                );
                if self == File {
                    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Files))
                        .unwrap();
                    respond(&mut app, linked_file_page(&task));
                }
                app
            }
            Parent | Links => crate::tui::tests::form_tests::task_picker(self == Parent),
            Logs | Filter => batch_list(View::Timeline),
            Versions => file_view(true),
            Context => {
                let mut app = written_card(Some("Blue"));
                app.loc.owner["desc"] = json!("Context ".repeat(100));
                app.loc.owner["continuations"] = json!([{"field":"/desc","cursor":"part"}]);
                render(&mut app, 80, 20);
                app
            }
            _ => ready(),
        };
        let other = concurrent.then(|| {
            page_change(&mut app, 7);
            let (id, Query::Overview { .. }) = app.requests.pop().expect("overview") else {
                panic!("{self:?}")
            };
            id
        });
        match self {
            First => press(&mut app, KeyCode::Char('3')),
            File => press(&mut app, KeyCode::Enter),
            History => {
                press(&mut app, KeyCode::Home);
                press(&mut app, KeyCode::Char('i'));
            }
            Logs => press(&mut app, KeyCode::Char('L')),
            Filter => {
                press(&mut app, KeyCode::Char('f'));
                control(&mut app, 's');
            }
            Versions => press(&mut app, KeyCode::Char(']')),
            Context => press(&mut app, KeyCode::Char('+')),
            Prepare => press(&mut app, KeyCode::Char('e')),
            Search => find(&mut app, "lamp"),
            SearchFile => {
                find(&mut app, "lamp");
                respond(
                    &mut app,
                    json!({"items":[{"project":PROJECT,"artifact":"plan.md","snippet":"lamp"}]}),
                );
                press(&mut app, KeyCode::Enter);
            }
            Settings | Tags => {
                press(&mut app, KeyCode::Char('/'));
                app.requests.retain(|(_, q)| {
                    matches!(
                        (self, q),
                        (Settings, Query::Settings) | (Tags, Query::TaskTags(_))
                    )
                });
            }
            Palette => press(&mut app, KeyCode::Char(':')),
            Parent => {}
            Links => press(&mut app, KeyCode::Char(']')),
            Project | Selection => {
                app.request_page_details();
                app.requests.retain(|(_, q)| match (self, q) {
                    (Project, Query::ProjectPage(project)) => project == PROJECT,
                    (Selection, Query::RowPreview { args, .. }) => {
                        args["project"] == PROJECT && args["task"] == "T1"
                    }
                    _ => false,
                });
            }
        }
        assert_eq!(app.requests.len(), 1, "{self:?}");
        (app, other)
    }
}
#[test]
fn single_reads_by_event() {
    use Single::*;
    for read in [
        First, File, History, SearchFile, Logs, Filter, Versions, Context, Prepare, Search,
        Palette, Parent, Links, Project, Selection, Settings, Tags,
    ] {
        for event in [Event::Own, Event::Other, Event::Leave, Event::Form] {
            // Only browse lists can open New task. Project status belongs to the project across tabs.
            if event == Event::Form && !matches!(read, First | Logs | Project | Selection | Prepare)
                || event == Event::Leave && matches!(read, Project | Prepare | Versions | Filter)
            {
                continue;
            }
            let (mut app, other) = read.start(event == Event::Other);
            let id = app.requests.pop().unwrap().0;
            match event {
                Event::Own => {
                    unavailable(&mut app, id);
                    offline_notice(&mut app);
                }
                Event::Other => {
                    unavailable(&mut app, other.unwrap());
                    offline_notice(&mut app);
                    assert!(app.requests.is_empty(), "{read:?}");
                    app.accept(id, Err(anyhow::anyhow!("late failure")));
                    app.refresh_if_changed();
                    assert!(app.requests.is_empty(), "{read:?}");
                }
                Event::Leave => {
                    if read == Context {
                        app.activate(Command::Navigate(Navigation::Back)).unwrap();
                    } else {
                        press(
                            &mut app,
                            if matches!(read, First | Selection | Logs) {
                                KeyCode::Char('2')
                            } else {
                                KeyCode::Esc
                            },
                        );
                    }
                    if app.top_layer() == Layer::Discard {
                        press(&mut app, KeyCode::Enter);
                    }
                    app.accept(id, Err(anyhow::anyhow!("late failure")));
                    assert!(!screen(&mut app).contains("late failure"), "{read:?}");
                }
                Event::Form => {
                    press(&mut app, KeyCode::Char('N'));
                    assert_eq!(app.top_layer(), Layer::Form);
                    press(&mut app, KeyCode::Esc);
                    app.accept(id, Err(anyhow::anyhow!("late failure")));
                    assert_eq!(
                        screen(&mut app).contains("late failure"),
                        read != Prepare,
                        "{read:?}"
                    );
                }
                _ => unreachable!(),
            }
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Condition {
    Online,
    Offline,
    Overview,
}
#[test]
fn failure_retry_by_connection() {
    use Failure::*;
    for owner in Failure::ALL {
        for condition in [Condition::Online, Condition::Offline, Condition::Overview] {
            let mut app = owner.setup();
            verify_retry(
                &mut app,
                condition,
                match owner {
                    Versions(_) => "versions",
                    InspectorDetail => "file",
                    Filter => "none",
                    SearchFile => "focus",
                    _ => "overview",
                },
                &format!("{owner:?}"),
            );
        }
    }
}
fn focused_editor(app: &mut App) -> &mut form::Editor {
    match app.top_layer() {
        Layer::Commands => &mut app.commands.as_mut().unwrap().editor,
        Layer::Search => &mut app.search.as_mut().unwrap().editor,
        Layer::Form => {
            let Mode::Form(form) = &mut app.mode else {
                panic!("expected form")
            };
            form.text_input().unwrap()
        }
        layer => panic!("expected input in {layer:?}"),
    }
}

fn verify_retry(app: &mut App, condition: Condition, kind: &str, label: &str) {
    match condition {
        Condition::Offline => disconnected(app),
        Condition::Overview => {
            page_change(app, 42);
            fail_read(app);
            app.refresh_if_changed();
        }
        Condition::Online => {}
    }
    let expected = if kind == "focus" {
        "focus"
    } else if condition != Condition::Online {
        "overview"
    } else {
        kind
    };
    let text = screen(app);
    let hint = footer_row(&text).contains("r retry");
    assert_eq!(
        hint,
        !matches!(expected, "focus" | "none"),
        "{label} {condition:?} {}",
        footer_row(&text)
    );
    let edited = (expected == "focus").then(|| focused_editor(app).clone());
    press(app, KeyCode::Char('r'));
    app.refresh_if_changed();
    if expected == "preview" {
        app.request_page_details();
    }
    assert_eq!(
        app.requests.len(),
        usize::from(!matches!(expected, "focus" | "none")),
        "{label} {condition:?}"
    );
    if let Some(mut editor) = edited {
        editor.insert("r");
        assert_eq!(
            focused_editor(app).value,
            editor.value,
            "{label} {condition:?}"
        );
    }
    let sent = match app.requests.last().map(|(_, q)| q) {
        Some(Query::Overview { .. }) => "overview",
        Some(Query::Continue {
            name: "artifact_show",
            ..
        }) => "versions",
        Some(Query::FileDetails(_)) => "file",
        Some(Query::History { .. }) => "history",
        Some(Query::RowPreview { .. }) => "preview",
        None => "none",
        _ => "other",
    };
    assert_eq!(
        sent,
        if expected == "focus" {
            "none"
        } else {
            expected
        },
        "{label} {condition:?}"
    );
}
#[test]
fn additional_failure_owners() {
    use Single::*;
    for owner in [
        Selection, Palette, Parent, Links, Settings, Tags, Search, History,
    ] {
        for condition in [Condition::Online, Condition::Offline, Condition::Overview] {
            let (mut app, _) = owner.start(false);
            fail_read(&mut app);
            app.refresh_if_changed();
            let text = screen(&mut app);
            assert!(text.contains("read failed"), "{owner:?} {text}");
            verify_retry(
                &mut app,
                condition,
                match owner {
                    Selection => "preview",
                    History => "history",
                    Links => "none",
                    _ => "focus",
                },
                &format!("{owner:?}"),
            );
        }
    }
    for condition in [Condition::Online, Condition::Offline, Condition::Overview] {
        let (mut app, _) = Search.start(false);
        respond(
            &mut app,
            json!({"items":[],"unavailable_count":1,"coverage":[{"project":PROJECT,"state":"unavailable","error":{"code":"project_unavailable","message":"read failed","fix":"Check permissions."}}]}),
        );
        assert!(screen(&mut app).contains("read failed"));
        verify_retry(&mut app, condition, "focus", "coverage");
        let (mut app, id) = dirty_history();
        app.accept(id, Err(anyhow::anyhow!("read failed")));
        assert!(screen(&mut app).contains("Could not read the latest change"));
        verify_retry(&mut app, condition, "focus", "deferred");
    }
}

#[test]
fn requested_read_leaves_scope() {
    for (view, key, tool) in [
        (View::Timeline, 'L', "timeline"),
        (
            View::Inbox(app::DecisionFilter::Open),
            'v',
            "task_decisions",
        ),
        (View::Timeline, 'p', "task_list"),
    ] {
        for disconnected in [false, true] {
            let mut app = batch_list(view.clone());
            page_change(&mut app, 2);
            let overview = app.requests.pop().unwrap();
            assert!(matches!(overview.1, Query::Overview { .. }));
            press(&mut app, KeyCode::Char(']'));
            assert!(screen(&mut app).contains("Loading…"));
            press(&mut app, KeyCode::Char(key));
            match key {
                'p' => {
                    assert!(matches!(app.loc.view, View::Projects(_)));
                    press(&mut app, KeyCode::Home);
                    press(&mut app, KeyCode::Enter);
                    assert!(matches!(app.loc.view, View::Tree(_)));
                    assert_eq!(pending_operation(&app, tool)["root"], true);
                }
                'L' => {
                    assert!(app.loc.view == View::Timeline);
                    let groups = &pending_operation(&app, tool)["groups"];
                    assert!(groups.as_array().unwrap().contains(&json!("logs")));
                }
                'v' => {
                    assert!(app.loc.view == View::Inbox(app::DecisionFilter::Answered));
                    assert_eq!(pending_operation(&app, tool)["state"], "answered");
                }
                _ => unreachable!(),
            }
            let args = pending_operation(&app, tool).clone();
            assert_eq!(args["project"], PROJECT);
            assert!(!args.contains_key("cursor"), "{key} {args:?}");
            if key == 'L' && disconnected {
                fail_read(&mut app);
                let after = screen(&mut app);
                assert!(
                    after.contains("read failed") && !after.contains("Loading…"),
                    "{after}"
                );
            } else {
                respond(&mut app, json!({"items":[]}));
            }
            if disconnected {
                unavailable(&mut app, overview.0);
                offline_notice(&mut app);
            } else {
                app.requests.push(overview);
                burst_overview(&mut app, 2);
                assert!(app.connected());
                assert_eq!(pending_operation(&app, tool), &args);
                respond(&mut app, json!({"items":[]}));
                app.refresh_if_changed();
            }
            assert!(app.requests.is_empty(), "{key} {disconnected}");
            assert!(!screen(&mut app).contains("Loading…"));
        }
    }
}

#[test]
fn sibling_section_unreachable() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('1'));
    overview_reply(&mut app, both_section_cursors(), vec![]);
    page_change(&mut app, 2);
    press(&mut app, KeyCode::Home);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Enter);
    assert_eq!(screen(&mut app).matches("Loading…").count(), 2);
    overview_reply(&mut app, both_section_cursors(), vec![]);
    let (id, Query::Needs { .. }) = app.requests.pop().unwrap() else {
        panic!()
    };
    unavailable(&mut app, id);
    assert!(app.requests.is_empty());
    let text = screen(&mut app);
    assert!(!text.contains("Loading…"));
    assert_eq!(
        text.lines()
            .filter(|line| line.contains("Load more") && !line.contains("failed"))
            .count(),
        2
    );
}

#[test]
fn restarted_task_unreachable() {
    let mut app = paged_log();
    press(&mut app, KeyCode::Char(']'));
    stale_page(&mut app);
    app.refresh_if_changed();
    let (id, Query::Task { .. }) = app.requests.pop().unwrap() else {
        panic!()
    };
    unavailable(&mut app, id);
    offline_notice(&mut app);
    reconnect(&mut app);
    burst_overview(&mut app, 2);
    Read::Record.replay(&mut app);
    assert!(app.requests.is_empty());
    assert!(screen(&mut app).contains("Load more"));
}
#[test]
fn buried_task_unreachable() {
    let mut app = blocked_workspace();
    page_change(&mut app, 2);
    let id = app.requests.pop().unwrap().0;
    press(&mut app, KeyCode::Enter);
    app.inspector_action(app::InspectorAction::Decision(
        json!({"project":PROJECT,"id":"Q2","type":"decision","resolution":"open"}),
    ))
    .unwrap();
    respond(
        &mut app,
        json!({"project":PROJECT,"id":"Q2","type":"decision","title":"Lamp","resolution":"answered","options":[],"options_total":0}),
    );
    unavailable(&mut app, id);
    press(&mut app, KeyCode::Esc);
    app.refresh_if_changed();
    let text = screen(&mut app);
    assert!(text.contains("Task not loaded."), "{text}");
    assert!(
        !app.requests
            .iter()
            .any(|(_, q)| matches!(q, Query::Task { .. }))
    );
}
#[test]
fn buried_search_unreachable() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('/'));
    settings(&mut app, true, None);
    let tags = app.requests.pop().unwrap().0;
    paste(&mut app, "lamp");
    app.request_search();
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"artifact":"plan.md","snippet":"lamp"}]}),
    );
    press(&mut app, KeyCode::Enter);
    respond(&mut app, json!({"name":"plan.md","source":"stored"}));
    unavailable(&mut app, tags);
    offline_notice(&mut app);
    press(&mut app, KeyCode::Esc);
    assert!(screen(&mut app).contains("plan.md"));
}

#[test]
fn unreachable_retry_retains_failed_read() {
    use Failure::*;
    for owner in Failure::ALL {
        let mut app = owner.setup();
        if owner == Filter {
            press(&mut app, KeyCode::BackTab);
            press(&mut app, KeyCode::BackTab);
            paste(&mut app, "2026-12-15");
        }
        if owner == Overview {
            app.changed(changes::Update::Online);
        }
        // Action and preflight refusals are cleared by a new attempt, so fail an independent read.
        if matches!(owner, Prepare | Action | Project | Overview) {
            page_change(&mut app, 42);
        } else {
            assert!(owner.retry(&mut app));
            if matches!(owner, Page | List | InspectorPage | InspectorRead) {
                burst_overview(&mut app, 2);
            }
        }
        let (id, request) = app.requests.pop().unwrap();
        unavailable(&mut app, id);
        offline_notice(&mut app);
        assert!(!screen(&mut app).contains("Loading…"), "{owner:?}");
        assert!(
            !app.requests
                .iter()
                .any(|(_, q)| matches!(q, Query::Needs { .. } | Query::TaskPage { .. }))
        );
        if owner == Filter {
            let text = screen(&mut app);
            assert!(
                text.contains("Filters") && text.contains("2026-12-15"),
                "{text}"
            );
            assert!(app.requests.is_empty());
            reconnect(&mut app);
            overview_reply(&mut app, blocked_status("fresh"), vec![]);
            let Query::Operation { args, .. } = request else {
                panic!("expected filter request");
            };
            assert!(args.contains_key("since"));
            assert!(!screen(&mut app).contains("read failed"));
            assert!(!app.requests.iter().any(|(_, q)| {
                matches!(q, Query::Operation { name, args, .. } if name == "timeline" && args.contains_key("since"))
            }));
            let before = app.requests.len();
            control(&mut app, 's');
            assert_eq!(app.requests.len(), before + 1);
            let (_, retry) = take_tool(&mut app, "timeline");
            assert_eq!(retry, Value::Object(args));
            continue;
        }
        if owner == Overview {
            // A normal overview success clears its own error. A stale section replay
            // restores the connection without satisfying the failed overview read.
            extend_blocked(&mut app);
            replay_stale_extension(&mut app);
        } else {
            reconnect(&mut app);
            overview_reply(&mut app, blocked_status("fresh"), vec![]);
        }
        let text = screen(&mut app);
        assert!(text.contains("read failed"), "{owner:?} {text}");
    }
}

#[test]
fn task_page_failure_ends_loading() {
    let mut app = paged_log();
    page_change(&mut app, 2);
    press(&mut app, KeyCode::Char(']'));
    burst_overview(&mut app, 2);
    Read::Record.replay(&mut app);
    fail_read(&mut app);
    app.refresh_if_changed();
    let text = screen(&mut app);
    assert!(
        text.contains("read failed") && text.contains("Load more") && !text.contains("Loading…"),
        "{text}"
    );
    check_read_retry(&mut app);
    burst_overview(&mut app, 3);
    Read::Record.replay(&mut app);
    assert!(matches!(app.requests.as_slice(),[(_,Query::TaskPage{cursor,..})] if cursor=="fresh"));
}
#[test]
fn leave_before_overview_cancels_requested_page() {
    let mut app = batch_list(View::Timeline);
    page_change(&mut app, 2);
    let queued = app.requests.pop().unwrap();
    press(&mut app, KeyCode::Char(']'));
    press(&mut app, KeyCode::Char('2'));
    respond(
        &mut app,
        json!({"items":[page_row(0)],"next_cursor":"later"}),
    );
    let text = screen(&mut app);
    assert!(
        text.contains("Load more") && !text.contains("Loading…"),
        "{text}"
    );
    app.requests.push(queued);
    burst_overview(&mut app, 2);
    respond(
        &mut app,
        json!({"items":[page_row(0)],"next_cursor":"fresh"}),
    );
    app.refresh_if_changed();
    assert!(app.requests.is_empty());
}

#[test]
fn returning_to_file_drops_section() {
    let mut app = file_palette_destination("Needs you");
    overview_reply(&mut app, blocked_status("old"), vec![]);
    page_change(&mut app, 1);
    extend_blocked(&mut app);
    assert!(screen(&mut app).contains("Loading…"));
    press(&mut app, KeyCode::Esc);
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    app.refresh_if_changed();
    assert!(screen(&mut app).contains("log.txt"));
    assert!(app.requests.is_empty());
}

#[test]
fn leaving_section_cancels_before_return() {
    let mut app = blocked_workspace();
    page_change(&mut app, 1);
    extend_blocked(&mut app);
    assert!(screen(&mut app).contains("Loading…"));
    press(&mut app, KeyCode::Char('3'));
    respond(&mut app, json!({"items":[page_row(0)]}));
    press(&mut app, KeyCode::Esc);
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    assert!(app.requests.is_empty());
    assert!(screen(&mut app).contains("Load more"));
}

#[test]
fn project_failure_keeps_only_sent_pages() {
    for read in [
        Read::Section(Some(PROJECT)),
        Read::Record,
        Read::Timeline,
        Read::Branch(false),
        Read::Branch(true),
    ] {
        for sent in [false, true] {
            let mut app = match read {
                Read::Record => {
                    let mut app = paged_log();
                    app.loc.project = Some(PROJECT.into());
                    app
                }
                _ => read.start(),
            };
            let id = pending_project_details(&mut app);
            app.requests.clear();
            page_change(&mut app, 2);
            press(&mut app, KeyCode::End);
            press(&mut app, KeyCode::Enter);
            if !sent {
                unavailable(&mut app, id);
            }
            read.overview(&mut app);
            read.replay(&mut app);
            if sent {
                unavailable(&mut app, id);
                assert!(screen(&mut app).contains("Loading…"), "{read:?}");
            }
            assert_eq!(
                matches!(app.requests.as_slice(), [(_, q)] if read.query(q, "fresh")),
                sent,
                "{read:?}"
            );
            assert_eq!(app.requests.len(), usize::from(sent));
            if sent {
                read.finish_page(&mut app);
                let text = screen(&mut app);
                read.check_added(&app, &text);
            }
            assert!(!screen(&mut app).contains("Loading…"));
        }
    }
}

#[test]
fn failed_unfold_leaves_queued_root_page() {
    let mut app = ready();
    app.refresh_tree();
    let mut roots = refresh_roots(&["A"], Some("old"));
    roots["items"][0]["has_children"] = true.into();
    roots["items"][0]["status"] = "closed".into();
    respond(&mut app, roots);
    page_change(&mut app, 1);
    press(&mut app, KeyCode::Char(']'));
    assert!(screen(&mut app).contains("Loading…"));
    press(&mut app, KeyCode::Right);
    let (id, args) = take_tool(&mut app, "task_list");
    assert_eq!(args["parent"], "A");
    app.accept(id, Err(anyhow::anyhow!("cannot unfold A")));
    let text = screen(&mut app);
    assert!(
        text.contains("cannot unfold A") && text.contains("Loading…"),
        "{text}"
    );
    burst_overview(&mut app, 1);
    respond(&mut app, refresh_roots(&["A"], Some("fresh")));
    app.refresh_if_changed();
    assert!(matches!(app.requests.as_slice(), [(_, q)] if Read::Branch(false).query(q, "fresh")));
    respond(&mut app, refresh_roots(&["B"], None));
    app.refresh_if_changed();
    assert!(screen(&mut app).contains("Task B"));
}

#[test]
fn unexpected_page_reply_ends_loading() {
    for read in [
        Read::Branch(false),
        Read::Branch(true),
        Read::Timeline,
        Read::History,
        Read::Section(None),
        Read::Record,
    ] {
        let mut app = read.start();
        app.requests.clear();
        press(&mut app, KeyCode::End);
        press(&mut app, KeyCode::Enter);
        let (id, query) = app.requests.pop().unwrap();
        assert!(read.query(&query, "old"));
        assert!(screen(&mut app).contains("Loading…"), "{read:?}");
        app.accept(id, Ok(Reply::TaskWriteDetails(TaskWriteDetails::default())));
        app.refresh_if_changed();
        let text = screen(&mut app);
        assert!(!text.contains("Loading…"), "{read:?} {text}");
        assert!(
            text.contains("Unexpected response from daemon"),
            "{read:?} {text}"
        );
        press(&mut app, KeyCode::Enter);
        assert!(
            matches!(app.requests.as_slice(), [(_, q)] if read.query(q, "old")),
            "{read:?}"
        );
    }
}

fn dirty_edit_during_buffered_log_page() -> (App, u64) {
    let mut app = paged_log();
    page_change(&mut app, 2);
    press(&mut app, KeyCode::Enter);
    burst_overview(&mut app, 2);
    Read::Record.replay(&mut app);
    let (page, Query::TaskPage { .. }) = app.requests.pop().unwrap() else {
        panic!("expected extra page")
    };
    press(&mut app, KeyCode::Char('e'));
    respond_to_edit(&mut app, burst_task(3));
    paste(&mut app, "draft");
    (app, page)
}

#[test]
fn dirty_edit_does_not_consume_a_buffered_log_page() {
    let (mut app, page) = dirty_edit_during_buffered_log_page();
    app.accept(page, Ok(Reply::Data(json!({"items":[page_row(90)]}))));
    respond(&mut app, burst_task(3));
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Enter);
    app.refresh_if_changed();
    Read::Record.replay(&mut app);
    assert!(matches!(app.requests.as_slice(), [(_, q)] if Read::Record.query(q, "fresh")));
    Read::Record.finish_page(&mut app);
    assert!(screen(&mut app).contains("tl 90"));
}

#[test]
fn inspector_detail_and_page_failures_retry_independently() {
    let (mut app, data) = paged_task_files();
    for (key, reason) in [
        (KeyCode::Enter, "file failed"),
        (KeyCode::Char(']'), "page failed"),
    ] {
        press(&mut app, key);
        let (id, _) = app.requests.pop().unwrap();
        app.accept(id, Err(anyhow::anyhow!(reason)));
    }
    let text = screen(&mut app);
    assert!(text.contains("file failed") && text.contains("page failed"));
    press(&mut app, KeyCode::Char('r'));
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::FileDetails(_))]
    ));
    respond(&mut app, json!({"versions":[]}));
    press(&mut app, KeyCode::Esc);
    let text = screen(&mut app);
    assert!(text.contains("page failed") && !text.contains("file failed"));
    press(&mut app, KeyCode::Char('r'));
    app.refresh_if_changed();
    overview_reply(&mut app, blocked_status("fresh"), vec![]);
    app.refresh_if_changed();
    respond(&mut app, data);
    app.refresh_if_changed();
    assert!(
        matches!(app.requests.last(), Some((_, Query::TaskPage { cursor, .. })) if cursor == "more")
    );
    respond(&mut app, json!({"items":[]}));
    assert!(!screen(&mut app).contains("page failed"));
}

#[test]
fn dirty_edit_handles_unreachable_page_before_deferral() {
    let (mut app, page) = dirty_edit_during_buffered_log_page();
    unavailable(&mut app, page);
    offline_notice(&mut app);
}

#[test]
fn status_switch_cancels_log_extension() {
    let mut app = paged_log();
    press(&mut app, KeyCode::Char(']'));
    assert!(matches!(
        app.requests.pop(),
        Some((_, Query::TaskPage { .. }))
    ));
    press(&mut app, KeyCode::Char('s'));
    respond_to_task_write(
        &mut app,
        form::TaskWrite::Status,
        TaskWriteDetails {
            record: burst_task(2),
            ..Default::default()
        },
    );
    app.refresh_if_changed();
    assert!(matches!(
        app.requests.last(),
        Some((
            _,
            Query::Task {
                tab: app::TaskTab::Work,
                ..
            }
        ))
    ));
    respond(
        &mut app,
        json!({"record":burst_task(2),"page":{"items":[],"next_cursor":"decisions"}}),
    );
    app.refresh_if_changed();
    assert!(
        !app.requests
            .iter()
            .any(|(_, q)| matches!(q, Query::TaskPage { .. }))
    );
}

#[test]
fn log_fallback_never_uses_decision_cursor() {
    let mut app = paged_log();
    press(&mut app, KeyCode::Enter);
    let (id, _) = app.requests.pop().unwrap();
    app.accept(id, Err(service_failure("cursor_stale", "changed")));
    let mut record = burst_task(2);
    record["parent"] = json!("T0");
    respond(
        &mut app,
        json!({"record":record,"page":{"items":[],"next_cursor":"decisions"}}),
    );
    app.refresh_if_changed();
    assert!(
        !app.requests
            .iter()
            .any(|(_, q)| matches!(q, Query::TaskPage { .. }))
    );
    assert_eq!(app.inspector.as_ref().unwrap().tab, app::TaskTab::Work);
}
