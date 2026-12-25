//! `backups` lists the backup refs that rewrites left and, with `--apply`, drops those selected by
//! age or by name. It does not ask whether anything else holds their commits. See
//! `design@history@old-head-kept`.

use crate::backup::{self, PREFIX};
use crate::output::outln;
use crate::utc;
use knowledge_architect_git::{self as git, ObjectId};
use std::path::Path;
use std::process::ExitCode;

/// The arguments of `backups`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BackupsArgs {
    /// Select every backup ref older than this many days, for `--older-than`.
    pub older_than_days: Option<u64>,
    /// Select these backup refs, for `--drop`. Each is a full name, `refs/klarch-history/...`.
    pub drop: Vec<String>,
    /// Drop what is selected. Without it the command only lists, and names what it would drop.
    pub apply: bool,
}

/// Read an age such as `30d`, a number of days followed by `d`.
///
/// # Errors
///
/// Any other text, or a number too large for `u64`. The message says how to write an age.
pub fn parse_days(text: &str) -> Result<u64, String> {
    text.strip_suffix('d')
        .filter(|n| n.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|n| n.parse().ok())
        .ok_or_else(|| {
            format!("`{text}` is no age: write a number of days followed by `d`, as `30d`")
        })
}

/// One backup ref.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Backup {
    name: String,
    id: ObjectId,
    /// Seconds since the Unix epoch, or `None` where the name holds no time.
    created: Option<u64>,
}

/// Whether `b` is older than `older_than` days at `now`, or among `named`. A ref whose age nobody
/// knows can be selected only by name.
fn selected(b: &Backup, now: u64, older_than: Option<u64>, named: &[String]) -> bool {
    let old = match (older_than, b.created) {
        (Some(days), Some(created)) => now.saturating_sub(created) > days.saturating_mul(86_400),
        _ => false,
    };
    old || named.contains(&b.name)
}

/// The line of the listing for `b`.
fn listed(b: &Backup, now: u64) -> String {
    let age = match b.created {
        Some(created) => format!("{} day(s) old", now.saturating_sub(created) / 86_400),
        None => "age unknown".to_string(),
    };
    format!("  {} {} {age}", b.name, b.id)
}

/// Run `backups`. `Err` promises that nothing was dropped, so a failure after the first drop
/// returns exit code 1.
pub(crate) fn backups(top: &Path, args: &BackupsArgs) -> Result<ExitCode, String> {
    let all: Vec<Backup> = git::list_refs(top, PREFIX)
        .map_err(|e| format!("cannot list the backup refs: {e}"))?
        .into_iter()
        .map(|r| Backup {
            created: backup::created(&r.name),
            name: r.name,
            id: r.id,
        })
        .collect();
    for name in &args.drop {
        if !all.iter().any(|b| b.name == *name) {
            return Err(format!(
                "`{name}` is no backup ref: `--drop` takes the full name of a ref under {PREFIX}, \
                 as `backups` lists them; nothing dropped"
            ));
        }
    }
    let now = utc::seconds(std::time::SystemTime::now());
    outln!("backups: {}", all.len());
    for b in &all {
        outln!("{}", listed(b, now));
    }
    let selection: Vec<&Backup> = all
        .iter()
        .filter(|b| selected(b, now, args.older_than_days, &args.drop))
        .collect();
    if !args.apply {
        for b in &selection {
            outln!("would drop: {}", b.name);
        }
        return Ok(ExitCode::SUCCESS);
    }
    let mut dropped = 0;
    for b in &selection {
        match git::delete_ref(top, &b.name, &b.id) {
            Ok(()) => {
                dropped += 1;
                outln!("dropped: {}", b.name);
            }
            Err(e) if dropped == 0 => {
                return Err(format!("cannot drop {}: {e}; nothing dropped", b.name));
            }
            Err(e) => {
                outln!("not dropped: {}: {e}", b.name);
                return Ok(ExitCode::from(1));
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `u64` would read `+1` as a number, so `+1d` shows that the digits are checked.
    #[test]
    fn an_age_is_days_followed_by_d() {
        assert_eq!(parse_days("30d"), Ok(30));
        assert_eq!(parse_days("0d"), Ok(0));
        for refused in [
            "",
            "d",
            "30",
            "30D",
            "-1d",
            "+1d",
            "1.5d",
            "30dd",
            "99999999999999999999d",
        ] {
            assert!(parse_days(refused).is_err(), "{refused:?}");
        }
    }

    /// An age is compared to the second. A ref without a time in its name is never dropped by age,
    /// and one that is named goes whatever its age.
    #[test]
    fn an_age_or_a_name_selects_a_backup() {
        let day = 86_400;
        let now = 100 * day;
        let backup = |created| Backup {
            name: "refs/klarch-history/x".to_string(),
            id: ObjectId::from_hex(&"a".repeat(40)).expect("an id"),
            created,
        };
        let by_age = |created| selected(&backup(created), now, Some(30), &[]);
        assert!(!by_age(Some(now - 30 * day)));
        assert!(by_age(Some(now - 30 * day - 1)));
        assert!(!by_age(None));
        assert!(!selected(&backup(Some(0)), now, None, &[]));
        let named = ["refs/klarch-history/x".to_string()];
        assert!(selected(&backup(None), now, None, &named));
    }
}
