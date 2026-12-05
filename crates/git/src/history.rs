//! What git says of the history of commits: the dates of a listing's last change, the revisions
//! of a range, the paths a commit and the work tree differ by, and a commit's message.
//!
//! The operations sit in modules by domain, so that each module is read whole in one pass, and
//! each asks git through `Invocation`, in `crate::invocation`, the one owner of the process.

use crate::invocation::git;
#[cfg(doc)]
use crate::invocation::Invocation;
use crate::repository::commit_of;
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

/// When each file under `dirs` last changed, as `git` reports it, keyed by project-relative
/// path.
///
/// **One process for the whole listing**: a `git log` per entry costs a process per row. An
/// empty map is what a tree with no history produces, and the caller prints a placeholder
/// rather than failing — this column is convenience, and the hard git dependency belongs to the
/// walk rather than to a listing.
pub fn last_changed(root: &Path, dirs: &[PathBuf]) -> BTreeMap<PathBuf, String> {
    if dirs.is_empty() {
        return BTreeMap::new();
    }
    let invocation = git(root)
        // `--relative` because the names are matched against project-relative paths, and a
        // project that is a subdirectory of its repository would otherwise get
        // repository-relative ones back and match nothing at all.
        .args(["log", "--format=%cs", "--name-only", "--relative", "--"])
        .args(dirs);
    let Ok(out) = invocation.output() else {
        return BTreeMap::new();
    };
    parse_log(&String::from_utf8_lossy(&out))
}

/// The log as a map from path to the date of its newest commit.
///
/// The two line kinds are told apart by shape: `%cs` is a bare `YYYY-MM-DD`, which no path can
/// be, so the log needs no second format field and no separator to parse.
fn parse_log(text: &str) -> BTreeMap<PathBuf, String> {
    let mut out = BTreeMap::new();
    let mut date: Option<&str> = None;
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        if is_date(line) {
            date = Some(line);
            continue;
        }
        let Some(date) = date else { continue };
        // The log is newest first, so the first mention of a path is its last change.
        out.entry(PathBuf::from(line))
            .or_insert_with(|| date.to_string());
    }
    out
}

fn is_date(line: &str) -> bool {
    let bytes = line.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit())
}

/// The commits a range names, oldest first.
///
/// **Topological order, not date order.** `--reverse` alone reverses git's default
/// reverse-chronological listing, and a commit whose recorded date precedes its parent's — a
/// rebase across a clock skew produces one — then lands before the commit it descends from.
/// The per-commit check reuses the previous model as the next commit's parent tree, so an
/// order that is not the parent chain would resolve a message against the wrong tree.
///
/// # Errors
///
/// An `Err` carrying git's reason where `git rev-list` fails, as on a range that names a revision
/// git does not know, as [`Invocation::output`] says.
pub fn rev_list(root: &Path, range: &str) -> io::Result<Vec<String>> {
    let out = git(root)
        .args(["rev-list", "--reverse", "--topo-order", range])
        .output()?;
    Ok(String::from_utf8_lossy(&out)
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect())
}

/// The paths under `root` that one commit and the work tree differ by, relative to `root`, sorted,
/// each once: every path whose content, mode or presence differs between the commit's tree and the
/// work tree, a deleted path and a path staged and never committed included, and every untracked
/// path git does not ignore.
///
/// `commit` is any revision [`commit_of`] resolves. A rename is its two paths, the old and the new,
/// whether git would pair them or not. Needs `git` 2.30 or newer, as [`commit_of`] does.
///
/// # Errors
///
/// [`commit_of`]'s `Err` is this function's; a failure of git asked what changed is an `Err`
/// carrying git's reason too, per `design@git@failed-git-is-an-error`, since a caller that marks
/// what changed reads an empty answer as nothing changed.
pub fn paths_changed_since(root: &Path, commit: &str) -> io::Result<Vec<PathBuf>> {
    // Resolved first, to one commit: `git diff` reads `A..B` as a diff between two commits and a
    // tree as a tree, either of which would answer another question with no error.
    let sha = commit_of(root, commit)?;
    // `--no-renames`, so a rename is its two paths whatever `diff.renames` says; `--relative`, so
    // a project in a subdirectory of its repository gets its own paths, relative to it. Without a
    // second revision `git diff` compares the commit with the work tree, for the paths the index
    // holds; the untracked paths are `ls-files --others`, which the diff never lists, without
    // those the ignore rules cover.
    let mut out = git(root)
        .args(["diff", "--name-only", "-z", "--no-renames", "--relative"])
        .args([sha.as_str(), "--"])
        .paths()?;
    out.extend(
        git(root)
            .args(["ls-files", "-z", "--others", "--exclude-standard"])
            .paths()?,
    );
    out.sort();
    out.dedup();
    Ok(out)
}

/// One commit's message, subject line and body, exactly as it was written.
///
/// # Errors
///
/// An `Err` carrying git's reason where `git log` fails, as for a `sha` that names no revision,
/// as [`Invocation::output`] says.
pub fn commit_message(root: &Path, sha: &str) -> io::Result<String> {
    let out = git(root).args(["log", "-1", "--format=%B", sha]).output()?;
    Ok(String::from_utf8_lossy(&out).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invocation::tests::{scratch_repository, write};
    use crate::repository::rev_parse;
    use crate::snapshot::{blobs, snapshot_entries, Source};

    #[test]
    fn the_log_names_paths_relative_to_the_project_and_not_to_the_repository() {
        // A project vendored as a subdirectory of its repository is the case: without
        // `--relative` git answers with repository-relative names, which match no
        // project-relative key and leave every row's last-change column empty.
        let scratch =
            tempfile::TempDir::with_prefix("klarch-git-log-").expect("a scratch directory");
        let repo = scratch.path();
        let project = repo.join("nested");
        std::fs::create_dir_all(project.join("notes")).expect("a nested project");
        std::fs::write(project.join("notes/a.md"), "# A\n").expect("a document");
        git(repo)
            .args(["init", "-q"])
            .output()
            .expect("a repository");
        git(repo)
            .args(["add", "-A"])
            .output()
            .expect("the document staged");
        git(repo)
            .args([
                "-c",
                "user.name=fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "commit",
                "-qm",
                "one",
            ])
            .output()
            .expect("a commit, which a log needs");

        let found = last_changed(&project, &[PathBuf::from("notes")]);
        assert_eq!(
            found.keys().collect::<Vec<_>>(),
            vec![&PathBuf::from("notes/a.md")],
            "project-relative, not `nested/notes/a.md`"
        );
    }

    #[test]
    fn the_log_maps_each_path_to_its_newest_commit_and_ignores_what_precedes_a_date() {
        // Newest first, so the first mention of a path wins; a name before any date belongs to
        // no commit and is dropped rather than attributed to the next one.
        let log = "docs/orphan.md\n2026-01-02\n\ndocs/a.md\ndocs/b.md\n\n\
                   2026-01-01\n\ndocs/a.md\ndocs/c.md\n";
        let found = parse_log(log);
        assert_eq!(
            found.get(Path::new("docs/a.md")).map(String::as_str),
            Some("2026-01-02")
        );
        assert_eq!(
            found.get(Path::new("docs/b.md")).map(String::as_str),
            Some("2026-01-02")
        );
        assert_eq!(
            found.get(Path::new("docs/c.md")).map(String::as_str),
            Some("2026-01-01")
        );
        assert_eq!(found.get(Path::new("docs/orphan.md")), None);
        assert!(parse_log("").is_empty());
    }

    /// The claim: a commit's message comes back as it was written, and the walk over a range
    /// follows the parent chain.
    ///
    /// The order matters because the previous commit's model is reused as the next one's
    /// parent tree: an order that is not the chain resolves a message against the wrong tree.
    #[test]
    fn a_range_walks_the_parent_chain_and_each_message_comes_back_whole() {
        let scratch =
            tempfile::TempDir::with_prefix("klarch-git-range-").expect("a scratch directory");
        let repo = scratch.path();
        for args in [
            vec!["init", "-q"],
            vec!["config", "user.name", "fixture"],
            vec!["config", "user.email", "fixture@example.invalid"],
        ] {
            git(repo).args(args).output().expect("a repository");
        }
        let mut shas = Vec::new();
        for (n, subject) in ["the first", "the second", "the third"].iter().enumerate() {
            std::fs::write(repo.join(format!("{n}.md")), "# A\n").expect("a document");
            git(repo).args(["add", "-A"]).output().expect("staged");
            git(repo)
                .args(["commit", "-q", "-m", &format!("{subject}\n\nA body.")])
                .output()
                .expect("a commit");
            shas.push(rev_parse(repo, "HEAD").expect("the new head"));
        }
        let walked = rev_list(repo, &format!("{}..HEAD", shas[0])).expect("a range");
        assert_eq!(walked, shas[1..], "oldest first, along the parent chain");
        let message = commit_message(repo, &shas[1]).expect("a message");
        assert!(message.starts_with("the second\n\nA body."), "{message:?}");
        assert_eq!(rev_parse(repo, "nowhere-at-all"), None);
        assert_eq!(
            rev_parse(repo, &format!("{}^", shas[0])),
            None,
            "a root commit has no first parent"
        );
        let listed: Vec<PathBuf> = snapshot_entries(repo, Source::Commit(&shas[2]))
            .expect("a tree listing")
            .into_iter()
            .map(|e| e.rel)
            .collect();
        assert_eq!(
            listed,
            vec![
                PathBuf::from("0.md"),
                PathBuf::from("1.md"),
                PathBuf::from("2.md")
            ]
        );
        let read = blobs(repo, Source::Commit(&shas[2]), &listed).expect("its blobs");
        assert_eq!(read.len(), 3);
        assert_eq!(
            read.get(Path::new("1.md")).map(String::as_str),
            Some("# A\n")
        );
    }

    /// The claim: the paths changed since a commit are the project's, relative to it, in a
    /// project that is a subdirectory of its repository: a file a later commit changed, a rename's
    /// two paths, a deleted path and an untracked file, and not an untracked file the ignore rules
    /// cover, nor a change of the repository outside the project. Mutations checked, in
    /// `paths_changed_since`: `"--relative"` removed, which names repository-relative paths and
    /// the sibling's change; `"--no-renames"` removed, which pairs the rename into its new path
    /// alone; and `"--exclude-standard"` removed, which lists the ignored file; each caught.
    #[test]
    fn the_paths_changed_since_a_commit_are_the_project_s_own() {
        let scratch = scratch_repository("since");
        let repo = scratch.path();
        let project = repo.join("proj");
        write(&project, "a.md", "# A\n");
        write(&project, "b.md", "# B, renamed later\n");
        write(&project, "gone.md", "# Gone\n");
        write(&project, ".gitignore", "ignored.md\n");
        write(repo, "other/o.md", "# Other\n");
        git(repo).args(["add", "-A"]).output().expect("staged");
        git(repo)
            .args(["commit", "-qm", "the base"])
            .output()
            .expect("a commit");
        let base = commit_of(repo, "HEAD").expect("the base");
        write(&project, "a.md", "# A, changed by a later commit\n");
        git(repo)
            .args(["commit", "-qam", "later"])
            .output()
            .expect("a commit");
        git(&project)
            .args(["mv", "b.md", "c.md"])
            .output()
            .expect("a rename");
        std::fs::remove_file(project.join("gone.md")).expect("a deletion");
        write(&project, "new.md", "# New\n");
        write(&project, "ignored.md", "# Ignored\n");
        write(repo, "other/o.md", "# Other, changed\n");
        assert_eq!(
            paths_changed_since(&project, &base).expect("a listing"),
            ["a.md", "b.md", "c.md", "gone.md", "new.md"].map(PathBuf::from)
        );
    }

    #[test]
    fn a_date_is_told_from_a_path_by_its_shape_alone() {
        assert!(is_date("2026-01-02"));
        assert!(!is_date("2026-1-2"));
        assert!(!is_date("docs/a.md"));
        assert!(!is_date("2026-01-022"));
        assert!(!is_date("abcd-ef-gh"));
    }
}
