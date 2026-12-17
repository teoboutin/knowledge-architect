//! The command that creates a project, `init`.
//!
//! **It writes where no project exists yet**, so it runs before a binary locates a project and before the
//! version refusal, which read a manifest it is about to write. Every binary that dispatches
//! it hands it here first, per `design@cli@init-is-handed-over-before-a-project-is-located`.
//! Its no-loss guarantee is that every refusal comes before the first write, per
//! `design@create@init-asks-no-confirmation`: a refused run leaves the filesystem as it found it,
//! and exits 2. Once it has written, a failure exits 1; a stdout closed early still exits 2, as
//! in every command, and `check --fix` completes that run.

use std::path::{Component, Path, PathBuf};
// Stderr is written with `writeln!`, its error ignored, per
// `design@knowledge-architect@stderr-written-with-its-error-ignored`.
use std::io::Write as _;
use std::process::ExitCode;

use crate::check::commands::{CheckMode, Library, IMPORT_LINE};
use crate::check::extension::Extension;
use crate::model::declared::{
    Shape, AGENT_DOCUMENT, ISSUE_REGISTER, LOCAL_AGENT_DOCUMENT, MILESTONE_REGISTER, OWNED_PREFIX,
    REJECTED_REGISTER, SPEC_REGISTER, TRIPWIRE_REGISTER,
};
use crate::model::table::{Anchor, Anchors, Constructed};
use crate::model::Manifest;
use crate::model::{slashed, Judged, RenderContext, MANIFEST_NAME};
use crate::output::outln;

/// What `init` creates.
#[derive(Clone, Debug)]
pub struct InitOptions {
    /// The project's directory, created when it does not exist.
    pub path: PathBuf,
    /// The project's name. `None` is the basename of `path`.
    pub name: Option<String>,
    /// The Components to add, as `new-component` adds one, each relative to `path`.
    pub components: Vec<PathBuf>,
    /// Also write the maintenance crate of a Rust project, and make `.gitignore` ignore `/target`.
    /// A Component at or under `target`, which that rule would keep out of the walk, is then
    /// refused.
    pub rust: bool,
    /// The project's command. `None` is `klarch`, or `cargo klarch` under `rust`.
    pub command: Option<String>,
    /// Whether to run `git init`. `None` runs it outside every git worktree, and refuses a directory
    /// there that already holds files.
    pub vcs: Option<Vcs>,
}

/// Whether `init` runs `git init`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vcs {
    /// Run `git init` at the path, inside a worktree or outside, unless it already holds `.git`.
    Git,
    /// Never run `git init`.
    None,
}

/// Refuse a project name by its form alone, as [`init`] refuses it, whether given in
/// [`InitOptions::name`] or taken from the basename of the path: a name that begins with the
/// installer's namespace, `knowledge-architect-`, a name a reference cannot spell as an anchor, and
/// a word the tool reserves. `Err` names the name. A binary's declaration of `--name` calls it
/// while parsing, per `design@knowledge-architect@a-value-alone-is-checked-while-parsing`. The name
/// `knowledge-architect` itself is accepted. A name that is the name of a kind passes here and is refused by [`init`], by the parse
/// of the manifest it would write, since the kinds are the manifest's registers.
///
/// # Errors
///
/// An `Err` naming the name and asking for another `--name`, where the name begins with
/// `knowledge-architect-`, holds a character an anchor cannot spell, or is a word the tool
/// reserves.
pub fn check_name(name: &str) -> Result<(), String> {
    // Per `design@create@init-refuses-the-installer-s-prefix`: a project's own skills take its
    // name and a hyphen as their prefix by default, per
    // `design@agent-skills@project-name-prefix`; under a name that begins with the installer's
    // namespace, that default lies inside it, and the install deletes such files as unshipped.
    // A name equal to the namespace without its hyphen is accepted: its project takes another
    // prefix, as the setup skill says.
    if name.starts_with(OWNED_PREFIX) {
        return Err(format!(
            "the project name `{name}` begins with `{OWNED_PREFIX}`, the installer's \
             namespace: the project's own skills, named after it, would be deleted by every \
             install. Pass another --name"
        ));
    }
    // The project's name is its root's anchor, so the manifest's parse refuses the two names
    // below, with the same rules; they are asked here so that the declaration can refuse them.
    if !crate::model::table::is_anchor_name(name) {
        return Err(format!(
            "the project name `{name}` cannot be spelled in a reference: name it in letters, \
             digits, `.`, `-` and `_`. Pass another --name"
        ));
    }
    if crate::model::table::is_reserved_anchor(name) {
        return Err(format!(
            "the project name `{name}` is a word the tool reserves. Pass another --name"
        ));
    }
    Ok(())
}

/// What the first complaint of a manifest a command would write states, as a run over the working
/// tree prints it, or `None` where the manifest draws no complaint.
pub(crate) fn first_complaint(manifest: &Manifest) -> Option<String> {
    let context = RenderContext {
        command: manifest.command().to_string(),
        judged: Judged::WorkingTree,
    };
    let complaint = manifest.complaints().first()?;
    Some(complaint.texts(&context).0)
}

/// Create a knowledge-architect project at `args.path`, as `klarch init` does.
///
/// A binary calls this before it locates a project, with the same `libraries` and `packages` it
/// hands [`crate::check::commands::refuse_a_foreign_build`] and the same `checker` and `extensions` it hands the
/// other commands. `Err` is a refusal: nothing was written, and the binary exits 2 with it.
///
/// A failure after the first write is no `Err`: it is printed to stderr, and the run returns
/// exit 1.
///
/// # Errors
///
/// A refusal, with nothing written, where:
///
/// - the working directory cannot be read, or the project has no name: no `name` is given and the
///   path's basename is missing or not UTF-8;
/// - the path already holds the manifest, lies at or under something that is not a directory, or
///   lies in a `.git` directory;
/// - the name fails [`check_name`], or the manifest `init` would write does not parse or is
///   refused, as for a name that is a kind;
/// - a Component's directory is the root, lies outside it, in a `.git` directory, in the
///   worktree pool or in the installer's namespace;
/// - where no repository is created, git ignores the path or a Component's directory;
/// - under `rust`, a `Cargo.toml` stands at or above the path, a Component lies at or under
///   `target`, or a file `rust` writes already exists or cannot be written;
/// - the `.gitignore` is a symlink, a directory or text that is not UTF-8;
/// - the tree holds another copy of a library the binary links;
/// - `GIT_INDEX_FILE` is set;
/// - the git rule refuses: outside every worktree, a directory that already holds files, unless
///   `vcs` decides;
/// - a destination cannot be written, two destinations overlap, or a file stands at the path of an
///   index the run would generate;
/// - git cannot answer whether the path lies in a worktree, or what it ignores.
pub fn init(
    args: InitOptions,
    libraries: &[Library],
    packages: &[&str],
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<ExitCode, String> {
    let cwd =
        std::env::current_dir().map_err(|e| format!("cannot read the working directory: {e}"))?;
    let root = lexical(&cwd.join(&args.path));
    let name = match &args.name {
        Some(name) => name.clone(),
        None => match root.file_name() {
            Some(n) => n.to_str().map(str::to_string).ok_or_else(|| {
                format!(
                    "{}'s basename is not UTF-8, and a project's name is: pass --name",
                    root.display()
                )
            })?,
            None => {
                return Err(format!(
                    "{} has no basename to name the project by: pass --name",
                    root.display()
                ))
            }
        },
    };

    // Every refusal before the first write.
    // Anything at the manifest's path refuses, a dangling symlink included, which `exists`
    // would not see and a write would follow out of the project.
    if std::fs::symlink_metadata(root.join(MANIFEST_NAME)).is_ok() {
        return Err(format!(
            "{} already holds {MANIFEST_NAME}: `init` creates a project, and this is one",
            root.display()
        ));
    }
    // The nearest path at or above PATH that exists is a directory, or the first write fails: a
    // PATH under a file, or a dangling symlink at PATH.
    if let Some(found) = root
        .ancestors()
        .find(|dir| std::fs::symlink_metadata(dir).is_ok())
    {
        if !found.is_dir() {
            return Err(format!(
                "{} lies at or under {}, which is not a directory",
                root.display(),
                found.display()
            ));
        }
    }
    // A repository's `.git` directory is no walk's, as a Component there is refused.
    if root.components().any(|part| part.as_os_str() == ".git") {
        return Err(format!(
            "{} lies in a git directory, which no walk reads",
            root.display()
        ));
    }
    check_name(&name)?;
    let mut components = args
        .components
        .iter()
        .map(|dir| component_path(&root, &lexical(&root.join(dir))))
        .collect::<Result<Vec<_>, _>>()?;
    let mut command = args.command.clone();
    if args.rust {
        // `--rust` writes a workspace of its own. Under a directory holding a Cargo.toml, cargo
        // would read that manifest as an enclosing workspace, and a `members` glob covering PATH
        // breaks it with two workspace roots; adding the maintenance crate to an existing
        // workspace or package is a design of its own, per `design@create@rust-scaffold`.
        if let Some(cargo) = root
            .ancestors()
            .map(|dir| dir.join("Cargo.toml"))
            .find(|path| path.exists())
        {
            return Err(format!(
                "{} exists: `--rust` writes a Cargo workspace of its own, and adding the \
                 maintenance crate to an existing workspace or package is left to the project. \
                 Nothing was written.",
                cargo.display()
            ));
        }
        // `--rust` writes the rule `/target` into `.gitignore` where nothing ignores `target`
        // yet, after the refusal of an ignored Component below has asked git, and that refusal
        // is skipped where `init` creates the repository: neither sees the rule, so a Component
        // at or under `target` would be outside the walk, and the check would report it missing.
        if let Some(ignored) = components.iter().find(|rel| under_target(rel)) {
            return Err(format!(
                "the Component `{ignored}` lies at or under `target`, which `--rust` makes `.gitignore` \
                 ignore, so the check would read none of its files: choose another directory. \
                 Nothing was written."
            ));
        }
        components.push(XTASK_DIR.to_string());
        command.get_or_insert_with(|| "cargo klarch".to_string());
    }
    let manifest = manifest_text(&name, command.as_deref(), &components);
    let parsed = Manifest::parse(&root, &manifest)
        .map_err(|e| format!("the manifest `init` would write does not parse: {e}"))?;
    if let Some(what) = first_complaint(&parsed) {
        return Err(format!(
            "the manifest `init` would write is refused: {what}. Pass another --name or \
             --component"
        ));
    }
    if root.is_dir() {
        crate::check::commands::refuse_a_foreign_build(&root, libraries, packages)?;
    }
    // Every invocation keeps `GIT_INDEX_FILE`, since a pre-commit hook gets it for the index its
    // commit records, per `design@git@index-file-variable-kept`. `init` belongs to no commit:
    // with the variable set, git would list and stage the project it writes through an index no
    // commit of that project records, so `init` refuses it, whether or not it creates a
    // repository. The variables that select another repository are removed from every
    // invocation, `init`'s included.
    if std::env::var_os("GIT_INDEX_FILE").is_some() {
        return Err(format!(
            "GIT_INDEX_FILE is set, so git would stage the project at {} into an index no commit \
             of it records: run `init` without it. Nothing was written.",
            root.display()
        ));
    }
    let run_git = git_rule(&root, args.vcs)?;
    if !run_git {
        refuse_ignored(&root, &components)?;
    }
    let mut documents = owed_documents(&parsed, &root, |_| true)?;
    if args.rust {
        documents.extend(rust_files(&root, &name)?);
    }
    // All projects need the worktree rule. Add `/target` under `--rust` and the machine-local
    // instruction file under the `claude` harness, whose ignore the check requires, per
    // `design@check@local-file-ignored`, so that the project `init` writes passes it.
    let mut rules = Vec::new();
    if args.rust {
        rules.push(&TARGET_RULE);
    }
    if parsed.serves_claude() {
        rules.push(&LOCAL_DOCUMENT_RULE);
    }
    rules.push(&WORKTREES_RULE);
    let ignore = read_gitignore(&root)?;
    let mut destinations: Vec<PathBuf> = documents.iter().map(|d| d.rel.clone()).collect();
    destinations.push(PathBuf::from(MANIFEST_NAME));
    destinations.push(PathBuf::from(".gitignore"));
    for (rel, _) in crate::check::commands::shipped(&parsed) {
        refuse_unwritable(&root, &root.join(&rel))?;
        destinations.push(rel);
    }
    refuse_overlaps(&destinations)?;
    refuse_present_indexes(&parsed, &root, |_| true)?;
    let enclosing = root
        .ancestors()
        .skip(1)
        .find(|dir| dir.join(MANIFEST_NAME).is_file())
        .map(Path::to_path_buf);

    // The writes. Once the first is made, a failure exits 1: exit 2 promises an untouched tree,
    // per `design@create@init-asks-no-confirmation`. Their lines are printed once every document
    // is written, since a stdout closed early ends the process with 2, as in every command, per
    // `principle@exit-code-ladder`: a run stopped between two documents would leave a project
    // that `init` refuses, holding a manifest, and that `check --fix` cannot complete, since it
    // writes no document. Stopped after them, it can.
    let mut log = vec![format!(
        "creating a knowledge-architect project `{name}` in {}",
        root.display()
    )];
    let written = (|| -> Result<(), String> {
        std::fs::create_dir_all(&root)
            .map_err(|e| format!("cannot create {}: {e}", root.display()))?;
        if run_git {
            crate::git::init_repository(&root).map_err(|e| e.to_string())?;
            log.push("created  a git repository".to_string());
        }
        create_new(&root.join(MANIFEST_NAME), &manifest)?
            .then_some(())
            .ok_or_else(|| {
                format!("{MANIFEST_NAME} appeared during the run: it is left as found")
            })?;
        log.push(format!("wrote    {MANIFEST_NAME}"));
        write_documents(&root, &documents, &mut log)?;
        let in_repository =
            run_git || crate::git::inside_work_tree(&root).map_err(|e| e.to_string())?;
        write_ignore_rules(&root, ignore, &rules, in_repository, &mut log)
    })();
    for line in &log {
        outln!("{line}");
    }
    if let Some(outer) = enclosing {
        outln!(
            "note: the project at {} walks this one too, unless its [walk] exclude names it",
            outer.display()
        );
    }
    match written.and_then(|()| Manifest::load(&root)) {
        Ok(manifest) => finish(manifest, checker, extensions),
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "error: {e}");
            Ok(ExitCode::FAILURE)
        }
    }
}

/// The last part of a run that wrote: the installed set and the indexes, through the code
/// `check --fix` runs, then the check, whose verdict is the run's.
///
/// Outside every worktree the walk cannot run, per `design@git@failed-git-is-an-error`, so
/// nothing more is done: the run said what it wrote, and says what comes next.
fn finish(
    mut manifest: Manifest,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<ExitCode, String> {
    // The manifest was parsed from the text this run wrote, so no extension has resolved it yet:
    // each `resolve` runs before the walk, as the doc of `Extension::resolve` promises, so a file an
    // extension generates is outside the walk and a table it refuses is the check's phase 1.
    crate::check::extension::configure(&mut manifest, extensions);
    let manifest = &manifest;
    let inside = match crate::git::inside_work_tree(manifest.root()) {
        Ok(inside) => inside,
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "error: the check cannot run: {e}");
            return Ok(ExitCode::FAILURE);
        }
    };
    if !inside {
        // The walk is git's listing, so outside a worktree no index is written and no check
        // runs, per `design@git@failed-git-is-an-error`. The install reads no listing, so the
        // agent files are written here all the same: a session started in the project finds them.
        if manifest.serves_claude() {
            let shipped = crate::check::commands::shipped(manifest);
            let mut done = crate::check::commands::Installed::default();
            let outcome =
                crate::check::commands::install_into(manifest.root(), &shipped, &mut done);
            for rel in &done.written {
                outln!("fixed: wrote {} (installed)", slashed(rel));
            }
            // No git holds a copy of a file removed here, so this line is what a session has of it,
            // per `design@check@owned-namespace-check`.
            for rel in &done.deleted {
                outln!("fixed: removed {} (installed)", slashed(rel));
            }
            if let Err(e) = outcome {
                let _ = writeln!(std::io::stderr(), "error: {e}");
                return Ok(ExitCode::FAILURE);
            }
        }
        outln!(
            "not inside a git repository: run `git init`, then `{} check --fix`, to write the \
             indexes and run the check",
            manifest.command()
        );
        return Ok(ExitCode::SUCCESS);
    }
    match crate::check::commands::check(manifest, CheckMode::Fix, checker, extensions) {
        // A 2 from `--fix` means it wrote nothing, which is not true of this run.
        Ok(outcome) => match crate::check::commands::render(&outcome.into()) {
            code if code == ExitCode::from(2) => Ok(ExitCode::FAILURE),
            code => Ok(code),
        },
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "error: {e}");
            Ok(ExitCode::FAILURE)
        }
    }
}

/// One hand-written document a Component or the plans directory owes, and what `init` does
/// with it.
struct Document {
    /// Project-relative.
    rel: PathBuf,
    text: String,
    /// The project-relative path of the document already there, in this shape or in the other
    /// shape of its heading register, which is left as it is.
    kept: Option<PathBuf>,
}

/// Every document the anchors `wanted` admits owe under `manifest`, of the Components and the
/// plans directory, each judged against the filesystem before anything is written.
///
/// The list is not written down here, per `design@create@init-command`: it is the required
/// documents and the register homes the check asks for, from [`Manifest::required_documents`] and [`Anchors::of`], with the plans
/// directory's README, which the check requires by its own rule. So a register declared, or a
/// document a Component comes to owe, reaches this with no edit. `Err` refuses the run: a
/// destination that is a symlink, a directory where a file is due, or under a file.
fn owed_documents(
    manifest: &Manifest,
    root: &Path,
    wanted: impl Fn(&Anchor) -> bool,
) -> Result<Vec<Document>, String> {
    let anchors = Anchors::of(manifest, &[] as &[PathBuf]);
    let mut out = Vec::new();
    for anchor in anchors.all().iter().filter(|a| wanted(a)) {
        if anchor.is_component {
            for name in manifest.required_documents() {
                let text =
                    component_document(name, &anchor.name, anchor.path.as_os_str().is_empty());
                out.push((anchor.path.join(name), text, None));
            }
        }
        if anchor.constructed == Some(Constructed::Plans) {
            out.push((
                anchor.path.join("README.md"),
                "# Plans\n\nThe plan documents of work designed and not yet built.\n".to_string(),
                None,
            ));
        }
    }
    for (anchor, register, home) in anchors
        .instances()
        .into_iter()
        .filter(|(a, _, _)| wanted(a))
    {
        let text = home_text(&register.name, &anchor.name);
        match register.shape {
            Shape::Heading => out.push((home.file, text, Some(home.readme))),
            Shape::File | Shape::Directory | Shape::Plan(_) => out.push((home.readme, text, None)),
            // An item register lives inside a plan document and has no home of its own.
            Shape::Section => {}
        }
    }
    out.into_iter()
        .map(|(rel, text, other_shape)| {
            refuse_unwritable(root, &root.join(&rel))?;
            let kept = std::iter::once(rel.clone())
                .chain(other_shape)
                .find(|r| root.join(r).is_file());
            Ok(Document { rel, text, kept })
        })
        .collect()
}

/// `Err` where writing `path` could follow a symlink, would meet anything but a regular file,
/// such as a directory or a FIFO a write would block on, or would need a directory where a file
/// stands, so the run refuses before its first write, as `index` refuses a symlinked destination,
/// per `design@check@index-takes-no-dry-run`.
fn refuse_unwritable(root: &Path, path: &Path) -> Result<(), String> {
    for at in path
        .ancestors()
        .take_while(|a| a.starts_with(root) && *a != root)
    {
        let Ok(meta) = std::fs::symlink_metadata(at) else {
            continue;
        };
        let refusal = if meta.file_type().is_symlink() {
            Some("is a symlink")
        } else if at == path && meta.is_dir() {
            Some("is a directory where a file is due")
        } else if at == path && !meta.is_file() {
            Some("is not a regular file")
        } else if at != path && !meta.is_dir() {
            Some("is a file where a directory is due")
        } else {
            None
        };
        if let Some(why) = refusal {
            return Err(format!("{} {why}: nothing was written", at.display()));
        }
    }
    Ok(())
}

/// `Err` where two destinations overlap: one is another, or lies inside another, as a Component
/// named like a file the run also writes. The filesystem cannot show it before the run writes.
fn refuse_overlaps(destinations: &[PathBuf]) -> Result<(), String> {
    for (i, a) in destinations.iter().enumerate() {
        for b in &destinations[i + 1..] {
            if a.starts_with(b) || b.starts_with(a) {
                return Err(format!(
                    "{} and {} would both be written: nothing was written",
                    slashed(a),
                    slashed(b)
                ));
            }
        }
    }
    Ok(())
}

/// `Err` where a file stands at a generated index's path of an anchor `wanted` admits before the
/// run: the index writer replaces it, and the text there is not one this tool generated, so
/// `design@check@index-takes-no-dry-run`'s "a generated file destroys nothing" does not cover it.
fn refuse_present_indexes(
    manifest: &Manifest,
    root: &Path,
    wanted: impl Fn(&Anchor) -> bool,
) -> Result<(), String> {
    let anchors = Anchors::of(manifest, &[] as &[PathBuf]);
    for (_, register, home) in anchors
        .instances()
        .into_iter()
        .filter(|(a, _, _)| wanted(a))
    {
        if matches!(
            register.shape,
            Shape::File | Shape::Directory | Shape::Plan(_)
        ) && std::fs::symlink_metadata(root.join(&home.index)).is_ok()
        {
            return Err(format!(
                "{} exists, and the index generated there would replace it: move it aside. \
                 Nothing was written.",
                slashed(&home.index)
            ));
        }
    }
    Ok(())
}

/// Write `text` at `path` only if nothing is there yet; `Ok(false)` where something appeared
/// since the destinations were judged, which is then left as found.
fn create_new(path: &Path, text: &str) -> Result<bool, String> {
    use std::io::Write;
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
    {
        Ok(mut file) => file
            .write_all(text.as_bytes())
            .map(|()| true)
            .map_err(|e| format!("cannot write {}: {e}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(format!("cannot write {}: {e}", path.display())),
    }
}

/// Write every document not kept, listing each; one that appeared during the run is kept too.
fn write_documents(
    root: &Path,
    documents: &[Document],
    log: &mut Vec<String>,
) -> Result<(), String> {
    for doc in documents {
        if let Some(kept) = &doc.kept {
            log.push(format!("kept     {}", slashed(kept)));
            continue;
        }
        let path = root.join(&doc.rel);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        }
        log.push(if create_new(&path, &doc.text)? {
            format!("wrote    {}", slashed(&doc.rel))
        } else {
            format!(
                "kept     {}, which appeared during the run",
                slashed(&doc.rel)
            )
        });
    }
    Ok(())
}

/// The starting text of a Component's README.md or CLAUDE.md, per
/// `principle@nothing-of-a-project-is-compiled-in`. The root's CLAUDE.md is the primer's
/// import line, on its first line per `design@check@import-on-first-line`, then its title, and
/// nothing else, since what every root would say alike is the primer's, per
/// `design@agent-skills@primer-limit`.
fn component_document(document: &str, name: &str, root: bool) -> String {
    match (document, root) {
        (AGENT_DOCUMENT, true) => format!("{IMPORT_LINE}\n\n# {name}\n"),
        (AGENT_DOCUMENT, false) => format!(
            "# {name}\n\nThe contracts and traps a developer of {name} needs: none recorded yet.\n"
        ),
        _ => format!("# {name}\n\nWhat {name} is for, and how to use it: not written yet.\n"),
    }
}

/// The starting text of a register's home under `anchor`, per
/// `principle@nothing-of-a-project-is-compiled-in`: a title and a line on what it holds, with no heading at a register's level, no reference and no link, so it passes every
/// check in any project. No goal is written: the goals are the owner's to state.
fn home_text(register: &str, anchor: &str) -> String {
    let (title, holds) = match register {
        "goal" => (
            "Goals",
            format!("What {anchor} is for. No entry yet: the goals are stated with the owner."),
        ),
        "principle" => (
            "Principles",
            format!(
                "The rules every future design decision of {anchor} on their subject follows, \
                 and why. No entry yet."
            ),
        ),
        "design" => (
            "Design",
            format!("How {anchor} is built, and why. No entry yet."),
        ),
        REJECTED_REGISTER => (
            "Rejected designs",
            format!("The designs {anchor} did not keep, and why. No entry yet."),
        ),
        TRIPWIRE_REGISTER => (
            "Tripwires",
            format!("The evidence that would reopen a decision of {anchor}. No entry yet."),
        ),
        ISSUE_REGISTER => (
            "Open issues",
            format!("One file per outstanding item of {anchor}. No entry yet."),
        ),
        // A plan home says what it holds, and nothing a first plan document makes false.
        SPEC_REGISTER => (
            "Specs",
            "One directory per spec, the plan of work done in one branch, holding its README.md. \
             The generated index.md lists them."
                .to_string(),
        ),
        MILESTONE_REGISTER => (
            "Milestones",
            "One directory per milestone, the plan of work done across several branches, holding \
             its README.md and one directory per slice. The generated index.md lists them."
                .to_string(),
        ),
        other => (
            other,
            format!("The entries of the {other} register. No entry yet."),
        ),
    };
    format!("# {title}\n\n{holds}\n")
}

/// The directory of the maintenance crate `--rust` writes, which is also a Component.
const XTASK_DIR: &str = "xtask";

/// The files `--rust` writes, each the setup skill's snippet with its placeholders filled: the
/// version this binary is, and the project's checkout variable. An existing one refuses the run,
/// per `design@create@rust-scaffold`, and so does an unwritable one.
fn rust_files(root: &Path, name: &str) -> Result<Vec<Document>, String> {
    let checkout = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_uppercase()
            } else {
                '_'
            }
        })
        .collect::<String>();
    let snippet = |file: &str| -> String {
        knowledge_architect_agent_skills::SNIPPETS
            .iter()
            .find(|(n, _)| *n == file)
            .map(|(_, text)| {
                text.replace("<version>", crate::check::CHECKER_VERSION)
                    .replace("<PROJECT>", &checkout)
            })
            .unwrap_or_else(|| panic!("the agent-skills crate ships the snippet {file}"))
    };
    [
        ("Cargo.toml", "workspace-cargo.toml"),
        ("xtask/Cargo.toml", "xtask-cargo.toml"),
        ("xtask/src/main.rs", "xtask-main.rs"),
        (".cargo/config.toml", "cargo-config.toml"),
    ]
    .into_iter()
    .map(|(rel, file)| {
        let path = root.join(rel);
        refuse_unwritable(root, &path)?;
        // Kept, the file would leave the project with a manifest declaring `cargo klarch` that an
        // older configuration may not define: the setup is the project's own, as a Cargo.toml is.
        if std::fs::symlink_metadata(&path).is_ok() {
            return Err(format!(
                "{} exists: `--rust` writes the maintenance crate's files and its cargo \
                 configuration whole, and merging into existing ones is left to the project. \
                 Nothing was written.",
                path.display()
            ));
        }
        Ok(Document {
            rel: PathBuf::from(rel),
            text: snippet(file),
            kept: None,
        })
    })
    .collect()
}

/// The `.gitignore` at `root` as it stands, `None` where there is none, read before the run's
/// first write: one `init` cannot append to, a symlink, a directory or text that is not UTF-8,
/// refuses the run.
fn read_gitignore(root: &Path) -> Result<Option<String>, String> {
    let path = root.join(".gitignore");
    refuse_unwritable(root, &path)?;
    match std::fs::read_to_string(&path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!(
            "cannot read {}: {e}. Nothing was written.",
            path.display()
        )),
    }
}

/// One rule `init` makes `.gitignore` hold.
struct IgnoreRule {
    /// The line written where the rule is missing.
    line: &'static str,
    coverage: Coverage,
}

enum Coverage {
    /// The project itself must carry the literal rule, and it must work.
    Anchored,
    /// Any rule in the repository's ignore files can cover the path.
    Path {
        query: &'static str,
        spellings: &'static [&'static str],
    },
}

/// `/target`, where cargo builds, under `--rust`.
const TARGET_RULE: IgnoreRule = IgnoreRule {
    line: "/target",
    coverage: Coverage::Path {
        query: "target/",
        spellings: &["/target", "/target/", "target", "target/"],
    },
};

/// The machine-local instruction file, under the `claude` harness.
const LOCAL_DOCUMENT_RULE: IgnoreRule = IgnoreRule {
    line: LOCAL_AGENT_DOCUMENT,
    coverage: Coverage::Path {
        query: LOCAL_AGENT_DOCUMENT,
        spellings: &[LOCAL_AGENT_DOCUMENT, "/CLAUDE.local.md"],
    },
};

const WORKTREES_RULE: IgnoreRule = IgnoreRule {
    line: crate::model::foundation::WORKTREES_RULE,
    coverage: Coverage::Anchored,
};

/// Make `.gitignore` hold each of `rules`, writing what [`ignore_file_text`] gives: an existing
/// file keeps every line and gains the missing rules, and nothing is written where every rule is
/// covered already. Where there is a repository, git is asked whether its `.gitignore` files
/// cover each rule's path, the question the check asks of the local instruction file, so the
/// project `init` writes passes it whether or not the file was there, and on every clone.
fn write_ignore_rules(
    root: &Path,
    existing: Option<String>,
    rules: &[&IgnoreRule],
    in_repository: bool,
    log: &mut Vec<String>,
) -> Result<(), String> {
    let path = root.join(".gitignore");
    let covered = if in_repository {
        let answers: Result<Vec<bool>, String> = rules
            .iter()
            .map(|rule| {
                match rule.coverage {
                    Coverage::Anchored => crate::git::anchored_ignore_rule(root, rule.line),
                    Coverage::Path { query, .. } => crate::git::gitignore_files_cover(root, query),
                }
                .map_err(|e| e.to_string())
            })
            .collect();
        Some(answers?)
    } else {
        None
    };
    match ignore_file_text(existing.as_deref(), rules, covered.as_deref()) {
        Some(text) => {
            std::fs::write(&path, text)
                .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
            log.push("wrote    .gitignore".to_string());
        }
        None if existing.is_some() => log.push("kept     .gitignore".to_string()),
        None => {}
    }
    Ok(())
}

/// The text `.gitignore` takes so that it holds each of `rules`, or `None` where nothing is
/// missing. `existing` is the file as it stands, `None` where there is none. `covered` is git's
/// answer for each rule, in order, where there is a repository to ask, whether the repository's
/// `.gitignore` files cover its path; with none, a rule is covered by a line of `existing` that
/// holds the literal anchored line or, for a path, one of its usual spellings.
///
/// An existing file keeps every byte and gains the missing rules' lines under a line saying who
/// added them, as `cargo init` appends its own, per
/// `principle@a-tool-s-writes-lose-nothing-the-project-wrote`; a new one holds those lines alone.
fn ignore_file_text(
    existing: Option<&str>,
    rules: &[&IgnoreRule],
    covered: Option<&[bool]>,
) -> Option<String> {
    let missing: Vec<&str> = rules
        .iter()
        .enumerate()
        .filter(|(i, rule)| match covered {
            Some(answers) => !answers[*i],
            None => !existing.is_some_and(|text| {
                text.lines().any(|line| match rule.coverage {
                    Coverage::Anchored => line == rule.line,
                    Coverage::Path { spellings, .. } => spellings.contains(&line.trim_end()),
                })
            }),
        })
        .map(|(_, rule)| rule.line)
        .collect();
    if missing.is_empty() {
        return None;
    }
    let lines: String = missing.iter().map(|l| format!("{l}\n")).collect();
    Some(match existing {
        Some(text) => {
            let sep = if text.is_empty() || text.ends_with('\n') {
                ""
            } else {
                "\n"
            };
            format!("{text}{sep}\n# Added by klarch\n{lines}")
        }
        None => lines,
    })
}

/// Add a Component to the project `manifest` describes, as `klarch new-component` does.
///
/// `dir` is read relative to the working directory, and so is a relative `manifest.root()`.
///
/// It runs inside a located project and behind the writer gate, so over a model phases 1 to 3
/// find incomplete it refuses, per
/// `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`. Every refusal comes
/// before its first write and is `Err`, exit 2. It edits the manifest with `toml_edit`, which
/// keeps every byte it does not change, comments included, per
/// `design@create@component-manifest-edit`.
///
/// A failure after the manifest is written is no `Err`: it is printed to stderr, and the run
/// returns exit 1.
///
/// # Errors
///
/// A refusal, with nothing written, where:
///
/// - the project cannot be read, or the model is incomplete, as `check` would report it;
/// - the working directory cannot be read;
/// - `dir` is the root, lies outside it, in a `.git` directory, in the worktree pool or in the
///   installer's namespace;
/// - the manifest cannot be read, holds no `[project] components` array, or with `dir` added does
///   not parse or is refused;
/// - the destination of a document the new Component owes is a symlink, a directory where a file
///   is due, or under a file, or a file stands at the path of an index the run would generate.
///
/// A failure to write the manifest, the run's first write, is an `Err` too.
pub fn new_component(
    manifest: &Manifest,
    dir: &Path,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<ExitCode, String> {
    let model = crate::model::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    crate::model::foundation::complete_working_tree(manifest, &model)?;
    let cwd =
        std::env::current_dir().map_err(|e| format!("cannot read the working directory: {e}"))?;
    let root = manifest.root();
    // DIR is relative to the working directory, so it is compared with the root resolved against
    // it: a manifest loaded from a relative root would otherwise put every DIR outside it.
    let rel = component_path(&lexical(&cwd.join(root)), &lexical(&cwd.join(dir)))?;

    let path = root.join(MANIFEST_NAME);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let edited = with_component(&text, &rel)?;
    let parsed = manifest
        .reparse(&edited)
        .map_err(|e| format!("{MANIFEST_NAME} with `{rel}` added does not parse: {e}"))?;
    if let Some(what) = first_complaint(&parsed) {
        return Err(format!(
            "{MANIFEST_NAME} with `{rel}` added is refused: {what}. Nothing was written."
        ));
    }
    let wanted = |a: &Anchor| a.is_component && a.path == Path::new(&rel);
    let documents = owed_documents(&parsed, root, wanted)?;
    refuse_present_indexes(&parsed, root, wanted)?;

    std::fs::write(&path, &edited).map_err(|e| format!("cannot write {MANIFEST_NAME}: {e}"))?;
    // Printed once the documents are written, as `init` prints its own.
    let mut log = vec![format!(
        "wrote    {MANIFEST_NAME}, its components gaining `{rel}`"
    )];
    let written = write_documents(root, &documents, &mut log);
    for line in &log {
        outln!("{line}");
    }
    if let Err(e) = written {
        let _ = writeln!(std::io::stderr(), "error: {e}");
        return Ok(ExitCode::FAILURE);
    }
    // **A run over staged changes stops before the indexes, and says why.** The new Component is
    // no part of the staged tree, so the index of each of its registers differs between the two
    // trees, and the refusal of `--fix` that ends the run keeps such a file from a partial commit,
    // per `design@check@fix-refusal-mixed-state`. Its own message speaks of a partial commit the
    // user did not make; this line says what happened and which command finishes the run. It is
    // printed where the refusal compares the two trees, as `staged_changes_stop_the_fix` answers it: where no
    // staged tree is there to commit, the fix runs and writes the indexes.
    if crate::check::commands::staged_changes_stop_the_fix(root, checker, extensions) {
        outln!(
            "note: git's index holds staged changes, which the new Component is no part of, so the \
             run stops before the indexes of its registers, as `check --fix` does over a partial \
             commit: `{} index` writes them",
            parsed.command()
        );
    }
    finish(parsed, checker, extensions)
}

/// `text`, a manifest, with `rel` appended to `[project] components` and nothing else changed.
///
/// `toml_edit` writes the whole document back with `\n` line breaks and no byte-order mark, so
/// only the array's own text is taken from it, spliced over the array's span in `text`: every
/// byte outside the array is kept, line endings and a mark included. Inside the array, `\r\n` is
/// written where the array's text held one.
fn with_component(text: &str, rel: &str) -> Result<String, String> {
    let does_not_parse = |e: toml_edit::TomlError| format!("{MANIFEST_NAME} does not parse: {e}");
    let no_array = || format!("{MANIFEST_NAME} holds no `[project] components` array");
    let span = toml_edit::Document::parse(text)
        .map_err(does_not_parse)?
        .get("project")
        .and_then(|p| p.get("components"))
        .filter(|c| c.is_array())
        .and_then(toml_edit::Item::span)
        .ok_or_else(no_array)?;
    let mut doc: toml_edit::DocumentMut = text.parse().map_err(does_not_parse)?;
    let components = doc
        .get_mut("project")
        .and_then(|p| p.get_mut("components"))
        .and_then(|c| c.as_array_mut())
        .ok_or_else(no_array)?;
    append(components, rel);
    let mut array = toml_edit::Value::Array(components.clone());
    array.decor_mut().clear();
    let mut array = array.to_string();
    if text[span.clone()].contains("\r\n") {
        array = array.replace('\n', "\r\n");
    }
    Ok(format!(
        "{}{array}{}",
        &text[..span.start],
        &text[span.end..]
    ))
}

/// Push `rel` onto `components`, keeping the array's layout.
fn append(components: &mut toml_edit::Array, rel: &str) {
    // In an array written one element per line, the new element takes a line of its own at the
    // last element's indentation. What follows the last element, up to the last line break before
    // `]`, is its reason comment, or comment lines before `]`: it moves ahead of the new element,
    // after the comma, so every comment line stays byte for byte on its own line and a reason never
    // reads as the new element's. `push` alone writes `"a", "svc", # reason for a`. A last element
    // whose prefix holds no line break opens on the line of the element before it or of the
    // bracket, and that line's indentation, if any, is not taken: with a line break after the last
    // element, in its suffix or in the array's trailing part, as after its reason, the new element
    // takes the next line, unindented. With no line break in either, as in an array on one line,
    // `push` keeps the layout as it is, a trailing comma and the space before `]` included. An
    // empty array takes `push` alone.
    let Some(last_value) = components.iter().last() else {
        components.push(rel);
        return;
    };
    let indent = last_value
        .decor()
        .prefix()
        .and_then(|p| p.as_str())
        .and_then(|prefix| prefix.rfind('\n').map(|at| prefix[at + 1..].to_string()));
    let breaks_after = last_value
        .decor()
        .suffix()
        .and_then(|s| s.as_str())
        .is_some_and(|s| s.contains('\n'))
        || components
            .trailing()
            .as_str()
            .is_some_and(|t| t.contains('\n'));
    let indent = match indent {
        Some(indent) => indent,
        None if breaks_after => String::new(),
        None => {
            components.push(rel);
            return;
        }
    };
    let last = components.len() - 1;
    let decor = components
        .get_mut(last)
        .expect("the array holds its last element")
        .decor_mut();
    let suffix = decor
        .suffix()
        .and_then(|s| s.as_str())
        .unwrap_or("")
        .to_string();
    decor.set_suffix("");
    let tail = format!("{suffix}{}", components.trailing().as_str().unwrap_or(""));
    let (comments, closing) = match tail.rfind('\n') {
        Some(at) => (&tail[..=at], &tail[at + 1..]),
        None => ("\n", tail.as_str()),
    };
    let mut value = toml_edit::Value::from(rel);
    value.decor_mut().set_prefix(format!("{comments}{indent}"));
    components.push_formatted(value);
    components.set_trailing(if tail.contains('\n') {
        format!("\n{closing}")
    } else {
        closing.to_string()
    });
}

/// Whether `rel`, a project-relative path with `/` separators, lies at or under `target`, which
/// the rule `/target` that `init --rust` writes ignores.
fn under_target(rel: &str) -> bool {
    rel.split('/').next() == Some("target")
}

/// `path` relative to `root`, with `/` separators, as a manifest lists a Component; `Err` where it
/// is the root itself, lies outside it, or lies where no Component can live, per
/// `design@create@component-command`: in a repository's
/// `.git` directory, in the ignored pool, or in the installer's namespace, whose
/// files the install deletes.
fn component_path(root: &Path, path: &Path) -> Result<String, String> {
    let rel = project_relative(root, path)?;
    if rel.split('/').any(|part| part == ".git") {
        return Err(format!(
            "`{rel}` lies in a git directory, which no walk reads"
        ));
    }
    // During init the rule that would hide the Component may still be unwritten.
    let pool = WORKTREES_RULE.line.trim_matches('/');
    if Path::new(&rel).starts_with(pool) {
        return Err(format!(
            "the Component `{rel}` lies at or under `{pool}`, which the project ignores for its \
             worktrees. Choose another directory. Nothing was written."
        ));
    }
    // The namespace is judged over files, so the README the Component would hold is asked.
    if crate::model::declared::owned_path(&Path::new(&rel).join("README.md")) {
        return Err(format!(
            "`{rel}` lies in the installer's namespace, whose files every install deletes"
        ));
    }
    Ok(rel)
}

/// `path` relative to `root`, with `/` separators; `Err` where it is the root itself or lies
/// outside it.
fn project_relative(root: &Path, path: &Path) -> Result<String, String> {
    let rel = path.strip_prefix(root).map_err(|_| {
        format!(
            "{} is outside the project at {}",
            path.display(),
            root.display()
        )
    })?;
    if rel.as_os_str().is_empty() {
        return Err(format!(
            "{} is the project's root, which is a Component already",
            path.display()
        ));
    }
    let parts: Vec<&str> = rel
        .components()
        .map(|c| {
            c.as_os_str()
                .to_str()
                .ok_or("a Component's path is not UTF-8")
        })
        .collect::<Result<_, _>>()?;
    Ok(parts.join("/"))
}

/// Whether `init` runs `git init` at `root`, or `Err` where its rule refuses.
///
/// Inside a worktree no repository is created unless `--vcs git` asks: a project in a
/// subdirectory of a repository is legal. Outside every worktree a new or empty directory gets
/// one, as `cargo init` gives one. A directory there that already holds files is refused unless
/// `--vcs` decides, since an accidental run would leave its files untracked beside the new ones,
/// where a `git clean` deletes both. The rule and its argument are `design@create@init-runs-git-init`.
fn git_rule(root: &Path, vcs: Option<Vcs>) -> Result<bool, String> {
    let existing = root
        .ancestors()
        .find(|dir| dir.is_dir())
        .ok_or_else(|| format!("no directory at or above {} exists", root.display()))?;
    // Asked whatever `--vcs` says: the check the run ends with reads the tree through git, so a
    // git that cannot answer refuses the run before its first write.
    let inside = crate::git::inside_work_tree(existing).map_err(|e| e.to_string())?;
    match vcs {
        // A repository's root already holds one, and `git init` there would only re-initialise it.
        Some(Vcs::Git) => return Ok(!root.join(".git").exists()),
        Some(Vcs::None) => return Ok(false),
        None => {}
    }
    if inside {
        return Ok(false);
    }
    let holds_files = root.is_dir()
        && std::fs::read_dir(root)
            .map_err(|e| format!("cannot read {}: {e}", root.display()))?
            .next()
            .is_some();
    if holds_files {
        return Err(format!(
            "{} is outside every git repository and already holds files: `git init` there \
             would leave them untracked beside the project's. Pass --vcs git to create the \
             repository anyway, or --vcs none to create none",
            root.display()
        ));
    }
    Ok(true)
}

/// `Err` where PATH or a Component's directory lies in a worktree and git ignores it: the walk
/// is git's listing, so the check would report every file written there missing, with no repair
/// but the ignore rule. A repository `init` creates holds no rule yet, so the caller asks only
/// where it creates none.
fn refuse_ignored(root: &Path, components: &[String]) -> Result<(), String> {
    let existing = root
        .ancestors()
        .find(|dir| dir.is_dir())
        .ok_or_else(|| format!("no directory at or above {} exists", root.display()))?;
    if !crate::git::inside_work_tree(existing).map_err(|e| e.to_string())? {
        return Ok(());
    }
    let from_existing = |dir: &Path| -> String {
        let rel = dir.strip_prefix(existing).unwrap_or(dir);
        if rel.as_os_str().is_empty() {
            ".".to_string()
        } else {
            format!("{}/", rel.display())
        }
    };
    let dirs = std::iter::once(root.to_path_buf()).chain(components.iter().map(|c| root.join(c)));
    for dir in dirs {
        if crate::git::ignores(existing, &from_existing(&dir)).map_err(|e| e.to_string())? {
            return Err(format!(
                "git ignores {}, so the check would read none of the files written there: \
                 remove the ignore rule, or choose another place. Nothing was written.",
                dir.display()
            ));
        }
    }
    Ok(())
}

/// The manifest `init` writes: the setup skill's smallest one, named, pinned, and listing the
/// Components it creates, each a project-relative path with `/` separators.
fn manifest_text(name: &str, command: Option<&str>, components: &[String]) -> String {
    let command = command
        .map(|c| format!("command = {}\n", toml_string(c)))
        .unwrap_or_default();
    let components = components
        .iter()
        .map(|c| toml_string(c))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "[project]\n\
         name = {}\n\
         checker-version = {}\n\
         {command}\
         components = [{components}]\n\
         \n\
         [walk]\n\
         skip-dirs = []\n\
         skip-files = []\n\
         exclude = []\n",
        toml_string(name),
        toml_string(crate::check::CHECKER_VERSION),
    )
}

/// A TOML basic string holding `text`.
fn toml_string(text: &str) -> String {
    toml::Value::String(text.to_string()).to_string()
}

/// `path` with every `.` and `..` folded away, without asking the filesystem, which may not hold
/// it yet.
fn lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The claims of the choice of the missing rules, where there is no repository to ask: each
    /// usual spelling of a rule, on a line of its own, covers it, and a rule no line covers is
    /// appended under the header, after the existing text and a newline it lacks; an absent file
    /// gains every rule, alone. Mutations checked: `"/CLAUDE.local.md"` dropped from
    /// `LOCAL_DOCUMENT_RULE`'s spellings; `"target/"` dropped from `TARGET_RULE`'s; the header
    /// dropped from the appended text; the separator made `""`; each caught.
    #[test]
    fn without_a_repository_a_usual_spelling_covers_a_rule() {
        let both = [&TARGET_RULE, &LOCAL_DOCUMENT_RULE];
        for target in ["/target", "/target/", "target", "target/"] {
            for local in ["CLAUDE.local.md", "/CLAUDE.local.md"] {
                let text = format!("{target}\n{local}  \n");
                assert_eq!(ignore_file_text(Some(&text), &both, None), None, "{text}");
            }
            assert_eq!(
                ignore_file_text(Some(target), &both, None).as_deref(),
                Some(format!("{target}\n\n# Added by klarch\nCLAUDE.local.md\n").as_str())
            );
        }
        assert_eq!(
            ignore_file_text(Some("/CLAUDE.local.md\n"), &both, None).as_deref(),
            Some("/CLAUDE.local.md\n\n# Added by klarch\n/target\n")
        );
        assert_eq!(
            ignore_file_text(Some("!target\n"), &both, None).as_deref(),
            Some("!target\n\n# Added by klarch\n/target\nCLAUDE.local.md\n")
        );
        assert_eq!(
            ignore_file_text(None, &both, None).as_deref(),
            Some("/target\nCLAUDE.local.md\n")
        );
    }

    /// The claims of the choice where there is a repository: git's answer alone decides, so an
    /// absent file gets nothing where the repository's `.gitignore` files cover every rule, and
    /// only the rules they miss otherwise, and an existing file is kept or gains what git says it
    /// misses, whatever lines it holds. Mutation checked: an absent file taken as missing every
    /// rule, `!answers[*i]` made `existing.is_none() || !answers[*i]`; caught.
    #[test]
    fn with_a_repository_git_s_answer_decides() {
        let both = [&TARGET_RULE, &LOCAL_DOCUMENT_RULE];
        assert_eq!(ignore_file_text(None, &both, Some(&[true, true])), None);
        assert_eq!(
            ignore_file_text(None, &both, Some(&[true, false])).as_deref(),
            Some("CLAUDE.local.md\n")
        );
        assert_eq!(
            ignore_file_text(Some("x\n"), &both, Some(&[true, true])),
            None
        );
        assert_eq!(
            ignore_file_text(
                Some("/target\nCLAUDE.local.md\n"),
                &both,
                Some(&[false, true])
            )
            .as_deref(),
            Some("/target\nCLAUDE.local.md\n\n# Added by klarch\n/target\n")
        );
    }

    /// The claim: a path is under `target` by its first segment alone. Mutation checked:
    /// `rel.starts_with("target")` accepts `targets`, and `rel == "target"` misses `target/sub`.
    #[test]
    fn under_target_is_the_first_segment() {
        assert!(under_target("target"));
        assert!(under_target("target/sub"));
        assert!(!under_target("targets"));
        assert!(!under_target("sub/target"));
    }

    /// The claim: a name is refused by its form alone when it begins with the installer's
    /// namespace, when a reference cannot spell it, or when the tool reserves it; the namespace
    /// without its hyphen, a name of a kind and an ordinary name pass. Mutations checked in
    /// `check_name`: each of its three tests negated, `is_reserved_anchor` asked for `"plans"` in
    /// place of the name, and the prefix test narrowed to a name longer than the prefix; each
    /// caught.
    #[test]
    fn a_name_is_refused_by_its_form() {
        for name in ["knowledge-architect", "design", "my-project", "a.b_c"] {
            assert_eq!(check_name(name), Ok(()), "{name}");
        }
        for name in [
            "knowledge-architect-",
            "knowledge-architect-x",
            "*",
            "Bad Name",
            "a/b",
            "",
            "plans",
            "elsewhere",
        ] {
            assert!(check_name(name).is_err(), "{name}");
        }
    }

    /// The manifest `with_component` writes from one whose `[project] components` is `array`.
    fn appended(array: &str, rel: &str) -> String {
        let text = format!("[project]\r\nname = \"p\"\r\ncomponents = {array}\r\n");
        let written = with_component(&text, rel).expect("the array is edited");
        let (head, rest) = written.split_at("[project]\r\nname = \"p\"\r\ncomponents = ".len());
        assert_eq!(
            head,
            &text[..head.len()],
            "the bytes before the array are kept"
        );
        rest.strip_suffix("\r\n")
            .expect("the bytes after the array are kept")
            .to_string()
    }

    /// The claim: inside an array written with `\r\n` line breaks, the new element's line takes
    /// `\r\n` too, where `toml_edit` writes `\n`. Mutation checked in `with_component`: the
    /// `replace('\n', "\r\n")` under `contains("\r\n")` removed; caught.
    #[test]
    fn a_crlf_array_gains_a_crlf_line() {
        assert_eq!(
            appended("[\r\n    \"a\",\r\n]", "b"),
            "[\r\n    \"a\",\r\n    \"b\",\r\n]"
        );
    }

    /// The claim: in an array written one element per line whose last element shares its line
    /// with the closing bracket, the new element takes a line of its own, and the bracket closes
    /// it. Mutation checked in `append`: `None => ("\n", tail.as_str()),` made
    /// `None => ("", tail.as_str()),`; caught.
    #[test]
    fn an_element_on_the_closing_bracket_s_line_is_followed_on_a_line_of_its_own() {
        assert_eq!(
            appended("[\n    \"a\",\n    \"b\"]", "c"),
            "[\n    \"a\",\n    \"b\",\n    \"c\"]"
        );
    }

    /// The claim: a reason after the last element of an array that opens on its bracket's line
    /// stays that element's, with or without its comma: the new element takes the next line, so
    /// the comment never reads as its own, and the array's trailing comma is kept where it held one.
    /// An array with no line break after its last element stays on one line. Mutation checked in
    /// `append`: the trailing part's `.is_some_and(|t| t.contains('\n'));` made
    /// `.is_some_and(|t| !t.is_empty());`; caught, by the row `["a", ]`.
    #[test]
    fn a_reason_after_the_last_element_of_a_one_line_array_stays_its_element_s() {
        assert_eq!(
            appended("[\"a\", \"b\", # why b\n]", "c"),
            "[\"a\", \"b\", # why b\n\"c\",\n]"
        );
        assert_eq!(
            appended("[\"a\", \"b\" # why b\n]", "c"),
            "[\"a\", \"b\", # why b\n\"c\"\n]"
        );
        // With no line break after the last element, the array stays on one line, a trailing
        // part that holds no line break included.
        assert_eq!(appended("[\"a\", \"b\"]", "c"), "[\"a\", \"b\", \"c\"]");
        assert_eq!(appended("[\"a\", ]", "c"), "[\"a\", \"c\", ]");
        assert_eq!(appended("[]", "c"), "[\"c\"]");
    }

    /// The claim: `.` and `..` fold away without the filesystem.
    #[test]
    fn lexical_folds_dots() {
        assert_eq!(lexical(Path::new("/a/./b/../c")), PathBuf::from("/a/c"));
    }
}
