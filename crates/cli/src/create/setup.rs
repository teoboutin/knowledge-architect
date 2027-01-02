//! `setup` shows what it would change and writes with `--apply`, per `design@cli@adoption-keeps-what-the-project-wrote`.
//!
//! It assumes that nobody else writes in the working tree during an apply. It reads each file again
//! before it replaces it.

use super::output::outln;
use knowledge_architect_git as git;
use knowledge_architect_model::{foundation::PRIVATE_RULES, handbook::SOURCE, slashed, Manifest};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

mod adopt;
pub(crate) use adopt::initial;
const LOCAL: &str = ".knowledge-architect/local.md";

/// One file to write. `before` is its text when the change was planned, and `None` where it must not
/// exist yet.
#[derive(Debug)]
pub(crate) struct Edit {
    pub(crate) path: PathBuf,
    before: Option<String>,
    after: String,
}

#[derive(Default)]
struct Plan {
    edits: Vec<Edit>,
    /// What the edits leave for the project to do.
    note: Option<String>,
}

fn message(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// What is at `path`, or `None`. A link is refused, since writing through one changes a file somewhere
/// else.
pub(crate) fn metadata(path: &Path) -> Result<Option<fs::Metadata>, String> {
    let meta = match path.symlink_metadata() {
        Ok(meta) => meta,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    #[cfg(windows)]
    // FILE_ATTRIBUTE_REPARSE_POINT, which junctions have as well as symbolic links.
    let redirected = std::os::windows::fs::MetadataExt::file_attributes(&meta) & 0x400 != 0;
    #[cfg(not(windows))]
    let redirected = meta.is_symlink();
    if redirected {
        return Err(format!("refusing redirected path {}", path.display()));
    }
    Ok(Some(meta))
}

/// Refuse `path` where it is anything but a directory, or a repository of its own. It may be missing.
pub(crate) fn directory(path: &Path) -> Result<(), String> {
    if metadata(path)?.is_some_and(|m| !m.is_dir()) {
        return Err(format!("expected directory {}", path.display()));
    }
    if metadata(&path.join(".git"))?.is_some() {
        return Err(format!("inspect nested repository at {}", path.display()));
    }
    Ok(())
}

fn read(root: &Path, rel: &Path) -> Result<Option<String>, String> {
    let path = root.join(rel);
    let mut at = root.to_owned();
    for part in rel.parent().into_iter().flatten() {
        at.push(part);
        directory(&at)?;
    }
    match metadata(&path)? {
        None => Ok(None),
        Some(m) if m.is_file() => fs::read_to_string(path)
            .map(Some)
            .map_err(|e| format!("{}: {e}", slashed(rel))),
        _ => Err(format!("expected regular file {}", slashed(rel))),
    }
}

fn plan(manifest: &Manifest, handbook: bool) -> Result<Plan, String> {
    if let Some(reason) = crate::create::command::first_complaint(manifest) {
        return Err(reason);
    }
    let root = manifest.root();
    let mut plan = Plan::default();
    directory(&root.join(".knowledge-architect"))?;
    directory(&root.join(".knowledge-architect/worktrees"))?;
    if metadata(&root.join(LOCAL))?.is_some_and(|m| !m.is_file()) {
        return Err(format!("expected regular file {LOCAL}"));
    }
    for rule in PRIVATE_RULES {
        if git::nested_negation(root, &rule[1..], ".knowledge-architect/.gitignore")
            .map_err(message)?
        {
            return Err(format!("inspect nested ignore rules overriding {rule}"));
        }
        let rel = Path::new(rule.trim_matches('/'));
        if let Some(path) = git::indexed_under(root, rel).map_err(message)? {
            return Err(format!(
                "inspect tracked private path {} before setup",
                slashed(&path)
            ));
        }
    }
    let entry = "AGENTS.md";
    let private = PRIVATE_RULES.map(|rule| rule[1..].to_string());
    let mut asked = private.to_vec();
    asked.push(entry.to_string());
    let covered = git::covered_by_gitignore_files(root, &asked).map_err(message)?;
    if covered.contains(entry) || git::ignores(root, entry).map_err(message)? {
        return Err(format!("make {entry} visible to Git before setup"));
    }
    let path = PathBuf::from(".gitignore");
    let before = read(root, &path)?;
    let mut after = before.clone().unwrap_or_default();
    let newline = if after.contains("\r\n") { "\r\n" } else { "\n" };
    for (rule, path) in PRIVATE_RULES.iter().zip(&private) {
        if !after.lines().any(|l| l == *rule) || !covered.contains(path) {
            if !after.is_empty() && !after.ends_with('\n') {
                after.push_str(newline);
            }
            after.push_str(rule);
            after.push_str(newline);
        }
    }
    if before.as_ref() != Some(&after) {
        plan.edits.push(Edit {
            path,
            before,
            after,
        });
    }
    if !manifest.handbook() {
        if !handbook {
            return Err(
                "preview handbook adoption with setup --handbook before applying changes".into(),
            );
        }
        adopt::propose(manifest, &mut plan)?;
    }
    Ok(plan)
}

/// Write one file, as [`apply_edit`] does.
pub(crate) fn update(
    root: &Path,
    name: &str,
    before: Option<String>,
    after: String,
) -> Result<(), String> {
    apply_edit(
        root,
        &Edit {
            path: name.into(),
            before,
            after,
        },
    )
}

/// Write one file, or fail where it changed since the edit was planned. It is replaced by renaming a
/// new one over it, so another hard link to it keeps the old text.
pub(crate) fn apply_edit(root: &Path, edit: &Edit) -> Result<(), String> {
    let path = root.join(&edit.path);
    if let Some(parent) = edit.path.parent() {
        fs::create_dir_all(root.join(parent)).map_err(message)?;
    }
    // `NamedTempFile::new_in` gives mode 0600, and a new file would keep it. Nobody else could then read
    // AGENTS.md in a checkout that several people share.
    let mut tmp = tempfile::Builder::new()
        .make_in(root, |path| fs::File::create_new(path))
        .map_err(message)?;
    tmp.write_all(edit.after.as_bytes()).map_err(message)?;
    // A flush is slow, above all on Windows, and `init` writes about fifty files. Only text that could be
    // lost needs one: the file replaced here, and the sources, which take the text of an old AGENTS.md
    // before that file is replaced. See `design@cli@adoption-keeps-what-the-project-wrote`.
    if edit.before.is_some() || edit.path.starts_with(SOURCE) {
        tmp.as_file().sync_all().map_err(message)?;
    }
    if read(root, &edit.path)? != edit.before {
        return Err(format!("{} changed during setup", path.display()));
    }
    if edit.before.is_some() {
        tmp.as_file()
            .set_permissions(fs::metadata(&path).map_err(message)?.permissions())
            .map_err(message)?;
        tmp.persist(path).map_err(message)?;
    } else {
        tmp.persist_noclobber(path).map_err(message)?;
    }
    Ok(())
}

fn execute(root: &Path, plan: &Plan) -> Result<(), String> {
    for edit in &plan.edits {
        apply_edit(root, edit)?;
    }
    let private = PRIVATE_RULES.map(|rule| rule[1..].to_string());
    let covered = git::covered_by_gitignore_files(root, &private).map_err(message)?;
    for (rule, path) in PRIVATE_RULES.iter().zip(&private) {
        if !covered.contains(path) {
            return Err(format!("inspect conflicting ignore rules for {rule}"));
        }
    }
    Ok(())
}

/// Preview the project entry files, or write them with `apply`. A failure while writing exits 1 and
/// keeps what was written before it.
///
/// # Errors
///
/// A refusal, before any write.
pub(crate) fn setup(manifest: &Manifest, apply: bool, handbook: bool) -> Result<ExitCode, String> {
    let plan = plan(manifest, handbook)?;
    if handbook && !manifest.handbook() {
        outln!("Review the main session prose in .knowledge-architect/handbook-src/introduction.md. Move shared context to project.md beside it. Generation owns AGENTS.md and everything in .knowledge-architect/handbook, .claude/agents/knowledge-architect and .codex/agents/knowledge-architect. Review converted additions before committing.");
    } else if manifest.handbook() {
        outln!(
            "Use `{} generate` to refresh the handbook.",
            manifest.command()
        );
    }
    for edit in &plan.edits {
        outln!("Update {}", slashed(&edit.path));
    }
    if let Some(note) = &plan.note {
        outln!("{note}");
    }
    if plan.edits.is_empty() {
        outln!("Already current.");
    } else if !apply {
        outln!("Preview only. Repeat with --apply to write.");
    } else if let Err(e) = execute(manifest.root(), &plan) {
        let _ = writeln!(
            io::stderr(),
            "Setup interrupted. Inspect the working tree before retrying. {e}"
        );
        return Ok(ExitCode::FAILURE);
    }
    Ok(ExitCode::SUCCESS)
}
