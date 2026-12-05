//! The range every command that takes a base reads: `merge-base(<base>, HEAD)..HEAD`, its base the
//! command's `--base` over the manifest's `[history] base`, per the milestone's decided design of
//! the base, `milestone@plans@history-commands`.

use knowledge_architect_git::{self as git, ObjectId};
use std::path::Path;

/// A command's range, every revision resolved once to its commit, so every later question to git
/// names a commit and never the caller's text again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Range {
    /// The base as the caller named it, for the output.
    pub(crate) base: String,
    /// The merge base of the base and HEAD, the range's exclusive start.
    pub(crate) merge_base: ObjectId,
    /// HEAD's commit, the range's inclusive end.
    pub(crate) head: ObjectId,
}

/// The base a command reads its range from: `argument`, its `--base`, over `configured`, the
/// manifest's `[history] base`, which a run with no manifest has none of.
///
/// The refusal names both repairs, since either gives a base; it is a refusal of the arguments,
/// exit 2, before git runs.
pub(crate) fn base<'a>(
    argument: Option<&'a str>,
    configured: Option<&'a str>,
) -> Result<&'a str, String> {
    argument.or(configured).ok_or_else(|| {
        "no base for the range: pass `--base <rev>`, or set `base` in the `[history]` table of \
         the project's manifest"
            .to_string()
    })
}

/// The range of `base` in the repository whose top level is `top`.
///
/// # Errors
///
/// Each is exit 2, nothing written: `base` or HEAD names no commit, with git's reason; no merge
/// base of the two, the refusal [`no_merge_base`] words; and any failure of git, with its reason,
/// never read as an empty range.
pub(crate) fn range(top: &Path, base: &str) -> Result<Range, String> {
    let commit = |revision: &str| -> Result<ObjectId, String> {
        let hex = git::commit_of(top, revision)
            .map_err(|e| format!("`{revision}` names no commit: {e}"))?;
        ObjectId::from_hex(&hex)
            .ok_or_else(|| format!("git named `{hex}` for `{revision}`, which is no object name"))
    };
    let base_commit = commit(base)?;
    let head = commit("HEAD")?;
    let found = git::merge_base(top, &base_commit, &head)
        .map_err(|e| format!("cannot read the merge base of `{base}` and HEAD: {e}"))?;
    match found {
        Some(merge_base) => Ok(Range {
            base: base.to_string(),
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

/// The refusal where `base` and HEAD have no merge base: it names both causes, two histories that
/// share no commit and a shallow clone cut above their common commit, and, in a shallow clone, the
/// command that fetches the rest of the history. Read as an empty range instead, a command would
/// report on no commit, which is no answer about the branch.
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

    /// The claim (C11, its part in the crate): `--base` overrides the configured base, the
    /// configured base serves where no `--base` is given, and with neither the refusal names both
    /// repairs. Mutation checked, in `base`: `argument.or(configured)` made
    /// `configured.or(argument)`; caught.
    #[test]
    fn the_argument_overrides_the_configured_base_and_neither_names_both_repairs() {
        assert_eq!(base(Some("a"), Some("b")), Ok("a"));
        assert_eq!(base(None, Some("b")), Ok("b"));
        assert_eq!(base(Some("a"), None), Ok("a"));
        let refused = base(None, None).expect_err("refused");
        assert!(refused.contains("`--base <rev>`"), "{refused}");
        assert!(refused.contains("`[history]`"), "{refused}");
    }

    /// The claim (C21, its wording): the refusal names both causes, and, in a shallow clone
    /// alone, `git fetch --unshallow`. Mutation checked, in `no_merge_base`: `if shallow` made
    /// `if !shallow`; caught.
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
