//! `backups`: every backup ref listed with its age, and, with `--apply`, those selected by age or by
//! name dropped, per `design@history@old-head-kept`.

use crate::backup::{self, PREFIX};
use crate::output::outln;
use crate::utc;
use knowledge_architect_git::{self as git, ObjectId};
use std::path::Path;
use std::process::ExitCode;

/// The arguments of `backups`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BackupsArgs {
    /// `--older-than <n>d`: select the backup refs older than this many days; `None` where not
    /// given.
    pub older_than_days: Option<u64>,
    /// `--drop <ref>`: the backup refs named, each by its full name.
    pub drop: Vec<String>,
    /// Whether to drop what is selected, `--apply`; the listing alone otherwise.
    pub apply: bool,
}

/// An age as `--older-than` takes it: a count of days followed by `d`, such as `30d`. A parser
/// calls it while it parses the command line.
///
/// # Errors
///
/// Any other text, and a count beyond `u64`, are refused, with the text and the shape an age takes.
pub fn parse_days(text: &str) -> Result<u64, String> {
    text.strip_suffix('d')
        .filter(|n| n.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|n| n.parse().ok())
        .ok_or_else(|| {
            format!("`{text}` is no age: write a number of days followed by `d`, as `30d`")
        })
}

/// One backup ref, with what the selection reads of it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Backup {
    name: String,
    id: ObjectId,
    /// When it was created, from the stamp of its name; `None` for a name with none.
    created: Option<u64>,
}

/// Whether `b` is selected: by age, created more than `older_than` days before `now`, in seconds since
/// the Unix epoch, a ref with no stamp never; or by name, whatever its age.
fn selected(b: &Backup, now: u64, older_than: Option<u64>, named: &[String]) -> bool {
    let old = match (older_than, b.created) {
        (Some(days), Some(created)) => now.saturating_sub(created) > days.saturating_mul(86_400),
        _ => false,
    };
    old || named.contains(&b.name)
}

/// The listing's line for one backup ref: its name, its commit and its age.
fn listed(b: &Backup, now: u64) -> String {
    let age = match b.created {
        Some(created) => format!("{} day(s) old", now.saturating_sub(created) / 86_400),
        None => "age unknown".to_string(),
    };
    format!("  {} {} {age}", b.name, b.id)
}

/// Run `backups` in the repository whose top level is `top`.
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

    /// The claim: an age is a count of days followed by `d`, and nothing else. Mutation checked,
    /// in `parse_days`: `.filter(|n| n.bytes().all(|b| b.is_ascii_digit()))` removed, which
    /// reads `+1d` as one day; caught.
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

    /// An age selects what is older, to the second, and never a ref whose name carries no time.
    /// A name selects its ref whatever the age.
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
