//! The text the checker installs into a project's agent configuration, rendered for that project.
//!
//! The text itself is the crate `knowledge-architect-agent-skills`. This module renders it, says what
//! the installed set must be, and writes it; the check of it is `crate::check::agents`. The decisions are
//! `design@check@agents-table`, `design@check@owned-namespace-check` and
//! `design@check@declared-command`.

use std::path::{Path, PathBuf};

use crate::commands::apply::{apply, Destination, Listed};
use crate::commands::FixedFile;
use crate::currency::lf;
use crate::model::declared::owned_path;
use crate::model::Fix;
use crate::model::{slashed, Manifest};

/// The install path of the primer, which the project's root CLAUDE.md imports.
pub(crate) const PRIMER: &str = ".claude/knowledge-architect/PRIMER.md";

/// The line that imports the primer, with no line ending: the root CLAUDE.md's first line, per
/// `design@check@import-on-first-line`, followed by `\n` or `\r\n` unless it is the whole file.
pub const IMPORT_LINE: &str = "@.claude/knowledge-architect/PRIMER.md";

/// A shipped template installed at `path` with the project's command filled in, as
/// [`knowledge_architect_agent_skills::render`] writes it there, with LF line endings.
pub(crate) fn render(path: &str, template: &str, command: &str) -> String {
    lf(&knowledge_architect_agent_skills::render(
        path, template, command,
    ))
}

/// Every file this version installs into the project, at its install path, rendered. Empty when
/// the project serves no agent harness.
pub fn shipped(manifest: &Manifest) -> Vec<(PathBuf, String)> {
    shipped_from(manifest, knowledge_architect_agent_skills::FILES)
}

/// The same, over a stated set of templates: what a test hands in.
pub(crate) fn shipped_from(
    manifest: &Manifest,
    templates: &[(&str, &str)],
) -> Vec<(PathBuf, String)> {
    if !manifest.installed_suite() {
        return Vec::new();
    }
    templates
        .iter()
        .map(|(path, text)| (PathBuf::from(path), render(path, text, manifest.command())))
        .collect()
}

/// Whether a root CLAUDE.md's first line is exactly the primer's import line, per
/// `design@check@import-on-first-line` and `design@check@import-line-exact-bytes`.
///
/// A byte-order mark before the line and the line ending after it, `\n` or `\r\n`, are not part
/// of it; nothing else is stripped. The import line anywhere else, or with a space before or
/// after it, does not count.
pub(crate) fn imports_primer(text: &str) -> bool {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    text.lines().next() == Some(IMPORT_LINE)
}

/// What an install did, each list in path order.
#[derive(Debug, Default)]
pub struct Installed {
    /// The shipped files whose bytes the install wrote, because they were missing or differed.
    pub written: Vec<PathBuf>,
    /// The files of the owned namespace that the shipped set does not hold, removed.
    pub deleted: Vec<PathBuf>,
}

/// Write every shipped file whose bytes differ from what is on disk, and delete every file of the
/// owned namespace that the shipped set does not hold, through `apply`, recording into `out` what
/// was written or deleted, so a caller still knows it when a later write fails part-way: `init`
/// prints that record outside a worktree, whether the install succeeds or fails, and
/// `install-agent-skills` lists it before the failure. It edits nothing outside the namespace: in
/// particular not the root CLAUDE.md, which belongs to the project.
///
/// # Errors
///
/// Returns a symbolic link on an owned path, the error naming the path, refused before the first
/// write, since following one would reach another directory, possibly another project's; and a
/// filesystem error naming the path, which leaves the earlier writes in place, recorded in `out`.
pub fn install_into(
    root: &Path,
    shipped: &[(PathBuf, String)],
    out: &mut Installed,
) -> Result<(), String> {
    // The walk of the namespace below must not follow a link out of the project, so the link is
    // refused before the walk, as before any write.
    for rel in [
        ".claude",
        ".claude/skills",
        ".claude/agents",
        ".claude/workflows",
        ".claude/knowledge-architect",
    ] {
        refuse_link(root, Path::new(rel))?;
    }
    // A link on the path of a file to write or remove is refused by `apply`, before its first
    // write.
    // The install compares by bytes, per `design@check@installed-files-compared-by-bytes`, and
    // removes every file of the namespace on disk that this version does not ship, tracked or not.
    let mut fixes = Vec::new();
    for (rel, text) in shipped {
        if std::fs::read(root.join(rel)).ok().as_deref() != Some(text.as_bytes()) {
            fixes.push(Fix::Write {
                path: rel.clone(),
                text: text.clone(),
            });
        }
    }
    let unshipped: Vec<PathBuf> = owned_on_disk(root)?
        .into_iter()
        .filter(|rel| !shipped.iter().any(|(s, _)| s == rel))
        .collect();
    fixes.extend(
        unshipped
            .iter()
            .map(|rel| Fix::Remove { path: rel.clone() }),
    );
    let listed = Listed {
        installed: shipped.to_vec(),
        unshipped,
        generated: Vec::new(),
    };
    let fixes: Vec<&Fix> = fixes.iter().collect();
    let applied = apply(root, &fixes, &listed, Destination::WorkingTree)?;
    for done in applied.done {
        match done {
            FixedFile::Installed(rel) => out.written.push(rel),
            FixedFile::RemovedInstalled(rel) => out.deleted.push(rel),
            FixedFile::Regenerated(_) => {}
        }
    }
    out.written.sort();
    out.deleted.sort();
    if let Some(failure) = applied.failure {
        return Err(failure);
    }
    // `apply` removes the empty owned directories only after it wrote or removed a file, as a
    // repair of `check --fix` does; an install removes them on every run, so one left by an earlier
    // removal, or made by hand, goes even when nothing else changes.
    remove_empty_owned_dirs(root)
        .map_err(|e| format!("{}: {e}", slashed(Path::new(".claude/skills"))))
}

/// An error naming the path when it is a symbolic link.
fn refuse_link(root: &Path, rel: &Path) -> Result<(), String> {
    match std::fs::symlink_metadata(root.join(rel)) {
        Ok(m) if m.file_type().is_symlink() => Err(format!(
            "{} is a symbolic link: the install writes and deletes only inside the project, so \
             it refuses to follow one",
            slashed(rel)
        )),
        _ => Ok(()),
    }
}

/// Every file of the owned namespace on disk, tracked or not, project-relative.
fn owned_on_disk(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    for base in [
        ".claude/knowledge-architect",
        ".claude/skills",
        ".claude/agents",
        ".claude/workflows",
    ] {
        files_under(root, Path::new(base), &mut out)?;
    }
    out.retain(|rel| owned_path(rel));
    out.sort();
    Ok(out)
}

/// Every file under a directory, without following a symbolic link: an owned link is refused.
fn files_under(root: &Path, rel: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let at = |e: std::io::Error| format!("{}: {e}", slashed(rel));
    let entries = match std::fs::read_dir(root.join(rel)) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(at(e)),
    };
    for entry in entries {
        let entry = entry.map_err(at)?;
        let child = rel.join(entry.file_name());
        let kind = entry.file_type().map_err(at)?;
        if kind.is_symlink() {
            if owned_path(&child) || owned_path(&child.join("x")) {
                refuse_link(root, &child)?;
            }
        } else if kind.is_dir() {
            files_under(root, &child, out)?;
        } else {
            out.push(child);
        }
    }
    Ok(())
}

/// Remove the owned directories a deletion left empty, so a removed skill leaves no directory.
pub(crate) fn remove_empty_owned_dirs(root: &Path) -> std::io::Result<()> {
    let skills = root.join(".claude/skills");
    if let Ok(entries) = std::fs::read_dir(&skills) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let owned = name
                .to_str()
                .is_some_and(|n| n.starts_with(crate::model::declared::OWNED_PREFIX));
            if owned && entry.file_type()?.is_dir() && is_empty_tree(&entry.path())? {
                std::fs::remove_dir_all(entry.path())?;
            }
        }
    }
    Ok(())
}

fn is_empty_tree(dir: &Path) -> std::io::Result<bool> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() || !is_empty_tree(&entry.path())? {
            return Ok(false);
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::link_dir;

    /// The install into a record of its own, which a failure drops: the tests below read what a
    /// run that succeeds wrote, or the message of one that fails.
    fn install(root: &Path, shipped: &[(PathBuf, String)]) -> Result<Installed, String> {
        let mut out = Installed::default();
        install_into(root, shipped, &mut out)?;
        Ok(out)
    }

    /// The claim: every file this version ships is installed inside the owned namespace, so the
    /// install edits nothing a project owns. The install paths come from the build script of
    /// `knowledge-architect-agent-skills`. Mutation: a prefix other than the owned one in that
    /// script fails it.
    #[test]
    fn every_shipped_file_is_installed_in_the_owned_namespace() {
        for (path, _) in knowledge_architect_agent_skills::FILES {
            assert!(
                owned_path(Path::new(path)),
                "{path} is outside the namespace"
            );
        }
    }

    /// The claim: an install writes a shipped workflow and removes a prefixed one the version does
    /// not ship from .claude/workflows/, and leaves the project's own workflows there. Mutation: the
    /// workflows directory left out of `owned_on_disk` keeps the old workflow.
    #[test]
    fn an_install_owns_the_prefixed_workflows_alone() {
        let scratch =
            tempfile::TempDir::with_prefix("klarch-install-wf-").expect("a scratch directory");
        let root = scratch.path();
        let write = |rel: &str, text: &str| {
            let p = root.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        };
        write(".claude/workflows/knowledge-architect-old.js", "old");
        write(".claude/workflows/project-own.js", "kept");
        let shipped = vec![(
            PathBuf::from(".claude/workflows/knowledge-architect-w.js"),
            "fresh".to_string(),
        )];
        let done = install(root, &shipped).expect("the install runs");
        assert_eq!(
            done.written,
            vec![PathBuf::from(".claude/workflows/knowledge-architect-w.js")]
        );
        assert_eq!(
            done.deleted,
            vec![PathBuf::from(
                ".claude/workflows/knowledge-architect-old.js"
            )]
        );
        assert!(root.join(".claude/workflows/project-own.js").exists());
    }

    /// The claim: an install writes what is missing or differs, removes an unshipped file of the
    /// namespace with its emptied skill directory, and touches nothing outside the namespace.
    #[test]
    fn an_install_writes_the_shipped_set_and_removes_the_rest_of_the_namespace() {
        let scratch =
            tempfile::TempDir::with_prefix("klarch-install-").expect("a scratch directory");
        let root = scratch.path();
        let write = |rel: &str, text: &str| {
            let p = root.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        };
        write(".claude/skills/knowledge-architect-old/SKILL.md", "old");
        write(".claude/skills/project-own/SKILL.md", "kept");
        write(".claude/agents/knowledge-architect-a.md", "stale");
        write("CLAUDE.md", "# P\n");
        let shipped = vec![
            (
                PathBuf::from(".claude/agents/knowledge-architect-a.md"),
                "fresh".to_string(),
            ),
            (PathBuf::from(PRIMER), "primer".to_string()),
        ];
        let done = install(root, &shipped).expect("the install runs");
        assert_eq!(
            done.written,
            vec![
                PathBuf::from(".claude/agents/knowledge-architect-a.md"),
                PathBuf::from(PRIMER)
            ]
        );
        assert_eq!(
            done.deleted,
            vec![PathBuf::from(
                ".claude/skills/knowledge-architect-old/SKILL.md"
            )]
        );
        assert!(!root.join(".claude/skills/knowledge-architect-old").exists());
        assert!(root.join(".claude/skills/project-own/SKILL.md").exists());
        assert_eq!(
            std::fs::read_to_string(root.join("CLAUDE.md")).unwrap(),
            "# P\n"
        );
        let again = install(root, &shipped).expect("a second install runs");
        assert!(again.written.is_empty() && again.deleted.is_empty());
        // An install is asked to write, so it compares bytes: a copy the check calls current, which
        // differs by its line endings alone, is written. Mutation checked, in `install_into`: the
        // comparison of bytes made one of `current` over the file read as text; caught.
        let with_lines = vec![(shipped[0].0.clone(), "one\ntwo\n".to_string())];
        write(".claude/agents/knowledge-architect-a.md", "one\r\ntwo\r\n");
        let over = install(root, &with_lines).expect("an install over CRLF runs");
        assert_eq!(over.written, vec![with_lines[0].0.clone()]);
    }

    /// The claim: an install refuses a symbolic link on an owned path before touching anything,
    /// and names it. Mutation: following the link deletes the other directory's file.
    #[test]
    fn an_install_refuses_a_symlinked_namespace() {
        let scratch = tempfile::TempDir::with_prefix("klarch-link-").expect("a scratch directory");
        let base = scratch.path();
        let shared = base.join("shared/knowledge-architect-other");
        std::fs::create_dir_all(&shared).unwrap();
        std::fs::write(shared.join("SKILL.md"), "keep").unwrap();
        let root = base.join("proj");
        std::fs::create_dir_all(root.join(".claude")).unwrap();
        link_dir(base.join("shared"), root.join(".claude/skills"));
        let e = install(&root, &[]).expect_err("a link is refused");
        assert!(e.contains(".claude/skills is a symbolic link"), "{e}");
        assert!(shared.join("SKILL.md").exists());
    }

    /// The claim: an unshipped file under the installer's own directory is removed, and a
    /// project's own skill directory, empty or not, is never touched. Mutations: dropping the
    /// installer's directory from the scan, or removing empty skill directories without the
    /// prefix test, each fail a case.
    #[test]
    fn the_install_scans_its_own_directory_and_spares_the_projects() {
        let scratch = tempfile::TempDir::with_prefix("klarch-scan-").expect("a scratch directory");
        let root = scratch.path();
        std::fs::create_dir_all(root.join(".claude/knowledge-architect")).unwrap();
        std::fs::write(root.join(".claude/knowledge-architect/OLD.md"), "old").unwrap();
        std::fs::create_dir_all(root.join(".claude/skills/project-empty")).unwrap();
        let done = install(root, &[]).expect("the install runs");
        assert_eq!(
            done.deleted,
            vec![PathBuf::from(".claude/knowledge-architect/OLD.md")]
        );
        assert!(root.join(".claude/skills/project-empty").is_dir());
    }
}

#[cfg(test)]
mod shipped_text_tests {
    use super::*;

    /// The setup skill tells a project to write the import line this module checks for. The
    /// agent-skills build script holds a copy of the line, which it cannot read from here, since
    /// this crate depends on that one; this test holds the two equal.
    #[test]
    fn the_setup_skill_ships_the_import_line_the_check_looks_for() {
        let (_, setup) = knowledge_architect_agent_skills::FILES
            .iter()
            .find(|(path, _)| *path == ".claude/skills/knowledge-architect-setup/SKILL.md")
            .expect("the setup skill is shipped");
        assert!(
            setup.contains(&format!("`{IMPORT_LINE}`")),
            "the setup skill does not show {IMPORT_LINE}"
        );
    }

    fn manifest(extra: &str) -> Manifest {
        let text = format!(
            "[project]\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n{extra}\n\
             [walk]\nskip-dirs = []\nskip-files = []\nexclude = []\n"
        );
        Manifest::parse(Path::new("/nowhere"), &text).expect("a declaration")
    }

    /// The claim: the placeholder takes the declared command, and the default command when
    /// none is declared. Mutation: rendering with a fixed command fails the declared case.
    #[test]
    fn the_shipped_text_is_rendered_with_the_declared_command() {
        let templates = [(
            ".claude/agents/knowledge-architect-a.md",
            "run `{{command}} check`",
        )];
        let declared = manifest("command = \"cargo klarch\"\n");
        assert_eq!(
            shipped_from(&declared, &templates)[0].1,
            "run `cargo klarch check`"
        );
        assert_eq!(
            shipped_from(&manifest(""), &templates)[0].1,
            "run `klarch check`"
        );
    }

    /// The claim: the install writes the declared command escaped in a saved workflow, the text
    /// both the install and the check of the installed bytes read. Mutation checked: `render`'s
    /// call of the agent-skills `render` made a plain replace; caught.
    #[test]
    fn a_saved_workflow_is_rendered_with_the_command_escaped() {
        let templates = [(
            ".claude/workflows/knowledge-architect-a.js",
            "const run = 'run {{command}} check'",
        )];
        let declared = manifest("command = \"cargo 'klarch\"\n");
        assert_eq!(
            shipped_from(&declared, &templates)[0].1,
            "const run = 'run cargo \\'klarch check'"
        );
    }

    /// The claim: a project that serves no harness is shipped nothing.
    #[test]
    fn no_harness_ships_nothing() {
        let templates = [(".claude/agents/knowledge-architect-a.md", "text")];
        let none = manifest("\n[agents]\nharness = []\n");
        assert!(shipped_from(&none, &templates).is_empty());
    }

    /// The claim: the import line counts as the file's first line, whatever follows it, with a
    /// byte-order mark before it and either line ending after it. Mutation: not stripping the
    /// mark fails the third case.
    #[test]
    fn the_import_line_counts_as_the_first_line() {
        for text in [
            "@.claude/knowledge-architect/PRIMER.md\n\n# P\n\nThe project's own rules.\n",
            "@.claude/knowledge-architect/PRIMER.md",
            "\u{feff}@.claude/knowledge-architect/PRIMER.md\r\n# P\r\n",
        ] {
            assert!(imports_primer(text), "{text:?}");
        }
    }

    /// The claim: the import line counts nowhere but as the first line, and only exactly. The
    /// first three cases are shapes the harness evaluates no import in, which a scanner of fences
    /// and comments let pass, per `rejected@check@import-in-prose-by-parser`. Mutations: comparing
    /// any line fails the cases whose import line is lower; trimming the first line fails the
    /// cases with spaces; stripping every byte-order mark fails the case with two; stripping a
    /// carriage return fails the case whose line ends with one alone.
    #[test]
    fn the_import_line_counts_nowhere_else_and_only_exactly() {
        for text in [
            "````\n```\n@.claude/knowledge-architect/PRIMER.md\n````\n",
            "```\n```md\n@.claude/knowledge-architect/PRIMER.md\n```\n",
            "x <!-- y\n@.claude/knowledge-architect/PRIMER.md\n-->\n",
            "# P\n\n@.claude/knowledge-architect/PRIMER.md\n",
            "\n@.claude/knowledge-architect/PRIMER.md\n",
            "    @.claude/knowledge-architect/PRIMER.md\n",
            " @.claude/knowledge-architect/PRIMER.md\n",
            "@.claude/knowledge-architect/PRIMER.md \n",
            "@.claude/knowledge-architect/PRIMER.md.bak\n",
            "see @.claude/knowledge-architect/PRIMER.md\n",
            "\u{feff}\u{feff}@.claude/knowledge-architect/PRIMER.md\n",
            "@.claude/knowledge-architect/PRIMER.md\r",
            "",
        ] {
            assert!(!imports_primer(text), "{text:?}");
        }
    }
}
