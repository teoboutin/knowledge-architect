//! The UTC times the pool prints, and the take id made of one, `YYYYMMDD-HHMMSS`: the clock, the
//! proleptic Gregorian calendar that turns a count of seconds into a date, and the shape of a take
//! id, read back by [`parse_take_id`].

/// Read a take id, as [`crate::take`] makes it: the UTC time of the take, `YYYYMMDD-HHMMSS`,
/// followed by `-<n>` for the second take of one second and later, `<n>` a number from 2. A
/// binary's declaration of the argument calls it while parsing, and [`crate::release`] checks the
/// id again, since its arguments can be built without the declaration.
///
/// # Errors
///
/// An `Err` naming the text where it has another shape: an empty text, `..` and a path among them,
/// which would otherwise name a directory of the pool that is no take's.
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

/// The current time, in seconds since the Unix epoch; 0 for a clock set before it.
pub(crate) fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The year, month and day of a day counted from 1970-01-01, in the proleptic Gregorian calendar:
/// Howard Hinnant's `civil_from_days`, over the 400-year era of 146097 days.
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

/// The UTC date and time of `secs`, as numbers: year, month, day, hour, minute, second.
fn utc_parts(secs: u64) -> (u64, u64, u64, u64, u64, u64) {
    let (year, month, day) = civil_from_days(secs / 86_400);
    let rest = secs % 86_400;
    (year, month, day, rest / 3600, rest / 60 % 60, rest % 60)
}

/// The base of a take id: the UTC time of the take, `YYYYMMDD-HHMMSS`, which reads in order in a
/// listing and by eye.
pub(crate) fn take_id_base(secs: u64) -> String {
    let (y, mo, d, h, mi, s) = utc_parts(secs);
    format!("{y:04}{mo:02}{d:02}-{h:02}{mi:02}{s:02}")
}

/// A time as it is printed, `YYYY-MM-DD HH:MM:SS UTC`.
pub(crate) fn utc_time(secs: u64) -> String {
    let (y, mo, d, h, mi, s) = utc_parts(secs);
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02} UTC")
}

/// An age as it is printed: whole days, else whole hours, else whole minutes.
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

    /// The claim: a take id is the UTC time of the take, `YYYYMMDD-HHMMSS`, and a printed time
    /// reads the same instant. 1796465730 is 2026-12-05 10:15:30 UTC, as `date -u -d
    /// 2026-12-05T10:15:30 +%s` prints it; 951782400 is 2000-02-29, a leap day of a year divisible
    /// by 400. Mutation checked, in `civil_from_days`: `u64::from(month <= 2)` made
    /// `u64::from(month < 2)`, which puts February in the year before; caught.
    #[test]
    fn a_take_id_is_the_utc_time_of_the_take() {
        assert_eq!(take_id_base(1_796_465_730), "20261205-101530");
        assert_eq!(utc_time(1_796_465_730), "2026-12-05 10:15:30 UTC");
        assert_eq!(take_id_base(0), "19700101-000000");
        assert_eq!(take_id_base(951_782_400), "20000229-000000");
    }

    /// The claim: a take id is the shape `take` makes, `YYYYMMDD-HHMMSS` with an optional `-<n>`
    /// from 2, and any other text is refused, an empty one, `..`, `.`, `/` and a path among them.
    /// Mutation checked, in `parse_take_id`: `&& digits(time, 6)` made
    /// `&& (digits(time, 6) || true)`, which accepts `20261205-..`; caught.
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
