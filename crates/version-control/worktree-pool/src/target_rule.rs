//! The rule that `target/` is ignored, which `take` and `feature` ask, per
//! `design@worktree-pool@build-output-is-ignored`: a project might otherwise track its generated
//! build, and `git worktree remove` would refuse a feature worktree holding its build.

use knowledge_architect_git::{ignores, worktree_prefix};
use std::path::Path;

/// The message of a `target/` that the rules that count do not ignore, in `where_`, for a project
/// at `prefix` in its worktree, as `worktree_prefix` spells it, `why` saying what that would
/// break: the `.gitignore` named is the project's own, in that directory.
pub(crate) fn target_refusal(where_: &str, prefix: &str, why: &str, after: &str) -> String {
    format!(
        "`{prefix}target/` is not ignored {where_} by the project's ignore files or the clone's \
         .git/info/exclude, so {why}: add the rule `/target/` to the project's {prefix}.gitignore, \
         or the rule `/{prefix}target/` to the clone's .git/info/exclude. {after}"
    )
}

/// The prefix of the project at `root` in its worktree, as `worktree_prefix` spells it, once git
/// says that `target/` is ignored there under the rules that count; otherwise the refusal of
/// [`target_refusal`], `why` saying what an unignored `target/` breaks for the verb asking. `take`
/// and `feature` ask it in `root` before any write.
pub(crate) fn require_target_ignored(root: &Path, why: &str) -> Result<String, String> {
    let prefix = worktree_prefix(root)
        .map_err(|e| format!("cannot ask git where {} lies: {e}", root.display()))?;
    let ignored = ignores(root, "target/")
        .map_err(|e| format!("cannot ask git whether `target/` is ignored: {e}"))?;
    if !ignored {
        return Err(target_refusal(
            &format!("in {}", root.display()),
            &prefix,
            why,
            "Nothing was written.",
        ));
    }
    Ok(prefix)
}
