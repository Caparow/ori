mod animation;
mod app;
mod bindings;
mod changes;
mod form;
mod screen;
mod service;
mod theme;
mod time;
pub(crate) use theme::Theme;
#[cfg(test)]
mod tests;

use anyhow::{Context, Result, ensure};
use app::{App, Layer, Mode, Start};
use crossterm::{
    cursor::Show,
    event::{
        DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
        Event, EventStream, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton,
        MouseEventKind,
    },
    execute,
    terminal::{
        DisableLineWrap, EnableLineWrap, EnterAlternateScreen, LeaveAlternateScreen,
        disable_raw_mode, enable_raw_mode,
    },
};
use futures_util::StreamExt;
use ratatui::{Terminal, backend::CrosstermBackend, layout::Position};
use screen::{Hit, Hits};
use std::{
    io::{self, IsTerminal},
    path::{Path, PathBuf},
};
use tokio::sync::mpsc;

struct TerminalGuard<W: io::Write>(W);
impl<W: io::Write> Drop for TerminalGuard<W> {
    fn drop(&mut self) {
        let _ = execute!(
            self.0,
            crossterm::terminal::EndSynchronizedUpdate,
            DisableBracketedPaste,
            DisableMouseCapture,
            EnableLineWrap,
            LeaveAlternateScreen,
            Show
        );
        let _ = disable_raw_mode();
    }
}

fn handle_hit(app: &mut App, hit: Hit) -> Result<()> {
    app.prompt = None;
    if app.saving() {
        return Ok(());
    }
    match hit {
        Hit::Scope(index) => app.select_scope(index),
        Hit::Projects => app.toggle_projects(),
        Hit::CycleSegment => app.cycle_segment(1)?,
        Hit::Label => unreachable!("labels are not clickable"),
        Hit::TreeToggle(i) => app.tree_disclosure(i)?,
        Hit::FlowSegment(i) => app.show_flow_segment(i),
        Hit::Inspector(action) => app.inspector_action(action)?,
        Hit::InspectorIndex(index) => {
            let ins = app.inspector.as_mut().unwrap();
            let already_selected =
                ins.index == index && (ins.tab != app::TaskTab::Work || ins.work_selected);
            if already_selected {
                if let Some(action) = ins.actions().nth(index) {
                    app.inspector_action(action)?;
                }
            } else {
                if ins.index != index {
                    ins.timeline_details = false;
                }
                ins.missing_selection = None;
                ins.index = index;
                ins.work_selected = true;
            }
        }
        Hit::Cmd(key) => app.activate(key)?,
        Hit::Binding(binding) => {
            key(app, KeyEvent::new(binding.key, binding.modifiers))?;
        }
        Hit::Command(index) => app.run_command(index)?,
        Hit::Menu(index) => choose_menu(app, index)?,
        Hit::Open(index) => {
            let open = app.on_decision_card() || index == app.loc.index;
            app.select_row(index);
            if open {
                app.open()?;
            }
        }
        Hit::Preview(index) => {
            app.select_row(index);
            app.open()?;
        }
        Hit::SearchResult(index) => {
            app.search.as_mut().expect("search layer").selected = index;
            app.open_search_result()?;
        }
        Hit::SearchFocus(focus) => {
            let search = app.search.as_mut().expect("search layer");
            search.set_focus(focus);
            if search.can_filter() {
                search.inside_filter = true;
                search.toggle_choice();
            } else if search.can_change_setting() {
                search.change(1);
            }
        }
        Hit::Project(path) => {
            app.set_focused_project(None, false);
            app.project(path);
        }
        Hit::ToggleMore => {
            if let Mode::Form(form) = &mut app.mode {
                form.toggle_more();
            }
        }
        Hit::LinkChoice(index) => {
            app.select_link_choice(index);
        }
        Hit::MoveParent(parent) => {
            if let Mode::Form(form) = &mut app.mode {
                form.select_parent(&parent);
            }
        }
        Hit::Field(index) => {
            if let Mode::Form(form) = &mut app.mode {
                form.focus = form::Focus::Field(index);
            }
        }
    }
    Ok(())
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Command {
    Navigate(Navigation),
    Search,
    Commands,
    Theme,
    Refresh,
    Help,
    Quit,
    More,
    Note,
    AppendLog,
    Status,
    SaveCopy,
    Owner,
    Answer,
    Reopen,
    ToggleLogs,
    ToggleDetails,
    Context,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Navigation {
    NeedsYou,
    WorkspaceDecisions,
    FilesOrProjects,
    WorkspaceTasks,
    WorkspaceFlows,
    Projects(app::ProjectSegment),
    Tree,
    ProjectFiles,
    Register,
    Back,
    UnavailableProjects,

    FilterTimeline,
    TaskFilters,
    NewProjectTask,
    History,
    Tasks(app::TaskFilter),
    Decisions(app::DecisionFilter),
    Timeline,
}

fn choose_menu(app: &mut App, index: usize) -> Result<()> {
    let items = bindings::action_items(app);
    if let Some((item, _)) = items.get(index)
        && let bindings::Action::Menu(code) = item.action
        && !app.refuse_offline_write()
    {
        menu_action(app, code)?;
    }
    Ok(())
}

fn menu_action(app: &mut App, code: bindings::TaskAction) -> Result<()> {
    use bindings::TaskAction;
    use form::TaskWrite;
    let available = bindings::action_items(app);
    if !available
        .iter()
        .any(|(item, disabled)| item.action == bindings::Action::Menu(code) && disabled.is_none())
    {
        return Ok(());
    }
    let write = match code {
        TaskAction::Edit => TaskWrite::Edit,
        TaskAction::Add => TaskWrite::Add,
        TaskAction::Link => TaskWrite::Link,
        TaskAction::Unlink => return app.open_link_choices(),
        TaskAction::Answer => {
            let result = app.write_decision();
            app.set_actions(None);
            return result;
        }
        TaskAction::Reopen => {
            let result = app.reopen_decision();
            app.set_actions(None);
            return result;
        }
        TaskAction::Note => TaskWrite::Note,
        TaskAction::Status => TaskWrite::Status,
        TaskAction::Log => return app.append_log(),
        TaskAction::Move => TaskWrite::Move,
        TaskAction::Archive => TaskWrite::Archive,
        TaskAction::Restore => TaskWrite::Restore,
    };
    app.write_on_task(write)
}

fn key(app: &mut App, key: KeyEvent) -> Result<()> {
    use app::{InspectorAction as A, View};
    use bindings::Action;
    app.prompt = None;
    if bindings::interrupts(key) {
        app.quit = true;
        return Ok(());
    }
    if app.saving() {
        return Ok(());
    }
    let layer = app.top_layer();
    let Some(action) = bindings::resolve(app, key) else {
        return Ok(());
    };
    if bindings::is_write(action) && app.refuse_offline_write() {
        return Ok(());
    }
    match (layer, action) {
        (_, Action::Run(name)) => return app.activate(name),
        (_, Action::Escape) => {
            match layer {
                Layer::Keys => app.toggle_keys(),
                Layer::Search => {
                    if !app.search.as_mut().expect("search layer").leave_filter() {
                        app.close_search();
                    }
                }
                Layer::Commands => app.close_commands(),
                Layer::Actions => app.set_actions(None),
                Layer::RemoveLink => {
                    app.close_remove_link();
                }
                Layer::Projects => app.set_focused_project(None, false),
                Layer::MoveResult => app.close_move_result(false)?,
                Layer::Review if !app.review().form.dirty() => {
                    app.close_review();
                    app.retry();
                }
                Layer::Decision if app.decision_expanded => app.toggle_decision_context(),
                _ => app.escape(),
            }
            return Ok(());
        }
        (Layer::Keys, Action::Move(delta)) => {
            app.set_keys(Some(app.keys_scroll().saturating_add_signed(delta)));
            return Ok(());
        }
        (Layer::Discard, Action::Open) => {
            app.discard_form();
            return Ok(());
        }
        (Layer::Review, Action::Reload) => {
            app.request_reload();
            return Ok(());
        }
        (Layer::Review, Action::Open) => {
            app.confirm_answer()?;
            return Ok(());
        }
        (Layer::Review, Action::Input) => {
            app.review_mut()
                .form
                .text_input()
                .expect("reason input")
                .key(key);
            return Ok(());
        }
        (Layer::MoveResult, Action::Open) => {
            app.close_move_result(true)?;
            return Ok(());
        }
        (Layer::MoveResult, Action::Move(delta)) => {
            let result = app.move_result.as_mut().expect("move result");
            result.scroll = scroll_delta(result.scroll, delta);
            return Ok(());
        }
        (Layer::Form, action) => {
            let Mode::Form(form) = &mut app.mode else {
                unreachable!("form layer")
            };
            if form.move_event_focus(key.code) {
                return Ok(());
            }
            match action {
                Action::Submit => app.submit()?,
                Action::Move(delta) => form.move_parent(delta),
                Action::Open if form.choosing_parent() => form.choose_parent(),
                Action::Open if form.disclosure_focus() => form.toggle_more(),
                Action::Open if form.enter_advances() && !form.on_last_field() => form.step(1),
                Action::Open => app.submit()?,
                Action::SaveMine => app.finish_edit_conflict(true)?,
                Action::UseSaved => app.finish_edit_conflict(false)?,
                Action::Reload => app.request_reload(),
                Action::Details => form.show_code = !form.show_code,
                Action::Tab(delta) => form.step(delta),
                Action::Arrow(right) => form.cycle_choice(if right { 1 } else { -1 }),
                Action::Newline => form.newline(),
                Action::Input => {
                    if let Some(input) = form.text_input() {
                        input.key(key);
                        form.reset_parent_selection();
                    }
                }
                _ => unreachable!("form binding"),
            }
            return Ok(());
        }
        (Layer::Commands, action) => {
            let menu = app.commands.as_mut().expect("commands layer");
            match action {
                Action::Input => menu.edit(|editor| editor.key(key)),
                Action::Move(delta) => menu.step(delta),
                Action::Open => {
                    let index = menu.selected;
                    app.run_command(index)?;
                }
                _ => unreachable!("commands binding"),
            }
            return Ok(());
        }
        (Layer::Search, action) => {
            let search = app.search.as_mut().expect("search layer");
            match action {
                Action::Tab(delta) => search.set_focus(search.focus.step(delta)),
                Action::Open => app.open_search_result()?,
                Action::ResetSearch => search.reset(),
                Action::ToggleChoice => search.toggle_choice(),
                Action::ClearFilter => search.clear_facet(),
                Action::Arrow(right) => search.change(if right { 1 } else { -1 }),
                Action::Input => search.edit(|editor| editor.key(key)),
                Action::Move(delta) => search.move_by(delta),
                _ => unreachable!("search binding"),
            }
            return Ok(());
        }
        _ => {}
    }
    match action {
        Action::Projects => app.toggle_projects(),
        Action::Actions => app.set_actions(Some(0)),
        Action::Menu(code) => menu_action(app, code)?,
        Action::Open => {
            if layer == Layer::RemoveLink {
                app.submit_unlink()?;
            } else if layer == Layer::Actions {
                if app.link_choices().is_some() {
                    app.choose_link();
                } else {
                    choose_menu(app, app.action_selection())?;
                }
            } else if layer == Layer::Projects {
                let project = app
                    .focused_project()
                    .and_then(|index| app.projects.get(index))
                    .cloned();
                let register = app.focused_project() == Some(app.projects.len());
                app.set_focused_project(None, false);
                if register {
                    app.activate(Command::Navigate(Navigation::Register))?;
                } else if let Some(project) = project {
                    app.project(project);
                }
            } else if layer == Layer::Task {
                let inspector = app.inspector.as_ref().expect("task layer");
                if inspector.file.is_none()
                    && inspector.event_detail.is_none()
                    && let Some(action) = inspector.selected_action()
                {
                    app.inspector_action(action)?;
                }
            } else if !app.rows.is_empty() {
                app.open()?;
            }
        }
        Action::Move(delta) => {
            app.cancel_prepare();
            if layer == Layer::Actions {
                if let Some(choices) = app.link_choices() {
                    let index = choices
                        .selected
                        .saturating_add_signed(delta)
                        .min(choices.links.len() - 1);
                    app.select_link_choice(index);
                } else {
                    let index = app.action_selection();
                    let last = bindings::action_items(app).len().saturating_sub(1);
                    app.set_actions(Some(index.saturating_add_signed(delta).min(last)));
                }
            } else if layer == Layer::Projects {
                if let Some(index) = app.focused_project() {
                    let next = index.saturating_add_signed(delta).min(app.projects.len());
                    app.set_focused_project(Some(next), app.project_popup());
                }
            } else if layer == Layer::Task {
                let inspector = app.inspector.as_mut().expect("task layer");
                if let Some(file) = &mut inspector.file {
                    file.scroll = scroll_delta(file.scroll, delta);
                } else if inspector.event_detail.is_some() {
                    inspector.detail_scroll = scroll_delta(inspector.detail_scroll, delta);
                } else if inspector.timeline_details && inspector.timeline_viewport.max_scroll > 0 {
                    inspector.detail_scroll = inspector
                        .timeline_viewport
                        .scroll(inspector.detail_scroll, delta);
                } else if delta == isize::MIN || delta == isize::MAX {
                    inspector.work_selected = true;
                    inspector.index = inspector.navigation_index(delta);
                    inspector.scroll = if delta < 0 { 0 } else { u16::MAX };
                    inspector.timeline_details = false;
                    inspector.reveal = delta > 0 && inspector.tab == app::TaskTab::Work;
                } else if inspector.tab == app::TaskTab::Timeline {
                    inspector.step(delta);
                } else if delta.unsigned_abs() > 1 {
                    inspector.scroll = inspector.scroll.saturating_add_signed(delta as i16);
                    inspector.reveal = false;
                } else {
                    inspector.step(delta);
                }
            } else if layer == Layer::Browse
                && app.loc.view == View::Timeline
                && app.selected_timeline_details()
                && app.timeline_viewport.max_scroll > 0
            {
                app.scroll = app.timeline_viewport.scroll(app.scroll, delta);
            } else if app.loc.view == View::File {
                app.scroll = scroll_delta(app.scroll, delta);
            } else if layer == Layer::Decision
                && !app.decision_expanded
                && app.loc.owner["resolution"] == "answered"
            {
                app.position_chosen = false;
                app.scroll =
                    scroll_delta(app.scroll, app.option_delta(delta)).min(app.last_option_offset);
            } else if layer == Layer::Decision && !app.decision_expanded && !app.rows.is_empty() {
                app.move_by(app.option_delta(delta));
            } else if layer == Layer::Decision && (app.decision_expanded || app.rows.is_empty()) {
                app.scroll =
                    app.scroll.saturating_add_signed(
                        delta.clamp(i16::MIN as isize, i16::MAX as isize) as i16,
                    );
            } else {
                app.move_by(delta);
            }
        }
        Action::ToggleDetails => app.toggle_details(),
        Action::Segment(delta) => app.cycle_segment(delta)?,
        Action::Tab(delta) => app.cycle_tab(delta)?,
        Action::Arrow(right) => app.arrow(right)?,
        Action::ClearFilter => {
            if layer == Layer::Browse && app.loc.view == View::Timeline {
                app.clear_timeline_filter();
            } else {
                app.clear_filters();
            }
        }
        Action::RemoveLink => {
            let task = app.inspector.as_ref().expect("selected Links row");
            if let Some(A::Link(link)) = task.selected_action() {
                app.confirm_remove_link(link);
            }
        }
        Action::Details => {
            if layer == Layer::RemoveLink {
                app.toggle_unlink_code();
            } else if layer == Layer::Task {
                app.task_details()?;
            } else if matches!(app.loc.view, View::File | View::History) {
                app.loc.owner["show_details"] = (app.loc.owner["show_details"] != true).into();
            } else if layer == Layer::Browse && app.loc.view == View::Timeline {
                app.toggle_timeline_details();
            }
        }
        _ => unreachable!("binding {action:?} in {layer:?}"),
    }
    Ok(())
}
fn scroll_delta(scroll: u16, delta: isize) -> u16 {
    match delta {
        isize::MIN => 0,
        isize::MAX => u16::MAX,
        delta => scroll.saturating_add_signed(delta as i16),
    }
}
fn event(app: &mut App, event: Event, hits: &Hits) -> Result<()> {
    match event {
        Event::Key(k) if k.kind != KeyEventKind::Release => key(app, k)?,
        Event::Mouse(mouse) => {
            if app.saving() {
                return Ok(());
            }
            let target = hits
                .iter()
                .rev()
                .find(|(r, _)| r.contains(Position::new(mouse.column, mouse.row)))
                .map(|(_, h)| h.clone());
            if matches!(mouse.kind, MouseEventKind::Down(MouseButton::Left)) {
                if let Some(hit) = target {
                    if !matches!(hit, Hit::Binding(_)) {
                        app.set_focused_project(None, false);
                    }
                    handle_hit(app, hit)?;
                }
            } else if matches!(
                mouse.kind,
                MouseEventKind::ScrollUp | MouseEventKind::ScrollDown
            ) {
                let keycode = if mouse.kind == MouseEventKind::ScrollUp {
                    KeyCode::Up
                } else {
                    KeyCode::Down
                };
                if let Some(Hit::Project(project)) = target {
                    let index = app.projects.iter().position(|path| path == &project);
                    app.set_focused_project(index, true);
                }
                key(app, KeyEvent::new(keycode, KeyModifiers::NONE))?;
            }
        }
        Event::Paste(text) if !app.saving() => match app.top_layer() {
            Layer::Review => app
                .review_mut()
                .form
                .text_input()
                .expect("reason input")
                .insert(&text),
            Layer::Commands => app
                .commands
                .as_mut()
                .expect("commands layer")
                .edit(|editor| editor.insert(&text)),
            Layer::Search if bindings::text_focus(app) => {
                app.search
                    .as_mut()
                    .expect("search layer")
                    .edit(|editor| editor.insert(&text));
            }
            Layer::Form => {
                let Mode::Form(form) = &mut app.mode else {
                    unreachable!("form layer")
                };
                if let Some(editor) = form.text_input() {
                    editor.insert(&text);
                    form.reset_parent_selection();
                }
            }
            _ => {}
        },
        _ => {}
    }
    Ok(())
}
fn dispatch(app: &mut App, requests: &mpsc::Sender<(u64, service::Query)>) -> Result<()> {
    app.request_page_details();
    app.request_search();
    for request in std::mem::take(&mut app.requests) {
        let id = request.0;
        if let Err(err) = requests.try_send(request) {
            match err {
                mpsc::error::TrySendError::Full(_) => app.accept(
                    id,
                    Err(anyhow::anyhow!("Request queue full; retry this action")),
                ),
                mpsc::error::TrySendError::Closed(_) => anyhow::bail!("HTTP worker exited"),
            }
        }
    }
    Ok(())
}
fn draw_frame<W: io::Write>(
    terminal: &mut Terminal<CrosstermBackend<W>>,
    render: impl FnOnce(&mut ratatui::Frame),
) -> io::Result<()> {
    crossterm::queue!(
        terminal.backend_mut(),
        crossterm::terminal::BeginSynchronizedUpdate
    )?;
    let result = terminal.draw(render).map(|_| ());
    execute!(
        terminal.backend_mut(),
        crossterm::terminal::EndSynchronizedUpdate
    )?;
    result
}

const IDLE_REDRAW: std::time::Duration = std::time::Duration::from_secs(1);

/// Sleeps until the idle tick, the next animation frame or the toast expires; true on the idle tick.
async fn wait_for_redraw(
    next_tick: &mut tokio::time::Instant,
    next_frame: Option<tokio::time::Instant>,
    toast: Option<std::time::Instant>,
) -> bool {
    let deadline = [
        Some(*next_tick),
        next_frame,
        toast
            .filter(|expires| *expires > std::time::Instant::now())
            .map(Into::into),
    ]
    .into_iter()
    .flatten()
    .min()
    .expect("idle tick");
    tokio::time::sleep_until(deadline).await;
    if tokio::time::Instant::now() < *next_tick {
        return false;
    }
    *next_tick = tokio::time::Instant::now() + IDLE_REDRAW;
    true
}

/// Explicit `project` wins; otherwise the canonical working directory, resolved on the first overview.
fn start(project: Option<PathBuf>, cwd: &Path) -> Result<Start> {
    match project {
        Some(path) => Ok(Start::Project(
            path.canonicalize()
                .with_context(|| format!("resolve {}", path.display()))?
                .into_os_string()
                .into_string()
                .map_err(|_| anyhow::anyhow!("project path must be UTF-8"))?,
        )),
        None => Ok(Start::Directory(
            cwd.canonicalize().context("resolve working directory")?,
        )),
    }
}

pub(super) async fn run(port: u16, project: Option<PathBuf>, theme: Theme) -> Result<()> {
    ensure!(
        io::stdin().is_terminal() && io::stdout().is_terminal(),
        "ori tui needs an interactive terminal"
    );
    let start = start(
        project,
        &std::env::current_dir().context("read working directory")?,
    )?;
    let mut app = App::new(start, jiff::tz::TimeZone::system());
    app.port = Some(port);
    let (requests, queue) = mpsc::channel(16);
    let (results, mut replies) = mpsc::channel(16);
    let worker = tokio::spawn(service::worker(port, queue, results));
    let (notices, mut changes) = mpsc::channel(64);
    let subscriber = tokio::spawn(changes::follow(port, notices));
    dispatch(&mut app, &requests)?;
    enable_raw_mode()?;
    let _guard = TerminalGuard(io::stdout());
    let mut stdout = io::stdout();
    execute!(
        stdout,
        EnterAlternateScreen,
        crossterm::terminal::Clear(crossterm::terminal::ClearType::All),
        DisableLineWrap,
        EnableMouseCapture,
        EnableBracketedPaste
    )?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout))?;

    app.theme = theme;
    let no_color = theme::no_color_enabled();
    let mut events = EventStream::new();
    let mut terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
    let mut interrupt = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt())?;
    let mut next_tick = tokio::time::Instant::now() + IDLE_REDRAW;
    let animated = animation::Animation::enabled_by(
        std::env::var(animation::ANIMATION_VARIABLE).ok().as_deref(),
    );
    let started = tokio::time::Instant::now();
    while !app.quit {
        let now = jiff::Timestamp::now();
        app.animation = animation::Animation::at(animated, started.elapsed());
        app.animated_on_screen.set(false);
        while let Ok((id, result)) = replies.try_recv() {
            app.accept(id, result);
        }
        while let Ok(update) = changes.try_recv() {
            app.changed(update);
        }
        app.refresh_if_changed();
        dispatch(&mut app, &requests)?;
        let mut hits = vec![];
        draw_frame(&mut terminal, |f| {
            let palette = app.theme.palette_for(no_color);
            hits = screen::draw(f, &mut app, &palette, now, std::time::Instant::now());
        })?;
        let next_frame = app
            .animated_on_screen
            .get()
            .then(|| started + animation::Animation::next_frame_at(started.elapsed()));
        tokio::select! {
            update=changes.recv()=>app.changed(update.context("Change subscriber ended")?),
            reply=replies.recv()=>{let (id,value)=reply.context("HTTP worker ended")?;app.accept(id,value);}
            input=events.next()=>{let input=input.context("terminal input closed")??;if let Err(err)=event(&mut app,input,&hits){app.error(format!("{err:#}"));}}
            tick=wait_for_redraw(&mut next_tick, next_frame, app.toast.as_ref().map(|toast| toast.expires))=>if tick { app.idle_tick(); },
            _=terminate.recv()=>break,
            _=interrupt.recv()=>break,
        }
    }
    subscriber.abort();
    worker.abort();
    Ok(())
}
