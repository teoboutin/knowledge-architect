//! The clock, the times that the pool prints, and the take id, which is made of one.

/// Check a take id and return it. [`crate::take`] makes it from the UTC time, as `YYYYMMDD-HHMMSS`.
/// The second take in the same second gets `-2` at the end, the third `-3` and so on.
///
/// A program can call it while it parses its arguments. [`crate::release`] checks the id again.
///
/// # Errors
///
/// The text has another shape. That includes an empty text, `..` and a path, which would otherwise
/// name a directory that belongs to no take.
pub fn parse_take_id(text: &str) -> Result<String, String> {
    let digits = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
    let mut parts = text.split('-');
    let well_formed = match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(day), Some(time), suffix, None) => {
            digits(day, 8)
                && digits(time, 6)
                && suffix.is_none_or(|n| {
                    !n.is_empty()
                        && !n.starts_with('0')
                        && n.bytes().all(|b| b.is_ascii_digit())
                        && n != "1"
                })
        }
        _ => false,
    };
    if well_formed {
        Ok(text.to_string())
    } else {
        Err(format!(
            "`{text}` is no take id: a take id is `YYYYMMDD-HHMMSS`, or that followed by `-<n>`, as \
             `take` prints it"
        ))
    }
}

/// The time in seconds since the Unix epoch, or 0 if the clock is set before it.
pub(crate) fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The year, month and day of a day counted from 1970-01-01, by Howard Hinnant's `civil_from_days`.
/// It works in eras of 400 years, which are 146097 days, and in years that begin on 1 March.
fn civil_from_days(days: u64) -> (u64, u64, u64) {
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

/// The year, month, day, hour, minute and second of `secs` in UTC.
fn utc_parts(secs: u64) -> (u64, u64, u64, u64, u64, u64) {
    let (year, month, day) = civil_from_days(secs / 86_400);
    let rest = secs % 86_400;
    (year, month, day, rest / 3600, rest / 60 % 60, rest % 60)
}

/// The take id of the first take in this second. The ids sort by time. [`parse_take_id`] has to
/// accept what this makes.
pub(crate) fn take_id_base(secs: u64) -> String {
    let (y, mo, d, h, mi, s) = utc_parts(secs);
    format!("{y:04}{mo:02}{d:02}-{h:02}{mi:02}{s:02}")
}

/// The time as we print it, `YYYY-MM-DD HH:MM:SS UTC`.
pub(crate) fn utc_time(secs: u64) -> String {
    let (y, mo, d, h, mi, s) = utc_parts(secs);
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02} UTC")
}

/// An age as we print it, in whole days, or hours below a day, or minutes below an hour.
pub(crate) fn age(seconds: u64) -> String {
    match seconds {
        s if s >= 86_400 => format!("{} d", s / 86_400),
        s if s >= 3600 => format!("{} h", s / 3600),
        s => format!("{} min", s / 60),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The expected dates come from `date -u -d 2026-12-05T10:15:30 +%s` and the like. 951782400 is
    /// 2000-02-29, a leap day in a year that ends a century and still has one.
    #[test]
    fn a_take_id_is_the_utc_time_of_the_take() {
        assert_eq!(take_id_base(1_796_465_730), "20261205-101530");
        assert_eq!(utc_time(1_796_465_730), "2026-12-05 10:15:30 UTC");
        assert_eq!(take_id_base(0), "19700101-000000");
        assert_eq!(take_id_base(951_782_400), "20000229-000000");
    }

    /// Take ids are joined to paths that `release` and `prune` act on, so `20261205-..` and the
    /// like must be refused.
    #[test]
    fn a_take_id_is_the_shape_take_makes() {
        for id in ["20261205-101530", "20261205-101530-2", "19700101-000000-12"] {
            assert_eq!(parse_take_id(id).as_deref(), Ok(id), "{id}");
        }
        for refused in [
            "",
            ".",
            "..",
            "/",
            "../worktrees",
            "20261205",
            "20261205-10153",
            "20261205-..",
            "20261205-101530-",
            "20261205-101530-1",
            "20261205-101530-02",
            "20261205-101530-2-3",
            "2026120a-101530",
        ] {
            assert!(parse_take_id(refused).is_err(), "{refused:?} is refused");
        }
        assert_eq!(
            parse_take_id(&take_id_base(1_796_465_730)).as_deref(),
            Ok("20261205-101530")
        );
    }
}
