//! Finding dates in text (quick capture and email share this) and repeat rules.

use crate::{Error, Result};
use jiff::{civil::{Date, Weekday}, tz::TimeZone, ToSpan};
use regex::Regex;
use serde::Serialize;
use std::sync::LazyLock;

pub fn local_tz() -> String {
    TimeZone::system().iana_name().unwrap_or("UTC").to_string()
}

pub fn parse_date(s: &str) -> Result<Date> {
    s.parse().map_err(|_| Error::invalid(format!("\"{s}\" is not a valid date.")))
}

pub fn parse_time(s: &str) -> Result<(i8, i8)> {
    let bad = || Error::invalid(format!("\"{s}\" is not a valid time."));
    let (h, m) = s.split_once(':').ok_or_else(bad)?;
    let (h, m): (i8, i8) = (h.parse().map_err(|_| bad())?, m.parse().map_err(|_| bad())?);
    if !(0..24).contains(&h) || !(0..60).contains(&m) {
        return Err(bad());
    }
    Ok((h, m))
}

/// The UTC instant for a local date and time in a named zone. Times skipped by a
/// clock change move forward, repeated times use the first one.
pub fn to_utc_ms(date: &str, time: &str, tz: &str) -> Result<i64> {
    let zone = TimeZone::get(tz).map_err(|_| Error::invalid(format!("Unknown time zone \"{tz}\".")))?;
    let (h, m) = parse_time(time)?;
    let z = parse_date(date)?.at(h, m, 0, 0).to_zoned_datetime(zone).map_err(|e| Error::invalid(e.to_string()))?;
    Ok(z.timestamp().as_millisecond())
}

/// When a daily quiet time ends, if `now` lies inside it. It may run over midnight.
/// The times are those on the wall clock, also on the days when the clock changes.
pub fn quiet_end(now: i64, from: &str, to: &str, tz: &str) -> Result<Option<i64>> {
    let zone = TimeZone::get(tz).map_err(|_| Error::invalid(format!("Unknown time zone \"{tz}\".")))?;
    let (from, until) = (parse_time(from)?, parse_time(to)?);
    let z = jiff::Timestamp::from_millisecond(now).map_err(|e| Error::invalid(e.to_string()))?.to_zoned_datetime(zone);
    let at = (z.time().hour(), z.time().minute());
    let over_midnight = from > until;
    if !(if over_midnight { at >= from || at < until } else { at >= from && at < until }) { return Ok(None); }
    let day = if over_midnight && at >= from { z.date().tomorrow().unwrap_or(z.date()) } else { z.date() };
    // In the hour that the clock repeats, the end can already be past. Then it is over.
    Ok(Some(to_utc_ms(&day.to_string(), to, tz)?).filter(|end| *end > now))
}

/// The local date and time of an instant, such as ("2026-12-29", "23:15").
pub fn ms_to_local(ms: i64) -> (String, String) {
    let z = jiff::Timestamp::from_millisecond(ms).unwrap_or(jiff::Timestamp::UNIX_EPOCH).to_zoned_datetime(TimeZone::system());
    (z.date().to_string(), format!("{:02}:{:02}", z.time().hour(), z.time().minute()))
}

pub fn ms_to_local_date(ms: i64) -> Date {
    jiff::Timestamp::from_millisecond(ms).unwrap_or(jiff::Timestamp::UNIX_EPOCH).to_zoned_datetime(TimeZone::system()).date()
}

pub fn today() -> Date {
    jiff::ZonedDateTime::now().date()
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct FoundDate {
    pub date: String,
    pub time: Option<String>,
    /// Why the reader should double-check, if the wording is unclear.
    pub note: Option<String>,
    pub quote: String,
    #[serde(skip)]
    pub start: usize,
    #[serde(skip)]
    pub end: usize,
}

const MONTHS: &str = "jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|june?|july?|aug(?:ust)?|sept?(?:ember)?|oct(?:ober)?|nov(?:ember)?|dec(?:ember)?";
const DAYS: &str = "mon(?:day)?|tue(?:s(?:day)?)?|wed(?:nesday)?|thu(?:rs?(?:day)?)?|fri(?:day)?|sat(?:urday)?|sun(?:day)?";

macro_rules! re {
    ($name:ident, $($p:tt)+) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!($($p)+)).expect("valid pattern"));
    };
}
re!(ISO, r"\b(20\d\d)-(\d{{1,2}})-(\d{{1,2}})\b");
re!(DMY, r"(?i)\b(\d{{1,2}})(?:st|nd|rd|th)?\s+(?:of\s+)?({MONTHS})\b\.?(?:,?\s+(20\d\d)\b)?");
re!(MDY, r"(?i)\b({MONTHS})\.?\s+(\d{{1,2}})(?:st|nd|rd|th)?\b(?:,?\s+(20\d\d)\b)?");
re!(NUM, r"\b(\d{{1,2}})[/.](\d{{1,2}})[/.](20\d\d)\b");
re!(REL, r"(?i)\b(day after tomorrow|today|tonight|tomorrow|in\s+(?:a|\d{{1,3}})\s+(?:days?|weeks?|months?)|next week|end of (?:the|this) (?:week|month))\b");
re!(WDAY, r"(?i)\b(?:(this|next|coming)\s+)?({DAYS})\b");
re!(TIME, r"(?i)\b(?:(\d{{1,2}})(?:[:.](\d\d))?\s*(a\.?m\b\.?|p\.?m\b\.?)|([01]?\d|2[0-3]):([0-5]\d)\b|(noon|midnight)\b)");

fn month(s: &str) -> i8 {
    const M: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
    let k = s.to_lowercase();
    M.iter().position(|m| k.starts_with(m)).map(|i| i as i8 + 1).unwrap_or(1)
}
fn weekday(s: &str) -> Weekday {
    match &s.to_lowercase()[..2] {
        "mo" => Weekday::Monday,
        "tu" => Weekday::Tuesday,
        "we" => Weekday::Wednesday,
        "th" => Weekday::Thursday,
        "fr" => Weekday::Friday,
        "sa" => Weekday::Saturday,
        _ => Weekday::Sunday,
    }
}
fn add_days(d: Date, n: i64) -> Date {
    d.checked_add(n.days()).unwrap_or(d)
}

/// Without a year, pick the closest reading: usually the next occurrence, but a
/// date a few weeks back stays in the past rather than jumping a year ahead.
fn infer_year(base: Date, m: i8, d: i8, year: Option<i16>) -> Option<Date> {
    if let Some(y) = year {
        return Date::new(y, m, d).ok();
    }
    let this = Date::new(base.year(), m, d).ok()?;
    if this < add_days(base, -60) { Date::new(base.year() + 1, m, d).ok() } else { Some(this) }
}

/// Finds every date in `text`. Relative words are resolved from `base`, which for
/// an email is the day it was sent. Nothing is guessed when no date is written.
pub fn find_dates(text: &str, base: Date) -> Vec<FoundDate> {
    let mut hits: Vec<(usize, usize, Date, Option<String>)> = Vec::new();
    let mut push = |s: usize, e: usize, d: Option<Date>, note: Option<&str>| {
        if let Some(d) = d {
            if !hits.iter().any(|h| s < h.1 && h.0 < e) {
                hits.push((s, e, d, note.map(String::from)));
            }
        }
    };
    let n = |c: &regex::Captures, i: usize| c.get(i).and_then(|m| m.as_str().parse::<i16>().ok());
    for c in ISO.captures_iter(text) {
        let m = c.get(0).unwrap();
        push(m.start(), m.end(), Date::new(n(&c, 1).unwrap_or(0), n(&c, 2).unwrap_or(0) as i8, n(&c, 3).unwrap_or(0) as i8).ok(), None);
    }
    for c in DMY.captures_iter(text) {
        let m = c.get(0).unwrap();
        push(m.start(), m.end(), infer_year(base, month(&c[2]), n(&c, 1).unwrap_or(0) as i8, n(&c, 3)), None);
    }
    for c in MDY.captures_iter(text) {
        let m = c.get(0).unwrap();
        push(m.start(), m.end(), infer_year(base, month(&c[1]), n(&c, 2).unwrap_or(0) as i8, n(&c, 3)), None);
    }
    for c in NUM.captures_iter(text) {
        let m = c.get(0).unwrap();
        let (a, b, y) = (n(&c, 1).unwrap_or(0) as i8, n(&c, 2).unwrap_or(0) as i8, n(&c, 3).unwrap_or(0));
        if a > 12 {
            push(m.start(), m.end(), Date::new(y, b, a).ok(), None);
        } else if b > 12 {
            push(m.start(), m.end(), Date::new(y, a, b).ok(), None);
        } else {
            let note = (a != b).then_some("The order of day and month is unclear. Read as day/month.");
            push(m.start(), m.end(), Date::new(y, b, a).ok(), note);
        }
    }
    for c in REL.captures_iter(text) {
        let m = c.get(0).unwrap();
        let w = c[1].to_lowercase();
        let to_friday = |d: Date| add_days(d, 4 - d.weekday().to_monday_zero_offset() as i64);
        let (d, note) = match w.as_str() {
            "today" | "tonight" => (Some(base), None),
            "tomorrow" => (Some(add_days(base, 1)), None),
            "day after tomorrow" => (Some(add_days(base, 2)), None),
            "next week" => (Some(to_friday(add_days(base, 7))), Some("Only \"next week\" was written. The Friday is assumed.")),
            _ if w.starts_with("end of") && w.ends_with("month") => (Some(base.last_of_month()), Some("Only the end of the month was written.")),
            _ if w.starts_with("end of") => (Some(to_friday(base)), Some("Only the end of the week was written.")),
            _ => {
                let mut p = w.split_whitespace().skip(1);
                let q = p.next().and_then(|x| if x == "a" { Some(1) } else { x.parse::<i64>().ok() }).unwrap_or(1);
                let unit = p.next().unwrap_or("days");
                let d = if unit.starts_with("month") { base.checked_add(q.months()).ok() } else { Some(add_days(base, if unit.starts_with("week") { q * 7 } else { q })) };
                (d, None)
            }
        };
        push(m.start(), m.end(), d, note);
    }
    for c in WDAY.captures_iter(text) {
        let m = c.get(0).unwrap();
        // "sat", "sun", "wed", "mon" and "fri" are also ordinary words: accept
        // the short forms only when capitalised.
        let word = &c[2];
        if word.len() <= 4 && !word.starts_with(|ch: char| ch.is_uppercase()) && c.get(1).is_none() {
            continue;
        }
        let target = weekday(word).to_monday_zero_offset() as i64;
        let cur = base.weekday().to_monday_zero_offset() as i64;
        let ahead = (target - cur).rem_euclid(7);
        let next = c.get(1).is_some_and(|x| x.as_str().eq_ignore_ascii_case("next"));
        let (delta, note) = if next {
            (7 - cur + target, Some("\"Next\" can mean this week or the week after. Read as the week after."))
        } else {
            (if ahead == 0 { 7 } else { ahead }, None)
        };
        // A weekday beside a full date ("Friday 8 January") only repeats it.
        let near = |a: usize, b: usize| a.abs_diff(b) <= 3;
        if hits.iter().any(|h| near(m.end(), h.0) || near(h.1, m.start())) {
            continue;
        }
        hits.push((m.start(), m.end(), add_days(base, delta), note.map(String::from)));
    }
    hits.sort_by_key(|h| h.0);
    let times: Vec<(usize, usize, String)> = TIME.captures_iter(text).filter_map(|c| {
        let m = c.get(0).unwrap();
        if hits.iter().any(|h| m.start() < h.1 && h.0 < m.end()) {
            return None;
        }
        let (h, min) = if let Some(w) = c.get(6) {
            if w.as_str().eq_ignore_ascii_case("noon") { (12, 0) } else { (23, 59) }
        } else if let Some(h) = c.get(4) {
            (h.as_str().parse().ok()?, c[5].parse().ok()?)
        } else {
            let h: u8 = c[1].parse().ok()?;
            let min: u8 = c.get(2).map_or(Some(0), |x| x.as_str().parse().ok())?;
            if !(1..=12).contains(&h) || min > 59 {
                return None;
            }
            let pm = c[3].to_lowercase().starts_with('p');
            (h % 12 + if pm { 12 } else { 0 }, min)
        };
        Some((m.start(), m.end(), format!("{h:02}:{min:02}")))
    }).collect();
    let mut out: Vec<FoundDate> = hits.iter().map(|(s, e, d, note)| {
        let t = times.iter().filter(|t| (t.0 >= *e && t.0 - *e <= 14) || (t.1 <= *s && *s - t.1 <= 14)).min_by_key(|t| if t.0 >= *e { t.0 - *e } else { *s - t.1 });
        let (a, b) = t.map_or((*s, *e), |t| (t.0.min(*s), t.1.max(*e)));
        FoundDate { date: d.to_string(), time: t.map(|t| t.2.clone()), note: note.clone(), quote: text[a..b].to_string(), start: a, end: b }
    }).collect();
    out.dedup_by(|a, b| a.date == b.date && a.time == b.time);
    out
}

/// A simple repeat rule: the RFC 5545 parts Everpane offers in its interface.
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    freq: char,
    interval: i64,
    days: Vec<Weekday>,
    month_day: Option<i8>,
    until: Option<Date>,
}

impl Rule {
    pub fn parse(s: &str) -> Result<Rule> {
        let mut r = Rule { freq: ' ', interval: 1, days: vec![], month_day: None, until: None };
        for part in s.trim_start_matches("RRULE:").split(';').filter(|p| !p.is_empty()) {
            let (k, v) = part.split_once('=').ok_or_else(|| Error::invalid("The repeat rule is not valid."))?;
            match k {
                "FREQ" => r.freq = match v { "DAILY" => 'd', "WEEKLY" => 'w', "MONTHLY" => 'm', "YEARLY" => 'y', _ => ' ' },
                "INTERVAL" => r.interval = v.parse().ok().filter(|n| (1..=366).contains(n)).ok_or_else(|| Error::invalid("The repeat interval is not valid."))?,
                "BYDAY" => {
                    for d in v.split(',') {
                        if !["MO", "TU", "WE", "TH", "FR", "SA", "SU"].contains(&d) {
                            return Err(Error::invalid("The repeat day is not valid."));
                        }
                        r.days.push(weekday(d));
                    }
                }
                "BYMONTHDAY" => r.month_day = v.parse().ok().filter(|n| *n == -1 || (1..=31).contains(n)),
                "UNTIL" => r.until = Some(parse_date(&if v.len() >= 8 && !v.contains('-') { format!("{}-{}-{}", &v[..4], &v[4..6], &v[6..8]) } else { v.to_string() })?),
                _ => return Err(Error::invalid(format!("Everpane does not support \"{k}\" in repeat rules."))),
            }
        }
        if r.freq == ' ' {
            return Err(Error::invalid("The repeat rule has no frequency."));
        }
        Ok(r)
    }

    fn matches(&self, start: Date, d: Date) -> bool {
        let days = start.until(d).map(|s| s.get_days() as i64).unwrap_or(-1);
        let months = (d.year() as i64 - start.year() as i64) * 12 + d.month() as i64 - start.month() as i64;
        let on_month_day = |want: i8| d.day() == if want == -1 { d.days_in_month() } else { want.min(d.days_in_month()) };
        match self.freq {
            'd' => days % self.interval == 0 && (self.days.is_empty() || self.days.contains(&d.weekday())),
            'w' => {
                let monday = |x: Date| add_days(x, -(x.weekday().to_monday_zero_offset() as i64));
                let weeks = monday(start).until(monday(d)).map(|s| s.get_days() as i64 / 7).unwrap_or(-1);
                weeks % self.interval == 0 && if self.days.is_empty() { d.weekday() == start.weekday() } else { self.days.contains(&d.weekday()) }
            }
            'm' => months % self.interval == 0 && on_month_day(self.month_day.unwrap_or(start.day())),
            _ => months % (12 * self.interval) == 0 && on_month_day(start.day()),
        }
    }

    /// The first occurrence strictly after `after`.
    pub fn next_after(&self, start: Date, after: Date) -> Option<Date> {
        let mut d = if after < start { start } else { add_days(after, 1) };
        for _ in 0..366 * 12 {
            if self.until.is_some_and(|u| d > u) {
                return None;
            }
            if self.matches(start, d) {
                return Some(d);
            }
            d = d.tomorrow().ok()?;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn d(s: &str) -> Date { s.parse().unwrap() }
    fn one(t: &str) -> (String, Option<String>) {
        let f = find_dates(t, d("2026-12-29")); // a Tuesday
        assert_eq!(f.len(), 1, "{t}: {f:?}");
        (f[0].date.clone(), f[0].time.clone())
    }

    #[test]
    fn quiet_hours_end_at_the_right_moment() {
        let at = |d: &str, t: &str, z: &str| to_utc_ms(d, t, z).unwrap();
        let end = |d: &str, t: &str, from: &str, to: &str| quiet_end(at(d, t, "Europe/Berlin"), from, to, "Europe/Berlin").unwrap();
        // Over midnight: before and after it, and both edges.
        for (d, t) in [("2026-12-29", "22:00"), ("2026-12-29", "23:59"), ("2026-12-30", "00:00"), ("2026-12-30", "06:59")] {
            assert_eq!(end(d, t, "22:00", "07:00"), Some(at("2026-12-30", "07:00", "Europe/Berlin")), "{d} {t}");
        }
        for t in ["07:00", "12:00", "21:59"] { assert_eq!(end("2026-12-30", t, "22:00", "07:00"), None, "{t}"); }
        // Within one day.
        assert_eq!(end("2026-12-30", "13:30", "13:00", "14:00"), Some(at("2026-12-30", "14:00", "Europe/Berlin")));
        for t in ["12:59", "14:00", "23:00"] { assert_eq!(end("2026-12-30", t, "13:00", "14:00"), None, "{t}"); }
        // The clock changes on 28 March and 31 October 2027: 07:00 stays 07:00 on the wall.
        assert_eq!(end("2027-03-27", "23:00", "22:00", "07:00").unwrap() - at("2027-03-27", "23:00", "Europe/Berlin"), 7 * 3_600_000);
        assert_eq!(end("2027-10-30", "23:00", "22:00", "07:00").unwrap() - at("2027-10-30", "23:00", "Europe/Berlin"), 9 * 3_600_000);
        // An end inside the repeated hour never lies in the past, or the wait would be zero.
        for m in 0..240 { let now = at("2027-10-31", "01:00", "Europe/Berlin") + m * 60_000; assert!(quiet_end(now, "22:00", "02:30", "Europe/Berlin").unwrap().is_none_or(|e| e > now), "{m}"); }
        // Every kind of time zone, also those with half hours.
        assert_eq!(quiet_end(at("2026-12-29", "23:00", "Asia/Kolkata"), "22:00", "07:00", "Asia/Kolkata").unwrap(), Some(at("2026-12-30", "07:00", "Asia/Kolkata")));
        assert!(quiet_end(0, "25:00", "07:00", "UTC").is_err());
    }

    #[test]
    fn reads_written_dates() {
        for (t, want) in [
            ("The deadline is 15 January 2027.", "2027-01-15"), ("before January 15th, please", "2027-01-15"),
            ("due 2027-02-03", "2027-02-03"), ("by the 3rd of March", "2027-03-03"), ("until 25/12/2026", "2026-12-25"),
            ("see you tomorrow", "2026-12-30"), ("in 2 weeks", "2027-01-12"), ("by Friday", "2027-01-01"),
            ("next Friday", "2027-01-08"), ("Friday 8 January", "2027-01-08"), ("on Tuesday", "2027-01-05"),
            ("Submitted on 1 December", "2026-12-01"),
        ] {
            assert_eq!(one(t).0, want, "{t}");
        }
    }
    #[test]
    fn reads_times_beside_dates() {
        assert_eq!(one("15 January 2027 at 5:00 pm").1.as_deref(), Some("17:00"));
        assert_eq!(one("at 14:30 on 15 January").1.as_deref(), Some("14:30"));
        assert_eq!(one("by 15 January, 23:59 JST").1.as_deref(), Some("23:59"));
        assert_eq!(one("12 am tomorrow").1.as_deref(), Some("00:00"));
    }
    #[test]
    fn marks_unclear_dates_and_ignores_ordinary_words() {
        assert!(find_dates("on 03/04/2027", d("2026-12-29"))[0].note.is_some());
        for t in ["We sat in the sun and may march on", "Room 12, version 2.0", "31 February 2027", "He sent 15 files"] {
            assert!(find_dates(t, d("2026-12-29")).is_empty(), "{t}: {:?}", find_dates(t, d("2026-12-29")));
        }
    }
    #[test]
    fn repeats() {
        let next = |r: &str, s: &str, a: &str| Rule::parse(r).unwrap().next_after(d(s), d(a)).map(|x| x.to_string());
        assert_eq!(next("FREQ=WEEKLY", "2027-01-04", "2027-01-04").as_deref(), Some("2027-01-11"));
        assert_eq!(next("FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,TH", "2027-01-04", "2027-01-07").as_deref(), Some("2027-01-18"));
        assert_eq!(next("FREQ=MONTHLY", "2027-01-31", "2027-01-31").as_deref(), Some("2027-02-28"));
        assert_eq!(next("FREQ=MONTHLY", "2027-01-31", "2027-02-28").as_deref(), Some("2027-03-31"));
        assert_eq!(next("FREQ=YEARLY", "2028-02-29", "2028-02-29").as_deref(), Some("2029-02-28"));
        assert_eq!(next("FREQ=DAILY;UNTIL=2027-01-02", "2027-01-01", "2027-01-02"), None);
        assert!(Rule::parse("FREQ=HOURLY").is_err());
    }
    #[test]
    fn clock_changes() {
        // 02:30 does not exist in Berlin on 28 March 2027; it moves to 03:30.
        let skipped = to_utc_ms("2027-03-28", "02:30", "Europe/Berlin").unwrap();
        assert_eq!(skipped, to_utc_ms("2027-03-28", "03:30", "Europe/Berlin").unwrap());
        // The same wall time is a different instant in summer and winter.
        let (w, s) = (to_utc_ms("2027-01-10", "09:00", "Europe/Berlin").unwrap(), to_utc_ms("2027-07-10", "09:00", "Europe/Berlin").unwrap());
        assert_eq!((w / 3_600_000) % 24, 8);
        assert_eq!((s / 3_600_000) % 24, 7);
    }
}
