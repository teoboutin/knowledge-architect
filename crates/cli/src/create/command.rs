//! The command that creates a project, `init`.
//!
//! **It writes where no project exists yet**, so it runs before a binary locates a project and before the
//! version refusal, which read a manifest it is about to write. Every binary that dispatches
//! it hands it here first, per `design@cli@a-manifest-above-the-work-tree-is-another-repository-s`.
//! Every refusal comes before the first write and exits 2, per
//! `design@cli@init-asks-no-confirmation`. Once it has written, a failure exits 1. A stdout closed
//! early still exits 2, as in every command, once everything is written.

use std::path::{Component, Path, PathBuf};
// Stderr is written with `writeln!`, its error ignored, per
// `design@knowledge-architect@output-nobody-reads`.
use std::io::Write as _;
use std::process::ExitCode;

use super::output::outln;
use crate::check::commands::{CheckMode, Library};
use crate::check::extension::Extension;
use crate::cli::Vcs;
use knowledge_architect_model::declared::Shape;
use knowledge_architect_model::table::{Anchor, Anchors};
use knowledge_architect_model::Manifest;
use knowledge_architect_model::{slashed, Judged, RenderContext, MANIFEST_NAME};

/// What `init` creates.
#[derive(Clone, Debug)]
pub(crate) struct InitOptions {
    /// The project's directory, created when it does not exist.
    pub path: PathBuf,
    /// The project's name. `None` is the basename of `path`.
    pub name: Option<String>,
    /// The Components to add, as `new-component` adds one: each directory, relative to `path`,
    /// paired with its description, one non-blank line.
    pub components: Vec<(PathBuf, String)>,
    /// Also write the maintenance crate of a Rust project, and declare `cargo klarch` as the
    /// project's command.
    pub rust: bool,
    /// Whether to run `git init`. `None` runs it outside every git worktree, and refuses a directory
    /// there that already holds files.
    pub vcs: Option<Vcs>,
}

/// Refuse a project name by its form alone, as [`init`] refuses it, whether given in
/// [`InitOptions::name`] or taken from the basename of the path: a name a reference cannot spell as an anchor, and
/// a word the tool reserves. `Err` names the name. A binary's declaration of `--name` calls it
/// while parsing, per `design@knowledge-architect@a-value-alone-is-checked-while-parsing`. The name
/// `knowledge-architect` itself is accepted. A name that is the name of a kind passes here and is refused by [`init`], by the parse
/// of the manifest it would write, since the kinds are the manifest's registers.
///
/// # Errors
///
/// An `Err` naming the name and asking for another `--name`, where the name holds a character an anchor cannot spell, or is a word the tool
/// reserves.
pub(crate) fn check_name(name: &str) -> Result<(), String> {
    // The project's name is its root's anchor, so the manifest's parse refuses the two names
    // below, with the same rules; they are asked here so that the declaration can refuse them.
    if !knowledge_architect_model::table::is_anchor_name(name) {
        return Err(format!(
            "the project name `{name}` cannot be spelled in a reference: name it in letters, \
             digits, `.`, `-` and `_`. Pass another --name"
        ));
    }
    if knowledge_architect_model::table::is_reserved_anchor(name) {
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
///   worktree pool or private project storage, or at or under `target`, or its description is
///   blank or spans lines;
/// - where no repository is created, git ignores the path, a Component's directory or a file the
///   run would write;
/// - under `rust`, a `Cargo.toml` stands at or above the path, or a file `rust` writes already
///   exists or cannot be written;
/// - the `.gitignore` is a symlink, a directory or text that is not UTF-8;
/// - the tree holds another copy of a library the binary links;
/// - `GIT_INDEX_FILE` is set;
/// - the git rule refuses: outside every worktree, a directory that already holds files, unless
///   `vcs` decides;
/// - a destination cannot be written, or two destinations overlap;
/// - git cannot answer whether the path lies in a worktree, or what it ignores.
pub(crate) fn init(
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
            "{} already holds {MANIFEST_NAME}: `init` creates a project, and this is one. To add a \
             component, use `new-component`",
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
    for kind in knowledge_architect_model::table::DeclarationKind::ALL {
        let path = root.join(kind.path());
        if std::fs::symlink_metadata(&path).is_ok() {
            return Err(format!("{} is reserved for a generated reading copy. Preserve any authored content and move it aside before initialising.", path.display()));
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
        .map(|(dir, description)| {
            let rel = component_path(&root, &lexical(&root.join(dir)))?;
            check_description(&rel, description)?;
            Ok((rel, description.clone()))
        })
        .collect::<Result<Vec<_>, String>>()?;
    // The rule `/target` this run may write would hide such a Component from the check, and git
    // cannot say so yet.
    if let Some((ignored, _)) = components.iter().find(|(rel, _)| under_target(rel)) {
        return Err(format!(
            "the Component `{ignored}` lies at or under `target`, which `init` makes `.gitignore` \
             ignore, so the check would read none of its files: choose another directory. \
             Nothing was written."
        ));
    }
    if args.rust {
        // the Rust scaffold writes a workspace of its own. Under a directory holding a Cargo.toml, cargo
        // would read that manifest as an enclosing workspace, and a `members` glob covering PATH
        // breaks it with two workspace roots; adding the maintenance crate to an existing
        // workspace or package is a design of its own, per `design@cli@rust-scaffold`.
        if let Some(cargo) = root
            .ancestors()
            .map(|dir| dir.join("Cargo.toml"))
            .find(|path| path.exists())
        {
            return Err(format!(
                "{} exists: the Rust scaffold writes a Cargo workspace of its own, and adding the \
                 maintenance crate to an existing workspace or package is left to the project. \
                 Use `init --docs-only` and follow the handbook setup reference. If an `init` that \
                 was stopped left this file, remove what it wrote and run this again. \
                 Nothing was written.",
                cargo.display()
            ));
        }
        components.push((XTASK_DIR.to_string(), XTASK_DESCRIPTION.to_string()));
    }
    let command = args.rust.then_some("cargo klarch");
    // The base is not known before Git has been asked, which comes after the refusals on names.
    let described = |base: &str| {
        let manifest = manifest_text(&name, command, &components, base);
        let parsed = Manifest::parse(&root, &manifest)
            .map_err(|e| format!("the manifest `init` would write does not parse: {e}"))?;
        Ok::<_, String>((manifest, parsed))
    };
    let (_, parsed) = described("main")?;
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
    let dirs: Vec<String> = components.iter().map(|(rel, _)| rel.clone()).collect();
    let repository = if run_git {
        None
    } else {
        refuse_ignored(&root, &dirs)?
    };
    // A new repository starts on `main`.
    let base = match repository {
        Some(existing) => integration_branch(existing)?,
        None => "main".to_string(),
    };
    let (manifest, parsed) = described(&base)?;
    let mut documents = owed_documents(&parsed, &root, |_| true)?;
    if args.rust {
        // The scaffold's own README, in place of the one that asks a contributor to write it.
        let files = rust_files(&root, &name)?;
        documents.retain(|doc| !files.iter().any(|file| file.rel == doc.rel));
        documents.extend(files);
    }
    refuse_unwritable(&root, &root.join("AGENTS.md"))?;
    let edition = super::setup::initial(&parsed, repository, |path| {
        path == Path::new(MANIFEST_NAME) || documents.iter().any(|doc| doc.rel.starts_with(path))
    })?;
    for (component, _) in &components {
        refuse_handbook_directory(component)?;
    }
    let rules = [&TARGET_RULE, &LOCAL_DOCUMENT_RULE, &WORKTREES_RULE];
    let ignore = read_gitignore(&root)?;
    let mut destinations: Vec<PathBuf> = documents.iter().map(|d| d.rel.clone()).collect();
    destinations.push(PathBuf::from(MANIFEST_NAME));
    destinations.push(PathBuf::from(".gitignore"));
    destinations.extend(edition.iter().map(|edit| edit.path.clone()));
    // Written after the project exists, by the check and by the first build.
    destinations.extend(
        knowledge_architect_model::table::DeclarationKind::ALL
            .map(|kind| PathBuf::from(kind.path())),
    );
    if args.rust {
        destinations.push(PathBuf::from("Cargo.lock"));
    }
    refuse_overlaps(&destinations)?;
    if let Some(existing) = repository {
        if let Some(rel) = ignored_destination(&root, existing, &destinations)? {
            return Err(format!("{} Nothing was written.", ignored_file(&rel)));
        }
    }
    let imported = root.join("AGENTS.md").is_file();
    let hiding = hiding_agents(&root);
    let enclosing = root
        .ancestors()
        .skip(1)
        .find(|dir| dir.join(MANIFEST_NAME).is_file())
        .map(Path::to_path_buf);

    // The writes. Once the first is made, a failure exits 1: exit 2 promises an untouched tree,
    // per `design@cli@init-asks-no-confirmation`. Their lines are printed by `finish`, once
    // everything is written, since a stdout closed early ends the process with 2, as in every
    // command, per `design@cli@exit-code-ladder`.
    // The manifest makes the directory a project. With it written first, an interrupted run left
    // a project that passed the check with files missing. AGENTS.md comes after it, being the one
    // file of the project's own that is replaced. Until the manifest stands, every line of the
    // log that says `wrote` names a new file, so the advice to remove them loses nothing.
    let mut log = vec![format!(
        "creating a knowledge-architect project `{name}` in {}",
        root.display()
    )];
    let mut is_project = false;
    let written = (|| -> Result<(), String> {
        std::fs::create_dir_all(&root)
            .map_err(|e| format!("cannot create {}: {e}", root.display()))?;
        if run_git {
            knowledge_architect_git::init_repository(&root).map_err(|e| e.to_string())?;
            log.push("created  a git repository on main (no commits yet)".to_string());
        }
        if run_git {
            // A repository of its own is judged by the ignore files already in PATH, which git
            // could not be asked about before it existed.
            let dirs = dirs.iter().map(|dir| PathBuf::from(format!("{dir}/")));
            let all: Vec<PathBuf> = dirs.chain(destinations.iter().cloned()).collect();
            if let Some(rel) = ignored_destination(&root, &root, &all)? {
                return Err(format!(
                    "{} The repository was created and nothing else was written.",
                    ignored_file(&rel)
                ));
            }
        }
        let (entry, pages): (Vec<_>, Vec<_>) = edition
            .iter()
            .partition(|edit| edit.path == Path::new("AGENTS.md"));
        let apply = |edit: &super::setup::Edit, log: &mut Vec<String>| {
            super::setup::apply_edit(&root, edit)
                .map_err(|e| format!("cannot write {}: {e}", slashed(&edit.path)))?;
            log.push(format!("wrote    {}", slashed(&edit.path)));
            Ok::<(), String>(())
        };
        for edit in pages {
            apply(edit, &mut log)?;
        }
        write_documents(&root, &documents, &mut log)?;
        let in_repository = run_git
            || knowledge_architect_git::inside_work_tree(&root).map_err(|e| e.to_string())?;
        write_ignore_rules(&root, ignore, &rules, in_repository, &mut log)?;
        create_new(&root.join(MANIFEST_NAME), &manifest)?
            .then_some(())
            .ok_or_else(|| {
                format!("{MANIFEST_NAME} appeared during the run: it is left as found")
            })?;
        log.push(format!("wrote    {MANIFEST_NAME}"));
        is_project = true;
        for edit in entry {
            apply(edit, &mut log)?;
        }
        Ok(())
    })();
    if let Some(outer) = enclosing {
        log.push(format!(
            "note: the project at {} walks this one too, unless its [walk] exclude names it",
            outer.display()
        ));
    }
    if let Err(e) = written {
        print_lines(&log);
        let next = if is_project {
            format!(
                "The project exists and lacks only the new AGENTS.md. The text of an earlier one is \
                 in .knowledge-architect/handbook-src/introduction.md. Repair the cause and run \
                 `{} check --fix`.",
                command.unwrap_or("klarch")
            )
        } else {
            format!(
                "This is no project yet, since {MANIFEST_NAME} was not written. Repair the cause, \
                 remove the files listed above as `wrote`, and run `init` again. Leave the others, \
                 which are yours."
            )
        };
        let _ = writeln!(std::io::stderr(), "error: {e}\n{next}");
        return Ok(ExitCode::FAILURE);
    }
    let manifest = match Manifest::load(&root) {
        Ok(manifest) => manifest,
        Err(e) => {
            print_lines(&log);
            let _ = writeln!(std::io::stderr(), "error: {e}");
            return Ok(ExitCode::FAILURE);
        }
    };
    let command = manifest.command().to_string();
    let code = finish(manifest, &log, checker, extensions)?;
    // Last, so that the report of the check does not push them out of sight.
    outln!("\n{}", next_steps(&command, args.rust, imported, &base));
    if let Some(note) = hiding {
        outln!("\n{note}");
    }
    Ok(code)
}

/// What a person or an agent does with a new project. `imported` says that the project had an
/// AGENTS.md, whose text the run moved.
///
/// `base` is the branch that work comes together on, as the manifest declares it.
fn next_steps(command: &str, rust: bool, imported: bool, base: &str) -> String {
    let import = if imported {
        " Your earlier AGENTS.md is now introduction.md beside it, which directs the main session. \
         Move what every agent needs to project.md."
    } else {
        ""
    };
    let verify = if rust {
        "Run `cargo x gates`, the checks a change has to pass. They need that commit."
    } else {
        "Say in project.md how contributors verify a change. `--docs-only` sets up no gates."
    };
    let lock = if rust { ", Cargo.lock included" } else { "" };
    let branch = if base == "main" {
        String::new()
    } else {
        format!(
            "\nYour work seems to come together on `{base}`, so the manifest declares it as `base`. \
             If another branch is meant, change it there and run `{command} generate`."
        )
    };
    format!(
        "Next:\n\
         1. Describe who uses this project and what it helps them do in \
         .knowledge-architect/handbook-src/project.md.{import}\n\
         2. Run `{command} generate` from the project root and read the opening of AGENTS.md.\n\
         3. Commit everything{lock}. A feature worktree starts from a commit.\n\
         4. {verify}\n\
         .knowledge-architect/handbook/references/setup.md continues from here.{branch}"
    )
}

/// The branch that work comes together on in an existing repository, for the manifest to declare
/// as `base`: the default branch of `origin` where a clone knows it, or else `main` or `master`,
/// here or on `origin`, or else the current branch. A branch that exists only on the remote keeps
/// its `origin/`. A current branch whose name would need quoting in a command the handbook prints
/// gives `main`.
fn integration_branch(root: &Path) -> Result<String, String> {
    let exists = |full: &str| {
        knowledge_architect_git::list_refs(root, full)
            .map(|refs| refs.iter().any(|found| found.name == full))
            .map_err(|e| e.to_string())
    };
    // Git answers with an error where `origin/HEAD` is not recorded, which is ordinary.
    let default = knowledge_architect_git::full_ref_name(root, "refs/remotes/origin/HEAD")
        .ok()
        .flatten()
        .and_then(|full| {
            full.strip_prefix("refs/remotes/origin/")
                .map(str::to_string)
        });
    let usual = ["main".to_string(), "master".to_string()];
    for name in default.iter().chain(&usual) {
        if exists(&format!("refs/heads/{name}"))? {
            return Ok(name.clone());
        }
        if Some(name) == default.as_ref() {
            return Ok(format!("origin/{name}"));
        }
    }
    // Some clones do not record `origin/HEAD`. Their own feature branch would be compared with itself.
    for name in &usual {
        if exists(&format!("refs/remotes/origin/{name}"))? {
            return Ok(format!("origin/{name}"));
        }
    }
    let current = knowledge_architect_git::current_branch(root).map_err(|e| e.to_string())?;
    Ok(current
        .as_deref()
        .and_then(|full| full.strip_prefix("refs/heads/"))
        .filter(|name| {
            name.chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_./#+@,=".contains(c))
        })
        .unwrap_or("main")
        .to_string())
}

/// The note for a project whose AGENTS.md Claude Code would not read, because of a file of its
/// own in the project or above it, per `grounding@harnesses@agents-file-hidden`. A file of the
/// project that imports AGENTS.md hides nothing.
fn hiding_agents(root: &Path) -> Option<String> {
    let names = ["CLAUDE.md", "CLAUDE.local.md", ".claude/CLAUDE.md"];
    for name in names {
        let path = root.join(name);
        if std::fs::read_link(&path).is_ok_and(|to| to == Path::new("AGENTS.md")) {
            return Some(format!(
                "note: {name} is a link to AGENTS.md, which Claude Code reads by itself. Remove the \
                 link, since the check reads no file through one."
            ));
        }
        // As a word of its own. In backticks it is no import.
        let import = if name.starts_with(".claude/") {
            "@../AGENTS.md"
        } else {
            "@AGENTS.md"
        };
        let imports = std::fs::read_to_string(&path)
            .is_ok_and(|text| text.split_whitespace().any(|word| word == import));
        if path.is_file() && !imports {
            return Some(format!(
                "note: Claude Code reads {name} instead of AGENTS.md, so its sessions start without \
                 this handbook. Move what {name} says to .knowledge-architect/handbook-src/ and \
                 remove it, or add a line `{import}` to it."
            ));
        }
    }
    // The user's own file under their home reaches every session and hides nothing.
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
    let personal = home.map(|home| Path::new(&home).join(".claude/CLAUDE.md"));
    let above = root
        .ancestors()
        .skip(1)
        .flat_map(|dir| names.map(|name| dir.join(name)))
        .find(|path| path.is_file() && Some(path) != personal.as_ref())?;
    Some(format!(
        "note: {} keeps Claude Code from reading AGENTS.md here, so its sessions start without this \
         handbook. Other projects may use that file. A CLAUDE.md in this project holding the line \
         `@AGENTS.md` brings AGENTS.md back.",
        above.display()
    ))
}

/// The last part of a run that wrote: the generated files, through the code
/// `check --fix` runs, then the check, whose verdict is the run's.
///
/// `log` says what the run wrote before. It is printed only once the generated files are written
/// too, since a reader that has gone away ends the process at the first line, and would leave the
/// project out of date.
///
/// Outside every worktree the walk cannot run, per `design@git@failed-git-is-an-error`, so
/// nothing more is done: the run said what it wrote, and says what comes next.
fn finish(
    mut manifest: Manifest,
    log: &[String],
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<ExitCode, String> {
    // The manifest was parsed from the text this run wrote, so no extension has resolved it yet:
    // each `resolve` runs before the walk, as the doc of `Extension::resolve` promises, so a file an
    // extension generates is outside the walk and a table it refuses is the check's phase 1.
    crate::check::extension::configure(&mut manifest, extensions);
    let manifest = &manifest;
    let checked = match knowledge_architect_git::inside_work_tree(manifest.root()) {
        Ok(true) => {
            crate::check::commands::check(manifest, CheckMode::Fix, checker, extensions).map(Some)
        }
        Ok(false) => Ok(None),
        Err(e) => Err(format!("the check cannot run: {e}")),
    };
    print_lines(log);
    match checked {
        Ok(None) => {
            outln!(
                "not inside a git repository: run `git init`, then `{} check --fix`, to write the \
                 generated files and run the check",
                manifest.command()
            );
            Ok(ExitCode::SUCCESS)
        }
        // A 2 from `--fix` means it wrote nothing, which is not true of this run.
        Ok(Some(outcome)) => match crate::check::commands::render(&outcome.into()) {
            code if code == ExitCode::from(2) => Ok(ExitCode::FAILURE),
            code => Ok(code),
        },
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "error: {e}");
            Ok(ExitCode::FAILURE)
        }
    }
}

fn print_lines(lines: &[String]) {
    for line in lines {
        outln!("{line}");
    }
}

/// One hand-written document a Component or a register home owes, and what `init` does with it.
struct Document {
    /// Project-relative.
    rel: PathBuf,
    text: String,
    /// The project-relative path of the document already there, in this shape or in the other
    /// shape of its heading register, which is left as it is.
    kept: Option<PathBuf>,
}

/// Every document the anchors `wanted` admits owe under `manifest`, of the Components and the
/// register homes, the directory of working documents among them, each judged against the
/// filesystem before anything is written.
///
/// The list is not written down here, per `design@cli@init-command`: it is the required
/// documents and the heading register homes the check asks for, from
/// [`COMPONENT_DOCUMENTS`](knowledge_architect_model::declared::COMPONENT_DOCUMENTS) and [`Anchors::of`]. So a register declared, or a document a
/// Component comes to owe, reaches this with no edit.
///
/// **A register of files, directories or working documents owes nothing until its first entry.**
/// Its directory may be absent and its introduction is optional, so no placeholder is written and
/// none of its directories is created. No working document is written either: the listing is empty,
/// so no working document exists, and a working document is the owner's to start.
///
/// **One destination is owed once.** A heading register kept at its carrier's own path has its
/// home at the carrier's: the first text owed there is written, and a second would make the run
/// refuse two writes of one file, which no declaration the check accepts should cost.
///
/// `Err` refuses the run: a destination that is a symlink, a directory where a file is due, or
/// under a file.
fn owed_documents(
    manifest: &Manifest,
    root: &Path,
    wanted: impl Fn(&Anchor) -> bool,
) -> Result<Vec<Document>, String> {
    let anchors = Anchors::of(manifest, &[] as &[PathBuf]);
    let mut out = Vec::new();
    for anchor in anchors.all().iter().filter(|a| wanted(a)) {
        if anchor.is_component {
            for name in knowledge_architect_model::declared::COMPONENT_DOCUMENTS {
                let text = format!(
                    "# {}\n\nWhat {} is for, and how to use it: not written yet.\n",
                    anchor.name, anchor.name
                );
                out.push((anchor.path.join(name), text, None));
            }
        }
    }
    for (anchor, register, home) in anchors
        .instances()
        .into_iter()
        .filter(|(a, _, _)| wanted(a))
    {
        let text = home_text(&register.name, &anchor.name);
        match register.shape {
            // A directory already there is the directory shape: its README is written where
            // missing, and the single file never, which would make a second home beside it.
            Shape::Subject if register.built_in => out.push((home.readme, text, Some(home.file))),
            Shape::Heading if root.join(&home.dir).is_dir() => {
                out.push((home.readme, text, Some(home.file)));
            }
            Shape::Heading => out.push((home.file, text, Some(home.readme))),
            // An empty register of files, directories or working documents needs no directory and
            // no introduction; an item lives inside a working document's files and has no home of
            // its own.
            Shape::Subject | Shape::File | Shape::Document | Shape::Section => {}
        }
    }
    let mut seen = std::collections::HashSet::new();
    out.into_iter()
        .filter(|(rel, _, _)| seen.insert(rel.clone()))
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
/// stands, so the run refuses before its first write, as `generate` refuses a symlinked destination,
/// per `design@check@index-takes-no-dry-run`.
fn refuse_unwritable(root: &Path, path: &Path) -> Result<(), String> {
    let mut at = root.to_path_buf();
    for part in path.strip_prefix(root).map_err(|e| e.to_string())? {
        at.push(part);
        if at != path {
            super::setup::directory(&at)?;
        } else if super::setup::metadata(&at)?.is_some_and(|meta| !meta.is_file()) {
            return Err(format!(
                "{} is not a regular file: nothing was written",
                at.display()
            ));
        }
    }
    Ok(())
}

/// The next generation deletes what it did not write there. Compare names as
/// a file system that ignores case would.
fn refuse_handbook_directory(component: &str) -> Result<(), String> {
    use knowledge_architect_model::handbook::{shadows_published, SOURCE};
    let folded = component.to_ascii_lowercase();
    if shadows_published(Path::new(component)) || Path::new(&folded).starts_with(SOURCE) {
        return Err(format!(
            "{component} belongs to the handbook. Choose another Component directory."
        ));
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

/// Write `text` at `path` only if nothing is there yet; `Ok(false)` where something appeared
/// since the destinations were judged, which is then left as found.
fn create_new(path: &Path, text: &str) -> Result<bool, String> {
    use std::io::Write;
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
    {
        Ok(mut file) => file.write_all(text.as_bytes()).map(|()| true).map_err(|e| {
            // A next run would keep the truncated file as one of the project's own.
            let _ = std::fs::remove_file(path);
            format!("cannot write {}: {e}", path.display())
        }),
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

/// The starting text of a heading register's home under `anchor`, per
/// `design@model@nothing-of-a-project-is-compiled-in`: a title and a line on what it holds, with no heading at a register's level, no reference and no link, so it passes every
/// check in any project. No goal is written: the goals are the owner's to state.
fn home_text(register: &str, anchor: &str) -> String {
    let (title, holds) = match register {
        "goal" => (
            "Goals",
            format!("What {anchor} has to achieve and for whom, as its owner states it."),
        ),
        "grounding" => (
            "Grounding",
            format!("Investigations, evidence and limits of findings relevant to {anchor}."),
        ),
        "design" => ("Design", format!("How {anchor} is built, and why.")),
        other => (other, format!("The entries of the {other} register.")),
    };
    format!("# {title}\n\n{holds}\n")
}

/// The directory of the maintenance crate the Rust scaffold writes, which is also a Component.
const XTASK_DIR: &str = "xtask";

/// The description the Rust scaffold gives the Component of its maintenance crate.
const XTASK_DESCRIPTION: &str =
    "Maintenance crate that runs the project's tools, `cargo klarch` among them";

/// The files the Rust scaffold writes, each a scaffold template with its placeholders filled: the
/// version this binary is and the project's checkout variable. An existing one refuses the run,
/// per `design@cli@rust-scaffold`, and so does an unwritable one.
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
    [
        ("Cargo.toml", include_str!("scaffold/workspace-cargo.toml")),
        (
            "xtask/Cargo.toml",
            include_str!("scaffold/xtask-cargo.toml"),
        ),
        ("xtask/src/main.rs", include_str!("scaffold/xtask-main.rs")),
        ("xtask/README.md", include_str!("scaffold/xtask-readme.md")),
        (
            ".cargo/config.toml",
            include_str!("scaffold/cargo-config.toml"),
        ),
    ]
    .into_iter()
    .map(|(rel, file)| {
        let path = root.join(rel);
        refuse_unwritable(root, &path)?;
        // Cargo reads the older name instead, and would find no `cargo klarch`, per
        // `grounding@knowledge-architect@cargo-config-names`.
        let path = match path.with_extension("") {
            older if rel == ".cargo/config.toml" && older.exists() => older,
            _ => path,
        };
        // Kept, the file would leave the project with a manifest declaring `cargo klarch` that an
        // older configuration may not define: the setup is the project's own, as a Cargo.toml is.
        if std::fs::symlink_metadata(&path).is_ok() {
            return Err(format!(
                "{} exists: the Rust scaffold writes the maintenance crate's files and its cargo \
                 configuration whole, and merging into existing ones is left to the project. \
                 Use `init --docs-only` and follow the handbook setup reference. \
                 Nothing was written.",
                path.display()
            ));
        }
        Ok(Document {
            rel: PathBuf::from(rel),
            text: file
                .replace("\r\n", "\n")
                .replace("<version>", crate::check::CHECKER_VERSION)
                .replace("<PROJECT>", &checkout),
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

/// `/target`, where cargo builds. A project without Rust carries the rule too, since
/// `klarch worktree` asks it of every project, per
/// `design@worktree-pool@build-output-is-ignored`.
const TARGET_RULE: IgnoreRule = IgnoreRule {
    line: "/target",
    coverage: Coverage::Path {
        query: "target/",
        spellings: &["/target", "/target/", "target", "target/"],
    },
};

const LOCAL_DOCUMENT_RULE: IgnoreRule = IgnoreRule {
    line: "/.knowledge-architect/local.md",
    coverage: Coverage::Anchored,
};

const WORKTREES_RULE: IgnoreRule = IgnoreRule {
    line: knowledge_architect_model::foundation::WORKTREES_RULE,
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
    let covered = if in_repository {
        let answers: Result<Vec<bool>, String> = rules
            .iter()
            .map(|rule| {
                match rule.coverage {
                    Coverage::Anchored => {
                        knowledge_architect_git::gitignore_files_cover(root, &rule.line[1..]).map(
                            |effective| {
                                effective
                                    && existing.as_deref().is_some_and(|text| {
                                        text.lines().any(|line| line == rule.line)
                                    })
                            },
                        )
                    }
                    Coverage::Path { query, .. } => {
                        knowledge_architect_git::gitignore_files_cover(root, query)
                    }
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
            // Its own word, since a file listed as `wrote` is new and can be removed.
            let done = if existing.is_some() {
                "extended"
            } else {
                "wrote   "
            };
            super::setup::update(root, ".gitignore", existing, text)?;
            log.push(format!("{done} .gitignore"));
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
/// `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`; a new one holds those lines alone.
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
/// `design@check@a-writer-refuses-over-an-incomplete-model`. Every refusal comes
/// before its first write and is `Err`, exit 2. It edits the manifest with `toml_edit`, which
/// keeps every byte it does not change, comments included, per
/// `design@cli@component-command`.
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
/// - `dir` is the root, lies outside it, in a `.git` directory, or in private project storage;
/// - `dir` belongs to the generated handbook, its sources or the agent definitions;
/// - `description` is blank or spans lines;
/// - the manifest cannot be read, lacks an inline array for `[project] components`,
///   or fails validation after adding the component;
/// - git ignores `dir` or a document the new Component owes;
/// - the destination of a document the new Component owes is a symlink, a directory where a file
///   is due, or under a file.
///
/// A failure to write the manifest, the run's first write, is an `Err` too.
pub(crate) fn new_component(
    manifest: &Manifest,
    dir: &Path,
    description: &str,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<ExitCode, String> {
    if !manifest.handbook() {
        return Err(format!(
            "the project has not adopted the handbook. Preview its adoption with `{} setup --handbook` before adding a component",
            manifest.command()
        ));
    }
    let model =
        knowledge_architect_model::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    knowledge_architect_model::foundation::complete_working_tree(manifest, &model)?;
    let cwd =
        std::env::current_dir().map_err(|e| format!("cannot read the working directory: {e}"))?;
    let root = manifest.root();
    // DIR is relative to the working directory, so it is compared with the root resolved against
    // it: a manifest loaded from a relative root would otherwise put every DIR outside it.
    let rel = component_path(&lexical(&cwd.join(root)), &lexical(&cwd.join(dir)))?;
    check_description(&rel, description)?;
    refuse_handbook_directory(&rel)?;
    // The walk is git's listing, so the check would report the Component missing.
    if ignored_destination(root, root, &[PathBuf::from(format!("{rel}/"))])?.is_some() {
        return Err(format!(
            "git ignores {rel}, so the check would read none of the files written there: remove the \
             ignore rule, or choose another directory. Nothing was written."
        ));
    }

    let path = root.join(MANIFEST_NAME);
    refuse_unwritable(root, &path)?;
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let edited = with_component(&text, &rel, description)?;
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
    let destinations: Vec<PathBuf> = documents.iter().map(|doc| doc.rel.clone()).collect();
    if let Some(rel) = ignored_destination(root, root, &destinations)? {
        return Err(format!("{} Nothing was written.", ignored_file(&rel)));
    }

    super::setup::update(root, MANIFEST_NAME, Some(text), edited)?;
    let mut log = vec![format!(
        "wrote    {MANIFEST_NAME}, its components gaining `{rel}`"
    )];
    let written = write_documents(root, &documents, &mut log);
    if let Err(e) = written {
        print_lines(&log);
        let _ = writeln!(std::io::stderr(), "error: {e}");
        return Ok(ExitCode::FAILURE);
    }
    // Only the actual fix knows which outputs it would write. Its refusal
    // names both ways to finish a partial commit.
    finish(parsed, &log, checker, extensions)
}

/// `text`, a manifest, with `{ path = rel, description = description }` appended to
/// `[project] components` and nothing else changed.
///
/// `toml_edit` writes the whole document back with `\n` line breaks and no byte-order mark, so
/// only the array's own text is taken from it, spliced over the array's span in `text`: every
/// byte outside the array is kept, line endings and a mark included. Inside the array, `\r\n` is
/// written where the array's text held one.
fn with_component(text: &str, rel: &str, description: &str) -> Result<String, String> {
    let does_not_parse = |e: toml_edit::TomlError| format!("{MANIFEST_NAME} does not parse: {e}");
    let no_array = || {
        format!("{MANIFEST_NAME} needs an inline array under [project] for new-component. Write components = [{{ path = 'io', description = 'Read measurements' }}] instead of separate tables")
    };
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
    append(components, component_entry(rel, description));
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

/// The inline table `{ path = rel, description = description }` a manifest lists a Component by.
fn component_entry(rel: &str, description: &str) -> toml_edit::Value {
    let mut entry = toml_edit::InlineTable::new();
    entry.insert("path", rel.into());
    entry.insert("description", description.into());
    entry.fmt();
    toml_edit::Value::InlineTable(entry)
}

/// `Err` where `description`, the description of the Component `rel`, is blank or spans lines:
/// a manifest lists each Component with one line saying what it is.
fn check_description(rel: &str, description: &str) -> Result<(), String> {
    if description.trim().is_empty() {
        return Err(format!(
            "the Component `{rel}` needs a description: one line saying what it is"
        ));
    }
    if description.chars().any(char::is_control) {
        return Err(format!(
            "the description of the Component `{rel}` contains control characters: give one line of plain text"
        ));
    }
    Ok(())
}

/// Push `entry` onto `components`, keeping the array's layout.
fn append(components: &mut toml_edit::Array, entry: toml_edit::Value) {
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
        components.push(entry);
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
            components.push(entry);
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
    let mut value = entry;
    value.decor_mut().set_prefix(format!("{comments}{indent}"));
    components.push_formatted(value);
    components.set_trailing(if tail.contains('\n') {
        format!("\n{closing}")
    } else {
        closing.to_string()
    });
}

/// Whether `rel`, a project-relative path with `/` separators, lies at or under `target`, which
/// the rule `/target` that `init` writes ignores.
fn under_target(rel: &str) -> bool {
    rel.split('/').next() == Some("target")
}

/// `path` relative to `root`, with `/` separators, as a manifest lists a Component; `Err` where it
/// is the root itself, lies outside it, or lies where no Component can live, per
/// `design@cli@component-command`: in a repository's
/// `.git` directory, in the ignored pool or in private storage.
fn component_path(root: &Path, path: &Path) -> Result<String, String> {
    let rel = project_relative(root, path)?;
    let lower = rel.to_ascii_lowercase();
    if lower.split('/').any(|part| part == ".git") {
        return Err(format!(
            "`{rel}` lies in a git directory, which no walk reads"
        ));
    }
    // During init the rule that would hide the Component may still be unwritten.
    let pool = WORKTREES_RULE.line.trim_matches('/');
    if Path::new(&lower).starts_with(pool) {
        return Err(format!(
            "the Component `{rel}` lies at or under `{pool}`, which the project ignores for its \
             worktrees. Choose another directory. Nothing was written."
        ));
    }
    if Path::new(&lower).starts_with(LOCAL_DOCUMENT_RULE.line.trim_matches('/')) {
        return Err(format!(
            "the Component `{rel}` lies in private project storage. Choose another directory."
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
/// where a `git clean` deletes both. The rule and its argument are `design@cli@init-follows-cargo-init`.
fn git_rule(root: &Path, vcs: Option<Vcs>) -> Result<bool, String> {
    let existing = root
        .ancestors()
        .find(|dir| dir.is_dir())
        .ok_or_else(|| format!("no directory at or above {} exists", root.display()))?;
    // Asked whatever `--vcs` says: the check the run ends with reads the tree through git, so a
    // git that cannot answer refuses the run before its first write.
    let inside = knowledge_architect_git::inside_work_tree(existing).map_err(|e| e.to_string())?;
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
/// is git's listing, so the check would report every file written there missing. The caller asks
/// only where `init` creates no repository.
fn refuse_ignored<'a>(root: &'a Path, components: &[String]) -> Result<Option<&'a Path>, String> {
    let existing = root
        .ancestors()
        .find(|dir| dir.is_dir())
        .ok_or_else(|| format!("no directory at or above {} exists", root.display()))?;
    if !knowledge_architect_git::inside_work_tree(existing).map_err(|e| e.to_string())? {
        return Ok(None);
    }
    let above = root.strip_prefix(existing).unwrap_or(root);
    if knowledge_architect_git::ignores(existing, &question(&format!("{}/", slashed(above))))
        .map_err(|e| e.to_string())?
    {
        return Err(format!(
            "git ignores {}, so the check would read none of the files written there. Pass \
             `--vcs git` to give the project a repository of its own, remove the ignore rule, or \
             choose another place. Nothing was written.",
            root.display()
        ));
    }
    let dirs: Vec<PathBuf> = components.iter().map(|c| format!("{c}/").into()).collect();
    if let Some(dir) = ignored_destination(root, existing, &dirs)? {
        return Err(format!(
            "git ignores the Component {}, so the check would read none of the files written \
             there: remove the ignore rule, or choose another directory. Nothing was written.",
            slashed(&dir)
        ));
    }
    Ok(Some(existing))
}

/// A path as `git check-ignore` takes one, where an empty path is the directory asked from.
fn question(rel: &str) -> String {
    if rel == "/" {
        ".".to_string()
    } else {
        rel.to_string()
    }
}

/// The first of `destinations`, each relative to `root`, that git ignores, asked from `existing`,
/// a directory at or above `root` that exists. A path that ends in `/` is a directory.
fn ignored_destination(
    root: &Path,
    existing: &Path,
    destinations: &[PathBuf],
) -> Result<Option<PathBuf>, String> {
    let above = root.strip_prefix(existing).unwrap_or(Path::new(""));
    for rel in destinations {
        let mut asked = slashed(&above.join(rel));
        if rel.as_os_str().to_string_lossy().ends_with('/') && !asked.ends_with('/') {
            asked.push('/');
        }
        if knowledge_architect_git::ignores(existing, &asked).map_err(|e| e.to_string())? {
            return Ok(Some(rel.clone()));
        }
    }
    Ok(None)
}

/// Why an ignored destination stops a run.
fn ignored_file(rel: &Path) -> String {
    format!(
        "git ignores {}, so the check and every clone would lack it: remove the ignore rule.",
        slashed(rel)
    )
}

/// The manifest `init` writes: the minimal one, named, pinned, and listing the
/// Components it creates, each a project-relative path with `/` separators and its description,
/// one inline table a line. `base` is the branch that work comes together on.
fn manifest_text(
    name: &str,
    command: Option<&str>,
    components: &[(String, String)],
    base: &str,
) -> String {
    let command = command
        .map(|c| format!("command = {}\n", toml_string(c)))
        .unwrap_or_default();
    let mut components: String = components
        .iter()
        .map(|(path, description)| {
            format!(
                "\n    {{ path = {}, description = {} }},",
                toml_string(path),
                toml_string(description)
            )
        })
        .collect();
    if !components.is_empty() {
        components.push('\n');
    }
    format!(
        "[project]\n\
         name = {}\n\
         checker-version = {}\n\
         handbook = \"v1\"\n\
         {command}\
         base = {}\n\
         components = [{components}]\n\
         \n\
         [walk]\n\
         skip-dirs = []\n\
         skip-files = []\n\
         exclude = []\n",
        toml_string(name),
        toml_string(crate::check::CHECKER_VERSION),
        toml_string(base),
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

    /// A project from before the handbook cannot receive a component. Its
    /// component would lack what version 0.12.0 asked of one. Mutation bypasses
    /// the guard and reaches filesystem discovery instead of this refusal.
    #[test]
    fn a_component_waits_for_the_handbook() {
        let root = tempfile::TempDir::with_prefix("klarch-old-manifest-").unwrap();
        let m = Manifest::parse(
            root.path(),
            &manifest_text("example", None, &[], "main").replace("handbook = \"v1\"\n", ""),
        )
        .unwrap();
        let error = new_component(&m, Path::new("service"), "A service", &[], &mut []).unwrap_err();
        assert!(error.contains("setup --handbook"), "{error}");
        assert_eq!(root.path().read_dir().unwrap().count(), 0);
    }

    /// The claim: a new project owes nothing in the home of a register of files, directories or
    /// working documents, whose directory may stay absent until its first entry, and still owes
    /// each heading register's home. Mutation checked: the File, Directory and Plan shapes owing
    /// their README again; caught.
    #[test]
    fn a_new_project_owes_no_placeholder_for_an_empty_register_of_entries() {
        let root = tempfile::TempDir::with_prefix("klarch-plans-home-").unwrap();
        let m = Manifest::parse(root.path(), &manifest_text("example", None, &[], "main")).unwrap();
        let owed = owed_documents(&m, root.path(), |_| true).unwrap();
        let rels: Vec<&PathBuf> = owed.iter().map(|d| &d.rel).collect();
        let anchors = Anchors::of(&m, &[] as &[PathBuf]);
        let mut entries = 0;
        for (_, register, home) in anchors.instances() {
            if matches!(register.shape, Shape::File | Shape::Document) {
                entries += 1;
                assert!(
                    !rels.iter().any(|rel| rel.starts_with(&home.dir)),
                    "{} owes {rels:?}",
                    register.name
                );
            }
        }
        assert!(
            entries >= 2,
            "the issue register and the working documents at least"
        );
        assert!(
            rels.contains(&&PathBuf::from("docs/design/README.md")),
            "a heading home is still owed: {rels:?}"
        );
        assert!(rels.contains(&&PathBuf::from("docs/grounding/README.md")));
        let mut destinations: Vec<PathBuf> = owed.iter().map(|d| d.rel.clone()).collect();
        destinations.push(PathBuf::from(MANIFEST_NAME));
        assert_eq!(refuse_overlaps(&destinations), Ok(()));
        assert_eq!(
            root.path().read_dir().unwrap().count(),
            0,
            "nothing written"
        );
    }

    /// The claims of the choice of the missing rules, where there is no repository to ask: each
    /// usual spelling of a rule, on a line of its own, covers it, and a rule no line covers is
    /// appended under the header, after the existing text and a newline it lacks; an absent file
    /// gains every rule, alone. Mutations checked: `"/.knowledge-architect/local.md"` dropped from
    /// `LOCAL_DOCUMENT_RULE`'s spellings; `"target/"` dropped from `TARGET_RULE`'s; the header
    /// dropped from the appended text; the separator made `""`; each caught.
    #[test]
    fn without_a_repository_a_usual_spelling_covers_a_rule() {
        let both = [&TARGET_RULE, &LOCAL_DOCUMENT_RULE];
        for target in ["/target", "/target/", "target", "target/"] {
            {
                let local = LOCAL_DOCUMENT_RULE.line;
                let text = format!("{target}\n{local}\n");
                assert_eq!(ignore_file_text(Some(&text), &both, None), None, "{text}");
            }
            assert_eq!(
                ignore_file_text(Some(target), &both, None).as_deref(),
                Some(
                    format!("{target}\n\n# Added by klarch\n/.knowledge-architect/local.md\n")
                        .as_str()
                )
            );
        }
        assert_eq!(
            ignore_file_text(Some("/.knowledge-architect/local.md\n"), &both, None).as_deref(),
            Some("/.knowledge-architect/local.md\n\n# Added by klarch\n/target\n")
        );
        assert_eq!(
            ignore_file_text(Some("!target\n"), &both, None).as_deref(),
            Some("!target\n\n# Added by klarch\n/target\n/.knowledge-architect/local.md\n")
        );
        assert_eq!(
            ignore_file_text(None, &both, None).as_deref(),
            Some("/target\n/.knowledge-architect/local.md\n")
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
            Some("/.knowledge-architect/local.md\n")
        );
        assert_eq!(
            ignore_file_text(Some("x\n"), &both, Some(&[true, true])),
            None
        );
        assert_eq!(
            ignore_file_text(
                Some("/target\n/.knowledge-architect/local.md\n"),
                &both,
                Some(&[false, true])
            )
            .as_deref(),
            Some("/target\n/.knowledge-architect/local.md\n\n# Added by klarch\n/target\n")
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

    /// Anchor syntax and reserved words constrain project names. Mutation
    /// checks negated the syntax and reservation checks.
    #[test]
    fn a_name_is_refused_by_its_form() {
        for name in [
            "knowledge-architect",
            "knowledge-architect-",
            "knowledge-architect-x",
            "design",
            "my-project",
            "a.b_c",
        ] {
            assert_eq!(check_name(name), Ok(()), "{name}");
        }
        for name in ["*", "Bad Name", "a/b", "", "elsewhere"] {
            assert!(check_name(name).is_err(), "{name}");
        }
    }

    /// The manifest `with_component` writes from one whose `[project] components` is `array`.
    fn appended(array: &str, rel: &str) -> String {
        let text = format!("[project]\r\nname = \"p\"\r\ncomponents = {array}\r\n");
        let written = with_component(&text, rel, "d").expect("the array is edited");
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
        let (a, b) = (e("a"), e("b"));
        assert_eq!(
            appended(&format!("[\r\n    {a},\r\n]"), "b"),
            format!("[\r\n    {a},\r\n    {b},\r\n]")
        );
    }

    /// The inline table `with_component` writes for `rel`, under the description `appended` gives.
    fn e(rel: &str) -> String {
        format!("{{ path = \"{rel}\", description = \"d\" }}")
    }

    /// The claim: in an array written one element per line whose last element shares its line
    /// with the closing bracket, the new element takes a line of its own, and the bracket closes
    /// it. Mutation checked in `append`: `None => ("\n", tail.as_str()),` made
    /// `None => ("", tail.as_str()),`; caught.
    #[test]
    fn an_element_on_the_closing_bracket_s_line_is_followed_on_a_line_of_its_own() {
        let (a, b, c) = (e("a"), e("b"), e("c"));
        assert_eq!(
            appended(&format!("[\n    {a},\n    {b}]"), "c"),
            format!("[\n    {a},\n    {b},\n    {c}]")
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
        let (a, b, c) = (e("a"), e("b"), e("c"));
        assert_eq!(
            appended(&format!("[{a}, {b}, # why b\n]"), "c"),
            format!("[{a}, {b}, # why b\n{c},\n]")
        );
        assert_eq!(
            appended(&format!("[{a}, {b} # why b\n]"), "c"),
            format!("[{a}, {b}, # why b\n{c}\n]")
        );
        // With no line break after the last element, the array stays on one line, a trailing
        // part that holds no line break included.
        assert_eq!(
            appended(&format!("[{a}, {b}]"), "c"),
            format!("[{a}, {b}, {c}]")
        );
        assert_eq!(appended(&format!("[{a}, ]"), "c"), format!("[{a}, {c}, ]"));
        assert_eq!(appended("[]", "c"), format!("[{c}]"));
    }

    /// Reject blank and multiline descriptions before writing the manifest.
    #[test]
    fn a_description_is_one_non_blank_line() {
        assert_eq!(check_description("a", "The service"), Ok(()));
        for blank in ["", "  ", "\t"] {
            assert!(check_description("a", blank).is_err(), "{blank:?}");
        }
        for multiline in ["one\ntwo", "one\r\ntwo", "one\n"] {
            assert!(check_description("a", multiline).is_err(), "{multiline:?}");
        }
    }

    /// The claim: `.` and `..` fold away without the filesystem.
    #[test]
    fn lexical_folds_dots() {
        assert_eq!(lexical(Path::new("/a/./b/../c")), PathBuf::from("/a/c"));
    }
}
