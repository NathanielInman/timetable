//! Time zone names as feeds write them: IANA names in any case and behind
//! any prefix, Windows names, Outlook's display names, a `VTIMEZONE`'s own
//! rules matched to an IANA zone, and plain offsets.

use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveDateTime, Offset, Utc, Weekday};
use chrono_tz::{Tz, TZ_VARIANTS};
use std::collections::HashMap;

/// Windows zone names and the IANA zone each stands for (CLDR's
/// `windowsZones`, territory 001).
const WINDOWS: &[(&str, &str)] = &[
    ("AUS Central Standard Time", "Australia/Darwin"),
    ("AUS Eastern Standard Time", "Australia/Sydney"),
    ("Afghanistan Standard Time", "Asia/Kabul"),
    ("Alaskan Standard Time", "America/Anchorage"),
    ("Aleutian Standard Time", "America/Adak"),
    ("Altai Standard Time", "Asia/Barnaul"),
    ("Arab Standard Time", "Asia/Riyadh"),
    ("Arabian Standard Time", "Asia/Dubai"),
    ("Arabic Standard Time", "Asia/Baghdad"),
    ("Argentina Standard Time", "America/Argentina/Buenos_Aires"),
    ("Astrakhan Standard Time", "Europe/Astrakhan"),
    ("Atlantic Standard Time", "America/Halifax"),
    ("Aus Central W. Standard Time", "Australia/Eucla"),
    ("Azerbaijan Standard Time", "Asia/Baku"),
    ("Azores Standard Time", "Atlantic/Azores"),
    ("Bahia Standard Time", "America/Bahia"),
    ("Bangladesh Standard Time", "Asia/Dhaka"),
    ("Belarus Standard Time", "Europe/Minsk"),
    ("Bougainville Standard Time", "Pacific/Bougainville"),
    ("Canada Central Standard Time", "America/Regina"),
    ("Cape Verde Standard Time", "Atlantic/Cape_Verde"),
    ("Caucasus Standard Time", "Asia/Yerevan"),
    ("Cen. Australia Standard Time", "Australia/Adelaide"),
    ("Central America Standard Time", "America/Guatemala"),
    ("Central Asia Standard Time", "Asia/Bishkek"),
    ("Central Brazilian Standard Time", "America/Cuiaba"),
    ("Central Europe Standard Time", "Europe/Budapest"),
    ("Central European Standard Time", "Europe/Warsaw"),
    ("Central Pacific Standard Time", "Pacific/Guadalcanal"),
    ("Central Standard Time", "America/Chicago"),
    ("Central Standard Time (Mexico)", "America/Mexico_City"),
    ("Chatham Islands Standard Time", "Pacific/Chatham"),
    ("China Standard Time", "Asia/Shanghai"),
    ("Coordinated Universal Time", "UTC"),
    ("Cuba Standard Time", "America/Havana"),
    ("Dateline Standard Time", "Etc/GMT+12"),
    ("E. Africa Standard Time", "Africa/Nairobi"),
    ("E. Australia Standard Time", "Australia/Brisbane"),
    ("E. Europe Standard Time", "Europe/Chisinau"),
    ("E. South America Standard Time", "America/Sao_Paulo"),
    ("Easter Island Standard Time", "Pacific/Easter"),
    ("Eastern Standard Time", "America/New_York"),
    ("Eastern Standard Time (Mexico)", "America/Cancun"),
    ("Egypt Standard Time", "Africa/Cairo"),
    ("Ekaterinburg Standard Time", "Asia/Yekaterinburg"),
    ("FLE Standard Time", "Europe/Kyiv"),
    ("Fiji Standard Time", "Pacific/Fiji"),
    ("GMT Standard Time", "Europe/London"),
    ("GTB Standard Time", "Europe/Bucharest"),
    ("Georgian Standard Time", "Asia/Tbilisi"),
    ("Greenland Standard Time", "America/Nuuk"),
    ("Greenwich Standard Time", "Atlantic/Reykjavik"),
    ("Haiti Standard Time", "America/Port-au-Prince"),
    ("Hawaiian Standard Time", "Pacific/Honolulu"),
    ("India Standard Time", "Asia/Kolkata"),
    ("Iran Standard Time", "Asia/Tehran"),
    ("Israel Standard Time", "Asia/Jerusalem"),
    ("Jordan Standard Time", "Asia/Amman"),
    ("Kaliningrad Standard Time", "Europe/Kaliningrad"),
    ("Kamchatka Standard Time", "Asia/Kamchatka"),
    ("Korea Standard Time", "Asia/Seoul"),
    ("Libya Standard Time", "Africa/Tripoli"),
    ("Line Islands Standard Time", "Pacific/Kiritimati"),
    ("Lord Howe Standard Time", "Australia/Lord_Howe"),
    ("Magadan Standard Time", "Asia/Magadan"),
    ("Magallanes Standard Time", "America/Punta_Arenas"),
    ("Marquesas Standard Time", "Pacific/Marquesas"),
    ("Mauritius Standard Time", "Indian/Mauritius"),
    ("Mid-Atlantic Standard Time", "Etc/GMT+2"),
    ("Middle East Standard Time", "Asia/Beirut"),
    ("Montevideo Standard Time", "America/Montevideo"),
    ("Morocco Standard Time", "Africa/Casablanca"),
    ("Mountain Standard Time", "America/Denver"),
    ("Mountain Standard Time (Mexico)", "America/Mazatlan"),
    ("Myanmar Standard Time", "Asia/Yangon"),
    ("N. Central Asia Standard Time", "Asia/Novosibirsk"),
    ("Namibia Standard Time", "Africa/Windhoek"),
    ("Nepal Standard Time", "Asia/Kathmandu"),
    ("New Zealand Standard Time", "Pacific/Auckland"),
    ("Newfoundland Standard Time", "America/St_Johns"),
    ("Norfolk Standard Time", "Pacific/Norfolk"),
    ("North Asia East Standard Time", "Asia/Irkutsk"),
    ("North Asia Standard Time", "Asia/Krasnoyarsk"),
    ("North Korea Standard Time", "Asia/Pyongyang"),
    ("Omsk Standard Time", "Asia/Omsk"),
    ("Pacific SA Standard Time", "America/Santiago"),
    ("Pacific Standard Time", "America/Los_Angeles"),
    ("Pacific Standard Time (Mexico)", "America/Tijuana"),
    ("Pakistan Standard Time", "Asia/Karachi"),
    ("Paraguay Standard Time", "America/Asuncion"),
    ("Qyzylorda Standard Time", "Asia/Qyzylorda"),
    ("Romance Standard Time", "Europe/Paris"),
    ("Russia Time Zone 10", "Asia/Srednekolymsk"),
    ("Russia Time Zone 11", "Asia/Kamchatka"),
    ("Russia Time Zone 3", "Europe/Samara"),
    ("Russian Standard Time", "Europe/Moscow"),
    ("SA Eastern Standard Time", "America/Cayenne"),
    ("SA Pacific Standard Time", "America/Bogota"),
    ("SA Western Standard Time", "America/La_Paz"),
    ("SE Asia Standard Time", "Asia/Bangkok"),
    ("Saint Pierre Standard Time", "America/Miquelon"),
    ("Sakhalin Standard Time", "Asia/Sakhalin"),
    ("Samoa Standard Time", "Pacific/Apia"),
    ("Sao Tome Standard Time", "Africa/Sao_Tome"),
    ("Saratov Standard Time", "Europe/Saratov"),
    ("Singapore Standard Time", "Asia/Singapore"),
    ("South Africa Standard Time", "Africa/Johannesburg"),
    ("South Sudan Standard Time", "Africa/Juba"),
    ("Sri Lanka Standard Time", "Asia/Colombo"),
    ("Sudan Standard Time", "Africa/Khartoum"),
    ("Syria Standard Time", "Asia/Damascus"),
    ("Taipei Standard Time", "Asia/Taipei"),
    ("Tasmania Standard Time", "Australia/Hobart"),
    ("Tocantins Standard Time", "America/Araguaina"),
    ("Tokyo Standard Time", "Asia/Tokyo"),
    ("Tomsk Standard Time", "Asia/Tomsk"),
    ("Tonga Standard Time", "Pacific/Tongatapu"),
    ("Transbaikal Standard Time", "Asia/Chita"),
    ("Turkey Standard Time", "Europe/Istanbul"),
    ("Turks And Caicos Standard Time", "America/Grand_Turk"),
    ("US Eastern Standard Time", "America/Indiana/Indianapolis"),
    ("US Mountain Standard Time", "America/Phoenix"),
    ("UTC-02", "Etc/GMT+2"),
    ("UTC-08", "Etc/GMT+8"),
    ("UTC-09", "Etc/GMT+9"),
    ("UTC-11", "Etc/GMT+11"),
    ("UTC+12", "Etc/GMT-12"),
    ("UTC+13", "Etc/GMT-13"),
    ("Ulaanbaatar Standard Time", "Asia/Ulaanbaatar"),
    ("Venezuela Standard Time", "America/Caracas"),
    ("Vladivostok Standard Time", "Asia/Vladivostok"),
    ("Volgograd Standard Time", "Europe/Volgograd"),
    ("W. Australia Standard Time", "Australia/Perth"),
    ("W. Central Africa Standard Time", "Africa/Lagos"),
    ("W. Europe Standard Time", "Europe/Berlin"),
    ("W. Mongolia Standard Time", "Asia/Hovd"),
    ("West Asia Standard Time", "Asia/Tashkent"),
    ("West Bank Standard Time", "Asia/Hebron"),
    ("West Pacific Standard Time", "Pacific/Port_Moresby"),
    ("Yakutsk Standard Time", "Asia/Yakutsk"),
    ("Yukon Standard Time", "America/Whitehorse"),
    // Outlook also writes the name a person picks from its list, after the
    // offset: "(UTC-05:00) Eastern Time (US & Canada)".
    ("Eastern Time (US & Canada)", "America/New_York"),
    ("Central Time (US & Canada)", "America/Chicago"),
    ("Mountain Time (US & Canada)", "America/Denver"),
    ("Pacific Time (US & Canada)", "America/Los_Angeles"),
    ("Atlantic Time (Canada)", "America/Halifax"),
    ("Alaska", "America/Anchorage"),
    ("Hawaii", "Pacific/Honolulu"),
    ("Arizona", "America/Phoenix"),
    ("Dublin, Edinburgh, Lisbon, London", "Europe/London"),
    (
        "Amsterdam, Berlin, Bern, Rome, Stockholm, Vienna",
        "Europe/Berlin",
    ),
    ("Brussels, Copenhagen, Madrid, Paris", "Europe/Paris"),
    (
        "Helsinki, Kyiv, Riga, Sofia, Tallinn, Vilnius",
        "Europe/Kyiv",
    ),
    ("Chennai, Kolkata, Mumbai, New Delhi", "Asia/Kolkata"),
    ("Beijing, Chongqing, Hong Kong, Urumqi", "Asia/Shanghai"),
    ("Kuala Lumpur, Singapore", "Asia/Singapore"),
    ("Osaka, Sapporo, Tokyo", "Asia/Tokyo"),
    ("Canberra, Melbourne, Sydney", "Australia/Sydney"),
    ("Auckland, Wellington", "Pacific/Auckland"),
];

fn windows(name: &str) -> Option<Tz> {
    WINDOWS
        .iter()
        .find(|(w, _)| w.eq_ignore_ascii_case(name))
        .and_then(|(_, iana)| iana.parse().ok())
}

fn iana(name: &str) -> Option<Tz> {
    name.parse().ok().or_else(|| {
        TZ_VARIANTS
            .iter()
            .copied()
            .find(|z| z.name().eq_ignore_ascii_case(name))
    })
}

/// A zone from a TZID's name: IANA in any case, Windows, Outlook's display
/// name, or either at the end of a path (`/citadel.org/.../America/Chicago`,
/// `tzone://Microsoft/Utc`).
pub fn zone(tzid: &str) -> Option<Tz> {
    let t = tzid.trim().trim_matches('"').trim();
    if let Some(z) = iana(t).or_else(|| windows(t)) {
        return Some(z);
    }
    if let Some(name) = t
        .strip_prefix('(')
        .and_then(|r| r.split_once(')'))
        .map(|(_, name)| name.trim())
    {
        if let Some(z) = windows(name) {
            return Some(z);
        }
    }
    let parts: Vec<&str> = t.split('/').filter(|p| !p.is_empty()).collect();
    if parts.len() < 2 {
        return None;
    }
    [3, 2, 1]
        .into_iter()
        .filter(|n| parts.len() >= *n)
        .find_map(|n| {
            let tail = parts[parts.len() - n..].join("/");
            iana(&tail).or_else(|| windows(&tail))
        })
}

/// A plain offset, as a zone that always has it: `GMT-0500`, `UTC+01:00`,
/// `+0530`, `(UTC-03:00) Somewhere`.
pub fn fixed(tzid: &str) -> Option<Tz> {
    let t = tzid.trim().trim_matches('"').trim();
    let t = match t.strip_prefix('(') {
        Some(r) => r.split_once(')')?.0,
        None => t,
    };
    let up = t.to_ascii_uppercase();
    let o = up
        .strip_prefix("GMT")
        .or_else(|| up.strip_prefix("UTC"))
        .unwrap_or(&up)
        .trim();
    let o: String = o.chars().filter(|c| *c != ':').collect();
    let (sign, digits) = match o.strip_prefix('+') {
        Some(d) => (1, d),
        None => (-1, o.strip_prefix('-')?),
    };
    if digits.is_empty() || digits.len() > 4 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: i32 = digits.parse().ok()?;
    let secs = match digits.len() {
        1 | 2 => n * 3600,
        _ => n / 100 * 3600 + n % 100 * 60,
    };
    constant(sign * secs)
}

/// The year a zone's rules are compared in.
const YEAR: i32 = 2026;

/// Samples through [`YEAR`], every three days at noon UTC.
fn samples() -> impl Iterator<Item = NaiveDateTime> {
    let first = NaiveDate::from_ymd_opt(YEAR, 1, 1).unwrap_or_default();
    (0..122).filter_map(move |i| {
        first
            .checked_add_signed(Duration::days(i * 3))?
            .and_hms_opt(12, 0, 0)
    })
}

fn offset_of(z: Tz, utc: NaiveDateTime) -> i32 {
    DateTime::<Utc>::from_naive_utc_and_offset(utc, Utc)
        .with_timezone(&z)
        .offset()
        .fix()
        .local_minus_utc()
}

/// The zones tried against a set of rules: well-known ones first.
fn candidates() -> impl Iterator<Item = Tz> {
    WINDOWS
        .iter()
        .filter_map(|(_, n)| n.parse().ok())
        .chain(TZ_VARIANTS.iter().copied())
}

fn constant(secs: i32) -> Option<Tz> {
    if secs == 0 {
        return Some(chrono_tz::UTC);
    }
    if secs % 3600 == 0 {
        // POSIX signs: Etc/GMT+5 is five hours behind.
        if let Ok(z) = format!("Etc/GMT{:+}", -secs / 3600).parse() {
            return Some(z);
        }
    }
    candidates().find(|z| samples().all(|t| offset_of(*z, t) == secs))
}

/// A `STANDARD` or `DAYLIGHT` block.
#[derive(Debug, Default, Clone)]
struct Observance {
    start: Option<NaiveDateTime>,
    to: Option<i32>,
    rrule: String,
}

impl Observance {
    /// When it takes over in [`YEAR`] (local time), or `None` when its rule
    /// ended before. Without a rule it is whenever it started.
    fn onset(&self) -> Option<NaiveDateTime> {
        let start = self.start?;
        if self.rrule.is_empty() {
            return (start.year() <= YEAR).then_some(start);
        }
        let part = |k: &str| {
            self.rrule.split(';').find_map(|p| {
                let (n, v) = p.split_once('=')?;
                n.trim().eq_ignore_ascii_case(k).then(|| v.trim())
            })
        };
        if let Some(y) = part("UNTIL").and_then(|u| u.get(..4)?.parse::<i32>().ok()) {
            if y < YEAR {
                return None;
            }
        }
        let month: u32 = match part("BYMONTH") {
            Some(m) => m.parse().ok()?,
            None => start.month(),
        };
        let first = NaiveDate::from_ymd_opt(YEAR, month, 1)?;
        let days: Vec<NaiveDate> = first
            .iter_days()
            .take_while(|d| d.month() == month)
            .collect();
        let date = match part("BYDAY") {
            None => first.with_day(match part("BYMONTHDAY") {
                Some(d) => d.parse().ok()?,
                None => start.day(),
            })?,
            Some(by) => {
                let by = by.split(',').next()?;
                let split = by.len().checked_sub(2)?;
                let day = weekday(by.get(split..)?)?;
                let on: Vec<NaiveDate> = days
                    .iter()
                    .copied()
                    .filter(|d| d.weekday() == day)
                    .collect();
                if let Some(list) = part("BYMONTHDAY") {
                    let set: Vec<u32> = list.split(',').filter_map(|d| d.parse().ok()).collect();
                    *on.iter().find(|d| set.contains(&d.day()))?
                } else {
                    let n: i32 = match by.get(..split)? {
                        "" => part("BYSETPOS").unwrap_or("1").parse().ok()?,
                        n => n.parse().ok()?,
                    };
                    let i = if n > 0 { n - 1 } else { on.len() as i32 + n };
                    *on.get(usize::try_from(i).ok()?)?
                }
            }
        };
        Some(date.and_time(start.time()))
    }
}

fn weekday(s: &str) -> Option<Weekday> {
    Some(match s.to_ascii_uppercase().as_str() {
        "MO" => Weekday::Mon,
        "TU" => Weekday::Tue,
        "WE" => Weekday::Wed,
        "TH" => Weekday::Thu,
        "FR" => Weekday::Fri,
        "SA" => Weekday::Sat,
        "SU" => Weekday::Sun,
        _ => return None,
    })
}

/// `+0530`, `-050000`: seconds.
fn utc_offset(s: &str) -> Option<i32> {
    let s = s.trim();
    let (sign, d) = match s.strip_prefix('-') {
        Some(d) => (-1, d),
        None => (1, s.strip_prefix('+').unwrap_or(s)),
    };
    let n = |r: std::ops::Range<usize>| d.get(r).and_then(|v| v.parse::<i32>().ok());
    let secs = n(0..2)? * 3600 + n(2..4)? * 60 + n(4..6).unwrap_or(0);
    Some(sign * secs)
}

/// The IANA zone whose rules a `VTIMEZONE`'s blocks describe.
fn matching(blocks: &[Observance]) -> Option<Tz> {
    let mut onsets: Vec<(NaiveDateTime, i32)> = blocks
        .iter()
        .filter_map(|o| Some((o.onset()?, o.to?)))
        .collect();
    onsets.sort();
    let yearly: Vec<(NaiveDateTime, i32)> = onsets
        .iter()
        .copied()
        .filter(|(t, _)| t.year() == YEAR)
        .collect();
    let &(_, last) = onsets.last()?;
    if yearly.is_empty() || onsets.iter().all(|(_, to)| *to == last) {
        return constant(last);
    }
    // Before the year's first change: what the year before ended with.
    let before = yearly.last().map(|(_, to)| *to).unwrap_or(last);
    let wanted: Vec<(NaiveDateTime, i32)> = samples()
        .filter_map(|utc| {
            let local = utc + Duration::seconds(before as i64);
            let near = yearly
                .iter()
                .any(|(t, _)| (local - *t).num_hours().abs() < 36);
            let at = yearly
                .iter()
                .rev()
                .find(|(t, _)| *t <= local)
                .map(|(_, to)| *to)
                .unwrap_or(before);
            (!near).then_some((utc, at))
        })
        .collect();
    candidates().find(|z| wanted.iter().all(|(t, o)| offset_of(*z, *t) == *o))
}

/// The zones a feed's `VTIMEZONE` blocks describe, by TZID, for the names
/// [`zone`] does not know. `text` is unfolded.
pub fn described(text: &str) -> HashMap<String, Tz> {
    let mut out = HashMap::new();
    let mut rest = text;
    while let Some(i) = rest.find("BEGIN:VTIMEZONE") {
        rest = &rest[i + "BEGIN:VTIMEZONE".len()..];
        let end = rest.find("END:VTIMEZONE").unwrap_or(rest.len());
        let (mut id, mut lic) = (String::new(), None);
        let mut blocks: Vec<Observance> = vec![];
        for p in rest[..end].lines().filter_map(crate::ical::prop) {
            let v = p.value.trim();
            match p.name.to_ascii_uppercase().as_str() {
                "TZID" => id = v.to_string(),
                "X-LIC-LOCATION" => lic = zone(v),
                "BEGIN" => blocks.push(Observance::default()),
                name => {
                    let Some(o) = blocks.last_mut() else { continue };
                    match name {
                        "DTSTART" => {
                            o.start = v.get(..15).and_then(|s| {
                                NaiveDateTime::parse_from_str(s, "%Y%m%dT%H%M%S").ok()
                            })
                        }
                        "TZOFFSETTO" => o.to = utc_offset(v),
                        "RRULE" => o.rrule = v.to_string(),
                        _ => {}
                    }
                }
            }
        }
        if !id.is_empty() && zone(&id).is_none() {
            if let Some(z) = lic.or_else(|| matching(&blocks)) {
                out.insert(id, z);
            }
        }
        rest = &rest[end..];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_windows_name_is_a_zone() {
        for (w, n) in WINDOWS {
            assert!(n.parse::<Tz>().is_ok(), "{w}: {n}");
        }
    }

    #[test]
    fn names() {
        for (id, want) in [
            ("America/Chicago", "America/Chicago"),
            ("america/new_york", "America/New_York"),
            ("Singapore Standard Time", "Asia/Singapore"),
            ("singapore standard time", "Asia/Singapore"),
            ("\"New Zealand Standard Time\"", "Pacific/Auckland"),
            ("(UTC-05:00) Eastern Time (US & Canada)", "America/New_York"),
            ("/citadel.org/20250101_1/America/Chicago", "America/Chicago"),
            ("/freeassociation.sourceforge.net/UTC", "UTC"),
            ("tzone://Microsoft/Utc", "UTC"),
        ] {
            assert_eq!(zone(id).map(|z| z.name()), Some(want), "{id}");
        }
        assert_eq!(zone("Mars/Olympus"), None);
        assert_eq!(zone("Customized Time Zone"), None);
    }

    #[test]
    fn offsets() {
        assert_eq!(fixed("GMT-0500").map(|z| z.name()), Some("Etc/GMT+5"));
        assert_eq!(fixed("UTC+01:00").map(|z| z.name()), Some("Etc/GMT-1"));
        assert_eq!(
            fixed("(UTC-03:00) Somewhere").map(|z| z.name()),
            Some("Etc/GMT+3")
        );
        assert_eq!(fixed("+0530").map(|z| z.name()), Some("Asia/Kolkata"));
        assert_eq!(fixed("Mars/Olympus"), None);
        assert_eq!(fixed("UTC-"), None);
    }

    fn vtz(id: &str, blocks: &str) -> String {
        format!(
            "BEGIN:VCALENDAR\nBEGIN:VTIMEZONE\nTZID:{id}\n{blocks}\nEND:VTIMEZONE\nEND:VCALENDAR\n"
        )
    }

    #[test]
    fn a_custom_vtimezone_is_matched_by_its_rules() {
        let us = vtz(
            "Customized Time Zone",
            "BEGIN:STANDARD\nDTSTART:16010101T020000\nTZOFFSETFROM:-0600\nTZOFFSETTO:-0700\nRRULE:FREQ=YEARLY;BYDAY=1SU;BYMONTH=11\nEND:STANDARD\nBEGIN:DAYLIGHT\nDTSTART:16010101T020000\nTZOFFSETFROM:-0700\nTZOFFSETTO:-0600\nRRULE:FREQ=YEARLY;BYDAY=2SU;BYMONTH=3\nEND:DAYLIGHT",
        );
        assert_eq!(
            described(&us)["Customized Time Zone"].name(),
            "America/Denver"
        );
        let eu = vtz(
            "Mine",
            "BEGIN:STANDARD\nDTSTART:19961027T030000\nTZOFFSETTO:+0100\nRRULE:FREQ=YEARLY;BYDAY=-1SU;BYMONTH=10\nEND:STANDARD\nBEGIN:DAYLIGHT\nDTSTART:19960331T020000\nTZOFFSETTO:+0200\nRRULE:FREQ=YEARLY;BYDAY=-1SU;BYMONTH=3\nEND:DAYLIGHT",
        );
        let z = described(&eu)["Mine"];
        let t = |m, d| {
            NaiveDate::from_ymd_opt(2026, m, d)
                .unwrap()
                .and_hms_opt(12, 0, 0)
                .unwrap()
        };
        assert_eq!(offset_of(z, t(3, 20)), 3600);
        assert_eq!(offset_of(z, t(4, 1)), 7200);
        assert_eq!(offset_of(z, t(11, 1)), 3600);
        // One offset all year, and one that names its zone.
        let fix = vtz(
            "Office",
            "BEGIN:STANDARD\nDTSTART:19700101T000000\nTZOFFSETTO:+0800\nEND:STANDARD",
        );
        assert_eq!(offset_of(described(&fix)["Office"], t(6, 1)), 8 * 3600);
        let lic = vtz(
            "Elsewhere",
            "X-LIC-LOCATION:Asia/Tokyo\nBEGIN:STANDARD\nTZOFFSETTO:+0900\nEND:STANDARD",
        );
        assert_eq!(described(&lic)["Elsewhere"].name(), "Asia/Tokyo");
        // A known name is not looked at, and nonsense is left unknown.
        assert!(described(&vtz("America/Chicago", "")).is_empty());
        assert!(described(&vtz("Nothing", "BEGIN:STANDARD\nEND:STANDARD")).is_empty());
    }
}
