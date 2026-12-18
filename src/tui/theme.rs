use std::ops::Deref;

use clap::ValueEnum;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
};

#[derive(Clone, Copy, Debug, ValueEnum)]
pub(crate) enum Theme {
    Terminal,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Role {
    Canvas,
    Surface,
    Text,
    Muted,
    Faint,
    Accent,
    Selection,
    SelectionText,
    Success,
    Failure,
    Attention,
    Needs,
}

pub(super) const SELECTION_BAR: &str = "▌";

/// Literal colours of design 2.1 for the RGB themes.
struct Colors {
    canvas: Color,
    surface: Color,
    text: Color,
    muted: Color,
    faint: Color,
    accent: Color,
    selection: Color,
    selection_text: Color,
    success: Color,
    failure: Color,
    attention: Color,
    needs: Color,
}

const LIGHT: Colors = Colors {
    canvas: Color::Rgb(0xF5, 0xF5, 0xF5),
    surface: Color::Rgb(0xE8, 0xE8, 0xE8),
    text: Color::Rgb(0x24, 0x29, 0x2F),
    muted: Color::Rgb(0x66, 0x69, 0x6C),
    faint: Color::Rgb(0xCB, 0xCC, 0xCD),
    accent: Color::Rgb(0x1C, 0x64, 0xC8),
    selection: Color::Rgb(0xA4, 0xCD, 0xFB),
    selection_text: Color::Rgb(0x00, 0x00, 0x2E),
    success: Color::Rgb(0x18, 0x78, 0x34),
    failure: Color::Rgb(0xA4, 0x0E, 0x26),
    attention: Color::Rgb(0x8A, 0x61, 0x13),
    needs: Color::Rgb(0x7B, 0x4B, 0xD3),
};

const DARK: Colors = Colors {
    canvas: Color::Rgb(0x1F, 0x1F, 0x1F),
    surface: Color::Rgb(0x2A, 0x2A, 0x2A),
    text: Color::Rgb(0xEE, 0xEE, 0xEE),
    muted: Color::Rgb(0x9B, 0x9B, 0x9B),
    faint: Color::Rgb(0x48, 0x48, 0x48),
    accent: Color::Rgb(0x63, 0xA8, 0xF8),
    selection: Color::Rgb(0x63, 0xA8, 0xF8),
    selection_text: Color::Rgb(0x00, 0x00, 0x2E),
    success: Color::Rgb(0x3F, 0xB9, 0x50),
    failure: Color::Rgb(0xFF, 0x7B, 0x72),
    attention: Color::Rgb(0xC4, 0xA7, 0x67),
    needs: Color::Rgb(0xBC, 0x8C, 0xFF),
};

/// The style of every role in one theme.
#[derive(Clone, Copy, Debug)]
pub(super) struct Palette {
    canvas: Style,
    surface: Style,
    text: Style,
    muted: Style,
    faint: Style,
    accent: Style,
    selection: Style,
    selection_text: Style,
    success: Style,
    failure: Style,
    attention: Style,
    needs: Style,
}

impl Theme {
    pub(super) fn palette(self) -> Palette {
        match self {
            Self::Terminal => Palette::terminal(),
            Self::Light => Palette::rgb(&LIGHT),
            Self::Dark => Palette::rgb(&DARK),
        }
    }
}

impl Palette {
    /// Default colours, SGR attributes and ANSI 0-15 only; no RGB sequence.
    fn terminal() -> Self {
        let default = Style::new().fg(Color::Reset).remove_modifier(Modifier::DIM);
        let bold = default
            .add_modifier(Modifier::BOLD)
            .remove_modifier(Modifier::DIM);
        Self {
            canvas: default.bg(Color::Reset),
            surface: Style::new().add_modifier(Modifier::UNDERLINED),
            text: default,
            muted: Style::new().add_modifier(Modifier::DIM),
            faint: Style::new().add_modifier(Modifier::DIM),
            accent: bold,
            selection: default.bg(Color::Reset).add_modifier(Modifier::REVERSED),
            selection_text: Style::new().add_modifier(Modifier::BOLD),
            success: default.fg(Color::Green),
            failure: default.fg(Color::Red),
            attention: bold,
            needs: default.fg(Color::Magenta),
        }
    }

    fn rgb(colors: &Colors) -> Self {
        let fg = |color| Style::new().fg(color);
        Self {
            canvas: fg(colors.text).bg(colors.canvas),
            surface: fg(colors.text).bg(colors.surface),
            text: fg(colors.text),
            muted: fg(colors.muted),
            faint: fg(colors.faint),
            accent: fg(colors.accent),
            selection: Style::new().bg(colors.selection),
            selection_text: fg(colors.selection_text).add_modifier(Modifier::BOLD),
            success: fg(colors.success),
            failure: fg(colors.failure),
            attention: fg(colors.attention),
            needs: fg(colors.needs),
        }
    }

    pub(super) fn terminal_theme(&self) -> bool {
        self.surface.bg.is_none()
    }
    pub(super) fn choice(&self) -> Self {
        Self {
            surface: self.surface.remove_modifier(Modifier::UNDERLINED),
            ..*self
        }
    }
    pub(super) fn style(&self, role: Role) -> Style {
        match role {
            Role::Canvas => self.canvas,
            Role::Surface => self.surface,
            Role::Text => self.text,
            Role::Muted => self.muted,
            Role::Faint => self.faint,
            Role::Accent => self.accent,
            Role::Selection => self.selection,
            Role::SelectionText => self.selection_text,
            Role::Success => self.success,
            Role::Failure => self.failure,
            Role::Attention => self.attention,
            Role::Needs => self.needs,
        }
    }

    /// Fills `area` with the canvas; every frame starts with this.
    pub(super) fn fill(&self, buffer: &mut Buffer, area: Rect) {
        buffer.set_style(area, self.style(Role::Canvas));
    }
}

pub(super) struct DrawContext<'a> {
    palette: &'a Palette,
    selection_visible: bool,
}

impl Deref for DrawContext<'_> {
    type Target = Palette;

    fn deref(&self) -> &Self::Target {
        self.palette
    }
}

impl<'a> DrawContext<'a> {
    pub(super) fn new(palette: &'a Palette, selection_visible: bool) -> Self {
        Self {
            palette,
            selection_visible,
        }
    }

    /// Selected-row rule: every cell takes the selection text on the fill, whatever role it had;
    /// the first cell of each line is reserved for the bar, accent on the canvas.
    pub(super) fn select(&self, buffer: &mut Buffer, area: Rect, current: bool) {
        if !self.selection_visible || !current {
            return;
        }
        let area = area.intersection(buffer.area);
        if area.width < 2 || area.height == 0 {
            return;
        }
        let selected = self
            .style(Role::Selection)
            .patch(self.style(Role::SelectionText));
        let bar = self.style(Role::Canvas).patch(self.style(Role::Accent));
        for y in area.top()..area.bottom() {
            for x in area.left()..area.right() {
                let cell = &mut buffer[(x, y)];
                cell.modifier = Modifier::empty();
                cell.set_style(selected);
            }
            let first = &mut buffer[(area.x, y)];
            first.modifier = Modifier::empty();
            first.set_symbol(SELECTION_BAR).set_style(bar);
        }
    }
}
