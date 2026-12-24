//! The backup ref every rewrite keeps the old head in, and the move of the branch that follows it,
//! shared by every rewriting command, per `design@history@old-head-kept`.
//!
//! The ref is `refs/klarch-history/<command>/<branch>/<UTC YYYYMMDDTHHMMSSZ>`, created before the
//! branch moves, and a name that exists takes the suffix `-<n>`, n from 2, by `git`'s create that
//! never overwrites. The branch then moves by compare-and-swap from the old head, so a branch that
//! moved meanwhile is reported, never forced.

use crate::utc;
use knowledge_architect_git::{self as git, ObjectId};
use std::path::Path;

/// The part of a ref's name under which every backup ref lies.
pub(crate) const PREFIX: &str = "refs/klarch-history/";

/// The name a backup ref of `command` for the branch `branch`, a full name such as
/// `refs/heads/feature/x`, takes at `secs` since the Unix epoch, before any suffix: the branch is
/// named without `refs/heads/`, so `feature/x` nests as git nests its branches.
pub(crate) fn name(command: &str, branch: &str, secs: u64) -> String {
    let short = branch.strip_prefix("refs/heads/").unwrap_or(branch);
    format!("{PREFIX}{command}/{short}/{}", utc::stamp(secs))
}

/// The seconds since the Unix epoch at which the backup ref `name` was created, read from the
/// stamp its last segment carries, a `-<n>` suffix allowed; `None` for a name that carries none,
/// such as a ref made by hand under the prefix.
pub(crate) fn created(name: &str) -> Option<u64> {
    let last = name.rsplit('/').next()?;
    let stamp = match last.split_once('-') {
        Some((stamp, n)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => stamp,
        Some(_) => return None,
        None => last,
    };
    utc::parse_stamp(stamp)
}

/// How the move of a branch after its backup ended.
#[derive(Debug)]
pub(crate) enum Moved {
    /// The backup ref was created and the branch moved.
    Done {
        /// The backup ref's name, its suffix included.
        backup: String,
    },
    /// The backup ref was created, and git refused to move the branch, as for a branch that moved
    /// meanwhile, with git's reason: exit 1, the backup ref left and named.
    NotMoved {
        /// The backup ref's name.
        backup: String,
        /// git's reason.
        reason: String,
    },
}

/// Keep `old`, the branch's head, in a backup ref of `command`, then move `branch` from `old` to
/// `new` by compare-and-swap.
///
/// # Errors
///
/// git fails to create the backup ref, with git's reason: no ref was created or moved, exit 2.
pub(crate) fn keep_and_move(
    top: &Path,
    command: &str,
    branch: &str,
    old: &ObjectId,
    new: &ObjectId,
) -> Result<Moved, String> {
    let wanted = name(command, branch, utc::seconds(std::time::SystemTime::now()));
    let backup = git::create_unique_ref(top, &wanted, old).map_err(|e| {
        format!("cannot create the backup ref {wanted}: {e}; no ref was created or moved")
    })?;
    Ok(match git::move_ref(top, branch, new, old) {
        Ok(()) => Moved::Done { backup },
        Err(e) => Moved::NotMoved {
            backup,
            reason: e.to_string(),
        },
    })
}

/// The command that undoes the move of `branch` from `old` to `new`: the compare-and-swap back,
/// which a later move of the branch makes fail rather than lose. Never `git reset --hard`, which
/// would destroy the uncommitted work a reword admits. Each argument is [`quoted`] for a POSIX
/// shell, so a branch whose name holds `;` or `$(` runs no other command where the line is pasted.
pub(crate) fn undo(branch: &str, old: &ObjectId, new: &ObjectId) -> String {
    format!(
        "git update-ref {} {} {}",
        quoted(branch),
        quoted(old.as_str()),
        quoted(new.as_str())
    )
}

/// The command that drops `backup`, which holds `old`. It is plain git like the undo, since a project
/// can run this tool under a name of its own, and it refuses where the ref holds something else.
pub(crate) fn drop_command(backup: &str, old: &ObjectId) -> String {
    format!(
        "git update-ref --no-deref -d {} {}",
        quoted(backup),
        quoted(old.as_str())
    )
}

/// The command that brings the index and the working tree back from the tree of `new` to the tree
/// of `old`, after [`undo`] moved the branch back: a refresh of the index, so a file written again
/// with the same bytes is no obstacle, then `git read-tree -u -m`, which refuses where a tracked
/// file it would write no longer holds `new`'s content in the index or the working tree, so such a
/// change made since is reported rather than lost; it overwrites an ignored file at a path `old`
/// tracks. Never `git reset --hard`, which would lose such a change.
pub(crate) fn undo_worktree(old: &ObjectId, new: &ObjectId) -> String {
    format!(
        "git update-index -q --refresh && git read-tree -u -m {} {}",
        quoted(new.as_str()),
        quoted(old.as_str())
    )
}

/// The whole undo of a rewrite that changed files, as one command line. The second half runs only
/// where the first succeeded. Otherwise it would stage a reversal of commits made since.
pub(crate) fn undo_with_files(branch: &str, old: &ObjectId, new: &ObjectId) -> String {
    format!("{} && {}", undo(branch, old, new), undo_worktree(old, new))
}

/// `word` as one word of a POSIX shell's command line: as it is where every byte is an ASCII
/// letter, a digit or one of `_-./:@%+,=`, which no shell reads specially inside a word that does
/// not open the line, and otherwise between single quotes, each single quote it holds written
/// `'\''`, since nothing is special between single quotes but the quote that ends them. An empty
/// word is `''`.
pub(crate) fn quoted(word: &str) -> String {
    let plain = !word.is_empty()
        && word
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-./:@%+,=".contains(&b));
    if plain {
        word.to_string()
    } else {
        format!("'{}'", word.replace('\'', "'\\''"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The printed undo, run after someone committed again, changes neither the branch nor a file.
    /// Run in time, it restores both, even where a file was written again with the same bytes.
    #[test]
    fn the_undo_leaves_newer_work_alone_and_passes_a_rewritten_file() {
        let scratch = tempfile::TempDir::with_prefix("klarch-history-undo-").expect("a directory");
        let repo = scratch.path();
        let git_in = |args: &[&str]| {
            let out = knowledge_architect_git::git(repo)
                .args(args.iter().copied())
                .output();
            String::from_utf8(out.expect("git runs"))
                .unwrap()
                .trim()
                .to_string()
        };
        git_in(&["init", "-q", "-b", "main"]);
        git_in(&["config", "user.name", "fixture"]);
        git_in(&["config", "user.email", "fixture@example.invalid"]);
        git_in(&["config", "commit.gpgsign", "false"]);
        git_in(&["config", "core.autocrlf", "false"]);
        let file = repo.join("a.md");
        let commit = |name: &str, text: &str| {
            std::fs::write(repo.join(name), text).unwrap();
            git_in(&["add", "-A"]);
            git_in(&["commit", "-q", "-m", "a"]);
            ObjectId::from_hex(&git_in(&["rev-parse", "HEAD"])).unwrap()
        };
        let (old, new) = (commit("a.md", "old\n"), commit("a.md", "new\n"));
        // It touches another file, so only the first half of the line can refuse.
        let newer = commit("b.md", "newer\n");
        let line = undo_with_files("refs/heads/main", &old, &new);
        let run = || {
            let mut sh = std::process::Command::new("sh");
            sh.args(["-c", &line]).current_dir(repo);
            for name in ["GIT_DIR", "GIT_INDEX_FILE", "GIT_WORK_TREE"] {
                sh.env_remove(name);
            }
            sh.output().expect("sh runs").status.success()
        };
        assert!(!run());
        assert_eq!(git_in(&["rev-parse", "HEAD"]), newer.as_str());
        assert_eq!(git_in(&["status", "--porcelain"]), "");

        git_in(&["reset", "-q", "--hard", new.as_str()]);
        std::fs::write(&file, "new\n").unwrap();
        let hour = std::time::Duration::from_secs(3600);
        let handle = std::fs::File::options().write(true).open(&file).unwrap();
        handle
            .set_modified(std::time::SystemTime::now() - hour)
            .unwrap();
        drop(handle);
        assert!(run());
        assert_eq!(git_in(&["rev-parse", "HEAD"]), old.as_str());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "old\n");
    }

    /// The claim: a word of the safe bytes is printed as it is; any other is single-quoted, a
    /// single quote it holds closed, escaped and reopened, so `sh` reads each back as the one
    /// word it was. Mutations checked, in `quoted`: `b"_-./:@%+,=".contains(&b)` made
    /// `b"_-./:@%+,=;$()".contains(&b)`, which leaves `;`, `$` and the parentheses bare; and
    /// `word.replace('\'', "'\\''")` made `word.to_string()`, which ends the quoting at the name's
    /// quote; each caught.
    #[test]
    fn a_printed_word_is_quoted_where_a_shell_would_split_or_expand_it() {
        assert_eq!(
            quoted("refs/heads/feature/x-1.2"),
            "refs/heads/feature/x-1.2"
        );
        assert_eq!(
            quoted("refs/heads/x;touch$(pwned)"),
            "'refs/heads/x;touch$(pwned)'"
        );
        assert_eq!(quoted("it's"), "'it'\\''s'");
        assert_eq!(quoted(""), "''");
        assert_eq!(quoted("a b"), "'a b'");
        #[cfg(unix)]
        for word in ["refs/heads/x;touch$(pwned)", "it's", "a b", "`id`|x&y*?~"] {
            let out = std::process::Command::new("sh")
                .args(["-c", &format!("printf %s {}", quoted(word))])
                .output()
                .expect("sh runs");
            assert_eq!(String::from_utf8_lossy(&out.stdout), word, "{word}");
        }
    }

    /// The claim (C4, its name): a backup ref is named under the prefix by its command, its branch
    /// without `refs/heads/`, and its UTC stamp; its creation time reads back from the stamp, a
    /// `-<n>` suffix included, and a name with no stamp reads as none. Mutations checked, in
    /// `name`: `strip_prefix("refs/heads/")` made
    /// `strip_prefix("refs/")`; in `created`: `Some(_) => return None,` made
    /// `Some((stamp, _)) => stamp,`; each caught.
    #[test]
    fn a_backup_ref_is_named_by_command_branch_and_stamp() {
        let secs = 1_796_481_002;
        assert_eq!(
            name("reword", "refs/heads/feature/x", secs),
            "refs/klarch-history/reword/feature/x/20261205T143002Z"
        );
        let named = "refs/klarch-history/reword/feature/x/20261205T143002Z";
        assert_eq!(created(named), Some(secs));
        assert_eq!(created(&format!("{named}-2")), Some(secs));
        assert_eq!(created(&format!("{named}-12")), Some(secs));
        assert_eq!(created(&format!("{named}-")), None);
        assert_eq!(created(&format!("{named}-x")), None);
        assert_eq!(created("refs/klarch-history/by-hand"), None);
        assert_eq!(
            undo(
                "refs/heads/main",
                &ObjectId::from_hex(&"a".repeat(40)).expect("an id"),
                &ObjectId::from_hex(&"b".repeat(40)).expect("an id"),
            ),
            format!(
                "git update-ref refs/heads/main {} {}",
                "a".repeat(40),
                "b".repeat(40)
            )
        );
    }
}
