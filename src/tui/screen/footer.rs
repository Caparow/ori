use super::chrome::{ViewBar, details_fit};
use super::*;
use crate::tui::bindings::{self, Binding, HintId, Shown};

impl Shown {
    fn parts(&self, compact: bool) -> (&'static str, &str) {
        let spec = self.id.spec();
        if compact {
            (spec.short_key, &self.short)
        } else {
            (spec.key, &self.label)
        }
    }
}

struct Fitted<'a> {
    index: usize,
    key: &'static str,
    label: &'a str,
    x: usize,
}
impl Fitted<'_> {
    fn width(&self) -> usize {
        self.key.width() + 1 + self.label.width()
    }
}

fn layout<'a>(hints: &'a [Shown], indices: &[usize], compact: bool, gap: usize) -> Vec<Fitted<'a>> {
    let mut x = 0;
    indices
        .iter()
        .map(|&index| {
            let (key, label) = hints[index].parts(compact);
            let entry = Fitted {
                index,
                key,
                label,
                x,
            };
            x += entry.width() + gap;
            entry
        })
        .collect()
}
fn used(row: &[Fitted<'_>]) -> usize {
    row.last().map_or(0, |h| h.x + h.width())
}

// Both terminal surfaces have one row. The last remaining hint is clipped by the buffer.
fn fit(hints: &[Shown], width: usize) -> Vec<Fitted<'_>> {
    let mut indices = (0..hints.len()).collect::<Vec<_>>();
    indices.sort_by_key(|&i| hints[i].id);
    let tier = |i: usize| hints[i].id.spec().tier;
    let full = layout(hints, &indices, false, SEPARATOR.width());
    if used(&full) <= width {
        return full;
    }
    loop {
        let row = layout(hints, &indices, true, SEPARATOR.width());
        if used(&row) <= width {
            return row;
        }
        let Some((position, _)) = indices
            .iter()
            .enumerate()
            .rev()
            .filter(|&(_, &i)| tier(i) < 5)
            .min_by_key(|&(_, &i)| tier(i))
        else {
            break;
        };
        indices.remove(position);
    }
    for id in [
        HintId::Open,
        HintId::Enter,
        HintId::RegisterHere,
        HintId::Keys,
        HintId::Submit,
    ] {
        let row = layout(hints, &indices, true, 2);
        if used(&row) <= width || indices.len() <= 1 {
            return row;
        }
        indices.retain(|&i| hints[i].id != id);
    }
    layout(hints, &indices, true, 2)
}

#[cfg(test)]
pub(in crate::tui) fn test_fit(input: Vec<(HintId, &str, Option<&str>)>, width: usize) -> String {
    let hints = input
        .into_iter()
        .map(|(id, label, short)| {
            let spec = id.spec();
            let short = short.unwrap_or(if label == spec.label || id == HintId::Details {
                spec.short_label
            } else {
                label
            });
            Shown {
                binding: bindings::OPEN,
                id,
                label: label.to_owned(),
                short: short.to_owned(),
            }
        })
        .collect::<Vec<_>>();
    let mut line = String::new();
    for item in fit(&hints, width) {
        if item.x > 0 {
            line.push_str(if item.x - line.width() == 2 {
                "  "
            } else {
                SEPARATOR
            });
        }
        line.push_str(item.key);
        line.push(' ');
        line.push_str(item.label);
    }
    line
}

fn push_hint(
    line: &mut Line<'static>,
    targets: &mut Vec<(u16, u16, Binding)>,
    width: usize,
    binding: Binding,
    key: &'static str,
    label: &str,
    p: &Palette,
) {
    let x = line.width();
    if x < width {
        line.push_span(styled(key, p.style(Role::Accent).bold()));
        line.push_span(styled(format!(" {label}"), p.style(Role::Muted)));
        targets.push((x as u16, (line.width().min(width) - x) as u16, binding));
    }
}

pub(super) fn hint_line(
    hints: &[Shown],
    width: usize,
    p: &Palette,
) -> (Line<'static>, Vec<(u16, u16, Binding)>) {
    let mut line = Line::default();
    let mut targets = Vec::new();
    for entry in fit(hints, width) {
        if entry.x > 0 {
            let sep = if entry.x - line.width() == 2 {
                "  "
            } else {
                SEPARATOR
            };
            line.push_span(styled(sep, p.style(Role::Faint)));
        }
        push_hint(
            &mut line,
            &mut targets,
            width,
            hints[entry.index].binding,
            entry.key,
            entry.label,
            p,
        );
    }
    (line, targets)
}

pub(super) fn hint_hits(
    output: &mut Output,
    area: Rect,
    targets: Vec<(u16, u16, Binding)>,
    hit: impl Fn(Binding) -> Hit,
) {
    for (x, width, binding) in targets {
        let left = (area.x + x).saturating_sub(1);
        let right = (area.x + x + width + 1).min(area.right());
        output
            .targets
            .push((Rect::new(left, area.y, right - left, 1), hit(binding)));
    }
}

pub(super) struct Footer {
    line: Line<'static>,
    targets: Vec<(u16, u16, Binding)>,
    status: Option<String>,
    pub shows_unavailable: bool,
    pub shows_retry: bool,
}

pub(super) fn content_hints(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    place: bindings::Place,
    output: &mut Output,
    p: &Palette,
) {
    if area.is_empty() {
        return;
    }
    let mut line = Line::default();
    let mut targets = Vec::new();
    let discovery = matches!(place, bindings::Place::Discovery);
    for binding in bindings::layer_bindings(app, place) {
        if !line.spans.is_empty() {
            line.push_span(styled(
                if discovery { "  " } else { SEPARATOR },
                p.style(Role::Faint),
            ));
        }
        push_hint(
            &mut line,
            &mut targets,
            area.width.into(),
            binding,
            binding.chord(),
            binding.label(),
            p,
        );
    }
    frame.render_widget(Paragraph::new(line), area);
    if discovery {
        hint_hits(output, area, targets, |b| Hit::Cmd(b.command()));
    } else {
        hint_hits(output, area, targets, Hit::Binding);
    }
}

pub(super) fn retry_width() -> u16 {
    (bindings::RETRY.chord().width() + 1 + bindings::RETRY.label().width()) as u16
}

pub(super) fn compact_unreadable(p: &Palette) -> Footer {
    let mut line = Line::from(vec![
        styled("Unreadable", p.style(Role::Failure)),
        styled(SEPARATOR, p.style(Role::Faint)),
    ]);
    let retry = bindings::RETRY;
    let mut targets = Vec::new();
    push_hint(
        &mut line,
        &mut targets,
        usize::MAX,
        retry,
        retry.chord(),
        retry.label(),
        p,
    );
    Footer {
        line,
        targets,
        status: None,
        shows_unavailable: true,
        shows_retry: true,
    }
}

pub(super) fn fit_footer(
    app: &App,
    terminal: Rect,
    p: &Palette,
    (bar, instant): (&ViewBar, Instant),
    decision_context_hint: bool,
    (tree_status, page): (Option<&str>, Option<crate::tui::picker::ListPage>),
) -> Footer {
    if let Some(toast) = &app.toast
        && instant < toast.expires
        && !matches!(app.top_layer(), Layer::Discard | Layer::RemoveLink)
    {
        let cells = terminal.width.saturating_sub(1);
        let notice = if toast.failure {
            styled(
                widgets::summary_line(&toast.text, cells),
                p.style(Role::Failure),
            )
        } else {
            styled(
                widgets::summary_line(&format!("✓ {}", toast.text), cells),
                p.style(Role::Success),
            )
        };
        return Footer {
            line: Line::from(notice),
            targets: Vec::new(),
            status: None,
            shows_unavailable: false,
            shows_retry: false,
        };
    }
    let option_status =
        (app.top_layer() == Layer::Decision && !app.decision_expanded && !app.rows.is_empty())
            .then(|| format!("option {} of {}", app.loc.index + 1, app.rows.len()));
    let search_status = (app.top_layer() == Layer::Search).then(|| {
        let results = &app.search.as_ref().expect("search layer").results;
        if results.len() == 0 {
            String::new()
        } else {
            match results.len() {
                1 => "1 match".to_owned(),
                count => format!("{count} matches"),
            }
        }
    });
    let status = if app.preparing() {
        app.status.as_str()
    } else if matches!(app.prompt, Some(crate::tui::app::Prompt::ChooseProject)) {
        crate::tui::app::CHOOSE_PROJECT_FIRST
    } else if app.loc.view == View::File {
        ""
    } else if let Some(status) = search_status.as_deref() {
        status
    } else if app.top_layer() == Layer::Task
        && let Some(marker) = tree_status
    {
        marker
    } else if app.view_error().is_some()
        || matches!(
            app.top_layer(),
            Layer::Task
                | Layer::Discard
                | Layer::Form
                | Layer::Commands
                | Layer::MoveResult
                | Layer::Review
                | Layer::RemoveLink
                | Layer::Keys
                | Layer::Actions
        )
    {
        ""
    } else if app.loc.view == View::Workspace && !app.view_loaded() && app.view_loading() {
        "Loading…"
    } else {
        option_status
            .as_deref()
            .or(tree_status)
            .unwrap_or(app.status.as_str())
    };
    let unavailable = app
        .availability()
        .count
        .filter(|_| matches!(app.top_layer(), Layer::Browse | Layer::Projects))
        .map(unavailable_title);
    let mut status = clean(status).replace(['\n', '\t'], " ");
    let position = page.filter(|page| page.loaded > 0).map(|page| {
        format!(
            "{}/{}{}",
            page.position,
            page.loaded,
            if page.unread { "+" } else { "" }
        )
    });
    if let Some(position) = &position {
        if !status.is_empty() {
            status.push_str("  ");
        }
        status.push_str(position);
    }
    if let Some(title) = &unavailable
        && !status.contains(title)
    {
        if !status.is_empty() {
            status.push_str(SEPARATOR);
        }
        status.push_str(title);
    }
    let content_height = terminal
        .height
        .saturating_sub(if is_short(terminal) { 2 } else { 3 });
    let show_details_hint = details_fit(terminal.width, content_height);
    let cue = bar
        .segments
        .iter()
        .any(|(_, hit, active)| matches!(hit, Hit::CycleSegment) && !*active);
    let hints = bindings::frame_hints(
        app,
        !bar.discovery,
        show_details_hint,
        decision_context_hint,
    )
    .into_iter()
    .filter(|b| !cue || b.id != HintId::Segment)
    .collect::<Vec<_>>();
    let capacity = usize::from(terminal.width).saturating_sub(1);
    let required_width = |tier| {
        let required = (0..hints.len())
            .filter(|&i| hints[i].id.spec().tier >= tier)
            .collect::<Vec<_>>();
        used(&layout(&hints, &required, true, SEPARATOR.width()))
    };
    let need = required_width(4);
    let has_notice = unavailable.is_some();
    let status = if !status.is_empty() && need + status.width() + 2 <= capacity {
        Some(status)
    } else if let Some(title) = unavailable {
        let counts = match position {
            Some(position) => format!("{position}{SEPARATOR}{title}"),
            None => title,
        };
        (required_width(5) + counts.width() + 2 <= capacity).then_some(counts)
    } else {
        position.filter(|s| need + s.width() + 2 <= capacity)
    };
    let width = capacity - status.as_ref().map_or(0, |s| s.width() + 2);
    let (line, targets) = hint_line(&hints, width, p);
    let shows_retry = targets
        .iter()
        .any(|(_, _, binding)| binding.hint() == Some(HintId::Retry));
    Footer {
        line,
        targets,
        shows_unavailable: has_notice && status.is_some(),
        shows_retry,
        status,
    }
}

pub(super) fn draw(
    frame: &mut Frame,
    footer: Footer,
    area: Rect,
    output: &mut Output,
    p: &Palette,
) {
    frame.render_widget(Block::default().style(p.style(Role::Bar)), area);
    let Footer {
        line,
        targets,
        status,
        ..
    } = footer;
    let start = area.x + 1;
    frame.render_widget(
        Paragraph::new(line),
        Rect::new(start, area.y, area.width.saturating_sub(1), 1),
    );
    hint_hits(
        output,
        Rect::new(start, area.y, area.width.saturating_sub(1), 1),
        targets,
        Hit::Binding,
    );
    if let Some(status) = status {
        let width = status.width() as u16 + 1;
        let cell = Rect::new(area.right() - width, area.y, width, 1);
        frame.render_widget(Paragraph::new(styled(status, p.style(Role::Muted))), cell);
    }
}
