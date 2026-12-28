use super::*;

const FOREGROUND_ROLES: [theme::Role; 12] = [
    theme::Role::Text,
    theme::Role::Ident,
    theme::Role::Muted,
    theme::Role::Faint,
    theme::Role::Guide,
    theme::Role::Accent,
    theme::Role::Progress,
    theme::Role::SelectionText,
    theme::Role::Success,
    theme::Role::Failure,
    theme::Role::Attention,
    theme::Role::Needs,
];

const MINIMUM_TEXT_CONTRAST: f64 = 4.5;

const MINIMUM_INDICATOR_CONTRAST: f64 = 3.0;

const MINIMUM_LAYER_STEP: f64 = 1.08;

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
fn a_glow_alternates_between_normal_and_bold_on_the_sixteen_colour_theme() {
    let theme = theme::Theme::Terminal;
    let bold = |frame| {
        mark_at_frame("waiting", frame, theme)
            .1
            .add_modifier
            .contains(ratatui::style::Modifier::BOLD)
    };
    assert_eq!(
        [bold(0), bold(1), bold(2), bold(3)],
        [false, false, true, false]
    );
}

#[test]
fn every_glowing_role_shows_three_distinct_steps_on_the_sixteen_colour_theme() {
    use ratatui::style::Modifier;
    let palette = theme::Theme::Terminal.palette();
    for role in [
        theme::Role::Needs,
        theme::Role::Failure,
        theme::Role::Attention,
    ] {
        let step = |glow| {
            let style = palette.glow(role, glow);
            if role == theme::Role::Attention {
                assert_eq!(style.fg, Some(ratatui::style::Color::Yellow));
            }
            (
                style.fg,
                style.add_modifier.contains(Modifier::BOLD),
                style.add_modifier.contains(Modifier::DIM),
            )
        };
        let steps = [
            step(super::animation::Glow::Dim),
            step(super::animation::Glow::Mid),
            step(super::animation::Glow::Bright),
        ];
        assert_ne!(steps[0], steps[1], "{role:?}");
        assert_ne!(steps[1], steps[2], "{role:?}");
        assert_ne!(steps[0], steps[2], "{role:?}");
    }
}

#[test]
fn every_design_contrast_pair_meets_its_ratio() {
    use theme::Role::*;
    type Pair = (theme::Role, theme::Role, f64);
    let on_layers = |role, ratios: [f64; 3]| -> [Pair; 3] {
        [
            (role, Canvas, ratios[0]),
            (role, Surface, ratios[1]),
            (role, Bar, ratios[2]),
        ]
    };
    let design: [(theme::Theme, Vec<Pair>); 2] = [
        (
            theme::Theme::Light,
            [
                on_layers(Text, [15.19, 16.83, 13.83]),
                on_layers(Ident, [8.08, 8.95, 7.35]),
                on_layers(Muted, [5.86, 6.49, 5.33]),
                on_layers(Accent, [6.08, 6.73, 5.53]),
                on_layers(Progress, [5.96, 6.60, 5.42]),
                on_layers(Needs, [7.31, 8.09, 6.65]),
                on_layers(Failure, [5.55, 6.14, 5.05]),
                on_layers(Attention, [6.09, 6.74, 5.54]),
                on_layers(Success, [5.62, 6.22, 5.11]),
            ]
            .concat()
            .into_iter()
            .chain([
                (SelectionText, Selection, 13.34),
                (Guide, Canvas, 3.79),
                (Guide, Surface, 4.19),
                (CursorEdge, Canvas, 5.55),
            ])
            .collect(),
        ),
        (
            theme::Theme::Dark,
            [
                on_layers(Text, [17.08, 15.01, 12.26]),
                on_layers(Ident, [11.54, 10.14, 8.28]),
                on_layers(Muted, [8.27, 7.27, 5.94]),
                on_layers(Accent, [8.08, 7.10, 5.80]),
                on_layers(Progress, [9.27, 8.14, 6.65]),
                on_layers(Needs, [8.16, 7.17, 5.85]),
                on_layers(Failure, [7.29, 6.41, 5.23]),
                on_layers(Attention, [13.11, 11.52, 9.41]),
                on_layers(Success, [11.51, 10.11, 8.26]),
            ]
            .concat()
            .into_iter()
            .chain([
                (SelectionText, Selection, 12.17),
                (Guide, Canvas, 4.76),
                (Guide, Surface, 4.19),
                (CursorEdge, Canvas, 13.11),
            ])
            .collect(),
        ),
    ];
    for (theme, pairs) in design {
        let palette = theme.palette();
        for (fg, bg, expected) in pairs {
            let ratio = contrast(rgb(palette.style(fg).fg), rgb(palette.style(bg).bg));
            assert_eq!(
                (ratio * RATIO_PRECISION).round() / RATIO_PRECISION,
                expected,
                "{theme:?} {fg:?} on {bg:?}"
            );
            let minimum = match fg {
                Guide | CursorEdge => MINIMUM_INDICATOR_CONTRAST,
                SelectionText => 7.0,
                _ => MINIMUM_TEXT_CONTRAST,
            };
            assert!(ratio >= minimum, "{theme:?} {fg:?} on {bg:?} {ratio}");
        }
        let background = |role| rgb(palette.style(role).bg);
        for (upper, lower) in [(Canvas, Surface), (Surface, Bar)] {
            let step = contrast(background(upper), background(lower));
            assert!(
                step >= MINIMUM_LAYER_STEP,
                "{theme:?} {upper:?} to {lower:?} {step}"
            );
        }
    }
}

#[test]
fn terminal_theme_uses_default_colours_attributes_and_ansi_slots_only() {
    use theme::Role::*;
    let palette = theme::Theme::Terminal.palette();
    for role in [Canvas, Surface, Selection, Bar, CursorEdge]
        .into_iter()
        .chain(FOREGROUND_ROLES)
    {
        let style = palette.style(role);
        assert!(
            ansi_or_default(style.fg) && ansi_or_default(style.bg),
            "{role:?} {style:?}"
        );
    }
    use ratatui::style::{Color, Modifier};
    assert_eq!(palette.style(Progress).fg, Some(Color::Cyan));
    let ident = palette.style(Ident);
    assert_eq!(ident.fg, Some(Color::Reset));
    assert!(!ident.add_modifier.contains(Modifier::DIM));
    assert!(palette.style(Guide).add_modifier.contains(Modifier::DIM));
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
            .patch(palette.style(Role::CursorEdge));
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
            .patch(palette.style(Role::CursorEdge));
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
    assert_eq!(rows.len(), 1, "{screen}");
    assert_eq!(rows[0].height, 1);
    let lines = screen.lines().collect::<Vec<_>>();
    let heading = lines[usize::from(rows[0].y)]
        .chars()
        .skip(usize::from(rows[0].x))
        .collect::<String>();
    assert!(heading.starts_with("▌13:45"), "{screen}");
    assert!(heading.contains("Timeline sample"), "{screen}");
    press(&mut app, KeyCode::Char('i'));
    assert!(render(&mut app, 80, 24).0.contains("Inspect the new lamp."));
    assert_eq!(screen.matches('▌').count(), 1, "{screen}");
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
                .patch(palette.style(Role::CursorEdge)),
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
                    let (_, outcome) = screen::draw(
                        frame,
                        &app,
                        &palette,
                        jiff::Timestamp::UNIX_EPOCH,
                        std::time::Instant::now(),
                    );
                    app.apply_frame(outcome);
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
                    if on_fill(cell) && y >= 3 {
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
fn focused_sidebar_and_popup_use_the_same_picker() {
    for width in [99, 100] {
        let mut app = ready();
        press(&mut app, KeyCode::Char('1'));
        let (screen, _) = render(&mut app, width, 32);
        assert!(screen.contains("All Projects"));
        key(
            &mut app,
            KeyEvent::new(KeyCode::Char('P'), KeyModifiers::NONE),
        )
        .unwrap();
        assert!(app.project_popup());
        assert!(render(&mut app, width, 32).0.contains("All projects"));
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Enter);
        assert_eq!(app.loc.project.as_deref(), Some("/work/Beta"));
        press(&mut app, KeyCode::Esc);
        assert!(matches!(app.loc.view, View::Workspace));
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

const LIST_COLUMNS_AT_160: u16 = 106;

#[test]
fn rail_divider_is_faint_in_every_theme() {
    for theme in THEMES {
        let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
        empty_project_overview(&mut app);
        let (buffer, _) =
            render_buffer_with_theme(&mut app, 160, 24, jiff::Timestamp::UNIX_EPOCH, theme);
        let x = LIST_COLUMNS_AT_160;
        let faint = theme.palette().style(theme::Role::Faint).fg;
        let dividers = (3..23)
            .filter(|y| buffer[(x, *y)].symbol() == "│")
            .collect::<Vec<_>>();
        assert!(!dividers.is_empty(), "{theme:?}");
        for y in dividers {
            if theme.palette().terminal_theme() {
                assert!(
                    buffer[(x, y)]
                        .modifier
                        .contains(ratatui::style::Modifier::DIM)
                );
                continue;
            }
            assert_eq!(Some(buffer[(x, y)].fg), faint, "{theme:?} row {y}");
        }
    }
}

#[test]
fn review_role_and_column_contracts() {
    use theme::Role;
    let now = jiff::Timestamp::UNIX_EPOCH;
    for theme in THEMES {
        let palette = theme.palette();
        for (width, height) in [(80, 24), (120, 40), (160, 40)] {
            let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
            overview_reply(
                &mut app,
                json!({"projects":[{"project":PROJECT,"attention":2}],"counts":{"attention":2,"open_decisions":2,"blocked":0},"decisions_open":[{"project":PROJECT,"id":"BCN-Q-1","title":"First?","option_previews":[],"desc_truncated":false,"options_total":0,"type":"decision"},{"project":PROJECT,"id":"BCN-Q-2","title":"Second?","option_previews":[],"desc_truncated":false,"options_total":0,"type":"decision"}]}),
                vec![],
            );
            let (buffer, hits) = render_buffer_with_theme(&mut app, width, height, now, theme);
            let expected = |role| drawn(palette.style(Role::Canvas).patch(palette.style(role)));
            let row = hits
                .iter()
                .find_map(|(rect, hit)| matches!(hit, Hit::Open(0)).then_some(*rect))
                .unwrap();
            assert_eq!(buffer[(row.x, row.y)].symbol(), "▌");
            assert_eq!(
                cell_drawn(&buffer[(row.x, row.y)]),
                expected(Role::CursorEdge)
            );
            let second = hits
                .iter()
                .find_map(|(rect, hit)| matches!(hit, Hit::Open(1)).then_some(*rect))
                .unwrap();
            assert_eq!(
                cell_drawn(&buffer[(second.x + 1, second.y)]),
                if palette.terminal_theme() {
                    expected(Role::Needs)
                } else {
                    drawn(
                        palette
                            .style(Role::Surface)
                            .patch(palette.style(Role::Needs)),
                    )
                }
            );
            assert_eq!(row.height, 1);
            app.project(PROJECT.to_owned());
            respond(&mut app, json!({"items":[]}));
            app.rows = vec![
                json!({"id":"BCN-T-3","title":"Release","depth":0,"status":"planned"}),
                json!({"id":"BCN-M-4","title":"Commission the lantern","depth":1,"status":"in-progress","has_children":true,"expanded":true}),
            ];
            app.loc.index = 1;
            let (buffer, hits) = render_buffer_with_theme(&mut app, width, height, now, theme);
            let row = hits
                .iter()
                .find_map(|(rect, hit)| matches!(hit, Hit::Open(1)).then_some(*rect))
                .unwrap();
            let prefix: String = (row.x..row.x + 16)
                .map(|x| buffer[(x, row.y)].symbol())
                .collect();
            assert!(
                prefix.contains('▌') && prefix.contains("▾ BCN-M-4 ◌"),
                "{prefix}"
            );
            let toggle = hits
                .iter()
                .find_map(|(rect, hit)| matches!(hit, Hit::TreeToggle(1)).then_some(*rect))
                .unwrap();
            assert_eq!(toggle.width, 3);
            assert_eq!(buffer[(toggle.x + 1, toggle.y)].symbol(), "▾");
            assert!(row.contains((toggle.x, toggle.y).into()));
            let mut app = ready();
            press(&mut app, KeyCode::Char('N'));
            let (buffer, hits) = render_buffer_with_theme(&mut app, width, height, now, theme);
            assert!(
                hits.iter()
                    .any(|(r, h)| matches!(h, Hit::Field(0)) && !r.is_empty()),
                "missing first field"
            );
            for (rect, hit) in hits {
                if matches!(hit, Hit::Field(_)) {
                    assert!(rect.bottom() < height && rect.right() <= width);
                }
            }
            assert!(buffer.content().iter().any(|c| c.symbol() == "▌"));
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
                ("█", Role::Success),
                ("▒", Role::Progress),
                ("░", Role::Guide),
            ] {
                let cell = buffer
                    .content()
                    .iter()
                    .find(|c| c.symbol() == glyph)
                    .expect("flow cell");
                let boxed = if palette.terminal_theme() {
                    expected(role)
                } else {
                    drawn(palette.style(Role::Surface).patch(palette.style(role)))
                };
                assert_eq!(cell_drawn(cell), boxed, "{glyph} {width}");
            }
        }
    }
}

#[test]
fn regression_selection_edge() {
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
            let palette = theme::Theme::Dark.palette();
            let (buffer, hits) = render_buffer_with_theme(
                &mut app,
                width,
                24,
                jiff::Timestamp::UNIX_EPOCH,
                theme::Theme::Dark,
            );
            let role = palette.style(theme::Role::Selection).bg.unwrap();
            let selected = hits
                .iter()
                .find_map(|(r, h)| match h {
                    Hit::Open(i) if *i == app.loc.index => Some(r),
                    Hit::SearchResult(i) if *i == app.search.as_ref().unwrap().selected => Some(r),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("{name} {width} missing selection target"));
            assert_eq!(
                buffer[(selected.x, selected.y)].symbol(),
                "▌",
                "{name} {width}"
            );

            for (rect, hit) in hits {
                if matches!(hit, Hit::Open(_) | Hit::SearchResult(_))
                    && buffer[(rect.x, rect.y)].symbol() == "▌"
                {
                    assert_eq!(
                        buffer[(rect.right() - 1, rect.y)].bg,
                        role,
                        "{name} {width} {rect:?}"
                    );
                }
            }
            assert!(
                buffer.content().iter().any(|cell| cell.symbol() == "▌"),
                "{name} {width}"
            );
        }
    }
}

#[test]
fn modal_background_has_reference_scrim() {
    let mut app = ready();
    let now = jiff::Timestamp::UNIX_EPOCH;
    let theme = theme::Theme::Dark;
    let (before, _) = render_buffer_with_theme(&mut app, 160, 48, now, theme);
    press(&mut app, KeyCode::Char(':'));
    let (after, _) = render_buffer_with_theme(&mut app, 160, 48, now, theme);
    let palette = theme.palette();
    let (surface, canvas) = ((1, 4), (155, 44));
    assert_eq!(
        rgb(Some(before[surface].bg)),
        rgb(palette.style(theme::Role::Surface).bg)
    );
    assert_eq!(
        rgb(Some(before[canvas].bg)),
        rgb(palette.style(theme::Role::Canvas).bg)
    );
    // Scrim: (c * 44 + overlay * 56 + 50) / 100 toward #070b1c.
    assert_eq!(rgb(Some(after[surface].bg)), [0x0c, 0x12, 0x2b]);
    assert_eq!(rgb(Some(after[canvas].bg)), [0x08, 0x0d, 0x20]);
    assert_eq!(after[surface].symbol(), before[surface].symbol());
    let text = rgb(palette.style(theme::Role::Text).fg);
    let column = |x: u16| (0..before.area.height).map(move |y| (x, y));
    let text_cell = (0..10)
        .flat_map(column)
        .find(|&cell| rgb(Some(before[cell].fg)) == text)
        .expect("text cell outside the modal");
    assert_eq!(rgb(Some(after[text_cell].fg)), [0x6d, 0x71, 0x80]);
}

#[test]
fn empty_workspace_scope_bar_uses_canvas_at_80_by_24() {
    use theme::Role;
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({"projects": [], "counts": {"attention": 0, "open_decisions": 0, "blocked": 0}}),
        vec![],
    );
    for theme in [theme::Theme::Light, theme::Theme::Dark] {
        let palette = theme.palette();
        let (buffer, _) =
            render_buffer_with_theme(&mut app, 80, 24, jiff::Timestamp::UNIX_EPOCH, theme);
        for x in 0..80 {
            assert_eq!(
                Some(buffer[(x, 0)].bg),
                palette.style(Role::Canvas).bg,
                "{theme:?} scope bar at column {x}"
            );
        }
        assert_eq!(Some(buffer[(0, 1)].bg), palette.style(Role::Bar).bg);
    }
}

#[test]
fn rgb_surface_and_canvas_match_reference_regions() {
    let mut app = ready();
    for theme in [theme::Theme::Dark, theme::Theme::Light] {
        let palette = theme.palette();
        let (buffer, _) =
            render_buffer_with_theme(&mut app, 160, 48, jiff::Timestamp::UNIX_EPOCH, theme);
        assert_eq!(
            Some(buffer[(30, 44)].bg),
            palette.style(theme::Role::Surface).bg
        );
        assert_eq!(
            Some(buffer[(155, 44)].bg),
            palette.style(theme::Role::Canvas).bg
        );
        assert_eq!(
            Some(buffer[(0, 0)].bg),
            palette.style(theme::Role::Canvas).bg
        );
        press(&mut app, KeyCode::Char(':'));
        let (modal, _) =
            render_buffer_with_theme(&mut app, 160, 48, jiff::Timestamp::UNIX_EPOCH, theme);
        let panel = modal
            .content()
            .iter()
            .enumerate()
            .find(|(index, cell)| {
                *index > 3 * 160
                    && cell.symbol() == "┌"
                    && cell.fg == palette.style(theme::Role::Accent).fg.unwrap()
            })
            .expect("modal accent border");
        assert_eq!(Some(panel.1.bg), palette.style(theme::Role::Surface).bg);
        press(&mut app, KeyCode::Esc);
    }
}

mod quantisation {
    use super::{MINIMUM_INDICATOR_CONTRAST, MINIMUM_TEXT_CONTRAST, contrast, rgb, theme};
    use theme::Role::*;

    const CUBE_LEVELS: [u8; 6] = [0x00, 0x5f, 0x87, 0xaf, 0xd7, 0xff];
    const CUBE_FIRST: usize = 16;
    const GREY_FIRST: usize = 232;
    const GREY_LAST_STEP: usize = 23;
    const GREY_BASE: usize = 8;
    const GREY_STEP: i32 = 10;
    const GREY_CEILING: usize = 238;
    const GREY_FLOOR: i32 = 3;

    fn cube_axis(v: u8) -> usize {
        if v < 48 {
            0
        } else if v < 114 {
            1
        } else {
            (usize::from(v) - 35) / 40
        }
    }

    fn distance(a: [u8; 3], b: [u8; 3]) -> i32 {
        (0..3)
            .map(|i| (i32::from(a[i]) - i32::from(b[i])).pow(2))
            .sum()
    }

    fn index_rgb(index: usize) -> [u8; 3] {
        if index >= GREY_FIRST {
            let grey = (GREY_BASE + GREY_STEP as usize * (index - GREY_FIRST)) as u8;
            return [grey; 3];
        }
        let cube = index - CUBE_FIRST;
        [
            CUBE_LEVELS[cube / 36],
            CUBE_LEVELS[cube / 6 % 6],
            CUBE_LEVELS[cube % 6],
        ]
    }

    /// Port of tmux colour.c `colour_find_rgb`: the xterm-256 index tmux emits for an RGB colour
    /// when the outer terminal lacks RGB. Ori always emits 38;2 and 48;2, so this models tmux.
    fn colour_find_rgb([r, g, b]: [u8; 3]) -> usize {
        let (qr, qg, qb) = (cube_axis(r), cube_axis(g), cube_axis(b));
        let cube = [CUBE_LEVELS[qr], CUBE_LEVELS[qg], CUBE_LEVELS[qb]];
        let cube_index = CUBE_FIRST + 36 * qr + 6 * qg + qb;
        if cube == [r, g, b] {
            return cube_index;
        }
        let average = (usize::from(r) + usize::from(g) + usize::from(b)) / 3;
        let grey_step = if average > GREY_CEILING {
            GREY_LAST_STEP
        } else {
            ((average as i32 - GREY_FLOOR) / GREY_STEP) as usize
        };
        let grey = (GREY_BASE + GREY_STEP as usize * grey_step) as u8;
        if distance([grey; 3], [r, g, b]) < distance(cube, [r, g, b]) {
            GREY_FIRST + grey_step
        } else {
            cube_index
        }
    }

    #[test]
    fn colour_find_rgb_maps_near_black_to_cube_black_like_tmux() {
        assert_eq!(index_rgb(CUBE_FIRST), [0; 3]);
        assert_eq!(colour_find_rgb([1, 1, 2]), CUBE_FIRST);
        assert_eq!(colour_find_rgb([2, 2, 2]), CUBE_FIRST);
    }

    const LAYERS: [theme::Role; 3] = [Canvas, Surface, Bar];
    const TEXT_ROLES: [theme::Role; 9] = [
        Text, Ident, Muted, Accent, Progress, Needs, Failure, Attention, Success,
    ];
    const STATE_ROLES: [theme::Role; 6] = [Success, Failure, Attention, Needs, Progress, Accent];

    fn quantised(role: theme::Role, theme: theme::Theme, foreground: bool) -> usize {
        let style = theme.palette().style(role);
        colour_find_rgb(rgb(if foreground { style.fg } else { style.bg }))
    }

    #[test]
    fn glow_phases_hold_non_text_contrast_and_distinct_steps() {
        use crate::tui::animation::Glow;
        for theme in [theme::Theme::Light, theme::Theme::Dark] {
            let palette = theme.palette_for(false);
            for state in [Failure, Attention, Needs] {
                let steps = [Glow::Dim, Glow::Mid, Glow::Bright]
                    .map(|phase| rgb(palette.glow(state, phase).fg));
                assert_ne!(steps[0], steps[1]);
                assert_ne!(steps[0], steps[2]);
                assert_ne!(steps[1], steps[2]);
                for layer in [Surface, Canvas] {
                    let bg = rgb(palette.style(layer).bg);
                    for fg in steps {
                        assert!(
                            contrast(fg, bg) >= MINIMUM_INDICATOR_CONTRAST,
                            "{theme:?} {state:?} {layer:?}: {fg:?}"
                        );
                    }
                }
                let [dim, mid, bright] = steps.map(colour_find_rgb);
                assert_ne!(dim, bright, "{theme:?} {state:?}");
                if matches!(theme, theme::Theme::Dark) {
                    assert_ne!(dim, mid, "{theme:?} {state:?}");
                    assert_ne!(mid, bright, "{theme:?} {state:?}");
                }
            }
        }
    }

    #[test]
    fn rgb_palettes_survive_xterm_256_quantisation() {
        for theme in [theme::Theme::Dark, theme::Theme::Light] {
            let layers = LAYERS.map(|role| quantised(role, theme, false));
            assert_eq!(
                layers,
                match theme {
                    theme::Theme::Dark => [233, 235, 237],
                    _ => [255, 231, 254],
                },
                "{theme:?} layers"
            );
            let states = STATE_ROLES.map(|role| quantised(role, theme, true));
            for (i, a) in states.iter().enumerate() {
                for (j, b) in states.iter().enumerate().skip(i + 1) {
                    assert_ne!(
                        a, b,
                        "{theme:?} {:?} and {:?}",
                        STATE_ROLES[i], STATE_ROLES[j]
                    );
                }
            }
            for role in TEXT_ROLES {
                for layer in LAYERS {
                    let ratio = contrast(
                        index_rgb(quantised(role, theme, true)),
                        index_rgb(quantised(layer, theme, false)),
                    );
                    assert!(
                        ratio >= MINIMUM_TEXT_CONTRAST,
                        "{theme:?} {role:?} on {layer:?} {ratio}"
                    );
                }
            }
            for layer in [Canvas, Surface] {
                let ratio = contrast(
                    index_rgb(quantised(Guide, theme, true)),
                    index_rgb(quantised(layer, theme, false)),
                );
                assert!(
                    ratio >= MINIMUM_INDICATOR_CONTRAST,
                    "{theme:?} Guide on {layer:?} {ratio}"
                );
            }
        }
    }
}

mod no_colour_cues {
    use super::screen::workspace::flow_badge;
    use crate::presentation::{kind_label, status_glyph, status_label};
    use std::collections::HashSet;

    #[test]
    fn every_state_has_a_glyph_and_word_without_colour() {
        let statuses = [
            "planned",
            "in-progress",
            "blocked",
            "paused",
            "closed",
            "open",
            "answered",
            "rejected",
        ];
        let pairs = statuses
            .iter()
            .map(|status| (status_glyph(status), status_label(status)))
            .collect::<Vec<_>>();
        assert!(
            pairs
                .iter()
                .all(|(glyph, label)| !glyph.is_empty() && !label.is_empty() && label != &"")
        );
        assert_eq!(pairs.iter().collect::<HashSet<_>>().len(), statuses.len());

        let flows = ["running", "waiting", "paused", "closed"]
            .map(|state| flow_badge(state).0)
            .to_vec();
        assert!(flows.iter().all(|badge| badge.contains(' ')));
        assert_eq!(flows.iter().collect::<HashSet<_>>().len(), flows.len());

        let terminal = crate::tui::theme::Theme::Terminal.palette();
        let weight = |severity| terminal.severity_style(severity).add_modifier;
        assert_ne!(weight("High"), weight("Low"));

        let kinds = crate::vocabulary::KINDS
            .iter()
            .map(|kind| kind_label(kind))
            .collect::<Vec<_>>();
        assert_eq!(kinds.iter().collect::<HashSet<_>>().len(), kinds.len());
        assert!(
            kinds
                .iter()
                .zip(crate::vocabulary::KINDS)
                .all(|(label, kind)| label != &kind)
        );
    }
}

#[test]
fn one_flow_badge_everywhere() {
    use screen::workspace::flow_badge;
    for (state, label) in [
        ("running", "● Running"),
        ("waiting", "◐ Waiting"),
        ("paused", "◇ Paused"),
        ("closed", "✓ Closed"),
    ] {
        assert_eq!(flow_badge(state).0, label);
    }
    let items = json!([
        json!({"project":PROJECT,"task_id":"T1","title":"Inspect source","state":"running","revision":12}),
    ]);
    let mut app = project_flows(items);
    let screen = render(&mut app, 160, 40).0;
    assert!(screen.contains("● Running (r12)"), "{screen}");
    assert!(
        !screen.contains("RUNNING") && !screen.contains("Flow running"),
        "{screen}"
    );
}

#[test]
fn no_color_falls_back_rgb_themes_to_terminal_attributes() {
    use ratatui::{buffer::Buffer, style::Modifier};
    use theme::Role::*;
    for theme in [theme::Theme::Light, theme::Theme::Dark] {
        assert!(!theme.palette_for(false).terminal_theme());
        let palette = theme.palette_for(true);
        assert!(palette.terminal_theme());
        assert!(
            palette
                .style(Selection)
                .add_modifier
                .contains(Modifier::REVERSED)
        );
        assert!(palette.style(Muted).add_modifier.contains(Modifier::DIM));
        let area = Rect::new(0, 0, 2, 2);
        let before = Buffer::with_lines(["ab", "cd"]);
        let mut after = before.clone();
        palette.scrim(&mut after, area);
        for (before, after) in before.content().iter().zip(after.content()) {
            assert_eq!(before.fg, after.fg);
            assert_eq!(before.bg, after.bg);
            assert!(after.modifier.contains(Modifier::DIM));
        }
    }
}
