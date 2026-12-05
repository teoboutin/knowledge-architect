//! `backups`: every backup ref listed, each marked where it holds a commit no other ref holds, and,
//! with `--apply`, dropped only where every commit it holds is held by another ref, per the
//! milestone's decided design of the backup ref, `milestone@plans@history-commands`.
//!
//! "Another ref holds its commits" means every commit the backup ref reaches is reached by the
//! refs outside `refs/klarch-history/`, taken together, HEAD included, by `git`'s
//! `commits_only_reached_by`: another backup ref holds nothing here, or two backup refs of the same
//! commits, which no other ref holds, would each count as the other's holder and one run would drop
//! both. A `--drop` that names a backup ref holding a commit no other ref holds refuses the whole
//! run, nothing dropped, with or without `--apply` (D4): deleting such a ref is an operation by
//! hand, which the owner reserves.

use crate::backup::{self, PREFIX};
use crate::output::outln;
use crate::utc;
use knowledge_architect_git::{self as git, ObjectId};
use std::path::Path;
use std::process::ExitCode;

/// The arguments of `backups`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BackupsArgs {
    /// `--older-than <n>d`: select the backup refs older than this many days whose commits another
    /// ref holds; `None` where not given.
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
    /// The commits it reaches that no ref outside the backup refs reaches.
    unheld: Vec<ObjectId>,
}

/// What a run selects, each an index into the backups.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Selection {
    /// The backup refs to drop, each held by another ref.
    drop: Vec<usize>,
    /// The backup refs `--older-than` reaches that hold a commit no other ref holds, kept.
    kept: Vec<usize>,
    /// The backup refs `--drop` names that hold a commit no other ref holds, which refuse the run.
    refused: Vec<usize>,
}

/// What `older_than` days and `named` select among `backups` at `now`, in seconds since the Unix
/// epoch: by age, each created more than `older_than` days before `now` whose commits another ref
/// holds, a ref with no stamp never; by name, each named whose commits another ref holds, whatever
/// its age; each that would lose a commit is kept, or, where named, refuses the run.
fn select(backups: &[Backup], now: u64, older_than: Option<u64>, named: &[String]) -> Selection {
    let mut selection = Selection::default();
    for (i, b) in backups.iter().enumerate() {
        let old = match (older_than, b.created) {
            (Some(days), Some(created)) => {
                now.saturating_sub(created) > days.saturating_mul(86_400)
            }
            _ => false,
        };
        let is_named = named.contains(&b.name);
        if b.unheld.is_empty() {
            if old || is_named {
                selection.drop.push(i);
            }
        } else if is_named {
            selection.refused.push(i);
        } else if old {
            selection.kept.push(i);
        }
    }
    selection
}

/// The listing's line for one backup ref: its name, its commit, its age, and whether another ref
/// holds its commits.
fn listed(b: &Backup, now: u64) -> String {
    let age = match b.created {
        Some(created) => format!("{} day(s) old", now.saturating_sub(created) / 86_400),
        None => "age unknown".to_string(),
    };
    let held = if b.unheld.is_empty() {
        "held by another ref".to_string()
    } else {
        format!("holds {} commit(s) no other ref holds", b.unheld.len())
    };
    format!("  {} {} {age}, {held}", b.name, b.id)
}

/// Run `backups` in the repository whose top level is `top`.
pub(crate) fn backups(top: &Path, args: &BackupsArgs) -> Result<ExitCode, String> {
    let refs =
        git::list_refs(top, PREFIX).map_err(|e| format!("cannot list the backup refs: {e}"))?;
    for name in &args.drop {
        if !refs.iter().any(|(n, _)| n == name) {
            return Err(format!(
                "`{name}` is no backup ref: `--drop` takes the full name of a ref under {PREFIX}, \
                 as `backups` lists them; nothing dropped"
            ));
        }
    }
    let mut all = Vec::with_capacity(refs.len());
    for (name, id) in refs {
        let unheld = git::commits_only_reached_by(top, &id, PREFIX)
            .map_err(|e| format!("cannot read which commits of {name} another ref holds: {e}"))?;
        all.push(Backup {
            created: backup::created(&name),
            name,
            id,
            unheld,
        });
    }
    let now = utc::seconds(std::time::SystemTime::now());
    let selection = select(&all, now, args.older_than_days, &args.drop);
    outln!("backups: {}", all.len());
    for b in &all {
        outln!("{}", listed(b, now));
    }
    for &i in &selection.kept {
        outln!(
            "kept: {}, older than the age, holds a commit no other ref holds",
            all[i].name
        );
    }
    if !selection.refused.is_empty() {
        for &i in &selection.refused {
            let commits: Vec<String> = all[i].unheld.iter().map(ObjectId::to_string).collect();
            outln!(
                "refused: {} holds commit(s) no other ref holds, which a drop would lose: {}",
                all[i].name,
                commits.join(" ")
            );
        }
        outln!("nothing dropped");
        return Ok(ExitCode::from(1));
    }
    if !args.apply {
        for &i in &selection.drop {
            outln!("would drop: {}", all[i].name);
        }
        return Ok(ExitCode::SUCCESS);
    }
    let mut dropped = 0;
    for &i in &selection.drop {
        let b = &all[i];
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

    fn id(n: u8) -> ObjectId {
        ObjectId::from_hex(&format!("{n:02x}").repeat(20)).expect("an id")
    }

    fn backup(name: &str, created: Option<u64>, unheld: Vec<ObjectId>) -> Backup {
        Backup {
            name: name.to_string(),
            id: id(1),
            created,
            unheld,
        }
    }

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

    /// The claim (C13, the selection): by age, a backup older than n days whose commits another
    /// ref holds is dropped, one as old holding a commit no other ref holds is kept, a younger one
    /// and one with no stamp are left; by name, a held backup is dropped whatever its age, and a
    /// named one holding a commit no other ref holds refuses. Mutations checked, in `select`:
    /// `if b.unheld.is_empty() {` made `if true {`, which drops by age and by name with no check
    /// of the other refs; `> days.saturating_mul(86_400)` made `>= 0`; each caught.
    #[test]
    fn the_age_and_the_names_select_only_backups_another_ref_holds() {
        let day = 86_400;
        let now = 100 * day;
        let backups = [
            backup("old-held", Some(now - 31 * day), vec![]),
            backup("old-unheld", Some(now - 31 * day), vec![id(2)]),
            backup("young-held", Some(now - 29 * day), vec![]),
            backup("no-stamp", None, vec![]),
            backup("named-held", Some(now), vec![]),
            backup("named-unheld", Some(now), vec![id(3)]),
        ];
        let by_age = select(&backups, now, Some(30), &[]);
        assert_eq!(by_age.drop, vec![0]);
        assert_eq!(by_age.kept, vec![1]);
        assert!(by_age.refused.is_empty());
        let by_name = select(
            &backups,
            now,
            None,
            &["named-held".to_string(), "named-unheld".to_string()],
        );
        assert_eq!(by_name.drop, vec![4]);
        assert_eq!(by_name.refused, vec![5]);
        assert!(by_name.kept.is_empty());
        assert_eq!(select(&backups, now, None, &[]), Selection::default());
    }
}
