use anyhow::{Context, Result};
use jiff::{
    Timestamp, ZonedDateTime,
    civil::{Date, DateTime},
    tz::TimeZone,
};

const PERIOD_DATE_TIME: &str = "%Y-%m-%d %H:%M";

const ZONE_LABEL_WIDTH: u16 = 100;
const SECONDS_PER_MINUTE: i64 = 60;
const SECONDS_PER_HOUR: i64 = 60 * SECONDS_PER_MINUTE;
const SECONDS_PER_DAY: i64 = 24 * SECONDS_PER_HOUR;

pub(super) struct LocalTime {
    zone: TimeZone,
}

impl LocalTime {
    pub fn new(zone: TimeZone) -> Self {
        Self { zone }
    }

    pub fn zone_name(&self, now: Timestamp) -> String {
        self.zone.iana_name().map_or_else(
            || {
                let offset = self.zone.to_offset(now);
                let sign = if offset.is_negative() { '-' } else { '+' };
                let seconds = i64::from(offset.seconds()).abs();
                format!(
                    "UTC{sign}{:02}:{:02}",
                    seconds / SECONDS_PER_HOUR,
                    seconds % SECONDS_PER_HOUR / SECONDS_PER_MINUTE
                )
            },
            str::to_owned,
        )
    }

    pub fn label(&self, now: Timestamp, width: u16) -> String {
        let zone = self.zone_name(now);
        if width >= ZONE_LABEL_WIDTH {
            format!("Times in {zone}")
        } else {
            zone
        }
    }

    fn zoned(&self, instant: &str) -> Option<ZonedDateTime> {
        instant
            .parse::<Timestamp>()
            .ok()
            .map(|at| at.to_zoned_datetime(self.zone.clone()))
    }

    pub fn exact_with_utc(&self, instant: &str) -> String {
        self.zoned(instant).map_or_else(
            || instant.to_owned(),
            |at| format!("{} · {instant}", at.strftime("%F %T")),
        )
    }
    pub fn period_input(&self, instant: &str) -> String {
        self.zoned(instant)
            .expect("validated period")
            .strftime(PERIOD_DATE_TIME)
            .to_string()
    }

    pub fn parse_period(&self, input: &str) -> Result<Timestamp> {
        let local = if input.contains(' ') {
            DateTime::strptime(PERIOD_DATE_TIME, input)
        } else {
            Date::strptime("%Y-%m-%d", input).map(|date| date.at(0, 0, 0, 0))
        }
        .context("Enter a date (YYYY-MM-DD) or a local date and time (YYYY-MM-DD HH:MM)")?;
        Ok(self.zone.to_ambiguous_timestamp(local).unambiguous()?)
    }

    pub fn clock(&self, instant: &str) -> String {
        self.zoned(instant)
            .map_or_else(|| "—".into(), |at| at.strftime("%H:%M").to_string())
    }

    pub fn deadline(&self, instant: &str) -> String {
        self.zoned(instant).map_or_else(
            || "—".into(),
            |at| at.strftime("%a %-d %b %H:%M").to_string(),
        )
    }

    pub fn day(&self, instant: &str) -> Option<Date> {
        self.zoned(instant)
            .map(|at| at.date())
            .or_else(|| instant.parse().ok())
    }

    pub fn day_header(&self, day: Date, now: Timestamp) -> String {
        let today = now.to_zoned_datetime(self.zone.clone()).date();
        if day == today {
            "Today".into()
        } else if today.yesterday().ok() == Some(day) {
            "Yesterday".into()
        } else {
            Self::long_date(day)
        }
    }

    pub fn due_date(date: Date) -> String {
        date.strftime("%a %-d %b").to_string()
    }
    pub fn activity_date(date: Date) -> String {
        date.strftime("%-d %b %Y").to_string()
    }

    pub fn long_date(date: Date) -> String {
        date.strftime("%A %-d %B").to_string()
    }
}

pub(super) fn age(at: Timestamp, now: Timestamp) -> String {
    format_age(at, now, false)
}

fn format_age(at: Timestamp, now: Timestamp, compact: bool) -> String {
    let seconds = now.duration_since(at).as_secs();
    let (amount, unit, suffix) = match seconds {
        ..SECONDS_PER_MINUTE => return if compact { "now" } else { "just now" }.into(),
        SECONDS_PER_MINUTE..SECONDS_PER_HOUR => (seconds / SECONDS_PER_MINUTE, "min", "m"),
        SECONDS_PER_HOUR..SECONDS_PER_DAY => (seconds / SECONDS_PER_HOUR, "h", "h"),
        _ => (seconds / SECONDS_PER_DAY, "d", "d"),
    };
    if compact {
        format!("{amount}{suffix}")
    } else {
        format!("{amount} {unit} ago")
    }
}

pub(super) fn relative(instant: &str, now: Timestamp) -> String {
    relative_age(instant, now, false)
}

pub(super) fn relative_age(instant: &str, now: Timestamp, compact: bool) -> String {
    instant
        .parse()
        .map(|at| format_age(at, now, compact))
        .unwrap_or_else(|_| "—".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_time_keeps_the_stored_utc_instant() {
        let time = LocalTime::new(TimeZone::UTC);
        assert_eq!(time.exact_with_utc("2026-12-17"), "2026-12-17");
        for s in [
            "2026-12-17T22:23:40.930Z",
            "2026-12-17T22:23:40.930000000Z",
            "2026-12-17T22:23:40.000Z",
            "2026-12-17T22:23:40.416Z",
            "2026-12-17T22:23:40.123456789Z",
        ] {
            assert_eq!(time.exact_with_utc(s), format!("2026-12-17 22:23:40 · {s}"));
        }
    }

    #[test]
    fn offset_label_and_local_date() {
        let time = LocalTime::new(TimeZone::posix("EET-2EEST,M3.5.0/3,M10.5.0/4").unwrap());
        let utc = "2026-12-06T22:23:00Z";
        let at = utc.parse().unwrap();
        assert_eq!(time.label(at, 99), "UTC+02:00");
        assert_eq!(time.label(at, 100), "Times in UTC+02:00");
        assert_eq!(time.clock(utc), "00:23");
        assert_eq!(
            LocalTime::long_date(time.day(utc).unwrap()),
            "Monday 7 December"
        );
        assert_eq!(time.clock("2026-12-06"), "—");
        assert_eq!(time.day("2026-12-06").unwrap().day(), 6);
    }

    #[test]
    fn age_crosses_each_unit_after_the_whole_duration() {
        let start = "2026-12-06T00:00:00.900Z";
        for (minute, before, after) in [
            ("06T00:01", "just now", "1 min ago"),
            ("06T01:00", "59 min ago", "1 h ago"),
            ("07T00:00", "23 h ago", "1 d ago"),
        ] {
            for (millis, expected) in [(100, before), (900, after), (901, after)] {
                let end = format!("2026-12-{minute}:00.{millis}Z").parse().unwrap();
                assert_eq!(relative(start, end), expected, "{end}");
            }
        }
    }

    #[test]
    fn compact_age() {
        let at = "2026-12-06T22:23:00Z";
        for (end, expected, compact) in [
            ("2026-12-06T22:23:30Z", "just now", "now"),
            ("2026-12-06T22:29:00Z", "6 min ago", "6m"),
            ("2026-12-07T01:23:00Z", "3 h ago", "3h"),
            ("2026-12-08T22:23:00Z", "2 d ago", "2d"),
        ] {
            let end = end.parse().unwrap();
            assert_eq!(relative(at, end), expected);
            assert_eq!(relative_age(at, end, true), compact);
        }
    }
}
