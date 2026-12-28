//! Numbers and names as someone reads them.

use std::collections::BTreeMap;

use crate::{
    session::{Phase, Session},
    store::Day,
};

const MINUTE: u64 = 60_000;

pub fn clock(ms: u64) -> String {
    let seconds = ms.div_ceil(1000);
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

pub fn duration(ms: u64) -> String {
    let minutes = ms / MINUTE;
    match (minutes / 60, minutes % 60) {
        (0, rest) => format!("{rest} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, rest) => format!("{hours} h {rest} min"),
    }
}

/// The time on a clock, some milliseconds after a minute of the day.
pub fn time_of_day(minute: u32, ms: u64) -> String {
    let minute = (u64::from(minute) + ms.div_ceil(MINUTE)) % (24 * 60);
    let (hour, half) = (minute / 60, if minute < 12 * 60 { "AM" } else { "PM" });
    format!("{}:{:02} {half}", (hour + 11) % 12 + 1, minute % 60)
}

pub fn count(amount: u32, one: &str) -> String {
    format!("{amount} {one}{}", if amount == 1 { "" } else { "s" })
}

pub fn session_left(session: &Session) -> u64 {
    let after = u64::from(session.rounds.saturating_sub(session.round));
    let breaks = match session.phase {
        Phase::Focus => after,
        Phase::Break => after.saturating_sub(1),
    };
    session.left_ms + after * session.focus_ms + breaks * session.break_ms
}

/// Days since 1970 of a `YYYY-MM-DD` day.
fn number(day: &str) -> Option<i64> {
    let mut parts = day.split('-').map(|part| part.parse::<i64>().ok());
    let (year, month, date) = (parts.next()??, parts.next()??, parts.next()??);
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + date - 1;
    Some(era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468)
}

/// The `YYYY-MM-DD` day of days since 1970.
pub fn date(number: i64) -> String {
    let shifted = number + 719_468;
    let era = shifted.div_euclid(146_097);
    let of_era = shifted - era * 146_097;
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let part = (5 * of_year + 2) / 153;
    let day = of_year - (153 * part + 2) / 5 + 1;
    let month = if part < 10 { part + 3 } else { part - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

pub fn weekday(day: &str) -> &'static str {
    const NAMES: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    NAMES[number(day).unwrap_or_default().rem_euclid(7) as usize]
}

pub fn last_days(today: &str, amount: i64) -> Vec<String> {
    let today = number(today).unwrap_or_default();
    (0..amount).map(|index| date(today + index - amount + 1)).collect()
}

/// Days in a row with a finished round. A day that has only begun does not end it.
pub fn streak(days: &BTreeMap<String, Day>, today: &str) -> u32 {
    let done = |day: i64| days.get(&date(day)).is_some_and(|day| day.rounds > 0);
    let today = number(today).unwrap_or_default();
    let mut day = if done(today) { today } else { today - 1 };
    let mut length = 0;
    while done(day) {
        length += 1;
        day -= 1;
    }
    length
}

/// Sums over days, the largest first, leaving out what lasted under a minute.
pub fn total<'a>(maps: impl Iterator<Item = &'a BTreeMap<String, u64>>) -> Vec<(String, u64)> {
    let mut sums: BTreeMap<&str, u64> = BTreeMap::new();
    for map in maps {
        for (name, ms) in map {
            *sums.entry(name).or_default() += ms;
        }
    }
    let mut rows: Vec<_> =
        sums.into_iter().filter(|(_, ms)| *ms >= MINUTE).map(|(name, ms)| (name.to_owned(), ms)).collect();
    rows.sort_by_key(|row| std::cmp::Reverse(row.1));
    rows
}

pub fn app_name(exe: &str, names: &BTreeMap<String, String>) -> String {
    if let Some(name) = names.get(exe) {
        return name.clone();
    }
    match exe {
        "epicgameslauncher.exe" => "Epic Games Launcher".into(),
        "steamwebhelper.exe" => "Steam window".into(),
        "whatsapp.exe" => "WhatsApp".into(),
        "whatsapp.root.exe" => "WhatsApp, new version".into(),
        _ => {
            let mut letters = exe.trim_end_matches(".exe").chars();
            letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(rounds: u32) -> Day {
        Day { rounds, ..Day::default() }
    }

    #[test]
    fn a_streak_survives_a_day_that_has_only_begun_and_ends_at_a_gap() {
        let days = BTreeMap::from([
            ("2026-03-01".into(), day(1)),
            ("2026-02-28".into(), day(2)),
            ("2026-02-26".into(), day(1)),
        ]);
        assert_eq!(streak(&days, "2026-03-01"), 2);
        assert_eq!(streak(&days, "2026-03-02"), 2);
        assert_eq!(streak(&days, "2026-03-03"), 0);
    }

    #[test]
    fn a_week_ends_today_and_crosses_months() {
        assert_eq!(last_days("2026-03-02", 3), ["2026-02-28", "2026-03-01", "2026-03-02"]);
        assert_eq!(last_days("2028-03-01", 2), ["2028-02-29", "2028-03-01"]);
        assert_eq!(weekday("2026-12-28"), "Mon");
    }

    #[test]
    fn what_is_left_counts_breaks_but_none_after_the_last_round() {
        let mut session = Session::new(String::new(), 50, 10, 3);
        session.left_ms = 20;
        assert_eq!(session_left(&session), 20 + 10 + 50 + 10 + 50);
        session.phase = Phase::Break;
        session.left_ms = 4;
        assert_eq!(session_left(&session), 4 + 50 + 10 + 50);
    }

    #[test]
    fn times_read_well() {
        assert_eq!(clock(3_000_000), "50:00");
        assert_eq!(clock(59_001), "01:00");
        assert_eq!(clock(7_200_000), "120:00");
        assert_eq!(duration(3_600_000), "1 h");
        assert_eq!(duration(4_800_000), "1 h 20 min");
        assert_eq!(time_of_day(0, 0), "12:00 AM");
        assert_eq!(time_of_day(23 * 60 + 30, 45 * MINUTE), "12:15 AM");
        assert_eq!(time_of_day(9 * 60, 71 * MINUTE), "10:11 AM");
    }

    #[test]
    fn days_add_up_and_moments_are_left_out() {
        let first = BTreeMap::from([("a".into(), 60_000), ("b".into(), 90_000)]);
        let second = BTreeMap::from([("a".into(), 60_000), ("c".into(), 500)]);
        let rows = total([&first, &second].into_iter());
        assert_eq!(rows, [("a".to_owned(), 120_000), ("b".to_owned(), 90_000)]);
    }
}
