//! The question whether `target/` is ignored, which `take` and `feature` ask before they write. The
//! reasons are in `design@worktree-pool@build-output-is-ignored`.

use knowledge_architect_git::{ignores, worktree_prefix};
use std::path::Path;

/// The message for a `target/` that is not ignored. `where_` says where that is, `why` what it
/// would break and `after` what became of the command's work. `prefix` is the project's path in its
/// worktree, ending in `/` unless empty, so that the message names the project's own `.gitignore`.
pub(crate) fn target_refusal(where_: &str, prefix: &str, why: &str, after: &str) -> String {
    format!(
        "`{prefix}target/` is not ignored {where_} by the project's ignore files or the clone's \
         .git/info/exclude, so {why}: add the rule `/target/` to the project's {prefix}.gitignore, \
         or the rule `/{prefix}target/` to the clone's .git/info/exclude. {after}"
    )
}

/// Refuse unless Git ignores `target/` in `root`, and return the project's path in its worktree, as
/// `worktree_prefix` gives it. `why` says what a visible `target/` would break. The message says
/// that nothing was written, so ask this before the first write.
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
