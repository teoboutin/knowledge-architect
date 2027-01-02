//! The gate `clean`. It asks Git whether the working tree holds what HEAD holds. What it cannot see
//! is in `design@gates@merge-checks-behind-one-flag`.

use crate::process::Completed;
use std::path::Path;

/// Judges the whole worktree that `root` lies in, from its top. The Git library ignores a variable
/// such as `GIT_DIR` in the caller's shell, and refuses while `GIT_INDEX_FILE` is set.
/// `design@gates@gates-drop-git-repository-variables-and-rustc-bootstrap` says why we keep that refusal.
pub(crate) fn clean_tree(root: &Path) -> Completed {
    let answer = knowledge_architect_git::worktree_prefix(root).and_then(|prefix| {
        let listed = knowledge_architect_git::worktree_clean(root)?;
        let hidden = knowledge_architect_git::hidden_index_entries(root)?;
        let ignored = if listed.is_empty() {
            ignored_sources(root)?
        } else {
            Vec::new()
        };
        Ok(Answer {
            prefix: prefix.into_bytes(),
            listed,
            hidden,
            ignored,
        })
    });
    tree_verdict(answer)
}

/// The files Git ignores in a place where Cargo looks for sources and tests. A build reads them
/// here, and the commit does not hold them.
///
/// Call it only when Git lists no change. The untracked entries are then exactly the ignored ones.
fn ignored_sources(root: &Path) -> std::io::Result<Paths> {
    let top = knowledge_architect_git::top_level(root)?.unwrap_or_else(|| root.to_owned());
    let mut entries = knowledge_architect_git::untracked_entries(&top)?;
    entries.retain(|entry| {
        let entry = String::from_utf8_lossy(entry);
        // Git lists an empty directory too.
        a_build_may_read(&entry) && (!entry.ends_with('/') || holds_a_file(&top.join(&*entry)))
    });
    Ok(entries)
}

fn holds_a_file(directory: &Path) -> bool {
    std::fs::read_dir(directory).is_ok_and(|entries| {
        entries
            .flatten()
            .any(|entry| !entry.path().is_dir() || holds_a_file(&entry.path()))
    })
}

/// Whether a build or a test may read a path, by Cargo's usual layout. An ignored directory comes
/// as one path that ends with `/`. A directory that tools fill does not count, or the note would
/// show it at every merge.
///
/// The documentation of `Check::CleanTree` repeats these places.
fn a_build_may_read(path: &str) -> bool {
    let mut parts = path.trim_end_matches('/').split('/');
    let name = parts.next_back().unwrap_or_default();
    if ["target", "node_modules", "__pycache__"].contains(&name) {
        return false;
    }
    let place = |part: &str| ["src", "tests", "benches", "examples"].contains(&part);
    name == "build.rs" || parts.any(place) || (path.ends_with('/') && place(name))
}

/// Paths as Git prints them. A path need not be UTF-8.
type Paths = Vec<Vec<u8>>;

/// What git says of the tree.
#[derive(Default)]
struct Answer {
    /// The project's directory below the top of the worktree, empty at the top.
    prefix: Vec<u8>,
    /// What `git status` lists.
    listed: Paths,
    /// What an index mark hides from `git status`.
    hidden: Paths,
    /// What [`ignored_sources`] found.
    ignored: Paths,
}

/// Ignored files are reported and do not fail the gate, since a project can generate one on purpose.
fn tree_verdict(answer: std::io::Result<Answer>) -> Completed {
    let Answer {
        prefix,
        listed,
        hidden,
        ignored,
    } = match answer {
        Ok(answer) => answer,
        Err(error) => {
            return Completed {
                output: format!("git could not say whether the tree is clean: {error}\n")
                    .into_bytes(),
                success: false,
            }
        }
    };
    let mut output = String::new();
    if !listed.is_empty() {
        output.push_str(
            "the working tree holds what HEAD does not: commit each path below, or remove it\n",
        );
        for path in &listed {
            output.push_str(&format!("  {}\n", String::from_utf8_lossy(path)));
        }
        let target = [prefix.as_slice(), b"target/"].concat();
        if listed.iter().any(|path| path.starts_with(&target)) {
            // `.git/info/exclude` counts from the top of the worktree and `.gitignore` from its own
            // directory, so the same rule is written differently in each.
            output.push_str(&format!(
                "add the rule `/target/` to the `.gitignore` at the project's root, or \
                 `/{}target/` to `.git/info/exclude`, so the run's own output is ignored\n",
                String::from_utf8_lossy(&prefix)
            ));
        }
    }
    if !hidden.is_empty() {
        output.push_str(
            "these index entries are marked assume-unchanged or skip-worktree, so git status shows \
             no edit of them:\n",
        );
        for path in &hidden {
            output.push_str(&format!("  {}\n", String::from_utf8_lossy(path)));
        }
        output.push_str(
            "clear each mark with `git update-index --no-assume-unchanged <path>` and \
             `git update-index --no-skip-worktree <path>`, or, under a sparse checkout, run \
             `git sparse-checkout disable`\n",
        );
    }
    let success = output.is_empty();
    if !ignored.is_empty() {
        const SHOWN: usize = 10;
        output.push_str(
            "note: Git ignores these files, so the commit lacks them, and the gates may have read \
             them here. If a build needs one, the commit fails elsewhere:\n",
        );
        for path in ignored.iter().take(SHOWN) {
            output.push_str(&format!("  {}\n", String::from_utf8_lossy(path)));
        }
        if ignored.len() > SHOWN {
            output.push_str(&format!("  and {} more\n", ignored.len() - SHOWN));
        }
    }
    Completed {
        success,
        output: output.into_bytes(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(done: &Completed) -> String {
        String::from_utf8_lossy(&done.output).into_owned()
    }

    #[test]
    fn a_tree_with_nothing_to_report_passes_in_silence() {
        let done = tree_verdict(Ok(Answer::default()));
        assert!(done.success && done.output.is_empty());
    }

    #[test]
    fn a_change_a_hidden_entry_and_a_failure_of_git_each_fail_the_tree() {
        let changed = tree_verdict(Ok(Answer {
            prefix: b"proj/".to_vec(),
            listed: vec![b"proj/src/new.rs".to_vec()],
            ..Answer::default()
        }));
        assert!(!changed.success);
        assert!(text(&changed).contains("  proj/src/new.rs\n"));
        assert!(!text(&changed).contains("target/"), "{}", text(&changed));

        let hidden = tree_verdict(Ok(Answer {
            hidden: vec![b"Cargo.lock".to_vec()],
            ..Answer::default()
        }));
        assert!(!hidden.success);
        assert!(text(&hidden).contains("  Cargo.lock\n"));
        assert!(text(&hidden).contains("git sparse-checkout disable"));

        let failed = tree_verdict(Err(std::io::Error::other("no repository")));
        assert!(!failed.success);
        assert!(text(&failed).contains("no repository"));
    }

    /// The project lies below the top of the worktree here, so the two files need different rules.
    #[test]
    fn the_run_s_own_logs_name_the_rule_that_ignores_them() {
        let own = tree_verdict(Ok(Answer {
            prefix: b"proj/".to_vec(),
            listed: vec![
                b"proj/src/new.rs".to_vec(),
                b"proj/target/gates/fmt.log".to_vec(),
            ],
            ..Answer::default()
        }));
        assert!(text(&own).contains("add the rule `/target/`"));
        assert!(text(&own).contains("`/proj/target/` to `.git/info/exclude`"));
    }

    #[test]
    fn an_ignored_source_is_reported_and_passes() {
        let done = tree_verdict(Ok(Answer {
            ignored: (0..12).map(|i| format!("src/{i}.rs").into()).collect(),
            ..Answer::default()
        }));
        assert!(done.success);
        assert!(text(&done).contains("  src/9.rs\n  and 2 more\n"));
    }

    /// The second list is what people commonly ignore. If the note showed it at every merge, they
    /// would learn to skip the note.
    #[test]
    fn only_places_where_cargo_looks_are_reported() {
        for path in [
            "src/local.rs",
            "crates/a/src/gen/",
            "crates/a/tests/data/x.log",
            "tests/",
            "build.rs",
        ] {
            assert!(a_build_may_read(path), "{path}");
        }
        for path in [
            "target/",
            "crates/cli/target/",
            "examples/web/target/",
            "tests/__pycache__/",
            "examples/web/node_modules/",
            ".env",
            ".claude/settings.local.json",
            "docs/principles.md",
            ".vscode/",
        ] {
            assert!(!a_build_may_read(path), "{path}");
        }
    }
}
