//! Preview adoption before writing. The operating condition is an exclusive
//! working tree for the duration of apply. Recheck each input before use.

use crate::{
    git,
    model::{slashed, Manifest},
    output::outln,
};
use knowledge_architect_methodology::{introduction, Introduction};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

mod adopt;
pub(crate) use adopt::initial;
const LOCAL: &str = ".knowledge-architect/local.md";
const STATE: &str = ".knowledge-architect/state";
const RULES: [&str; 3] = [
    "/.knowledge-architect/worktrees/",
    "/.knowledge-architect/state/",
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
    retire: Vec<(PathBuf, String)>,
    local: bool,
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

fn plan(manifest: &Manifest, migrate: bool, handbook: bool) -> Result<Plan, String> {
    if let Some(reason) = crate::command::first_complaint(manifest) {
        return Err(reason);
    }
    let root = manifest.root();
    let principal = git::registered_worktrees(root).map_err(message)?.principal;
    let mut plan = Plan::default();
    directory(&root.join(".knowledge-architect"))?;
    directory(&root.join(STATE))?;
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
    for path in ["AGENTS.md", ".knowledge-architect/methodology.toml"] {
        if git::ignores(root, path).map_err(message)?
            || git::gitignore_files_cover(root, path).map_err(message)?
        {
            return Err(format!("make {path} visible to Git before setup"));
        }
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
        if handbook {
            adopt::propose(manifest, &mut plan)?;
        } else if let Some(edit) = entry(manifest)? {
            plan.edits.push(edit);
        }
    }
    if migrate {
        legacy(root, &principal, manifest.command(), &mut plan)?;
    }
    Ok(plan)
}

pub(crate) fn entry(manifest: &Manifest) -> Result<Option<Edit>, String> {
    let path = PathBuf::from("AGENTS.md");
    let before = read(manifest.root(), &path)?;
    Ok(
        match introduction(manifest.command(), before.as_deref().unwrap_or_default())? {
            Introduction::Prepend(after) => Some(Edit {
                path,
                before,
                after,
            }),
            Introduction::Current => None,
        },
    )
}

mod fingerprints;

fn matches_template(text: &str, command: &str, template: &fingerprints::Template) -> bool {
    use sha2::{Digest, Sha256};
    let mut remaining = text.as_bytes();
    let mut digest = Sha256::new();
    for &length in template.literals {
        let Some((literal, tail)) = remaining.split_at_checked(length) else {
            return false;
        };
        let Some(rest) = tail.strip_prefix(command.as_bytes()) else {
            return false;
        };
        digest.update(literal);
        digest.update(b"{{command}}");
        remaining = rest;
    }
    digest.update(remaining);
    use std::fmt::Write as _;
    let mut hex = String::with_capacity(64);
    for b in digest.finalize() {
        write!(hex, "{b:02x}").expect("writing to a String");
    }
    hex == template.sha256
}

// Legacy workflows interpolated the command inside single-quoted JavaScript.
// Match the installed bytes without running a script or loading an installer.
fn legacy_command(path: &str, command: &str) -> String {
    if !path.ends_with(".js") {
        return command.to_string();
    }
    let mut out = String::with_capacity(command.len());
    for c in command.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            _ => out.push(c),
        }
    }
    out
}

fn legacy(root: &Path, principal: &Path, command: &str, plan: &mut Plan) -> Result<(), String> {
    for &(name, templates) in fingerprints::FILES {
        let rel = Path::new(name);
        let Some(text) = read(root, rel)? else {
            continue;
        };
        let rendered = legacy_command(name, command);
        let lf = text.replace("\r\n", "\n");
        if !templates
            .iter()
            .any(|t| matches_template(&lf, &rendered, t))
        {
            return Err(format!(
                "inspect changed legacy file {name} and preserve local content before migration"
            ));
        }
        plan.retire.push((rel.to_owned(), text));
    }
    let path = PathBuf::from("CLAUDE.md");
    if let Some(text) = read(root, &path)? {
        let import = "@.claude/knowledge-architect/PRIMER.md";
        let mentions = text
            .replace('\\', "/")
            .to_ascii_lowercase()
            .matches("knowledge-architect/primer.md")
            .count();
        if mentions > 0 {
            if text.trim_start_matches('\u{feff}').lines().next() != Some(import) || mentions != 1 {
                return Err("inspect ambiguous primer import in CLAUDE.md before migration".into());
            }
            let after = text.replacen(import, "@AGENTS.md", 1);
            plan.edits.push(Edit {
                path,
                before: Some(text),
                after,
            });
        }
    }
    if root.canonicalize().map_err(message)? == principal.canonicalize().map_err(message)? {
        let old = "CLAUDE.local.md";
        if let Some(meta) = metadata(&root.join(old))? {
            if !meta.is_file()
                || metadata(&root.join(LOCAL))?.is_some()
                || git::indexed_under(root, Path::new(old))
                    .map_err(message)?
                    .is_some()
                || !git::gitignore_files_cover(root, old).map_err(message)?
            {
                return Err(format!(
                    "inspect machine information before moving {old} to {LOCAL}"
                ));
            }
            plan.local = true;
        }
    } else {
        outln!("Check machine information separately at the principal checkout root.");
    }
    Ok(())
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
    if plan.local {
        fs::create_dir_all(root.join(".knowledge-architect")).map_err(message)?;
        if metadata(&root.join(LOCAL))?.is_some() {
            return Err(format!("{LOCAL} appeared during setup"));
        }
        fs::rename(root.join("CLAUDE.local.md"), root.join(LOCAL)).map_err(message)?;
    }
    if !plan.retire.is_empty() {
        let state = root.join(STATE);
        fs::create_dir_all(&state).map_err(message)?;
        let backup = tempfile::Builder::new()
            .prefix("legacy-")
            .tempdir_in(state)
            .map_err(message)?
            .keep();
        outln!(
            "Recovery directory {}",
            slashed(backup.strip_prefix(root).map_err(message)?)
        );
        for (rel, before) in &plan.retire {
            if read(root, rel)?.as_ref() != Some(before) {
                return Err(format!("{} changed during setup", slashed(rel)));
            }
            let destination = backup.join(rel);
            fs::create_dir_all(destination.parent().ok_or("missing recovery directory")?)
                .map_err(message)?;
            fs::rename(root.join(rel), destination).map_err(message)?;
        }
    }
    Ok(())
}

/// Preview or apply the project entry files and optionally migrate verified
/// legacy material. A failure during apply exits 1 with any prior writes retained.
///
/// # Errors
///
/// Returns a refusal before any write if ownership or prerequisites are unclear.
pub fn setup(
    manifest: &Manifest,
    apply: bool,
    migrate: bool,
    handbook: bool,
) -> Result<ExitCode, String> {
    let plan = plan(manifest, migrate, handbook)?;
    if handbook && !manifest.handbook() {
        outln!("Move AGENTS.md project prose to .knowledge-architect/handbook-src/introduction.md. Generation owns AGENTS.md and everything in .knowledge-architect/handbook. Review converted additions before committing.");
    } else if manifest.handbook() {
        outln!(
            "Use `{} index` to refresh the handbook.",
            manifest.command()
        );
    }
    for edit in &plan.edits {
        outln!("Update {}", slashed(&edit.path));
    }
    if plan.local {
        outln!("Move CLAUDE.local.md to {LOCAL}");
    }
    for (rel, _) in &plan.retire {
        outln!("Retain {} under {STATE}/legacy-*", slashed(rel));
    }
    if plan.edits.is_empty() && plan.retire.is_empty() && !plan.local {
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
