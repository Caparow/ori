use super::detect::{
    Background, LATE_REPLY_WINDOW, LateReply, MAX_ATTRIBUTES_CHARACTERS, MAX_REPLY_CHARACTERS,
    TerminalVariables, ThemeChoice, colorfgbg_theme, query_background, reported_background,
    resolve,
};
use super::*;
use std::{
    io::{Read, Write},
    os::unix::net::UnixStream,
    time::{Duration, Instant},
};
use theme::Theme;

const WHITE: Background = [1., 1., 1.];
const BLACK: Background = [0., 0., 0.];
const DEVICE_ATTRIBUTES: &[u8] = b"\x1b[?62;22c";

fn variables(term: &str, colorterm: &str, colorfgbg: &str) -> TerminalVariables {
    let set = |value: &str| (!value.is_empty()).then(|| value.to_owned());
    TerminalVariables {
        no_color: false,
        term: set(term),
        colorterm: set(colorterm),
        colorfgbg: set(colorfgbg),
    }
}

fn auto(terminal: &TerminalVariables, background: Option<Background>) -> Theme {
    resolve(ThemeChoice::Auto, terminal, || background)
}

fn auto_without_query(terminal: &TerminalVariables) -> Theme {
    resolve(ThemeChoice::Auto, terminal, || {
        panic!("queried the terminal")
    })
}

#[test]
fn an_explicit_theme_ignores_the_environment_and_never_queries_the_terminal() {
    let mut terminal = variables("dumb", "", "0;15");
    terminal.no_color = true;
    for (choice, expected) in [
        (ThemeChoice::Terminal, Theme::Terminal),
        (ThemeChoice::Light, Theme::Light),
        (ThemeChoice::Dark, Theme::Dark),
    ] {
        let theme = resolve(choice, &terminal, || panic!("queried the terminal"));
        assert_eq!(theme, expected);
    }
}

#[test]
fn auto_uses_the_terminal_theme_under_no_color_before_any_other_rule() {
    let mut terminal = variables("xterm-256color", "truecolor", "0;15");
    terminal.no_color = true;
    assert_eq!(auto_without_query(&terminal), Theme::Terminal);
}

#[test]
fn auto_uses_the_terminal_theme_unless_the_terminal_advertises_enough_colours() {
    for term in ["", "dumb", "xterm", "vt100"] {
        for colorterm in ["", "yes"] {
            let terminal = variables(term, colorterm, "0;15");
            assert_eq!(auto_without_query(&terminal), Theme::Terminal, "{term}");
        }
    }
    for (term, colorterm) in [
        ("xterm-256color", ""),
        ("xterm-direct", ""),
        ("xterm-kitty", ""),
        ("xterm-ghostty", ""),
        ("alacritty", ""),
        ("foot", ""),
        ("foot-extra", ""),
        ("wezterm", ""),
        ("xterm", "truecolor"),
        ("", "24bit"),
        ("xterm-truecolor", ""),
        ("xterm-24bit", ""),
        ("xterm", "256color"),
        ("xterm", "direct"),
    ] {
        let terminal = variables(term, colorterm, "0;15");
        assert_eq!(auto_without_query(&terminal), Theme::Light, "{term}");
    }
}

#[test]
fn auto_prefers_colorfgbg_to_the_query_and_queries_when_it_does_not_parse() {
    let dark = variables("xterm-256color", "", "15;0");
    assert_eq!(auto_without_query(&dark), Theme::Dark);
    for unusable in ["", "15;default"] {
        let terminal = variables("xterm-256color", "", unusable);
        assert_eq!(auto(&terminal, Some(WHITE)), Theme::Light, "{unusable}");
        assert_eq!(auto(&terminal, Some(BLACK)), Theme::Dark, "{unusable}");
    }
}

#[test]
fn auto_splits_reported_backgrounds_at_half_luminance_and_falls_back_to_dark() {
    let terminal = variables("xterm-256color", "", "");
    for (background, expected) in [
        (None, Theme::Dark),
        // Luminance 0.216: a linear reading of the channels would call this light.
        (Some([0.502, 0.502, 0.502]), Theme::Dark),
        (Some([0.8, 0.8, 0.8]), Theme::Light),
        (Some([0.73535; 3]), Theme::Dark),
        (Some([0.73536; 3]), Theme::Light),
        (Some([0., 1., 0.]), Theme::Light),
        (Some([1., 0., 1.]), Theme::Dark),
    ] {
        assert_eq!(auto(&terminal, background), expected, "{background:?}");
    }
}

#[test]
fn colorfgbg_names_the_background_in_its_last_field() {
    for index in 0..16 {
        let expected = if matches!(index, 0..=6 | 8) {
            Theme::Dark
        } else {
            Theme::Light
        };
        assert_eq!(colorfgbg_theme(&format!("3;{index}")), Some(expected));
        assert_eq!(
            colorfgbg_theme(&format!("3;default;{index}")),
            Some(expected)
        );
    }
    for value in ["", "15", "15;", "15;16", "15;default", "15;-1", "1;2;3;4"] {
        assert_eq!(colorfgbg_theme(value), None, "{value:?}");
    }
}

#[test]
fn a_background_reply_scales_each_channel_by_its_digit_count() {
    for reply in [
        "\x1b]11;rgb:f/00/000\x07",
        "\x1b]11;rgb:FFFF/0/0000\x1b\\",
        "\x1b]11;rgb:ff/0/0\x1b\\\x1b[?62c",
        "\x1b]11;rgba:ffff/0000/0000/8000\x07",
    ] {
        assert_eq!(
            reported_background(reply.as_bytes()),
            Some([1., 0., 0.]),
            "{reply:?}"
        );
    }
    let [r, g, b] = reported_background(b"\x1b]11;rgb:8/80/8000\x07").unwrap();
    assert_eq!([r, g, b], [8. / 15., 128. / 255., 32768. / 65535.]);
}

#[test]
fn a_malformed_or_unterminated_background_reply_gives_no_colour() {
    for reply in [
        "",
        "\x1b[?62;22c",
        "\x1b]11;rgb:ffff/ffff/ffff",
        "\x1b]11;rgb:ffff/ffff\x07",
        "\x1b]11;rgb:f/f/f/f\x07",
        "\x1b]11;rgba:f/f/f\x07",
        "\x1b]11;rgba:f/f/f/x\x07",
        "\x1b]11;rgb:fffff/0/0\x07",
        "\x1b]11;rgb:/0/0\x07",
        "\x1b]11;rgb:+f/0/0\x07",
        "\x1b]11;white\x07",
        "\x1b]10;rgb:ffff/ffff/ffff\x07",
    ] {
        assert_eq!(reported_background(reply.as_bytes()), None, "{reply:?}");
    }
}

struct TimedReply {
    filter: LateReply,
    now: Instant,
}

fn partial(received: &[u8]) -> TimedReply {
    let now = Instant::now();
    TimedReply {
        filter: LateReply::after(received, now + LATE_REPLY_WINDOW),
        now,
    }
}

/// Runs the query against a terminal that already sent `replies`; returns the unread bytes too.
fn query(replies: &[u8]) -> (Option<Background>, TimedReply, Vec<u8>) {
    let (mut terminal, mut input) = UnixStream::pair().unwrap();
    terminal.write_all(replies).unwrap();
    let mut written = vec![];
    let now = Instant::now();
    let (background, filter) = query_background(&mut written, &input);
    assert_eq!(written, b"\x1b]11;?\x1b\\\x1b[c");
    drop(terminal);
    let mut unread = vec![];
    input.read_to_end(&mut unread).unwrap();
    (background, TimedReply { filter, now }, unread)
}

fn pressed(code: KeyCode, modifiers: KeyModifiers) -> Event {
    Event::Key(KeyEvent::new(code, modifiers))
}

fn typed(text: &str) -> Vec<Event> {
    text.chars()
        .map(|c| pressed(KeyCode::Char(c), KeyModifiers::NONE))
        .collect()
}

fn alt(c: char) -> Event {
    pressed(KeyCode::Char(c), KeyModifiers::ALT)
}

const REPLY_TEXT: &str = "11;rgb:ffff/0a0a/0000";

fn takes_all(late: &mut TimedReply, events: &[Event]) -> bool {
    events
        .iter()
        .all(|event| late.filter.takes(event, late.now))
}

fn passes_all(late: &mut TimedReply, events: &[Event]) -> bool {
    events
        .iter()
        .all(|event| !late.filter.takes(event, late.now))
}

fn awaited() -> TimedReply {
    partial(b"")
}

#[test]
fn the_query_reads_through_the_device_attributes_and_leaves_later_keys() {
    let replies = [b"j\x1b]11;rgb:ffff/ffff/ffff\x07", DEVICE_ATTRIBUTES, b"jc"].concat();
    let (background, mut late, unread) = query(&replies);
    assert_eq!((background, unread), (Some(WHITE), b"jc".to_vec()));
    assert!(passes_all(&mut late, &[alt(']')]));
}

#[test]
fn device_attributes_without_a_background_end_the_query_and_the_wait() {
    let replies = [DEVICE_ATTRIBUTES, b"j"].concat();
    let (background, mut late, unread) = query(&replies);
    assert_eq!((background, unread), (None, b"j".to_vec()));
    assert!(passes_all(&mut late, &[alt(']')]));
}

#[test]
fn the_query_gives_up_on_a_silent_terminal_and_filters_the_rest_of_its_reply() {
    for (received, rest) in [
        (&b""[..], [vec![alt(']')], typed(REPLY_TEXT)].concat()),
        (b"\x1b", typed(&format!("]{REPLY_TEXT}"))),
        (b"\x1b]11;rgb:ff", typed("ff/0a0a/0000")),
    ] {
        let (background, mut late, unread) = query(received);
        assert!(unread.is_empty(), "{unread:?}");
        assert_eq!(background, None);
        assert!(takes_all(&mut late, &rest), "{received:?}");
        assert!(takes_all(&mut late, &[alt('\\')]), "{received:?}");
        assert!(passes_all(&mut late, &typed("1")), "{received:?}");
    }
    let (background, mut late, unread) = query(b"\x1b]11;rgb:ffff/ffff/ffff\x1b");
    assert!(unread.is_empty(), "{unread:?}");
    assert_eq!(background, None);
    assert!(takes_all(&mut late, &typed("\\")));
    assert!(passes_all(&mut late, &typed("1")));
}

#[test]
fn a_failed_query_counts_as_no_reply() {
    let (_terminal, input) = UnixStream::pair().unwrap();
    let mut full: &mut [u8] = &mut [];
    let now = Instant::now();
    let (background, filter) = query_background(&mut full, &input);
    let mut late = TimedReply { filter, now };
    assert_eq!(background, None);
    assert!(takes_all(&mut late, &[alt(']')]));
}

#[test]
fn the_background_query_stops_at_100_ms_even_with_queued_input() {
    let (mut terminal, mut input) = UnixStream::pair().unwrap();
    terminal.write_all(b"ab").unwrap();
    drop(terminal);
    let start = Instant::now();
    let end = start + Duration::from_millis(100);
    let mut clock = [start, end - Duration::from_nanos(1)].into_iter();
    let mut received = vec![];
    let complete = detect::receive_replies(&mut vec![], &input, &mut received, || {
        clock.next().unwrap_or(end)
    })
    .unwrap();
    assert!(!complete);
    assert_eq!(received, b"a");
    let mut unread = vec![];
    input.read_to_end(&mut unread).unwrap();
    assert_eq!(unread, b"b");
}

#[test]
fn the_query_ends_at_its_time_limit_while_input_keeps_coming() {
    const FLOOD: Duration = Duration::from_secs(3);
    let (mut terminal, input) = UnixStream::pair().unwrap();
    let bytes = b"\x1b[A".repeat(300);
    terminal.write_all(&bytes).unwrap();
    terminal.set_read_timeout(Some(FLOOD)).unwrap();
    terminal.set_write_timeout(Some(FLOOD)).unwrap();
    let (ready, wait) = std::sync::mpsc::channel();
    let flood = std::thread::spawn(move || {
        ready.send(()).unwrap();
        const EXPECTED: &[u8] = b"\x1b]11;?\x1b\\\x1b[c";
        let mut query = [0; EXPECTED.len()];
        terminal.read_exact(&mut query).unwrap();
        assert_eq!(query, EXPECTED);
        let start = Instant::now();
        let mut writes = 0;
        while start.elapsed() < FLOOD && terminal.write_all(&bytes).is_ok() {
            writes += 1;
        }
        writes
    });
    wait.recv_timeout(FLOOD).unwrap();
    let started = Instant::now();
    let (background, _) = query_background(&mut &input, &input);
    let elapsed = started.elapsed();
    drop(input);
    assert!(
        flood.join().unwrap() > 1,
        "no sustained input after the query"
    );
    assert_eq!(background, None);
    assert!(elapsed < FLOOD / 3, "{elapsed:?}");
}

#[test]
fn the_rest_of_a_split_device_attributes_reply_is_filtered() {
    for (received, rest) in [
        (&b"\x1b]11;rgb:ffff/ffff/ffff\x1b\\\x1b"[..], "[?62;22c"),
        (b"\x1b]11;rgb:ffff/ffff/ffff\x07\x1b[?62", ";22c"),
        (b"\x1b", "[?62;22c"),
        (b"\x1b[", "?62;22c"),
        (b"\x1b[?62;", "22c"),
    ] {
        let mut late = partial(received);
        assert!(takes_all(&mut late, &typed(rest)), "{received:?}");
        assert!(passes_all(&mut late, &typed("1?qc")), "{received:?}");
    }
}

#[test]
fn replies_that_arrive_late_byte_by_byte_are_filtered() {
    let escape = || pressed(KeyCode::Esc, KeyModifiers::NONE);
    let mut late = awaited();
    assert!(passes_all(&mut late, &[escape()]));
    assert!(takes_all(&mut late, &typed(&format!("]{REPLY_TEXT}"))));
    assert!(takes_all(&mut late, &[escape()]));
    assert!(takes_all(&mut late, &typed("\\")));
    assert!(passes_all(&mut late, &[escape()]));
    assert!(takes_all(&mut late, &typed("[?62;22c")));
    assert!(passes_all(&mut late, &typed("1?qc")));
    assert!(passes_all(&mut late, &[escape()]));
    assert!(passes_all(&mut late, &typed("[")));
}

#[test]
fn a_late_reply_is_filtered_up_to_either_terminator() {
    let escape = pressed(KeyCode::Esc, KeyModifiers::NONE);
    for end in [
        vec![alt('\\')],
        vec![pressed(KeyCode::Char('g'), KeyModifiers::CONTROL)],
        vec![escape.clone(), typed("\\")[0].clone()],
    ] {
        let mut late = awaited();
        assert!(passes_all(&mut late, &typed("1rg]")));
        assert!(takes_all(&mut late, &[alt(']')]));
        assert!(takes_all(&mut late, &typed("11;rgb:f/0/0")));
        assert!(takes_all(&mut late, &end), "{end:?}");
        assert!(passes_all(&mut late, &typed("1rg")), "{end:?}");
        assert!(passes_all(&mut late, &[alt(']')]), "{end:?}");
    }
}

#[test]
fn a_late_reply_is_filtered_when_its_first_escape_came_alone() {
    let mut late = awaited();
    assert!(passes_all(
        &mut late,
        &[pressed(KeyCode::Esc, KeyModifiers::NONE)]
    ));
    late.now += LATE_REPLY_WINDOW - Duration::from_nanos(1);
    assert!(takes_all(&mut late, &typed(&format!("]{REPLY_TEXT}"))));
}

#[test]
fn a_key_that_no_reply_contains_ends_the_filter() {
    let mut late = awaited();
    assert!(takes_all(&mut late, &[alt(']')]));
    let interrupt = pressed(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert!(passes_all(&mut late, std::slice::from_ref(&interrupt)));
    assert!(passes_all(&mut late, &typed("1rg")));
    for received in [&b"\x1b["[..], b"\x1b[?6"] {
        for key in [&interrupt, &typed("q")[0]] {
            let mut late = partial(received);
            assert!(
                passes_all(&mut late, std::slice::from_ref(key)),
                "{received:?}"
            );
            assert!(passes_all(&mut late, &typed("?6c")), "{received:?}");
        }
    }
}

#[test]
fn keys_after_a_reply_start_act_unless_they_continue_the_reply_in_order() {
    let escape = pressed(KeyCode::Esc, KeyModifiers::NONE);
    let interrupt = pressed(KeyCode::Char('g'), KeyModifiers::CONTROL);
    for (taken, passed) in [
        ("]", typed("4")),
        ("]1", typed("4")),
        ("]", typed("rg:/")),
        ("]11;", typed("f")),
        ("]", vec![escape.clone(), typed("\\")[0].clone()]),
        ("]1", vec![interrupt]),
        ("]1", vec![alt('\\')]),
        ("[", typed("4")),
    ] {
        let mut late = awaited();
        assert!(passes_all(&mut late, std::slice::from_ref(&escape)));
        assert!(takes_all(&mut late, &typed(taken)), "{taken}");
        assert!(passes_all(&mut late, &passed), "{taken} {passed:?}");
    }
}

#[test]
fn each_late_reply_has_its_own_character_limit() {
    let mut late = awaited();
    assert!(takes_all(&mut late, &[alt(']')]));
    assert!(takes_all(&mut late, &typed(REPLY_TEXT)));
    assert!(takes_all(&mut late, &[alt('\\')]));
    let escape = pressed(KeyCode::Esc, KeyModifiers::NONE);
    assert!(passes_all(&mut late, &[escape]));
    let parameters = "6".repeat(MAX_ATTRIBUTES_CHARACTERS);
    assert!(takes_all(&mut late, &typed(&format!("[?{parameters}c"))));
}

#[test]
fn a_late_reply_with_an_alpha_channel_is_filtered_whole() {
    let mut late = awaited();
    assert!(takes_all(&mut late, &[alt(']')]));
    assert!(takes_all(&mut late, &typed("11;rgba:ffff/ffff/ffff/ffff")));
    assert!(takes_all(&mut late, &[alt('\\')]));
}

#[test]
fn the_filter_expires_after_its_character_limit_and_its_time_limit() {
    let mut late = awaited();
    assert!(takes_all(&mut late, &[alt(']')]));
    let reply = "11;rgb:";
    assert!(takes_all(&mut late, &typed(reply)));
    assert!(takes_all(
        &mut late,
        &typed(&"f".repeat(MAX_REPLY_CHARACTERS - reply.len()))
    ));
    assert!(passes_all(&mut late, &typed("f1rg")));

    let mut late = partial(b"\x1b[?");
    assert!(takes_all(
        &mut late,
        &typed(&"6".repeat(MAX_ATTRIBUTES_CHARACTERS))
    ));
    assert!(passes_all(&mut late, &typed("6;c")));

    let asked = Instant::now();
    for start in [vec![], vec![alt(']')]] {
        let mut late = LateReply::after(b"", asked + LATE_REPLY_WINDOW);
        assert!(start.iter().all(|event| late.takes(event, asked)));
        for event in [typed("1rg"), vec![alt(']')]].concat() {
            assert!(!late.takes(&event, asked + LATE_REPLY_WINDOW), "{event:?}");
        }
    }
}
