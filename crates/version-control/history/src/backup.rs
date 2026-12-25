//! The backup ref that a rewrite leaves at the old head, the move of the branch after it, and the
//! commands it prints to go back. See `design@history@old-head-kept`.

use crate::utc;
use knowledge_architect_git::{self as git, ObjectId};
use std::path::Path;

/// Every backup ref lies under this.
pub(crate) const PREFIX: &str = "refs/klarch-history/";

/// The name of a backup ref that `command` makes for `branch` at `secs` since the Unix epoch.
/// `branch` is a full name such as `refs/heads/feature/x`. A taken name later gets a suffix `-2`,
/// `-3` and so on. [`created`] reads the time back, so change the two together.
pub(crate) fn name(command: &str, branch: &str, secs: u64) -> String {
    let short = branch.strip_prefix("refs/heads/").unwrap_or(branch);
    format!("{PREFIX}{command}/{short}/{}", utc::stamp(secs))
}

/// When the backup ref `name` was made, in seconds since the Unix epoch. `None` where the name ends
/// in no time, as for a ref that someone made by hand.
pub(crate) fn created(name: &str) -> Option<u64> {
    let last = name.rsplit('/').next()?;
    let stamp = match last.split_once('-') {
        Some((stamp, n)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => stamp,
        Some(_) => return None,
        None => last,
    };
    utc::parse_stamp(stamp)
}

/// The move of a branch by a rewrite. The fields have names because swapped ids would compile.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BranchMove<'a> {
    /// The full name of the branch.
    pub(crate) branch: &'a str,
    /// Where it was.
    pub(crate) old: &'a ObjectId,
    /// Where the rewrite puts it.
    pub(crate) new: &'a ObjectId,
}

/// What became of the branch once the backup ref was there.
#[derive(Debug)]
pub(crate) enum Moved {
    /// The branch moved.
    Done {
        /// The name of the backup ref, with its suffix.
        backup: String,
    },
    /// Git refused, for instance because someone else moved the branch. The backup ref stays.
    NotMoved {
        /// The name of the backup ref, with its suffix.
        backup: String,
        /// What git said.
        reason: String,
    },
}

/// Create a backup ref at the old head, then move the branch if it is still there.
///
/// # Errors
///
/// Git cannot create the backup ref. Then no ref was created or moved.
pub(crate) fn keep_and_move(top: &Path, command: &str, step: &BranchMove) -> Result<Moved, String> {
    let BranchMove { branch, old, new } = *step;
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

/// The command that moves the branch back. Git refuses it once the branch has moved on, so it
/// cannot lose a newer commit. `git reset --hard` would, and with it the uncommitted work that
/// `reword` allows.
pub(crate) fn undo(step: &BranchMove) -> String {
    format!(
        "git update-ref {} {} {}",
        quoted(step.branch),
        quoted(step.old.as_str()),
        quoted(step.new.as_str())
    )
}

/// The command that drops `backup`. Git refuses it if the ref no longer holds `old`.
pub(crate) fn drop_command(backup: &str, old: &ObjectId) -> String {
    format!(
        "git update-ref --no-deref -d {} {}",
        quoted(backup),
        quoted(old.as_str())
    )
}

/// The command that brings the index and the files back to the old head, for after [`undo`].
///
/// Git refuses it if a tracked file that it would write was edited since. It overwrites an ignored
/// file, per `issue@history@the-printed-undo-overwrites-an-ignored-file`. Without the refresh, git
/// would also refuse where a tool wrote a file again with the same bytes. `-q` makes the refresh
/// go on past a real edit, which `read-tree` then judges.
fn undo_worktree(step: &BranchMove) -> String {
    format!(
        "git update-index -q --refresh && git read-tree -u -m {} {}",
        quoted(step.new.as_str()),
        quoted(step.old.as_str())
    )
}

/// The way back from a rewrite that changed files, as one command line. The second half must run
/// only if the first succeeded. Otherwise it would stage a reversal of commits made since.
pub(crate) fn undo_with_files(step: &BranchMove) -> String {
    format!("{} && {}", undo(step), undo_worktree(step))
}

/// `word` for a command line that someone pastes into a POSIX shell. Without quotes, a branch name
/// that holds `;` or `$(` would run something else. Do not use it for the first word of a line,
/// where a bare `=` makes an assignment.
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

    /// Someone runs the printed line after committing again. Neither the branch nor a file may
    /// change. Run in time it restores both, even where a file was written again with the same
    /// bytes.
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
        // It touches another file, so `read-tree` would accept it. Only the move can refuse.
        let newer = commit("b.md", "newer\n");
        let line = undo_with_files(&BranchMove {
            branch: "refs/heads/main",
            old: &old,
            new: &new,
        });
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

    /// A branch name can hold characters that a shell acts on, and a quote that would end the
    /// quoting early. The shell itself reads each word back.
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
        for word in ["refs/heads/x;touch$(pwned)", "it's", "a b", "`id`|x&y*?~"] {
            let out = std::process::Command::new("sh")
                .args(["-c", &format!("printf %s {}", quoted(word))])
                .output()
                .expect("sh runs");
            assert_eq!(String::from_utf8_lossy(&out.stdout), word, "{word}");
        }
    }

    /// The listing and `--older-than` read the age out of the name, with or without a suffix. A
    /// name they cannot read must have no age, or a ref made by hand could be dropped by age.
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
            undo(&BranchMove {
                branch: "refs/heads/main",
                old: &ObjectId::from_hex(&"a".repeat(40)).expect("an id"),
                new: &ObjectId::from_hex(&"b".repeat(40)).expect("an id"),
            }),
            format!(
                "git update-ref refs/heads/main {} {}",
                "a".repeat(40),
                "b".repeat(40)
            )
        );
    }
}
