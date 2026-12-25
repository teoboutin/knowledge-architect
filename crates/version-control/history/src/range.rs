//! Which commits does a command work on? `merge-base(<base>, HEAD)..HEAD`, per
//! `design@history@range-and-base`.

use knowledge_architect_git::{self as git, ObjectId};
use std::path::Path;

/// The commits a command works on. The base is resolved once, together with the ref it names. Ask
/// git about the ids and the ref's full name from then on, since the caller's text could by now
/// name something else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Range {
    /// The base as the caller wrote it, for the output only.
    pub(crate) base: String,
    /// The full name of the ref that the base names, or `None` where it names no ref.
    pub(crate) base_ref: Option<String>,
    /// The merge base, right before the first commit of the range.
    pub(crate) merge_base: ObjectId,
    /// The commit of HEAD, the last of the range.
    pub(crate) head: ObjectId,
}

/// The base to use, `argument` from `--base` before `configured` from the manifest.
pub(crate) fn base<'a>(
    argument: Option<&'a str>,
    configured: Option<&'a str>,
) -> Result<&'a str, String> {
    argument.or(configured).ok_or_else(|| {
        "no base for the range: pass `--base <rev>`, or set `base` in the `[project]` table of \
         the project's manifest"
            .to_string()
    })
}

/// The range from `base` to HEAD.
///
/// # Errors
///
/// - `base` or HEAD names no commit.
/// - They have no merge base. An empty range would look like an answer about the branch.
/// - Git fails, with its reason.
pub(crate) fn range(top: &Path, base: &str) -> Result<Range, String> {
    let resolved =
        git::resolve_revision(top, base).map_err(|e| format!("`{base}` names no commit: {e}"))?;
    let base_commit = resolved.commit;
    let hex = git::commit_of(top, "HEAD").map_err(|e| format!("`HEAD` names no commit: {e}"))?;
    let head = ObjectId::from_hex(&hex)
        .ok_or_else(|| format!("git named `{hex}` for `HEAD`, which is no object name"))?;
    let found = git::merge_base(top, &base_commit, &head)
        .map_err(|e| format!("cannot read the merge base of `{base}` and HEAD: {e}"))?;
    match found {
        Some(merge_base) => Ok(Range {
            base: base.to_string(),
            base_ref: resolved.ref_name,
            merge_base,
            head,
        }),
        None => {
            let shallow = git::is_shallow(top)
                .map_err(|e| format!("cannot tell whether this clone is shallow: {e}"))?;
            Err(no_merge_base(base, shallow))
        }
    }
}

/// The line of a plan that names the base. For a remote-tracking ref it says when the ref last
/// moved, since an old one puts commits into the range that have already landed.
///
/// # Errors
///
/// Git cannot read the reflog.
pub(crate) fn base_line(top: &Path, range: &Range) -> Result<String, String> {
    let remote = match &range.base_ref {
        Some(name) if name.starts_with("refs/remotes/") => {
            let moved = git::ref_last_moved(top, name)
                .map_err(|e| format!("cannot read when {name} last moved: {e}"))?;
            Some((name.as_str(), moved.map(crate::utc::seconds)))
        }
        _ => None,
    };
    Ok(printed_base(&range.base, remote))
}

/// The text of [`base_line`]. `remote` is the remote-tracking ref with the time it last moved, in
/// seconds since the Unix epoch. Nobody knows the time if the reflog is empty.
fn printed_base(base: &str, remote: Option<(&str, Option<u64>)>) -> String {
    match remote {
        None => format!("base: {base}"),
        Some((name, Some(secs))) => {
            format!(
                "base: {base}, {name} last moved {}",
                crate::utc::printed(secs)
            )
        }
        Some((name, None)) => format!(
            "base: {base}, {name}, whose reflog holds no entry: when it last moved is unknown"
        ),
    }
}

/// Why there is no range between `base` and HEAD. In a shallow clone the text also gives the
/// command that fetches the rest of the history.
pub(crate) fn no_merge_base(base: &str, shallow: bool) -> String {
    let mut text = format!(
        "`{base}` and HEAD have no merge base: their histories share no commit, or this clone is \
         shallow and stops above their common commit"
    );
    if shallow {
        text.push_str("; this clone is shallow: run `git fetch --unshallow`, then run this again");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `--base` replaces the configured base for one run. Without either, the refusal says how to
    /// give one.
    #[test]
    fn the_argument_overrides_the_configured_base_and_neither_names_both_repairs() {
        assert_eq!(base(Some("a"), Some("b")), Ok("a"));
        assert_eq!(base(None, Some("b")), Ok("b"));
        assert_eq!(base(Some("a"), None), Ok("a"));
        let refused = base(None, None).expect_err("refused");
        assert!(refused.contains("`--base <rev>`"), "{refused}");
        assert!(refused.contains("`[project]`"), "{refused}");
    }

    /// An empty reflog must be mentioned. Otherwise the reader takes a base of unknown age for a
    /// fresh one.
    #[test]
    fn the_base_line_names_when_a_remote_tracking_base_last_moved() {
        assert_eq!(printed_base("HEAD~2", None), "base: HEAD~2");
        assert_eq!(
            printed_base(
                "origin/main",
                Some(("refs/remotes/origin/main", Some(1_796_481_002)))
            ),
            "base: origin/main, refs/remotes/origin/main last moved 2026-12-05T14:30:02Z"
        );
        let unknown = printed_base("origin/main", Some(("refs/remotes/origin/main", None)));
        assert!(unknown.contains("refs/remotes/origin/main"), "{unknown}");
        assert!(unknown.contains("reflog holds no entry"), "{unknown}");
    }

    /// Fetching the rest of the history helps only in a shallow clone.
    #[test]
    fn the_refusal_with_no_merge_base_names_both_causes_and_the_unshallow_in_a_shallow_clone() {
        for shallow in [false, true] {
            let text = no_merge_base("origin/main", shallow);
            assert!(text.contains("share no commit"), "{text}");
            assert!(text.contains("shallow"), "{text}");
            assert_eq!(text.contains("git fetch --unshallow"), shallow, "{text}");
        }
    }
}
