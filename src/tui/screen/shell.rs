use super::chrome::{
    RIGHT_MARGIN, TAB_GAP, ViewBar, discovery_width, divider, modal, revision_label, tabs_width,
};
use super::*;
use crate::tui::app::{ProjectSegment, REGISTER_ROW_LABEL};
use crate::tui::bindings::{self, Action, Place};
use std::collections::HashSet;

const ACTIONS_COLUMNS: u16 = 49;
const PROJECT_POPUP_COLUMNS: u16 = 32;
const PART_SEPARATOR_MARK: &str = "·";
/// Terminal width from which the scope bar shows the project hint.
const PROJECT_HINT_MIN_WIDTH: u16 = 67;
const MAX_PROJECT_TAB_NAME_COLUMNS: u16 = 24;
/// A cut name keeps a character before its ellipsis; a tab without that room goes to the overflow.
const MIN_CUT_TAB_NAME_COLUMNS: usize = 2;
/// Columns of the tab bar kept free beside the project tabs.
const TAB_BAR_RESERVED_COLUMNS: u16 = 17;
const MAX_MENU_ROWS: u16 = 10;
const MENU_CHROME_ROWS: u16 = 3;
/// `title` cut to `cells`, with no part separator left before the ellipsis.
fn cut_before_separator(title: &str, cells: u16) -> String {
    let cut = widgets::summary_line(title, cells);
    let Some(body) = cut.strip_suffix('…') else {
        return cut;
    };
    match body.trim_end().strip_suffix(PART_SEPARATOR_MARK) {
        Some(head) => format!("{} …", head.trim_end()),
        None => cut,
    }
}

/// What the tab of an unreadable project carries in place of a count.
const UNREADABLE_MARK: &str = "(!)";
pub(super) fn top(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    output: &mut Output,
    p: &Palette,
    bar: &ViewBar,
) {
    if area.height > 1 {
        scope_bar(frame, app, row_within(area, 0), output, p);
    }
    let nav = row_within(area, u16::from(area.height > 1));
    frame.render_widget(Block::default().style(p.style(Role::Bar)), nav);
    let mut right = nav.width.saturating_sub(RIGHT_MARGIN);
    if bar.discovery {
        right -= discovery_width() as u16;
        super::footer::content_hints(
            frame,
            app,
            widgets::columns(nav, right, nav.width - right),
            Place::Discovery,
            output,
            p,
        );
        right = right.saturating_sub(TAB_GAP);
    }
    for (tabs, style) in [
        (&bar.controls, TabStyle::Segment),
        (&bar.segments, TabStyle::Segment),
    ] {
        if tabs.is_empty() {
            continue;
        }
        let width = (tabs_width(tabs) as u16).min(right);
        right -= width;
        let slots = tabs
            .iter()
            .map(|(l, hit, active)| (l.as_str(), hit.clone(), *active))
            .collect::<Vec<_>>();
        tab_buttons(
            style,
            TAB_GAP,
            frame,
            widgets::columns(nav, right, width),
            &slots,
            output,
            p,
        );
        right = right.saturating_sub(TAB_GAP);
    }
    let slots = bar
        .views
        .iter()
        .map(|(l, hit, active)| (l.as_str(), hit.clone(), *active))
        .collect::<Vec<_>>();
    tab_buttons(
        TabStyle::ViewNav,
        TAB_GAP,
        frame,
        widgets::columns(nav, 1, right.saturating_sub(1)),
        &slots,
        output,
        p,
    );
}

fn scope_bar(frame: &mut Frame, app: &App, scope: Rect, output: &mut Output, p: &Palette) {
    let background = if p.terminal_theme() {
        Role::Bar
    } else {
        Role::Canvas
    };
    frame.render_widget(Block::default().style(p.style(background)), scope);
    widgets::text(
        frame,
        widgets::columns(scope, 0, 5),
        " Ori ",
        p.style(Role::Text).bold(),
    );
    let mut labels = vec![("All Projects".to_owned(), String::new(), false)];
    let counts = app.project_counts("attention");
    let unavailable: HashSet<_> = app
        .unavailable_tabs()
        .into_iter()
        .map(|row| row["project"].as_str().expect("project path"))
        .collect();
    for path in &app.projects {
        let error = unavailable.contains(path.as_str());
        let badge = if error {
            format!("{COUNT_SEPARATOR}{UNREADABLE_MARK}")
        } else {
            count_mark(counts(path))
        };
        let name = widgets::summary_line(
            app.label(path),
            scope
                .width
                .saturating_sub(9 + badge.width() as u16)
                .min(MAX_PROJECT_TAB_NAME_COLUMNS),
        );
        labels.push((name, badge, error));
    }
    let current = match app.loc.project.as_deref() {
        None => Some(0),
        Some(path) => app.projects.iter().position(|p| p == path).map(|i| i + 1),
    };
    let pinned = 1 + usize::from(app.has_pinned_project());
    let pivot = current.unwrap_or(pinned).max(pinned).min(labels.len());
    let hint = format!(" {} ", bindings::NEXT_PROJECT.caption());
    let mut show_hint = scope.width >= PROJECT_HINT_MIN_WIDTH;
    let available = |show_hint| {
        usize::from(scope.width.saturating_sub(5)) - if show_hint { hint.width() } else { 0 }
    };
    let width = |labels: &[(String, String, bool)], items: &[(usize, usize)]| -> usize {
        items
            .iter()
            .flat_map(|&(lo, hi)| &labels[lo..hi])
            .map(|(name, badge, _)| name.width() + badge.width() + 3)
            .sum::<usize>()
            .saturating_sub(1)
    };
    let marker = |name: &str, hidden: &[(String, String, bool)]| {
        if hidden.is_empty() {
            String::new()
        } else if hidden.iter().any(|l| l.2) {
            format!("{name}{UNREADABLE_MARK}")
        } else {
            name.into()
        }
    };
    let all = [(0, labels.len())];
    let mut pin_start = 0;
    let mut pin_end = pinned;
    let (mut lo, mut hi) = (pinned, labels.len());
    if width(&labels, &all) > available(show_hint) {
        labels[0].0 = "All".into();
        if width(&labels, &all) > available(show_hint) {
            (lo, hi) = (pivot, (pivot + 1).min(labels.len()));
            let cost = |labels: &[(String, String, bool)], pin_start, pin_end, lo, hi| {
                let overflow = |hidden: &[(String, String, bool)]| {
                    if hidden.is_empty() {
                        0
                    } else if hidden.iter().any(|label| label.2) {
                        6
                    } else {
                        3
                    }
                };
                let left = if pin_start < pin_end {
                    overflow(&labels[..pin_start]) + overflow(&labels[pin_end..lo])
                } else {
                    overflow(&labels[..lo])
                };
                width(labels, &[(pin_start, pin_end), (lo, hi)]) + left + overflow(&labels[hi..])
            };
            labels[0].0 = "All Projects".into();
            if cost(&labels, 0, pinned, lo, hi) > available(show_hint) {
                labels[0].0 = "All".into();
            }
            if cost(&labels, 0, pinned, lo, hi) > available(show_hint) {
                show_hint = false;
            }
            if cost(&labels, 0, pinned, lo, hi) > available(show_hint) && current != Some(0) {
                pin_start = 1;
            }
            if cost(&labels, pin_start, pinned, lo, hi) > available(show_hint) && current != Some(1)
            {
                pin_end = pin_start.max(usize::from(current == Some(0)));
            }
            if hi > lo && current != Some(lo) {
                let cut =
                    cost(&labels, pin_start, pin_end, lo, hi).saturating_sub(available(show_hint));
                if labels[lo].0.width().saturating_sub(cut) < MIN_CUT_TAB_NAME_COLUMNS {
                    hi = lo;
                }
            }
            loop {
                let (left, right) = (
                    lo > pinned
                        && cost(&labels, pin_start, pin_end, lo - 1, hi) <= available(show_hint),
                    hi < labels.len()
                        && cost(&labels, pin_start, pin_end, lo, hi + 1) <= available(show_hint),
                );
                if left && (!right || pivot - lo < hi - pivot) {
                    lo -= 1;
                } else if right {
                    hi += 1;
                } else {
                    break;
                }
            }
        }
    }
    let mut x = 5;
    let limit = scope.width - if show_hint { hint.width() as u16 } else { 0 };
    let (before_pinned, left) = if pin_start < pin_end {
        (
            marker("+L", &labels[..pin_start]),
            marker("+L", &labels[pin_end..lo]),
        )
    } else {
        (String::new(), marker("+L", &labels[..lo]))
    };
    let right = marker("+R", &labels[hi..]);
    let draw_marker = |frame: &mut Frame, output: &mut Output, x: &mut u16, label: &str| {
        if label.is_empty() {
            return;
        }
        let rect = widgets::columns(
            scope,
            *x,
            (label.width() as u16).min(limit.saturating_sub(*x)),
        );
        if rect.is_empty() {
            return;
        }
        widgets::text(
            frame,
            rect,
            label,
            p.style(if label.ends_with(')') {
                Role::Failure
            } else {
                Role::Muted
            }),
        );
        let left = rect.x.saturating_sub(1).max(scope.x);
        let right = (rect.right() + 1).min(scope.x + limit);
        output
            .targets
            .push((Rect::new(left, rect.y, right - left, 1), Hit::Projects));
        *x += rect.width + 1;
    };
    for (group, overflow) in [(pin_start..pin_end, &before_pinned), (lo..hi, &left)] {
        draw_marker(frame, output, &mut x, overflow);
        for i in group.clone() {
            let (name, badge, error) = &labels[i];
            let right_space = if !right.is_empty() {
                right.width() as u16 + 1
            } else {
                0
            };
            let room = limit.saturating_sub(x + right_space);
            if room < 3 {
                break;
            }
            let name = widgets::summary_line(name, room.saturating_sub(badge.width() as u16 + 2));
            let cell = widgets::columns(scope, x, (name.width() + badge.width() + 2) as u16);
            let active = current == Some(i);
            let edge = if active {
                p.style(Role::Accent).bold()
            } else {
                p.style(Role::Muted)
            };
            frame.render_widget(
                Paragraph::new(Line::from(vec![
                    styled(if active { "[" } else { " " }, edge),
                    styled(name, if *error { p.style(Role::Failure) } else { edge }),
                    styled(
                        badge.clone(),
                        if *error {
                            p.style(Role::Failure)
                        } else {
                            p.style(Role::Needs).bold()
                        },
                    ),
                    styled(if active { "]" } else { " " }, edge),
                ])),
                cell,
            );
            let gap =
                u16::from(i + 1 < group.end || (group.end == pinned && left.is_empty() && lo < hi));
            output
                .targets
                .push((widgets::columns(scope, x, cell.width + gap), Hit::Scope(i)));
            x += cell.width + 1;
        }
    }
    draw_marker(frame, output, &mut x, &right);
    if show_hint {
        let rect = widgets::columns(scope, limit, hint.width() as u16);
        widgets::text(frame, rect, &hint, p.style(Role::Muted));
        output
            .targets
            .push((rect, Hit::Scope((current.unwrap_or(0) + 1) % labels.len())));
    }
}

pub(super) fn record_header(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    output: &mut Output,
    p: &Palette,
) {
    if area.is_empty() {
        return;
    }
    if let Some(task) = &app.inspector {
        let mut labels = task
            .tabs()
            .into_iter()
            .map(|tab| {
                let mut label = tab.label().to_owned();
                if let Some(count) = task.tab_count(tab) {
                    label.push_str(&count_mark(count));
                }
                (tab, label)
            })
            .collect::<Vec<_>>();
        if labels
            .iter()
            .map(|(_, label)| label.width() + 2)
            .sum::<usize>()
            .saturating_sub(2)
            > usize::from(area.width.saturating_sub(TAB_BAR_RESERVED_COLUMNS))
        {
            for (tab, label) in &mut labels {
                *label = tab.label().to_owned();
            }
        }
        let tabs = labels
            .iter()
            .map(|(tab, label)| {
                (
                    label.as_str(),
                    Hit::Inspector(crate::tui::app::InspectorAction::Tab(*tab)),
                    *tab == task.tab,
                )
            })
            .collect::<Vec<_>>();
        let desired = tabs
            .iter()
            .map(|(label, _, _)| label.width() + 2)
            .sum::<usize>()
            .saturating_sub(2);
        let width = (desired as u16).min(area.width.saturating_sub(TAB_BAR_RESERVED_COLUMNS));
        let left = area.width.saturating_sub(width + 1 + RIGHT_MARGIN);
        let mut title = format!(" ┌ TASK {}", task_label(&task.record));
        if title.width() < usize::from(left) {
            title.push_str(&format!(
                " · {} · {}",
                revision_label(&task.record["revision"]),
                app.label(&task.project)
            ));
        }
        widgets::text(
            frame,
            widgets::columns(area, 0, left),
            &cut_before_separator(&title, left),
            p.style(Role::Accent),
        );
        tab_buttons(
            TabStyle::Inspector,
            2,
            frame,
            widgets::columns(area, left + 1, width),
            &tabs,
            output,
            p,
        );
    } else if app.on_decision_card() {
        let title = format!(
            " ┌ DECISION {} · {} · {}",
            task_label(&app.loc.owner),
            app.loc
                .project
                .as_deref()
                .map_or("", |path| app.label(path)),
            revision_label(&app.loc.owner["revision"])
        );
        widgets::text(frame, area, &title, p.style(Role::Accent));
    }
}

fn projects(frame: &mut Frame, app: &App, area: Rect, output: &mut Output, p: &Palette) {
    let selection = DrawContext::new(p, true);
    let counts = app
        .overview
        .as_ref()
        .map(|overview| &overview.status["counts"]);
    let totals = [
        (
            4,
            "All tasks",
            " open",
            matches!(&app.loc.view, View::AllTasks(_)),
            Command::Navigate(Navigation::WorkspaceTasks),
            counts.and_then(|counts| {
                counts["states"]
                    .as_object()
                    .map(|states| states.values().filter_map(serde_json::Value::as_u64).sum())
                    .or_else(|| counts["open_tasks"].as_u64())
            }),
        ),
        (
            5,
            "All flows",
            "",
            matches!(&app.loc.view, View::AllFlows(_)),
            Command::Navigate(Navigation::WorkspaceFlows),
            app.overview
                .as_ref()
                .and_then(|overview| overview.flow_count(None, crate::tui::app::FlowSegment::All)),
        ),
        (
            6,
            "All projects",
            "",
            matches!(&app.loc.view, View::Projects(_)),
            Command::Navigate(Navigation::Projects(ProjectSegment::Active)),
            app.overview.as_ref().map(|_| app.projects.len() as u64),
        ),
    ];
    // Keep the heading, selected project and register action. Drop the gap
    // before dropping a navigation total to make room for the warning.
    const PROJECT_AND_REGISTER: u16 = 2;
    let first_project = optional_rows(area.height, PROJECT_AND_REGISTER, totals.len() as u16 + 2);
    let unavailable = app.unavailable_projects();
    let totals_height = first_project.saturating_sub(1 + u16::from(unavailable > 0));
    for (y, (key, title, suffix, active, command, count)) in
        totals.into_iter().take(totals_height.into()).enumerate()
    {
        let cell = row_within(area, y as u16);
        if cell.is_empty() {
            break;
        }
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                styled(format!(" {key} "), p.style(Role::Muted)),
                styled(
                    title,
                    if active {
                        p.style(Role::Accent).bold().underlined()
                    } else {
                        p.style(Role::Text)
                    },
                ),
            ])),
            cell,
        );
        if let Some(count) = count {
            let count = format!("{count}{suffix} ");
            frame.render_widget(
                Paragraph::new(styled(count, p.style(Role::Muted))).right_aligned(),
                cell,
            );
        }
        output.targets.push((cell, Hit::Cmd(command)));
    }
    if unavailable > 0 {
        frame.render_widget(
            Paragraph::new(styled(
                format!(" {}", unavailable_title(unavailable)),
                p.style(Role::Failure),
            )),
            row_within(area, totals_height),
        );
    }
    if !app.projects.is_empty() {
        frame.render_widget(
            Paragraph::new(styled(" Projects", p.style(Role::Text)).bold()),
            row_within(area, first_project - 1),
        );
    }
    let context = app
        .focused_project()
        .and_then(|index| app.projects.get(index))
        .or(app.loc.project.as_ref())
        .and_then(|path| app.project_error(path));
    let error_lines = context.map(|context| {
        let message = context["message"]
            .as_str()
            .expect("project read error message");
        let fix = context["fix"].as_str().expect("project read error fix");
        Paragraph::new(format!("{message}\n{fix}\n{}", bindings::RETRY.caption()))
            .style(p.style(Role::Failure))
            .wrap(Wrap { trim: true })
    });
    let register_focused = app.focused_project() == Some(app.projects.len());
    let top = app
        .focused_project()
        .unwrap_or(0)
        .min(app.projects.len().saturating_sub(1));
    let error_height = error_lines.as_ref().map_or(0, |widget| {
        optional_rows(
            area.height,
            first_project + PROJECT_AND_REGISTER,
            widget.line_count(area.width) as u16,
        )
    });
    let register_rows = if area.height <= first_project + PROJECT_AND_REGISTER + error_height {
        1
    } else {
        2
    };
    let capacity = area
        .height
        .saturating_sub(first_project + error_height + register_rows);
    let shown = widgets::list(
        app.projects.len(),
        app.project_viewport.anchor(top),
        capacity,
        |_| 1,
        |_| None,
        |_| false,
        false,
    )
    .rows;
    output.outcome.projects = Some(shown.first().map_or(0, |&(i, _)| i));
    if shown.len() < app.projects.len() {
        let hidden = app.projects.len() - shown.len();
        frame.render_widget(
            Paragraph::new(styled(format!(" {hidden} more "), p.style(Role::Muted)))
                .right_aligned(),
            row_within(area, first_project - 1),
        );
    }
    let register_y =
        (first_project + shown.len() as u16 + register_rows - 1).min(area.height.saturating_sub(1));
    let counts = app.project_counts("attention");
    let failed: HashSet<_> = app.failed_projects().collect();
    for (index, y) in shown {
        let path = &app.projects[index];
        let error = failed.contains(path.as_str());
        let name = app.label(path);
        let key = app.distinct_key(path);
        let count = count_mark(counts(path));
        let count = if count.is_empty() {
            count
        } else {
            format!("{count} ")
        };
        let available = area
            .width
            .saturating_sub((count.width() + 1 + 2 * usize::from(error)) as u16);
        let label = if key.is_empty() {
            widgets::summary_line(name, available)
        } else {
            let capacity = available.saturating_sub(1);
            let key_width =
                (key.width() as u16).min(capacity - (name.width() as u16).min(capacity / 2));
            let key = widgets::summary_line(key, key_width);
            let name = widgets::summary_line(name, capacity.saturating_sub(key.width() as u16));
            format!("{key} {name}")
        };
        let cell = row_within(area, first_project + y);
        let (prefix, name) = if key.is_empty() {
            ("", label.as_str())
        } else {
            label.split_once(' ').unwrap_or(("", &label))
        };
        let role = if error { Role::Failure } else { Role::Text };
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                styled(
                    if error {
                        format!(" ! {prefix}")
                    } else {
                        format!(" {prefix}")
                    },
                    p.style(if error { Role::Failure } else { Role::Muted }),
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
            app.focused_project() == Some(index),
        );
        output.targets.push((cell, Hit::Project(path.clone())));
    }
    if let Some(widget) = error_lines {
        let y = area.bottom().saturating_sub(error_height + 1);
        frame.render_widget(
            widget,
            Rect::new(area.x + 1, y, area.width.saturating_sub(1), error_height),
        );
    }
    if area.height > first_project {
        let cell = row_within(area, register_y);
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                styled(
                    format!(" {}", bindings::REGISTER.chord()),
                    p.style(Role::Accent),
                )
                .bold(),
                styled(format!(" {REGISTER_ROW_LABEL}"), p.style(Role::Muted)),
            ])),
            cell,
        );
        selection.select(frame.buffer_mut(), cell, register_focused);
        output
            .targets
            .push((cell, Hit::Cmd(bindings::REGISTER.command())));
    }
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
    let mut inside = widgets::columns(area, u16::from(left), area.width - 1);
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
    frame.buffer_mut().set_style(inside, p.boxed());
    widgets::columns(inside, 1, inside.width.saturating_sub(2))
}

pub(super) fn popup(frame: &mut Frame, app: &App, area: Rect, output: &mut Output, p: &Palette) {
    let width = area.width.min(PROJECT_POPUP_COLUMNS);
    let menu = Rect::new(area.x, area.y, width, area.height);
    let menu = overlay(frame, menu, false, p);
    projects(frame, app, menu, output, p);
}

pub(super) const COMMAND_MIN_ROWS: u16 = MENU_CHROME_ROWS + 1;

pub(super) fn commands(frame: &mut Frame, app: &App, area: Rect, output: &mut Output, p: &Palette) {
    let menu = app.commands.as_ref().expect("commands layer");
    if !menu.picker.unavailable.is_empty() {
        let names = menu
            .picker
            .unavailable
            .iter()
            .map(|path| app.label(path))
            .collect::<Vec<_>>()
            .join(", ");
        let notice = format!(
            " ! {} · {names}",
            unavailable_title(menu.picker.unavailable.len())
        );
        widgets::text(
            frame,
            row_within(area, 1),
            &widgets::summary_line(&notice, area.width),
            p.style(Role::Failure),
        );
    }
    frame.render_widget(
        Paragraph::new(editor_window(&menu.editor, area.width, p.style(Role::Text))),
        row_within(area, 0),
    );
    let selected = DrawContext::new(p, true);
    let page = menu.picker.page(menu.selected, menu.labels().len());
    let visible = widgets::picker_window(
        &page,
        menu.picker.viewport.anchor(menu.selected),
        area.height
            .saturating_sub(MENU_CHROME_ROWS)
            .min(MAX_MENU_ROWS),
    );
    output.outcome.commands = Some(visible.start);
    let labels = menu.labels();
    if labels.len() == 0
        && !menu.picker.more()
        && (menu.picker.loaded() || menu.picker.first_page_pending())
    {
        let (label, role) = if menu.picker.first_page_pending() {
            (" Loading…", Role::Accent)
        } else {
            (" No matching commands", Role::Muted)
        };
        widgets::text(frame, row_within(area, 2), label, p.style(role));
    }
    if page.more() && visible.contains(&page.loaded) {
        let cell = row_within(area, 2 + (page.loaded - visible.start) as u16);
        widgets::more_row(
            frame,
            cell,
            2,
            (
                page.label(),
                menu.selected == page.loaded,
                Hit::Command(page.loaded),
            ),
            output,
            &selected,
        );
    }
    for (offset, (index, label)) in labels
        .enumerate()
        .take(visible.end)
        .skip(visible.start)
        .enumerate()
    {
        let line = row_within(area, 2 + offset as u16);
        widgets::text(
            frame,
            line,
            &format!(
                "  {}",
                widgets::summary_line(label, line.width.saturating_sub(2))
            ),
            p.style(Role::Text),
        );
        selected.select(frame.buffer_mut(), line, index == menu.selected);
        output.targets.push((line, Hit::Command(index)));
    }
    if let Some(error) = &menu.picker.error {
        widgets::text(
            frame,
            row_within(area, area.height.saturating_sub(1)),
            error,
            p.style(Role::Failure),
        );
    }
}

pub(super) const ACTION_MIN_ROWS: u16 = 4; // Borders, optional link prompt and selection.

pub(super) fn actions(frame: &mut Frame, app: &App, area: Rect, output: &mut Output, p: &Palette) {
    let width = area.width.saturating_sub(2).min(ACTIONS_COLUMNS);
    if let Some(choices) = app.link_choices() {
        let len = choices.links.len() + usize::from(choices.picker.more());
        let height = (len as u16 + 3).min(area.height);
        let panel = modal(frame, area, width, height, "Remove link", None, p);
        let owner = &choices.owner["id"];
        let id = owner.as_str().expect("link owner");
        let line = super::controls::line;
        line(
            frame,
            row_within(panel, 0),
            choices
                .picker
                .error
                .as_deref()
                .unwrap_or(&format!(" Remove a link from {id}")),
            if choices.picker.error.is_some() {
                Role::Failure
            } else {
                Role::Text
            },
            p,
        );
        let selection = DrawContext::new(p, true);
        let page = choices.picker.page(choices.selected, choices.links.len());
        let visible = widgets::picker_window(
            &page,
            choices.picker.viewport.anchor(choices.selected),
            panel.height.saturating_sub(1),
        );
        output.outcome.links = Some(visible.start);
        output.placement.selected = None;
        for (offset, index) in visible.enumerate() {
            let cell = row_within(panel, offset as u16 + 1);
            if index == choices.links.len() {
                widgets::more_row(
                    frame,
                    cell,
                    1,
                    (
                        page.label(),
                        choices.selected == index,
                        Hit::LinkChoice(index),
                    ),
                    output,
                    &selection,
                );
                continue;
            }
            let copy = crate::tui::form::link_text(&choices.links[index], owner);
            line(frame, cell, &format!(" {copy}"), Role::Text, p);
            selection.select(frame.buffer_mut(), cell, index == choices.selected);
            if index == choices.selected {
                output.placement.selected = Some(cell);
            }
            output.targets.push((cell, Hit::LinkChoice(index)));
        }
        return;
    }
    let items = bindings::action_items(app);
    let has_separator = items
        .iter()
        .any(|(binding, _)| binding.action == Action::Menu(crate::tui::bindings::TaskAction::Move));
    let height = (items.len() as u16 + 2 + u16::from(has_separator)).min(area.height);
    let panel = modal(frame, area, width, height, "Actions", None, p);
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
        let label =
            widgets::summary_line(disabled.unwrap_or(binding.label()), width.saturating_sub(4));
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                styled(format!(" {}  ", binding.chord()), p.style(Role::Text)).bold(),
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
            output.targets.push((cell, Hit::Menu(index)));
        }
        y += 1;
    }
}
