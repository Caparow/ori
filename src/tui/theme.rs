use std::ops::Deref;

use super::animation::Glow;
use clap::ValueEnum;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
};

/// Share of a glowing state's colour kept at the two dimmer brightnesses, in percent.
const GLOW_DIM_PERCENT: u16 = 45;
const GLOW_MID_PERCENT: u16 = 72;
const GLOW_BRIGHT_PERCENT: u16 = FULL_PERCENT;
const FULL_PERCENT: u16 = 100;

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
    Bar,
    CursorEdge,
    Text,
    Ident,
    Muted,
    Faint,
    Guide,
    Accent,
    Progress,
    Selection,
    SelectionText,
    Success,
    Failure,
    Attention,
    Needs,
}

/// Role of a task or decision status; one mapping for every surface.
pub(super) fn status_role(status: &str) -> Role {
    match status {
        "blocked" => Role::Failure,
        "open" => Role::Needs,
        "paused" => Role::Attention,
        "closed" => Role::Success,
        "answered" => Role::Success,
        "planned" | "rejected" => Role::Muted,
        "in-progress" => Role::Progress,
        _ => Role::Text,
    }
}

/// Role of a flow state.
pub(super) fn flow_role(state: &str) -> Role {
    match state {
        "running" => Role::Success,
        "waiting" => Role::Needs,
        "paused" => Role::Attention,
        "closed" => Role::Progress,
        _ => Role::Text,
    }
}

/// Role and weight of a record identifier by its record type.
pub(super) fn id_role(record_type: &str) -> (Role, bool) {
    match record_type {
        "milestone" => (Role::Ident, true),
        "defect" => (Role::Failure, false),
        "decision" => (Role::Needs, false),
        "backlog_item" => (Role::Muted, false),
        _ => (Role::Ident, false),
    }
}

/// Role and weight of the name of an actor: the owner, an agent, or an unknown author.
pub(super) fn actor_role(author: &serde_json::Value) -> (Role, bool) {
    if author["kind"] == "owner" {
        (Role::Needs, true)
    } else if author.is_null() {
        (Role::Muted, false)
    } else {
        (Role::Accent, true)
    }
}

fn emphasis(style: Style, bold: bool) -> Style {
    if bold {
        style.add_modifier(Modifier::BOLD)
    } else {
        style
    }
}

pub(super) const FLOW_TAG_PASS_STARTED: &str = "[PASS STARTED]";
pub(super) const FLOW_TAG_PASS_FINISHED: &str = "[PASS FINISHED]";

/// Role of a bracketed flow timeline tag such as `[WAIT]`.
pub(super) fn flow_tag_role(tag: &str) -> Role {
    match tag {
        FLOW_TAG_PASS_STARTED | "[CLOSED]" => Role::Progress,
        FLOW_TAG_PASS_FINISHED | "[LIVE]" => Role::Success,
        "[WAIT]" => Role::Needs,
        "[CHECKPOINT]" => Role::Accent,
        "[PAUSED]" => Role::Attention,
        _ => Role::Muted,
    }
}

pub(super) const SELECTION_BAR: &str = "▌";

/// Literal colours of design 2.1 for the RGB themes.
struct Colors {
    canvas: Color,
    surface: Color,
    bar: Color,
    cursor_edge: Color,
    text: Color,
    ident: Color,
    muted: Color,
    faint: Color,
    guide: Color,
    accent: Color,
    progress: Color,
    selection: Color,
    selection_text: Color,
    success: Color,
    failure: Color,
    attention: Color,
    needs: Color,
    scrim_overlay: [u8; 3],
    scrim_percent: u32,
}

const LIGHT: Colors = Colors {
    canvas: Color::Rgb(0xF3, 0xF5, 0xF8),
    surface: Color::Rgb(0xFF, 0xFF, 0xFF),
    bar: Color::Rgb(0xE4, 0xE8, 0xEE),
    cursor_edge: Color::Rgb(0xB3, 0x6B, 0x00),
    text: Color::Rgb(0x18, 0x20, 0x2C),
    ident: Color::Rgb(0x3F, 0x4D, 0x62),
    muted: Color::Rgb(0x5A, 0x65, 0x75),
    faint: Color::Rgb(0xC2, 0xCA, 0xD5),
    guide: Color::Rgb(0x7B, 0x87, 0x97),
    accent: Color::Rgb(0x00, 0x6D, 0x72),
    progress: Color::Rgb(0x14, 0x58, 0xC4),
    selection: Color::Rgb(0x11, 0x18, 0x23),
    selection_text: Color::Rgb(0xFF, 0xFF, 0xFF),
    success: Color::Rgb(0x16, 0x6E, 0x2A),
    failure: Color::Rgb(0xB5, 0x22, 0x18),
    attention: Color::Rgb(0x8F, 0x56, 0x00),
    needs: Color::Rgb(0x5B, 0x2F, 0xB8),
    scrim_overlay: [10, 15, 24],
    scrim_percent: 45,
};

const DARK: Colors = Colors {
    canvas: Color::Rgb(0x15, 0x1B, 0x25),
    surface: Color::Rgb(0x1E, 0x27, 0x34),
    bar: Color::Rgb(0x2A, 0x35, 0x46),
    cursor_edge: Color::Rgb(0xFF, 0xBC, 0x13),
    text: Color::Rgb(0xE1, 0xE8, 0xF1),
    ident: Color::Rgb(0xB6, 0xC5, 0xD9),
    muted: Color::Rgb(0x9B, 0xA9, 0xBC),
    faint: Color::Rgb(0x3B, 0x4A, 0x60),
    guide: Color::Rgb(0x67, 0x7A, 0x95),
    accent: Color::Rgb(0x4F, 0xD1, 0xCB),
    progress: Color::Rgb(0x82, 0xB4, 0xF8),
    selection: Color::Rgb(0x4F, 0xD1, 0xCB),
    selection_text: Color::Rgb(0x08, 0x12, 0x16),
    success: Color::Rgb(0x6D, 0xD0, 0x97),
    failure: Color::Rgb(0xF5, 0x88, 0x80),
    attention: Color::Rgb(0xFF, 0xBC, 0x13),
    needs: Color::Rgb(0xBF, 0xA6, 0xFF),
    scrim_overlay: [13, 17, 23],
    scrim_percent: 55,
};

const PERCENT: u32 = 100;
const PERCENT_HALF: u32 = PERCENT / 2;

/// Overlay colour and opacity percentage of the modal backdrop of an RGB theme.
#[derive(Clone, Copy, Debug)]
struct Scrim {
    overlay: [u8; 3],
    percent: u32,
}

impl Scrim {
    /// Integer blend `(c*(100-P) + o*P + 50) / 100` per channel.
    fn composite(self, color: Color) -> Color {
        let Color::Rgb(r, g, b) = color else {
            return color;
        };
        let blend = |channel: u8, over: u8| {
            ((u32::from(channel) * (PERCENT - self.percent)
                + u32::from(over) * self.percent
                + PERCENT_HALF)
                / PERCENT) as u8
        };
        Color::Rgb(
            blend(r, self.overlay[0]),
            blend(g, self.overlay[1]),
            blend(b, self.overlay[2]),
        )
    }
}

/// The style of every role in one theme.
#[derive(Clone, Copy, Debug)]
pub(super) struct Palette {
    canvas: Style,
    surface: Style,
    bar: Style,
    cursor_edge: Style,
    text: Style,
    ident: Style,
    muted: Style,
    faint: Style,
    guide: Style,
    accent: Style,
    progress: Style,
    selection: Style,
    selection_text: Style,
    success: Style,
    failure: Style,
    attention: Style,
    needs: Style,
    scrim: Option<Scrim>,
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
            bar: Style::new().add_modifier(Modifier::UNDERLINED),
            cursor_edge: bold,
            text: default,
            ident: default,
            muted: Style::new().add_modifier(Modifier::DIM),
            faint: Style::new().add_modifier(Modifier::DIM),
            guide: Style::new().add_modifier(Modifier::DIM),
            accent: bold,
            progress: default.fg(Color::Cyan),
            selection: default.bg(Color::Reset).add_modifier(Modifier::REVERSED),
            selection_text: Style::new().add_modifier(Modifier::BOLD),
            success: default.fg(Color::Green),
            failure: default.fg(Color::Red),
            attention: default.fg(Color::Yellow),
            needs: default.fg(Color::Magenta),
            scrim: None,
        }
    }

    fn rgb(colors: &Colors) -> Self {
        let fg = |color| Style::new().fg(color);
        Self {
            canvas: fg(colors.text).bg(colors.canvas),
            surface: fg(colors.text).bg(colors.surface),
            bar: fg(colors.text).bg(colors.bar),
            cursor_edge: fg(colors.cursor_edge),
            text: fg(colors.text),
            ident: fg(colors.ident),
            muted: fg(colors.muted),
            faint: fg(colors.faint),
            guide: fg(colors.guide),
            accent: fg(colors.accent),
            progress: fg(colors.progress),
            selection: Style::new().bg(colors.selection),
            selection_text: fg(colors.selection_text).add_modifier(Modifier::BOLD),
            success: fg(colors.success),
            failure: fg(colors.failure),
            attention: fg(colors.attention),
            needs: fg(colors.needs),
            scrim: Some(Scrim {
                overlay: colors.scrim_overlay,
                percent: colors.scrim_percent,
            }),
        }
    }

    pub(super) fn terminal_theme(&self) -> bool {
        self.surface.bg.is_none()
    }
    /// Style of a box interior or modal panel: Surface without the terminal underline.
    pub(super) fn boxed(&self) -> Style {
        self.surface.remove_modifier(Modifier::UNDERLINED)
    }
    /// Background of `boxed` alone, for filling behind content that is already drawn.
    pub(super) fn box_fill(&self) -> Style {
        Style {
            bg: self.surface.bg,
            ..Style::new()
        }
    }
    /// Style of an input: Canvas on the RGB themes, where a Surface input on a Surface panel has
    /// no edge; underlined on the terminal theme.
    pub(super) fn input(&self) -> Style {
        if self.terminal_theme() {
            self.surface
        } else {
            self.canvas
        }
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
            Role::Bar => self.bar,
            Role::CursorEdge => self.cursor_edge,
            Role::Text => self.text,
            Role::Ident => self.ident,
            Role::Muted => self.muted,
            Role::Faint => self.faint,
            Role::Guide => self.guide,
            Role::Accent => self.accent,
            Role::Progress => self.progress,
            Role::Selection => self.selection,
            Role::SelectionText => self.selection_text,
            Role::Success => self.success,
            Role::Failure => self.failure,
            Role::Attention => self.attention,
            Role::Needs => self.needs,
        }
    }

    /// Style of a record identifier by its record type.
    pub(super) fn id_style(&self, record_type: &str) -> Style {
        let (role, bold) = id_role(record_type);
        emphasis(self.style(role), bold)
    }

    /// Style of the name of the actor of an event; `author` is the `{kind, agent}` object.
    pub(super) fn actor_style(&self, author: &serde_json::Value) -> Style {
        let (role, bold) = actor_role(author);
        emphasis(self.style(role), bold)
    }

    /// Style of a role at one brightness of a glow: the role's colour mixed towards the canvas on
    /// the RGB themes; normal and bold on the terminal theme.
    pub(super) fn glow(&self, role: Role, glow: Glow) -> Style {
        let base = self.style(role);
        if self.terminal_theme() {
            return match glow {
                Glow::Dim => base
                    .remove_modifier(Modifier::BOLD)
                    .add_modifier(Modifier::DIM),
                Glow::Mid => base.remove_modifier(Modifier::BOLD),
                Glow::Bright => base.add_modifier(Modifier::BOLD),
            };
        }
        let (Some(Color::Rgb(r, g, b)), Some(Color::Rgb(cr, cg, cb))) = (base.fg, self.canvas.bg)
        else {
            panic!("an RGB theme paints roles and the canvas in RGB colours");
        };
        let percent = match glow {
            Glow::Dim => GLOW_DIM_PERCENT,
            Glow::Mid => GLOW_MID_PERCENT,
            Glow::Bright => GLOW_BRIGHT_PERCENT,
        };
        let mix = |colour: u8, canvas: u8| {
            let (colour, canvas) = (u16::from(colour), u16::from(canvas));
            ((colour * percent + canvas * (FULL_PERCENT - percent)) / FULL_PERCENT) as u8
        };
        base.fg(Color::Rgb(mix(r, cr), mix(g, cg), mix(b, cb)))
    }

    /// Style of a severity word, in any letter case.
    pub(super) fn severity_style(&self, severity: &str) -> Style {
        match severity.to_ascii_lowercase().as_str() {
            "high" | "critical" => self.style(Role::Failure).add_modifier(Modifier::BOLD),
            "medium" => self.style(Role::Attention),
            _ => self.style(Role::Muted),
        }
    }

    pub(super) fn scrim(&self, buffer: &mut Buffer, area: Rect) {
        let Some(scrim) = self.scrim else {
            buffer.set_style(area, Style::new().add_modifier(Modifier::DIM));
            return;
        };
        for y in area.top()..area.bottom() {
            for x in area.left()..area.right() {
                let cell = &mut buffer[(x, y)];
                cell.fg = scrim.composite(cell.fg);
                cell.bg = scrim.composite(cell.bg);
            }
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
    /// the first cell of each line is reserved for the bar, attention on the canvas.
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
        let bar = self.style(Role::Canvas).patch(self.style(Role::CursorEdge));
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
