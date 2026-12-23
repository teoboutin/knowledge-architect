//! Times in UTC, printed and read back with no dependency: the stamp a backup ref's name carries,
//! `YYYYMMDDTHHMMSSZ`, and the time a plan prints, `YYYY-MM-DDTHH:MM:SSZ`. Pure: the clock is read by
//! the caller.
//!
//! The conversion between a count of days since 1970-01-01 and a civil date is the proleptic
//! Gregorian calendar's, valid for every date from 1970, the Unix epoch, before which a time reads
//! as no date, to year 9999, the last a four-digit year prints; a leap second is not counted, as
//! Unix time counts none.

use std::time::{SystemTime, UNIX_EPOCH};

/// The seconds since the Unix epoch of `time`, 0 for a time before it.
pub(crate) fn seconds(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// The civil date `(year, month, day)` of `days` since 1970-01-01.
fn civil(days: u64) -> (u64, u64, u64) {
    // Shifted to 0000-03-01, so a year's leap day is its last day: 719468 days separate it from
    // 1970-01-01, and an era is 400 years of 146097 days.
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

/// The days since 1970-01-01 of the civil date, or `None` before it or for no such date.
fn days(year: u64, month: u64, day: u64) -> Option<u64> {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let length = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return None,
    };
    if day == 0 || day > length {
        return None;
    }
    let y = if month <= 2 {
        year.checked_sub(1)?
    } else {
        year
    };
    let era = y / 400;
    let yoe = y % 400;
    let mp = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    (era * 146_097 + doe).checked_sub(719_468)
}

/// The parts of `secs`: year, month, day, hour, minute, second.
fn parts(secs: u64) -> (u64, u64, u64, u64, u64, u64) {
    let (year, month, day) = civil(secs / 86_400);
    let rest = secs % 86_400;
    (year, month, day, rest / 3600, rest % 3600 / 60, rest % 60)
}

/// `secs` as a backup ref's stamp, `YYYYMMDDTHHMMSSZ`.
pub(crate) fn stamp(secs: u64) -> String {
    let (y, mo, d, h, mi, s) = parts(secs);
    format!("{y:04}{mo:02}{d:02}T{h:02}{mi:02}{s:02}Z")
}

/// `secs` as a plan prints it, `YYYY-MM-DDTHH:MM:SSZ`.
pub(crate) fn printed(secs: u64) -> String {
    let (y, mo, d, h, mi, s) = parts(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

/// The seconds a stamp `YYYYMMDDTHHMMSSZ` names, or `None` for any other text or no such time.
pub(crate) fn parse_stamp(text: &str) -> Option<u64> {
    let b = text.as_bytes();
    let digits = |r: std::ops::Range<usize>| -> Option<u64> {
        let s = text.get(r)?;
        s.bytes()
            .all(|c| c.is_ascii_digit())
            .then(|| s.parse().ok())?
    };
    if b.len() != 16 || b[8] != b'T' || b[15] != b'Z' {
        return None;
    }
    let (h, mi, s) = (digits(9..11)?, digits(11..13)?, digits(13..15)?);
    if h > 23 || mi > 59 || s > 59 {
        return None;
    }
    let day = days(digits(0..4)?, digits(4..6)?, digits(6..8)?)?;
    Some(day * 86_400 + h * 3600 + mi * 60 + s)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The claim: a time prints as its UTC stamp and its printed form, a leap day and the turn of
    /// a century included, and a stamp reads back to the same time, while a stamp of no time, a
    /// 29 February of a year that has none among them, reads as none. Mutations checked, in
    /// `civil`: `u64::from(month <= 2)` made `u64::from(month < 2)`; in `days`:
    /// `2 if leap => 29,` made `2 => 29,`; and in `parse_stamp`: `if h > 23 ||` made
    /// `if h > 24 ||`; each caught.
    #[test]
    fn a_time_prints_as_its_utc_stamp_and_reads_back() {
        for (secs, stamped, shown) in [
            (0, "19700101T000000Z", "1970-01-01T00:00:00Z"),
            (951_782_400, "20000229T000000Z", "2000-02-29T00:00:00Z"),
            (1_709_251_199, "20240229T235959Z", "2024-02-29T23:59:59Z"),
            (1_796_481_002, "20261205T143002Z", "2026-12-05T14:30:02Z"),
            (4_102_444_800, "21000101T000000Z", "2100-01-01T00:00:00Z"),
        ] {
            assert_eq!(stamp(secs), stamped);
            assert_eq!(printed(secs), shown);
            assert_eq!(parse_stamp(stamped), Some(secs), "{stamped}");
        }
        for refused in [
            "",
            "20261205T143002",
            "20261205 143002Z",
            "2026120XT143002Z",
            "20230229T000000Z",
            "21000229T000000Z",
            "20261305T000000Z",
            "20261200T000000Z",
            "20261205T240000Z",
            "20261205T236000Z",
            "20261205T235960Z",
            "19691231T235959Z",
            "+0261205T143002Z",
        ] {
            assert_eq!(parse_stamp(refused), None, "{refused}");
        }
    }
}
