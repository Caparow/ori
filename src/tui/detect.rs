use super::theme::{Theme, no_color_enabled};
use clap::ValueEnum;
use crossterm::event::{Event, KeyCode, KeyModifiers};
use rustix::{
    event::{PollFd, PollFlags, Timespec, poll},
    io::{Errno, read},
};
use std::{
    io::Write,
    os::fd::AsFd,
    time::{Duration, Instant},
};

/// Longest wait for the terminal to report its background colour.
const REPLY_TIMEOUT: Duration = Duration::from_millis(100);
/// Time after `REPLY_TIMEOUT` in which late replies are kept out of the key presses. A reply later
/// than this is delivered as key presses.
pub(super) const LATE_REPLY_WINDOW: Duration = Duration::from_secs(2);
/// Length of `11;rgba:ffff/ffff/ffff/ffff`, the longest colour reply without its delimiters.
pub(super) const MAX_REPLY_CHARACTERS: usize = 27;
/// Room for the parameters of a device attributes reply; known terminals send at most about 40.
pub(super) const MAX_ATTRIBUTES_CHARACTERS: usize = 64;

/// OSC 11 asks for the background; every terminal answers the Primary Device Attributes query after
/// it, so that answer ends the wait where OSC 11 is not supported.
const QUERY: &[u8] = b"\x1b]11;?\x1b\\\x1b[c";
const REPLY_START: &[u8] = b"\x1b]";
/// Start of both colour replies after the introducer.
const COLOUR_PREFIX: &[u8] = b"11;rgb";
const RGB_REPLY: &str = "11;rgb:";
const RGBA_REPLY: &str = "11;rgba:";
const DEVICE_ATTRIBUTES_REPLY: &[u8] = b"\x1b[?";
const DEVICE_ATTRIBUTES_END: u8 = b'c';
const ESC: u8 = b'\x1b';
const BEL: u8 = b'\x07';
const MAX_CHANNEL_DIGITS: usize = 4;

/// `TERM` values of RGB terminals that do not state their colours in the name.
const RGB_TERMINALS: [&str; 6] = [
    "xterm-kitty",
    "xterm-ghostty",
    "alacritty",
    "foot",
    "foot-extra",
    "wezterm",
];

/// Backgrounds of a higher relative luminance take the light theme.
const LIGHT_LUMINANCE: f64 = 0.5;

/// Value of `--theme`; `resolve` turns it into the theme on screen.
#[derive(Clone, Copy, Debug, ValueEnum)]
pub(crate) enum ThemeChoice {
    Auto,
    Terminal,
    Light,
    Dark,
}

/// Red, green and blue of the terminal background, each from 0 to 1.
pub(super) type Background = [f64; 3];

/// The environment variables that decide `ThemeChoice::Auto`.
pub(super) struct TerminalVariables {
    pub(super) no_color: bool,
    pub(super) term: Option<String>,
    pub(super) colorterm: Option<String>,
    pub(super) colorfgbg: Option<String>,
}

impl TerminalVariables {
    pub(super) fn read() -> Self {
        let variable = |name| std::env::var(name).ok();
        Self {
            no_color: no_color_enabled(),
            term: variable("TERM"),
            colorterm: variable("COLORTERM"),
            colorfgbg: variable("COLORFGBG"),
        }
    }
}

pub(super) fn resolve(
    choice: ThemeChoice,
    terminal: &TerminalVariables,
    query: impl FnOnce() -> Option<Background>,
) -> Theme {
    match choice {
        ThemeChoice::Terminal => return Theme::Terminal,
        ThemeChoice::Light => return Theme::Light,
        ThemeChoice::Dark => return Theme::Dark,
        ThemeChoice::Auto => {}
    }
    if terminal.no_color || !shows_rgb_palettes(terminal) {
        return Theme::Terminal;
    }
    if let Some(theme) = terminal.colorfgbg.as_deref().and_then(colorfgbg_theme) {
        return theme;
    }
    match query() {
        Some(background) if relative_luminance(background) > LIGHT_LUMINANCE => Theme::Light,
        _ => Theme::Dark,
    }
}

/// 256 colours suffice: the RGB palettes stay readable after quantisation.
fn shows_rgb_palettes(terminal: &TerminalVariables) -> bool {
    terminal
        .term
        .as_deref()
        .is_some_and(|term| RGB_TERMINALS.contains(&term))
        || [terminal.term.as_deref(), terminal.colorterm.as_deref()]
            .into_iter()
            .flatten()
            .any(|value| {
                value
                    .split('-')
                    .any(|part| matches!(part, "256color" | "direct" | "truecolor" | "24bit"))
            })
}

/// Theme for a `COLORFGBG` of `fg;bg` or `fg;default;bg`; the last field is an ANSI colour index.
pub(super) fn colorfgbg_theme(value: &str) -> Option<Theme> {
    let fields: Vec<_> = value.split(';').collect();
    let ([_, background] | [_, _, background]) = fields[..] else {
        return None;
    };
    match background.parse::<u8>().ok()? {
        0..=6 | 8 => Some(Theme::Dark),
        7 | 9..=15 => Some(Theme::Light),
        _ => None,
    }
}

/// WCAG relative luminance of an sRGB colour.
fn relative_luminance([r, g, b]: Background) -> f64 {
    let linear = |c: f64| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}

/// Content of the OSC reply and whether its terminator arrived.
fn background_reply(received: &[u8]) -> Option<(&[u8], bool)> {
    let start = received
        .windows(REPLY_START.len())
        .position(|bytes| bytes == REPLY_START)?;
    let content = &received[start + REPLY_START.len()..];
    let end = content.iter().position(|byte| matches!(*byte, BEL | ESC));
    Some(match end {
        Some(end) if content[end] == BEL || content.get(end + 1) == Some(&b'\\') => {
            (&content[..end], true)
        }
        _ => (content, false),
    })
}

pub(super) fn reported_background(received: &[u8]) -> Option<Background> {
    let (content, true) = background_reply(received)? else {
        return None;
    };
    let content = std::str::from_utf8(content).ok()?;
    let channels = |values: &str| values.split('/').map(channel).collect::<Option<Vec<_>>>();
    if let Some(values) = content.strip_prefix(RGBA_REPLY) {
        let [r, g, b, _alpha] = channels(values)?.try_into().ok()?;
        return Some([r, g, b]);
    }
    channels(content.strip_prefix(RGB_REPLY)?)?.try_into().ok()
}

/// Value from 0 to 1 of a channel of one to four hexadecimal digits.
fn channel(digits: &str) -> Option<f64> {
    if digits.len() > MAX_CHANNEL_DIGITS || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(digits, 16).ok()?;
    let maximum = 16_u32.pow(digits.len() as u32) - 1;
    Some(f64::from(value) / f64::from(maximum))
}

fn device_attributes_received(received: &[u8]) -> bool {
    received.last() == Some(&DEVICE_ATTRIBUTES_END)
        && received
            .iter()
            .rposition(|byte| *byte == ESC)
            .is_some_and(|start| received[start..].starts_with(DEVICE_ATTRIBUTES_REPLY))
}

/// Asks the terminal, already in raw mode, for its background colour. Crossterm has no event for
/// an OSC reply and turns its bytes into key presses, so this reads the input itself. An
/// input or output error counts as no reply yet.
pub(super) fn query_background(
    output: &mut impl Write,
    input: impl AsFd,
) -> (Option<Background>, LateReply) {
    let mut received = vec![];
    let complete = receive_replies(output, input, &mut received, Instant::now).unwrap_or(false);
    let late = if complete {
        LateReply::settled()
    } else {
        LateReply::after(&received, Instant::now() + LATE_REPLY_WINDOW)
    };
    (reported_background(&received), late)
}

/// Reads until the device attributes, the last reply; false when `REPLY_TIMEOUT` passed or the input
/// ended first.
pub(super) fn receive_replies(
    output: &mut impl Write,
    input: impl AsFd,
    received: &mut Vec<u8>,
    mut now: impl FnMut() -> Instant,
) -> std::io::Result<bool> {
    output.write_all(QUERY)?;
    output.flush()?;
    let deadline = now() + REPLY_TIMEOUT;
    while !device_attributes_received(received) {
        // Keys typed before the last reply are dropped; reading single bytes keeps the later ones.
        let Some(byte) = read_byte(&input, deadline, &mut now)? else {
            return Ok(false);
        };
        received.push(byte);
    }
    Ok(true)
}

/// The next input byte, or none at the deadline or the end of the input.
fn read_byte(
    input: &impl AsFd,
    deadline: Instant,
    now: &mut impl FnMut() -> Instant,
) -> std::io::Result<Option<u8>> {
    loop {
        let left = deadline.saturating_duration_since(now());
        // At zero, poll would still report queued input as ready.
        if left.is_zero() {
            return Ok(None);
        }
        let left = Timespec::try_from(left).expect("the reply timeout fits a Timespec");
        let mut ready = [PollFd::new(input, PollFlags::IN)];
        match poll(&mut ready, Some(&left)) {
            Err(Errno::INTR) => continue,
            Err(error) => return Err(error.into()),
            Ok(0) => return Ok(None),
            Ok(_) if ready[0].revents().contains(PollFlags::IN) => {}
            // Hang-up, error or a descriptor that poll does not support.
            Ok(_) => return Err(Errno::IO.into()),
        }
        let mut byte = [0];
        return match read(input, &mut byte) {
            Err(Errno::INTR) => continue,
            Err(error) => Err(error.into()),
            Ok(0) => Ok(None),
            Ok(_) => Ok(Some(byte[0])),
        };
    }
}

/// Filter for the OSC 11 and device attributes replies that come after `REPLY_TIMEOUT`, as on a
/// slow remote connection, and reach the event stream as key presses. A real key can be lost as
/// well: within `LATE_REPLY_WINDOW`, `]` or `[` after Esc and Alt+`]` count as the start of a reply,
/// and so do the keys after it while they continue that reply in order. The first key that does not
/// acts normally and ends the filter.
#[derive(Debug)]
pub(super) struct LateReply {
    state: LateReplyState,
    /// The colour reply comes first and only once; the device attributes end the filter.
    colour_ended: bool,
    expires: Instant,
    characters: usize,
}

#[derive(Clone, Copy, Debug)]
enum LateReplyState {
    Awaited,
    EscapeBeforeStart,
    Colour,
    EscapeBeforeColourEnd,
    AttributesBracket,
    Attributes,
    Settled,
}

impl LateReply {
    pub(super) fn settled() -> Self {
        Self {
            state: LateReplyState::Settled,
            colour_ended: true,
            expires: Instant::now(),
            characters: 0,
        }
    }

    /// Waits until `expires` for what is missing from the bytes already received.
    pub(super) fn after(received: &[u8], expires: Instant) -> Self {
        let colour = background_reply(received);
        let in_colour = matches!(colour, Some((_, false)));
        let last_escape = received.iter().rposition(|byte| *byte == ESC);
        let state = match last_escape.map_or(&[][..], |start| &received[start..]) {
            [ESC] if in_colour => LateReplyState::EscapeBeforeColourEnd,
            [ESC] => LateReplyState::EscapeBeforeStart,
            [ESC, b'['] => LateReplyState::AttributesBracket,
            [ESC, b'[', b'?', ..] => LateReplyState::Attributes,
            _ if in_colour => LateReplyState::Colour,
            _ => LateReplyState::Awaited,
        };
        Self {
            state,
            colour_ended: matches!(colour, Some((_, true))),
            expires,
            characters: colour.map_or(0, |(content, ended)| if ended { 0 } else { content.len() }),
        }
    }

    /// Whether the event is part of a reply and must not act as a key press.
    pub(super) fn takes(&mut self, event: &Event, now: Instant) -> bool {
        use LateReplyState::*;
        if now >= self.expires {
            self.state = Settled;
        }
        let Event::Key(key) = event else {
            return false;
        };
        let alt = key.modifiers == KeyModifiers::ALT;
        let control = key.modifiers == KeyModifiers::CONTROL;
        let plain = !alt && !control;
        let after_prefix = self.characters >= COLOUR_PREFIX.len();
        // Crossterm joins ESC to the next character as Alt, or reports Esc when it came alone. It
        // recognises device attributes itself unless they are split after ESC or in the query.
        let (state, taken) = match (self.state, key.code) {
            (Awaited | EscapeBeforeStart, KeyCode::Esc) => (EscapeBeforeStart, false),
            (Awaited, KeyCode::Char(']')) if alt && !self.colour_ended => (Colour, true),
            (EscapeBeforeStart, KeyCode::Char(']')) if !self.colour_ended => (Colour, true),
            (EscapeBeforeStart, KeyCode::Char('[')) => (AttributesBracket, true),
            (Awaited | EscapeBeforeStart, _) => (Awaited, false),
            (Colour, KeyCode::Esc) if after_prefix => (EscapeBeforeColourEnd, true),
            (Colour, KeyCode::Char('\\')) if alt && after_prefix => (Awaited, true),
            (Colour, KeyCode::Char('g')) if control && after_prefix => (Awaited, true),
            (Colour, KeyCode::Char(c))
                if plain
                    && self.characters < MAX_REPLY_CHARACTERS
                    && continues_colour(self.characters, c) =>
            {
                (Colour, true)
            }
            (EscapeBeforeColourEnd, KeyCode::Char('\\')) => (Awaited, true),
            (AttributesBracket, KeyCode::Char('?')) => (Attributes, true),
            (Attributes, KeyCode::Char('c')) if plain => (Settled, true),
            (Attributes, KeyCode::Char(c))
                if plain
                    && self.characters < MAX_ATTRIBUTES_CHARACTERS
                    && (c.is_ascii_digit() || c == ';') =>
            {
                (Attributes, true)
            }
            (Colour | EscapeBeforeColourEnd | AttributesBracket | Attributes | Settled, _) => {
                (Settled, false)
            }
        };
        self.colour_ended |= matches!(self.state, Colour | EscapeBeforeColourEnd);
        self.characters = match (self.state, state) {
            (Colour, Colour) | (Attributes, Attributes) => self.characters + 1,
            _ => 0,
        };
        self.state = state;
        taken
    }
}

/// Whether `c` can stand at `position` of a colour reply: first the prefix in order, then `a`, `:`,
/// `/` and hexadecimal digits in any order.
fn continues_colour(position: usize, c: char) -> bool {
    match COLOUR_PREFIX.get(position) {
        Some(expected) => c == char::from(*expected),
        None => c.is_ascii_hexdigit() || ":/".contains(c),
    }
}
