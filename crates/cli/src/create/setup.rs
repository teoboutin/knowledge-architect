//! Preview adoption before writing. The operating condition is an exclusive
//! working tree for the duration of apply. Recheck each input before use.

use super::output::outln;
use knowledge_architect_git as git;
use knowledge_architect_model::{slashed, Manifest};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

mod adopt;
pub(crate) use adopt::initial;
const LOCAL: &str = ".knowledge-architect/local.md";
const RULES: [&str; 2] = [
    "/.knowledge-architect/worktrees/",
    "/.knowledge-architect/local.md",
];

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

pub(crate) fn metadata(path: &Path) -> Result<Option<fs::Metadata>, String> {
    let meta = match path.symlink_metadata() {
        Ok(meta) => meta,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    #[cfg(windows)]
    let redirected = std::os::windows::fs::MetadataExt::file_attributes(&meta) & 0x400 != 0;
    #[cfg(not(windows))]
    let redirected = meta.is_symlink();
    if redirected {
        return Err(format!("refusing redirected path {}", path.display()));
    }
    Ok(Some(meta))
}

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
    for rule in RULES {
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
    if git::ignores(root, entry).map_err(message)?
        || git::gitignore_files_cover(root, entry).map_err(message)?
    {
        return Err(format!("make {entry} visible to Git before setup"));
    }
    let path = PathBuf::from(".gitignore");
    let before = read(root, &path)?;
    let mut after = before.clone().unwrap_or_default();
    let newline = if after.contains("\r\n") { "\r\n" } else { "\n" };
    for rule in RULES {
        if !after.lines().any(|l| l == rule)
            || !git::gitignore_files_cover(root, &rule[1..]).map_err(message)?
        {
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

/// Replace a single validated project input without changing other hard links.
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

pub(crate) fn apply_edit(root: &Path, edit: &Edit) -> Result<(), String> {
    let path = root.join(&edit.path);
    if let Some(parent) = edit.path.parent() {
        fs::create_dir_all(root.join(parent)).map_err(message)?;
    }
    let mut tmp = tempfile::NamedTempFile::new_in(root).map_err(message)?;
    tmp.write_all(edit.after.as_bytes()).map_err(message)?;
    tmp.as_file().sync_all().map_err(message)?;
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
    for rule in RULES {
        if !git::gitignore_files_cover(root, &rule[1..]).map_err(message)? {
            return Err(format!("inspect conflicting ignore rules for {rule}"));
        }
    }
    Ok(())
}

/// Preview or apply the project entry files. Files of an older installation
/// stay where they are, per `design@cli@setup-ownership`. A failure during apply exits 1 with
/// any prior writes retained.
///
/// # Errors
///
/// Returns a refusal before any write if ownership or prerequisites are unclear.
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
