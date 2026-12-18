use super::*;
use crate::tui::bindings::{self, Action, Binding};
use crossterm::event::KeyCode;
use std::time::Instant;

pub(in crate::tui) const SIDEBAR_WIDTH: u16 = 110;
const RAIL_WIDTH: u16 = 150;
const ACTIONS_COLUMNS: u16 = 49;
const SIDEBAR_COLUMNS: u16 = 23;
const RAIL_COLUMNS: u16 = 40;
const PROJECT_POPUP_COLUMNS: u16 = 32;
const FOOTER_SEPARATOR: &str = " · ";

pub(super) fn top(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    hits: &mut Hits,
    p: &Palette,
    now: Timestamp,
) {
    frame.render_widget(
        Paragraph::new("").style(p.style(Role::Surface).remove_modifier(Modifier::UNDERLINED)),
        area,
    );
    let badge = app
        .overview
        .as_ref()
        .map(|overview| overview.badge())
        .filter(|count| *count > 0);
    let needs = badge.map_or_else(
        || "Needs you".to_owned(),
        |count| format!("Needs you {count}"),
    );
    let zone = app.time.label(now, area.width);
    let brand = " ori   ";
    let brand_width = brand.width() as u16;
    frame.render_widget(
        Paragraph::new(styled(brand, p.style(Role::Accent)).bold()),
        area,
    );
    let numbered = area.width >= SIDEBAR_WIDTH;
    let tabs = [
        (
            needs.as_str(),
            Command::Navigate(Navigation::NeedsYou),
            matches!(app.top_bar_view(), View::Workspace),
        ),
        (
            "Decisions",
            Command::Navigate(Navigation::WorkspaceDecisions),
            matches!(app.top_bar_view(), View::Inbox(_) | View::Decision),
        ),
        (
            "Timeline",
            Command::Navigate(Navigation::WorkspaceTimeline),
            matches!(app.top_bar_view(), View::Timeline),
        ),
    ];
    let search = "/ search   ";
    let zone = format!("{zone} ");
    let tab_width = tabs
        .iter()
        .map(|(label, _, _)| label.width() as u16 + 2)
        .sum::<u16>()
        + tabs.len().saturating_sub(1) as u16;

    let view = tabs.iter().find(|(_, _, selected)| *selected).map_or_else(
        || match app.loc.view {
            View::Tree(_) => "Project tasks",
            View::AllFlows(_) => "All flows",
            View::AllTasks(_) => "All tasks",
            View::Projects | View::ActiveProjects => "All projects",
            View::ProjectFiles | View::File => "Files",
            View::Task => "Task",
            _ => "Ori",
        },
        |(label, _, _)| label,
    );
    let tab_cells = |label: &str| label.width() as u16 + 2;
    let compact_width = tab_cells(&needs)
        + if view == needs {
            0
        } else {
            1 + tab_cells(view)
        };
    let zone = if area.width - brand_width >= compact_width + zone.width() as u16 {
        zone
    } else {
        String::new()
    };
    let available = area.width.saturating_sub(brand_width + zone.width() as u16);
    let show_search = available >= compact_width + search.width() as u16;
    let search = if show_search { search } else { "" };
    let right = Line::from(vec![
        styled(
            if search.is_empty() { "" } else { "/" },
            p.style(Role::Text),
        )
        .bold(),
        styled(search.trim_start_matches('/'), p.style(Role::Muted)),
        styled(zone, p.style(Role::Muted)),
    ])
    .right_aligned();
    let right_width = right.width() as u16;
    let tab_area = Rect::new(
        area.x + brand_width,
        area.y,
        area.width.saturating_sub(brand_width + right_width),
        1,
    );
    let active = tabs.iter().copied().find(|(_, _, selected)| *selected);
    let visible = if tab_area.width >= tab_width || view == needs {
        tabs.to_vec()
    } else if tab_area.width >= compact_width {
        vec![
            tabs[0],
            active.unwrap_or((view, Command::Navigate(Navigation::NeedsYou), true)),
        ]
    } else {
        vec![]
    };
    let labels: Vec<_> = visible
        .iter()
        .enumerate()
        .map(|(i, (name, _, _))| {
            if numbered {
                format!("{} {name}", i + 1)
            } else {
                name.to_string()
            }
        })
        .collect();
    let mut targets = Vec::new();
    tab_buttons(
        3,
        frame,
        tab_area,
        &visible
            .iter()
            .zip(&labels)
            .map(|((_, cmd, selected), label)| (label.as_str(), Hit::Cmd(*cmd), *selected))
            .collect::<Vec<_>>(),
        &mut targets,
        p,
    );
    if targets.is_empty() {
        let name = if view == needs { "Needs you" } else { view };
        frame.render_widget(
            Paragraph::new(
                styled(
                    tree::summary_line(name, tab_area.width),
                    p.style(Role::Accent),
                )
                .bold(),
            ),
            tab_area,
        );
    } else if let Some(count) = badge {
        let x = tab_area.x + 2 * u16::from(numbered) + "Needs you ".width() as u16;
        let label = count.to_string();
        let width = label.width() as u16;
        frame.render_widget(
            Paragraph::new(styled(label, p.style(Role::Needs)).bold()),
            Rect::new(x, area.y, width, 1),
        );
    }
    if app.top_layer() == Layer::Browse {
        if active.is_none() && visible.len() == 2 {
            targets.truncate(1);
        }
        hits.extend(targets);
    }
    frame.render_widget(Paragraph::new(right), area);
    if !search.is_empty()
        && bindings::resolve(
            app,
            crossterm::event::KeyEvent::from(crossterm::event::KeyCode::Char('/')),
        ) == Some(Action::Run(Command::Search))
    {
        hits.push((
            Rect::new(
                area.right().saturating_sub(right_width),
                area.y,
                search.width() as u16,
                1,
            ),
            Hit::Cmd(Command::Search),
        ));
    }
}

fn hint_label(app: &App, binding: Binding) -> std::borrow::Cow<'static, str> {
    if binding.action == Action::Run(Command::Owner) {
        if app.on_decision_card()
            && let Some(owner) = app.loc.owner["parent"].as_str()
        {
            return format!("open {owner}").into();
        }
        let file = app
            .inspector
            .as_ref()
            .and_then(|task| task.file.as_ref())
            .map(|file| &file.row)
            .or_else(|| (app.loc.view == View::File).then_some(&app.loc.owner));
        if let Some(owner) = file.and_then(|row| row["task_id"].as_str()) {
            return format!("open {owner}").into();
        }
    }
    if binding.action == Action::Run(Command::Owner)
        && let Some(owner) = app
            .inspector
            .as_ref()
            .filter(|task| task.tab == crate::tui::app::TaskTab::Flow && task.file.is_none())
            .and_then(crate::tui::app::Inspector::budget_root)
    {
        return format!("open {owner}").into();
    }
    if binding.action == Action::Open
        && let Some(result) = &app.move_result
    {
        return format!("open {}", result.id).into();
    }
    if binding.action == Action::Submit
        && let Mode::Form(form) = &app.mode
        && form.is_write(TaskWrite::Move)
    {
        let count = form.task.as_ref().expect("move form").branch.len().max(1);
        let noun = if count == 1 { "task" } else { "tasks" };
        return format!("move {count} {noun}").into();
    }
    binding.label.into()
}

fn hint_width(app: &App, hints: &[Binding]) -> usize {
    hints
        .iter()
        .map(|&binding| binding.chord.width() + 1 + hint_label(app, binding).width())
        .sum::<usize>()
        + hints.len().saturating_sub(1) * Span::raw(FOOTER_SEPARATOR).width()
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum HintPriority {
    Secondary,
    Layer,
    Navigation,
    Retry,
    Keys,
    Primary,
    Escape,
}

fn hint_priority(binding: Binding) -> HintPriority {
    if binding.key == KeyCode::Esc {
        return HintPriority::Escape;
    }
    if (binding.key == KeyCode::Enter && binding.action != Action::Newline)
        || binding.action == Action::Submit
    {
        return HintPriority::Primary;
    }
    match binding.action {
        Action::Run(Command::Help) => HintPriority::Keys,
        Action::Run(Command::Refresh) => HintPriority::Retry,
        Action::Move(_) if binding.label == "scroll" || binding.label == "navigate" => {
            HintPriority::Navigation
        }
        Action::Move(_) | Action::Run(Command::Answer) | Action::Segment(-1) | Action::Tab(-1) => {
            HintPriority::Secondary
        }
        Action::Tab(1) if binding.label == "next field" => HintPriority::Layer,
        Action::ClearFilter | Action::Tab(1) | Action::Segment(1) => HintPriority::Navigation,
        _ => HintPriority::Layer,
    }
}

fn fit_hints(app: &App, mut hints: Vec<Binding>, width: usize) -> Vec<Binding> {
    while hint_width(app, &hints) > width {
        let Some((index, _)) = hints
            .iter()
            .enumerate()
            .rev()
            .min_by_key(|(_, binding)| hint_priority(**binding))
        else {
            break;
        };
        hints.remove(index);
    }
    hints
}

pub(super) fn footer(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    hits: &mut Hits,
    p: &Palette,
    now: Instant,
    tree_status: Option<&str>,
) {
    if let Some(toast) = &app.toast
        && now < toast.expires
        && !matches!(app.top_layer(), Layer::Discard | Layer::RemoveLink)
    {
        frame.render_widget(
            Paragraph::new(styled(
                format!(" ✓ {}", clean(&toast.text).replace(['\n', '\t'], " ")),
                p.style(Role::Success),
            )),
            area,
        );
        return;
    }
    let option_status =
        (app.top_layer() == Layer::Decision && !app.decision_expanded && !app.rows.is_empty())
            .then(|| format!("option {} of {}", app.loc.index + 1, app.rows.len()));
    let search_status = (app.top_layer() == Layer::Search).then(|| {
        let results = &app.search.as_ref().expect("search layer").results;
        if results.len() == 0 {
            String::new()
        } else {
            format!(
                "{}, {}",
                crate::vocabulary::counted(results.tasks.len() as u64, "task"),
                crate::vocabulary::counted(results.files.len() as u64, "file")
            )
        }
    });
    let status = if let Some(prompt) = app.prompt.as_deref() {
        prompt
    } else if app.loc.view == View::File {
        ""
    } else if let Some(status) = search_status.as_deref() {
        status
    } else if app.top_layer() == Layer::Task
        && let Some(marker) = tree_status
    {
        marker
    } else if app.error
        || matches!(
            app.top_layer(),
            Layer::Task
                | Layer::Discard
                | Layer::Form
                | Layer::MoveResult
                | Layer::Filter
                | Layer::Review
                | Layer::RemoveLink
                | Layer::Keys
                | Layer::Actions
        )
    {
        ""
    } else {
        option_status
            .as_deref()
            .or(tree_status)
            .unwrap_or(app.status.as_str())
    };
    let mut all = bindings::hints(app);
    if area.width < 90
        && matches!(app.loc.view, View::Tree(_))
        && let Some(clear) = all.iter_mut().find(|b| b.action == Action::ClearFilter)
    {
        clear.label = "clear";
    }

    let hint_capacity = usize::from(area.width).saturating_sub(1);
    if app.top_layer() == Layer::Review && hint_width(app, &all[..2]) > hint_capacity {
        all[1].label = "back";
    }
    let required = all
        .iter()
        .copied()
        .filter(|&hint| hint_priority(hint) > HintPriority::Navigation)
        .collect::<Vec<_>>();
    let status = clean(status).replace(['\n', '\t'], " ");
    let status_width = Span::raw(&status).width();
    let status_space = status_width + 2;
    let status = (!status.is_empty() && hint_width(app, &required) + status_space <= hint_capacity)
        .then_some(status);
    let hints = fit_hints(
        app,
        all,
        hint_capacity - status.as_ref().map_or(0, |_| status_space),
    );
    let mut text = vec![Span::raw(" ")];
    let mut x = area.x + 1;
    for (i, hint) in hints.into_iter().enumerate() {
        if i > 0 {
            text.push(styled(FOOTER_SEPARATOR, p.style(Role::Muted)));
            x += Span::raw(FOOTER_SEPARATOR).width() as u16;
        }
        let label = hint_label(app, hint);
        let width = (hint.chord.width() + 1 + label.width()) as u16;
        if x.saturating_add(width) > area.right() {
            break;
        }
        text.push(styled(hint.chord, p.style(Role::Text)).bold());
        text.push(styled(format!(" {label}"), p.style(Role::Muted)));
        hits.push((Rect::new(x, area.y, width, 1), Hit::Binding(hint)));
        x += width;
    }
    frame.render_widget(Paragraph::new(Line::from(text)), area);
    if let Some(status) = status {
        let width = status_width as u16 + 1;
        let cell = Rect::new(area.right() - width, area.y, width, 1);
        frame.render_widget(Paragraph::new(styled(status, p.style(Role::Muted))), cell);
    }
}

fn divider(frame: &mut Frame, area: Rect, p: &Palette) {
    for y in 0..area.height {
        frame.render_widget(
            Paragraph::new(styled("│", p.style(Role::Faint))),
            row_within(area, y),
        );
    }
}

pub(super) fn browse_area(
    frame: &mut Frame,
    app: &mut App,
    area: Rect,
    hits: &mut Hits,
    p: &Palette,
    now: Timestamp,
) -> Rect {
    let mut main = area;
    if area.width >= SIDEBAR_WIDTH {
        let [sidebar, rule, rest] = Layout::horizontal([
            Constraint::Length(SIDEBAR_COLUMNS),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .areas(area);
        projects(
            frame,
            app,
            workspace::below(sidebar, 1),
            hits,
            p,
            sidebar_focused(app),
        );
        divider(frame, rule, p);
        main = rest;
    }
    if area.width >= RAIL_WIDTH
        && !app.projects.is_empty()
        && !app.empty_project()
        && matches!(app.loc.view, View::Workspace | View::Tree(_))
        && app.overview.as_ref().is_some_and(|overview| {
            let at_project = |row: &serde_json::Value| {
                app.loc
                    .project
                    .as_ref()
                    .is_none_or(|project| row["project"] == *project)
            };
            overview
                .flows
                .iter()
                .any(|row| at_project(row) && row["state"] != "closed")
                || if app.loc.view == View::Workspace {
                    overview.status["recent"][0].is_object()
                } else {
                    overview.status["decisions_open"]
                        .as_array()
                        .is_some_and(|rows| rows.iter().any(at_project))
                }
        })
    {
        let [rest, rule, rail] = Layout::horizontal([
            Constraint::Min(1),
            Constraint::Length(1),
            Constraint::Length(RAIL_COLUMNS),
        ])
        .areas(main);
        divider(frame, rule, p);
        previews(frame, app, rail, p, now);
        main = rest;
    }
    main
}

fn projects(frame: &mut Frame, app: &App, area: Rect, hits: &mut Hits, p: &Palette, focused: bool) {
    const FIRST_PROJECT: u16 = 5;
    let selection = DrawContext::new(p, focused);
    let counts = app
        .overview
        .as_ref()
        .map(|overview| &overview.status["counts"]);
    let totals = [
        (
            "All tasks",
            Command::Navigate(Navigation::WorkspaceTasks),
            counts.and_then(|counts| {
                counts["states"]
                    .as_object()
                    .map(|states| states.values().filter_map(serde_json::Value::as_u64).sum())
                    .or_else(|| counts["open_tasks"].as_u64())
            }),
        ),
        (
            "All flows",
            Command::Navigate(Navigation::WorkspaceFlows),
            app.overview
                .as_ref()
                .map(|overview| overview.flows.len() as u64),
        ),
        (
            "All projects",
            Command::Navigate(Navigation::ActiveProjects),
            app.overview.as_ref().map(|_| app.projects.len() as u64),
        ),
    ];
    for (y, (title, command, count)) in totals.into_iter().enumerate() {
        let cell = row_within(area, y as u16);
        if cell.is_empty() {
            break;
        }
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                styled(format!(" {} ", y + 4), p.style(Role::Muted)),
                styled(
                    title,
                    if matches!(
                        (y, &app.loc.view),
                        (0, View::AllTasks(_))
                            | (1, View::AllFlows(_))
                            | (2, View::Projects | View::ActiveProjects)
                    ) {
                        p.style(Role::Accent).bold().underlined()
                    } else {
                        p.style(Role::Text)
                    },
                ),
            ])),
            cell,
        );
        if let Some(count) = count {
            let count = if y == 0 {
                format!("{count} open ")
            } else {
                format!("{count} ")
            };
            frame.render_widget(
                Paragraph::new(styled(count, p.style(Role::Muted))).right_aligned(),
                cell,
            );
        }
        hits.push((cell, Hit::Cmd(command)));
    }
    if !app.projects.is_empty() {
        frame.render_widget(
            Paragraph::new(styled(" Projects", p.style(Role::Text)).bold()),
            row_within(area, FIRST_PROJECT - 1),
        );
    }
    let visible = app.visible_projects();
    let context = app
        .sidebar_selection()
        .and_then(|index| app.projects.get(index))
        .or(app.loc.project.as_ref())
        .and_then(|path| app.project_error(path));
    let error_lines = context.map(|context| {
        let message = context["message"]
            .as_str()
            .expect("project read error message");
        let fix = context["fix"].as_str().expect("project read error fix");
        Paragraph::new(format!("{message}\n{fix}\nr retry"))
            .style(p.style(Role::Failure))
            .wrap(Wrap { trim: true })
    });
    let selected = app.sidebar_selection().or_else(|| {
        app.loc
            .project
            .as_ref()
            .and_then(|project| app.projects.iter().position(|path| path == project))
    });
    let top = visible
        .iter()
        .position(|index| Some(*index) == selected)
        .unwrap_or(0);
    let error_height = error_lines.as_ref().map_or(0, |widget| {
        (widget.line_count(area.width) as u16).min(area.height.saturating_sub(FIRST_PROJECT + 2))
    });
    let register_rows = if area.height <= FIRST_PROJECT + 2 {
        1
    } else {
        2
    };
    let capacity = area
        .height
        .saturating_sub(FIRST_PROJECT + error_height + register_rows);
    let shown = range(top, visible.len(), capacity);
    if app.project_popup() && shown.len() < visible.len() {
        let hidden = visible.len() - shown.len();
        frame.render_widget(
            Paragraph::new(styled(format!(" {hidden} more "), p.style(Role::Muted)))
                .right_aligned(),
            row_within(area, FIRST_PROJECT - 1),
        );
    }
    let register_y =
        (FIRST_PROJECT + shown.len() as u16 + register_rows - 1).min(area.height.saturating_sub(1));
    for (y, index) in shown.enumerate() {
        let index = visible[index];
        let path = &app.projects[index];
        let error = app.project_error(path);
        let name = app.label(path);
        let key = app.distinct_key(path);
        let count = app
            .overview
            .as_ref()
            .and_then(|overview| {
                overview
                    .projects()
                    .iter()
                    .find(|row| row["project"] == *path)
            })
            .and_then(|row| row["open_decisions"].as_u64())
            .filter(|count| *count != 0)
            .map_or_else(String::new, |count| format!(" {count}"));
        let count = if count.is_empty() {
            count
        } else {
            format!("{count} ")
        };
        let available = area
            .width
            .saturating_sub((count.width() + 1 + 2 * usize::from(error.is_some())) as u16);
        let label = if key.is_empty() {
            tree::summary_line(name, available)
        } else {
            let capacity = available.saturating_sub(1);
            let key_width =
                (key.width() as u16).min(capacity - (name.width() as u16).min(capacity / 2));
            let key = tree::summary_line(key, key_width);
            let name = tree::summary_line(name, capacity.saturating_sub(key.width() as u16));
            format!("{key} {name}")
        };
        let cell = row_within(area, FIRST_PROJECT + y as u16);
        let (prefix, name) = if key.is_empty() {
            ("", label.as_str())
        } else {
            label.split_once(' ').unwrap_or(("", &label))
        };
        let role = if error.is_some() {
            Role::Failure
        } else {
            Role::Text
        };
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                styled(
                    if error.is_some() {
                        format!(" ! {prefix}")
                    } else {
                        format!(" {prefix}")
                    },
                    p.style(if error.is_some() {
                        Role::Failure
                    } else {
                        Role::Muted
                    }),
                ),
                styled(
                    if prefix.is_empty() {
                        name.to_owned()
                    } else {
                        format!(" {name}")
                    },
                    if app.loc.project.as_ref() == Some(path) {
                        p.style(Role::Accent).bold().underlined()
                    } else {
                        p.style(role)
                    },
                ),
            ])),
            cell,
        );
        frame.render_widget(
            Paragraph::new(styled(count, p.style(Role::Needs)).bold()).right_aligned(),
            cell,
        );
        selection.select(
            frame.buffer_mut(),
            cell,
            app.sidebar_selection() == Some(index),
        );
        hits.push((cell, Hit::Project(path.clone())));
    }
    if let Some(widget) = error_lines {
        let y = area.bottom().saturating_sub(error_height + 1);
        frame.render_widget(
            widget,
            Rect::new(area.x + 1, y, area.width.saturating_sub(1), error_height),
        );
    }
    if area.height > FIRST_PROJECT {
        let cell = row_within(area, register_y);
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                styled(" R", p.style(Role::Text)).bold(),
                styled(" register", p.style(Role::Muted)),
            ])),
            cell,
        );
        hits.push((cell, Hit::Cmd(Command::Navigate(Navigation::Register))));
    }
}

fn previews(frame: &mut Frame, app: &App, area: Rect, p: &Palette, now: Timestamp) {
    const RECENT_LIMIT: usize = 6;
    const RIGHT_MARGIN: u16 = 2;
    let area = Rect {
        width: area.width.saturating_sub(RIGHT_MARGIN),
        ..area
    };
    let overview = app.overview.as_ref().expect("visible overview rail");
    let mut lines = Vec::new();
    let preview = |text: &str, role| styled(tree::summary_line(text, area.width), p.style(role));
    if app.loc.view == View::Workspace && overview.status["recent"][0].is_object() {
        lines.push(Line::default());
        let heading = " Recent changes";
        let link = "3 Timeline";
        let spacing = usize::from(area.width)
            .saturating_sub(Span::raw(heading).width() + Span::raw(link).width());
        lines.push(Line::from(vec![
            styled(heading, p.style(Role::Text)).bold(),
            Span::raw(" ".repeat(spacing)),
            styled("3", p.style(Role::Text)).bold(),
            styled(" Timeline", p.style(Role::Muted)),
        ]));
        for event in overview.status["recent"]
            .as_array()
            .into_iter()
            .flatten()
            .take(RECENT_LIMIT)
        {
            let (activity, target) = super::timeline::heading(
                event,
                app,
                false,
                true,
                area.width,
                &DrawContext::new(p, false),
            );
            lines.push(activity);
            lines.extend(target);
        }
    } else if app.loc.view != View::Workspace {
        let decisions = overview.status["decisions_open"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|row| row["project"].as_str() == app.loc.project.as_deref())
            .collect::<Vec<_>>();
        let count = overview
            .projects()
            .iter()
            .find(|row| row["project"].as_str() == app.loc.project.as_deref())
            .and_then(|row| row["open_decisions"].as_u64())
            .unwrap_or(decisions.len() as u64);
        if count > 0 {
            lines.push(Line::default());
            let heading = " tab Waiting for your answer";
            let width = usize::from(area.width).saturating_sub(heading.width());
            lines.push(Line::from(vec![
                styled(heading, p.style(Role::Text)).bold(),
                styled(format!("{count:>width$}"), p.style(Role::Muted)),
            ]));
        }
        for decision in decisions.iter().take(3) {
            lines.push(preview(&format!(" {}", row_title(decision, Some(now))), Role::Text).into());
            let age = decision["created_at"]
                .as_str()
                .map(|at| super::super::time::relative(at, now));
            let age = age.map_or_else(String::new, |age| format!(" · {age}"));
            let target = format!(" {}", task_label(decision));
            let title_width = area
                .width
                .saturating_sub(Span::raw(age.as_str()).width() as u16);
            lines.push(
                styled(
                    format!("{}{age}", tree::summary_line(&target, title_width)),
                    p.style(Role::Muted),
                )
                .into(),
            );
        }
        if count > 3 {
            lines.push(
                styled(
                    format!(" {} more in Decisions", count - 3),
                    p.style(Role::Accent),
                )
                .into(),
            );
        }
    }
    lines.push(Line::default());
    let needs = app.loc.view == View::Workspace;
    let total = overview
        .flows
        .iter()
        .filter(|row| {
            row["state"] != "closed"
                && app
                    .loc
                    .project
                    .as_ref()
                    .is_none_or(|path| row["project"] == *path)
        })
        .count();
    if total > 0 {
        let heading = " 5 Flows";
        let count = if needs {
            format!("{total} active")
        } else {
            total.to_string()
        };
        let padding = usize::from(area.width).saturating_sub(heading.width() + count.width());
        lines.push(Line::from(vec![
            styled(heading, p.style(Role::Text)).bold(),
            Span::raw(" ".repeat(padding)),
            styled(count, p.style(Role::Muted)),
        ]));
    }
    for flow in overview
        .flows
        .iter()
        .filter(|row| {
            app.loc
                .project
                .as_deref()
                .is_none_or(|project| row["project"] == project)
        })
        .filter(|row| row["state"] != "closed")
        .take(RECENT_LIMIT)
    {
        let state = flow["state"].as_str().expect("flow state");
        let role = match state {
            "running" => Role::Success,
            "paused" => Role::Attention,
            "waiting" => Role::Needs,
            _ => Role::Muted,
        };
        let id = format!(" {} ", task_label(flow));
        let title = tree::summary_line(
            &row_title(flow, Some(now)),
            area.width.saturating_sub(id.width() as u16),
        );
        lines.push(Line::from(vec![
            styled(id, p.style(Role::Muted)),
            styled(title, p.style(Role::Text)),
        ]));
        if flow["budget"]["cap"].is_u64() {
            let [done, open, empty] = meter(&flow["budget"], 12);
            let summary = format!(" {}", budget_summary(&flow["budget"], BudgetFormat::Rail));
            lines.push(Line::from(vec![
                Span::raw(" "),
                styled(done, p.style(Role::Accent)),
                styled(open, p.style(Role::Accent)),
                styled(empty, p.style(Role::Faint)),
                styled(summary, p.style(Role::Muted)),
            ]));
            if needs
                && let Some(deadline) = flow["budget"]["deadline"]
                    .as_str()
                    .and_then(|at| app.time.day(at))
            {
                lines.push(
                    preview(
                        &format!(" due {}", crate::tui::time::LocalTime::due_date(deadline)),
                        Role::Muted,
                    )
                    .into(),
                );
            }
        } else {
            let status = match state {
                "running" => "● Flow running",
                "paused" => "‖ Flow paused",
                "waiting" => "◆ Waiting",
                _ => state,
            };
            let detail = match state {
                "paused" => flow["checkpoint"].as_str(),
                "waiting" => flow["wait"]["key"].as_str(),
                _ => None,
            };
            lines.push(preview(&format!(" {status}"), role).into());
            if let Some(detail) = detail {
                lines.push(preview(&format!(" {detail}"), Role::Muted).into());
            }
        }
        lines.push(Line::default());
    }
    frame.render_widget(Paragraph::new(lines), area);
}

fn overlay(frame: &mut Frame, area: Rect, left: bool, p: &Palette) -> Rect {
    clear(frame, area, p);
    let rule = Rect::new(
        if left { area.x } else { area.right() - 1 },
        area.y,
        1,
        area.height,
    );
    divider(frame, rule, p);
    let mut inside = workspace::columns(area, u16::from(left), area.width - 1);
    if left && area.height > 1 {
        inside.height -= 1;
        frame.render_widget(
            Paragraph::new(styled(
                format!("└{}", "─".repeat(inside.width.into())),
                p.style(Role::Faint),
            )),
            row_within(area, inside.height),
        );
    }
    frame.buffer_mut().set_style(
        inside,
        p.style(Role::Surface).remove_modifier(Modifier::UNDERLINED),
    );
    workspace::columns(inside, 1, inside.width.saturating_sub(2))
}

pub(super) fn popup(frame: &mut Frame, app: &App, area: Rect, hits: &mut Hits, p: &Palette) {
    hits.clear();
    let width = area.width.min(PROJECT_POPUP_COLUMNS);
    let menu = Rect::new(area.x, area.y, width, area.height);
    let menu = overlay(frame, menu, false, p);
    projects(frame, app, menu, hits, p, true);
}

pub(super) fn actions(frame: &mut Frame, app: &App, area: Rect, hits: &mut Hits, p: &Palette) {
    let offset = hits
        .iter()
        .find_map(|(cell, hit)| {
            matches!(
                hit,
                Hit::Inspector(crate::tui::app::InspectorAction::Tab(_))
            )
            .then(|| cell.y.saturating_sub(area.y) + 1)
        })
        .unwrap_or(4)
        .min(area.height.saturating_sub(1));
    hits.clear();
    let width = area.width.saturating_sub(2).min(ACTIONS_COLUMNS);
    if let Some(choices) = app.link_choices() {
        let height = area
            .height
            .saturating_sub(offset + 1)
            .min(choices.links.len() as u16 + 2);
        let panel = Rect::new(area.right() - width - 2, area.y + offset, width, height);
        let panel = overlay(frame, panel, true, p);
        let owner = &choices.owner["id"];
        let id = owner.as_str().expect("link owner");
        let line = super::form::line;
        line(
            frame,
            row_within(panel, 0),
            &format!(" Remove a link from {id}"),
            Role::Text,
            p,
        );
        let selection = DrawContext::new(p, true);
        for (offset, index) in super::range(
            choices.selected,
            choices.links.len(),
            panel.height.saturating_sub(1),
        )
        .enumerate()
        {
            let cell = row_within(panel, offset as u16 + 1);
            let copy = crate::tui::form::link_text(&choices.links[index], owner);
            line(frame, cell, &format!(" {copy}"), Role::Text, p);
            selection.select(frame.buffer_mut(), cell, index == choices.selected);
            hits.push((cell, Hit::LinkChoice(index)));
        }
        return;
    }
    let items = bindings::action_items(app);
    let has_separator = items
        .iter()
        .any(|(binding, _)| binding.action == Action::Menu(crate::tui::bindings::TaskAction::Move));
    let height = area
        .height
        .saturating_sub(offset)
        .min(items.len() as u16 + 1 + u16::from(has_separator));
    let panel = Rect::new(area.right() - width - 2, area.y + offset, width, height);
    let panel = overlay(frame, panel, true, p);
    let width = panel.width;
    let selected = app.action_selection();
    let separator = has_separator && usize::from(panel.height) > items.len();
    let visible = range(selected, items.len(), panel.height);

    let selection = DrawContext::new(p, true);
    let mut y = 0;
    for index in visible {
        let (binding, disabled) = &items[index];
        if separator && binding.action == Action::Menu(crate::tui::bindings::TaskAction::Move) {
            frame.render_widget(
                Paragraph::new(styled("─".repeat(width.into()), p.style(Role::Muted))),
                row_within(panel, y),
            );
            y += 1;
        }
        let cell = row_within(panel, y);
        let label = tree::summary_line(disabled.unwrap_or(binding.label), width.saturating_sub(4));
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                styled(format!(" {}  ", binding.chord), p.style(Role::Text)).bold(),
                styled(
                    label,
                    p.style(if disabled.is_some() {
                        Role::Muted
                    } else {
                        Role::Text
                    }),
                ),
            ])),
            cell,
        );
        selection.select(frame.buffer_mut(), cell, selected == index);
        if !cell.is_empty() {
            hits.push((cell, Hit::Menu(index)));
        }
        y += 1;
    }
}
