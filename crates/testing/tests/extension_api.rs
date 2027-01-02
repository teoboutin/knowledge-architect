//! What an extension can do, and what the commands do with it.
//!
//! The extensions here use nothing but what `knowledge_architect` exports. This file is compiled as
//! a crate of its own, so if something that an author needs is private, it does not build.

mod mocks;

mod links;

use mocks::copy_tree;
use std::path::{Path, PathBuf};

use knowledge_architect::document::Observation;
use knowledge_architect::extension::{
    configure, DumpRow, Extension, ExtensionReport, Inputs, Prepared, Purpose, Resolution, Tree,
};
use knowledge_architect::{cli, Custom, Document, Finding, Fix, Manifest, Model};
use knowledge_architect_check::commands::{
    self, CheckEnd, CheckMode, CommitCause, CommitVerdict, FixRefusal, FixedFile, IndexMode,
    IndexOutcome, IndexState,
};
use knowledge_architect_check::{CommitId, Source};
use knowledge_architect_testing::{foundation, run_with, CHECKS};
use links::link_dir;

/// The mock projects of this crate. A test here runs in process, and no command refuses the version
/// that a mock pins there.
fn mocks() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/projects")
}

/// One check: the first level-1 heading of the root README is reported, at its line.
#[derive(Default)]
struct FirstHeading;

impl Extension for FirstHeading {
    fn tables(&self) -> &'static [&'static str] {
        &[]
    }

    fn resolve(&mut self, _: &Manifest) -> Resolution {
        Resolution::default()
    }

    fn checks(&self) -> &'static [&'static str] {
        &["first-heading"]
    }

    fn dump(&self, _: &Model) -> Vec<DumpRow> {
        Vec::new()
    }

    fn prepare(
        &mut self,
        _: &Manifest,
        _: &Model,
        tree: Tree<'_>,
        purpose: Purpose,
    ) -> Result<Box<dyn Prepared>, String> {
        // Exhaustive on purpose, so that with a new kind of tree an extension has to say how it
        // reads it.
        match tree {
            Tree::Checkout(_) => {}
            Tree::Snapshot(_) => return Err("this extension reads the checkout only".into()),
        }
        assert_eq!(purpose, Purpose::Check);
        Ok(Box::new(Prepared1))
    }
}

struct Prepared1;

impl Prepared for Prepared1 {
    fn check(&self, model: &Model, _: &Manifest, inputs: &Inputs) -> ExtensionReport {
        let mut report = ExtensionReport::default();
        let readme: &Document = model
            .documents()
            .iter()
            .find(|d| d.rel == std::path::Path::new("README.md"))
            .expect("the mock's root README is walked");
        let first = readme.observations.iter().find_map(|o| match &o.what {
            Observation::Heading { level: 1, .. } => Some(o.line),
            _ => None,
        });
        if let Some(line) = first {
            report.findings.push(Finding::from(Custom::at(
                "first-heading",
                "check",
                &readme.rel,
                line,
                "the first level-1 heading",
                "nothing: this extension reports it to show it ran",
            )));
        }
        // Each line of a summary starts with a newline, as those of `check` do.
        report.summary = format!("\nfirst-heading: {} file(s) present", inputs.present.len());
        report
    }

    fn check_message(&self, _: &Document) -> Vec<Finding> {
        Vec::new()
    }

    fn generated(&self, _: &Model, _: &Manifest) -> Vec<knowledge_architect::extension::Generated> {
        Vec::new()
    }
}

#[test]
fn an_extension_written_against_the_public_api_runs_over_a_mock_project() {
    let scratch = tempfile::TempDir::with_prefix("klarch-first-heading-").expect("a scratch");
    let root = scratch.path();
    copy_tree(&mocks().join("dirhome"), root);
    git(root, &["init", "-q"]);
    git(root, &["add", "-A"]);
    let mut manifest = Manifest::load(root).expect("the mock project's manifest");
    let mut extensions: Vec<Box<dyn Extension>> = vec![Box::new(FirstHeading)];
    configure(&mut manifest, &mut extensions);
    assert!(
        manifest.complaints().is_empty(),
        "{:?}",
        manifest.complaints()
    );

    let model = Model::build(&manifest, &[]).expect("a model of the mock");
    let gathered = cli::Gathered::over(&manifest, &model).expect("the inputs of the mock");
    let inputs = gathered.inputs();
    if let Err(stop) = foundation(&model, &manifest, &inputs) {
        panic!("dirhome stopped at {:?}: {:#?}", stop.phase, stop.findings);
    }

    let prepared = extensions[0]
        .prepare(
            &manifest,
            &model,
            Tree::Checkout(manifest.root()),
            Purpose::Check,
        )
        .expect("the extension prepares");
    let report = run_with(
        &model,
        &manifest,
        &inputs,
        &[(extensions[0].checks(), prepared.as_ref())],
    );

    // Read from the file and not from the model, so that the line number in the model is tested.
    let text = std::fs::read_to_string(root.join("README.md")).expect("the mock's README");
    let line = text
        .lines()
        .position(|l| l.starts_with("# "))
        .expect("the README opens with a level-1 heading") as u32
        + 1;
    assert_eq!(
        report.findings.len(),
        1,
        "dirhome holds no finding of `check`, so the extension's is the only one: {:#?}",
        report.findings
    );
    assert_eq!(
        report.findings[0].path().expect("a path"),
        PathBuf::from("README.md")
    );
    assert_eq!(report.findings[0].line(), Some(line));
    assert!(report.failed(), "a finding fails the run");
    // `changelog` runs only if the manifest declares `[changelog]`, and `versions` only if a lock
    // file holds our crates.
    let mut checks: Vec<&str> = CHECKS
        .iter()
        .copied()
        .filter(|c| !["changelog", "versions"].contains(c))
        .collect();
    checks.push("first-heading");
    assert_eq!(
        report.checks, checks,
        "`check`'s checks, then the extension's"
    );
    assert!(
        report
            .summaries
            .iter()
            .any(|s| s.starts_with("\nfirst-heading: ")),
        "{:?}",
        report.summaries
    );
}

/// Generates one file, `listing.md`, with the number of walked documents.
#[derive(Default)]
struct Listing;

impl Extension for Listing {
    fn tables(&self) -> &'static [&'static str] {
        &[]
    }

    fn resolve(&mut self, _: &Manifest) -> Resolution {
        let mut resolution = Resolution::default();
        resolution.generated.push(PathBuf::from("listing.md"));
        resolution
    }

    fn checks(&self) -> &'static [&'static str] {
        &[]
    }

    fn dump(&self, _: &Model) -> Vec<DumpRow> {
        Vec::new()
    }

    fn prepare(
        &mut self,
        _: &Manifest,
        _: &Model,
        _: Tree<'_>,
        _: Purpose,
    ) -> Result<Box<dyn Prepared>, String> {
        Ok(Box::new(ListingPrepared))
    }
}

struct ListingPrepared;

impl Prepared for ListingPrepared {
    fn check(&self, _: &Model, _: &Manifest, _: &Inputs) -> ExtensionReport {
        ExtensionReport::default()
    }

    fn check_message(&self, _: &Document) -> Vec<Finding> {
        Vec::new()
    }

    fn generated(
        &self,
        model: &Model,
        _: &Manifest,
    ) -> Vec<knowledge_architect::extension::Generated> {
        vec![knowledge_architect::extension::Generated {
            rel: PathBuf::from("listing.md"),
            text: format!("{} documents\n", model.documents().len()),
            action: "regenerate it",
        }]
    }
}

/// Generates the same file, and can prepare only for the first check of a run.
#[derive(Default)]
struct ListingThenFails {
    checks: usize,
}

impl Extension for ListingThenFails {
    fn tables(&self) -> &'static [&'static str] {
        &[]
    }

    fn resolve(&mut self, manifest: &Manifest) -> Resolution {
        Listing.resolve(manifest)
    }

    fn checks(&self) -> &'static [&'static str] {
        &[]
    }

    fn dump(&self, _: &Model) -> Vec<DumpRow> {
        Vec::new()
    }

    fn prepare(
        &mut self,
        _: &Manifest,
        _: &Model,
        _: Tree<'_>,
        purpose: Purpose,
    ) -> Result<Box<dyn Prepared>, String> {
        if purpose == Purpose::Check {
            self.checks += 1;
            if self.checks > 1 {
                return Err("this extension cannot prepare for the check".into());
            }
        }
        Ok(Box::new(ListingPrepared))
    }
}

/// Runs Git in `dir` without the user's ignore file.
fn git(dir: &std::path::Path, args: &[&str]) {
    let status = std::process::Command::new("git")
        .args(["-c", "core.excludesFile=/dev/null"])
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .current_dir(dir)
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?}");
}

/// `check --fix` writes the generated file of an extension, and the check that follows finds it
/// current.
#[test]
fn check_fix_writes_an_extensions_generated_file_and_the_run_passes() {
    let scratch =
        tempfile::TempDir::with_prefix("klarch-fix-extension-").expect("a scratch directory");
    let root = scratch.path();
    copy_tree(&mocks().join("dirhome"), root);
    git(root, &["init", "-q"]);
    git(root, &["add", "-A"]);
    let manifest = Manifest::load(root).expect("the copy's manifest");
    let mut extensions: Vec<Box<dyn Extension>> = vec![Box::new(Listing)];
    let check = |fix: bool, extensions: &mut Vec<Box<dyn Extension>>| {
        cli::run(
            cli::Command::Check(cli::CheckArgs { fix, staged: false }),
            &manifest,
            &[],
            extensions,
        )
        .expect("the check runs")
    };
    assert_eq!(
        check(false, &mut extensions),
        std::process::ExitCode::FAILURE
    );
    assert_eq!(
        check(true, &mut extensions),
        std::process::ExitCode::SUCCESS
    );
    let listing = std::fs::read_to_string(root.join("listing.md")).expect("the generated file");
    assert!(listing.ends_with(" documents\n"), "{listing}");
    assert_eq!(
        check(false, &mut extensions),
        std::process::ExitCode::SUCCESS
    );
}

/// A copy of `dirhome` with every file staged, and its manifest configured with `Listing`.
fn listing_project(tag: &str) -> (tempfile::TempDir, Manifest, Vec<Box<dyn Extension>>) {
    let scratch = tempfile::TempDir::with_prefix(format!("klarch-{tag}-")).expect("a scratch");
    let root = scratch.path();
    copy_tree(&mocks().join("dirhome"), root);
    git(root, &["init", "-q"]);
    git(root, &["add", "-A"]);
    let mut manifest = Manifest::load(root).expect("the copy's manifest");
    let mut extensions: Vec<Box<dyn Extension>> = vec![Box::new(Listing)];
    configure(&mut manifest, &mut extensions);
    (scratch, manifest, extensions)
}

/// The outcome of `generate --staged` says what it did with an extension's file. The first run
/// stages it and names the working copy, which does not exist, as out of date. The second finds it
/// current.
#[test]
fn index_staged_holds_what_it_did_with_an_extensions_file_in_its_outcome() {
    let (_scratch, manifest, mut extensions) = listing_project("index-staged-outcome");
    let listing = PathBuf::from("listing.md");
    let state = |outcome: &IndexOutcome| {
        outcome
            .files
            .iter()
            .find(|(rel, _)| *rel == listing)
            .map(|(_, state)| *state)
    };
    let first = commands::index(&manifest, IndexMode::Staged, &[], &mut extensions)
        .expect("the index runs");
    assert_eq!(state(&first), Some(IndexState::Staged));
    assert!(
        first.out_of_date.contains(&listing),
        "{:?}",
        first.out_of_date
    );
    assert_eq!(first.failure, None);
    let second = commands::index(&manifest, IndexMode::Staged, &[], &mut extensions)
        .expect("the index runs");
    assert_eq!(state(&second), Some(IndexState::Current));
}

/// The outcome of `check --fix` lists the extension's file that it wrote, and holds the judgement
/// of the final check.
#[test]
fn check_fix_holds_an_extensions_file_it_wrote_and_its_judgement_in_its_outcome() {
    let (_scratch, manifest, mut extensions) = listing_project("fix-outcome");
    let outcome =
        commands::check(&manifest, CheckMode::Fix, &[], &mut extensions).expect("the fix runs");
    assert_eq!(
        outcome.fixed,
        [FixedFile::Regenerated(PathBuf::from("listing.md"))]
    );
    let judgement = outcome.judgement().expect("the final check ran");
    assert!(!judgement.failed(), "{:?}", judgement.report.findings);
}

/// An extension whose check raises one finding with `fix`. If `message_finding` is set, it also
/// raises one on each message without saying where.
struct MisFixing {
    fix: Option<Fix>,
    message_finding: bool,
}

impl Extension for MisFixing {
    fn tables(&self) -> &'static [&'static str] {
        &[]
    }

    fn resolve(&mut self, _: &Manifest) -> Resolution {
        Resolution::default()
    }

    fn checks(&self) -> &'static [&'static str] {
        &["fixing"]
    }

    fn dump(&self, _: &Model) -> Vec<DumpRow> {
        Vec::new()
    }

    fn prepare(
        &mut self,
        _: &Manifest,
        _: &Model,
        _: Tree<'_>,
        _: Purpose,
    ) -> Result<Box<dyn Prepared>, String> {
        Ok(Box::new(MisFixing {
            fix: self.fix.clone(),
            message_finding: self.message_finding,
        }))
    }
}

impl Prepared for MisFixing {
    fn check(&self, _: &Model, _: &Manifest, _: &Inputs) -> ExtensionReport {
        let mut report = ExtensionReport::default();
        if let Some(fix) = &self.fix {
            report.findings.push(Finding::from(
                Custom::in_file("fixing", "check", "README.md", "what", "action")
                    .with_fix(fix.clone()),
            ));
        }
        report
    }

    fn check_message(&self, _: &Document) -> Vec<Finding> {
        if self.message_finding {
            vec![Finding::from(Custom::new(
                "fixing", "nowhere", None, "what", "action",
            ))]
        } else {
            Vec::new()
        }
    }

    fn generated(&self, _: &Model, _: &Manifest) -> Vec<knowledge_architect::extension::Generated> {
        Vec::new()
    }
}

/// A copy of `dirhome` with every file staged, and its manifest configured with `extension`.
fn configured_copy(
    tag: &str,
    extension: Box<dyn Extension>,
) -> (tempfile::TempDir, Manifest, Vec<Box<dyn Extension>>) {
    let scratch = tempfile::TempDir::with_prefix(format!("klarch-{tag}-")).expect("a scratch");
    let root = scratch.path();
    copy_tree(&mocks().join("dirhome"), root);
    git(root, &["init", "-q"]);
    git(root, &["add", "-A"]);
    let mut manifest = Manifest::load(root).expect("the copy's manifest");
    let mut extensions = vec![extension];
    configure(&mut manifest, &mut extensions);
    (scratch, manifest, extensions)
}

/// A finding may ask to write a generated file, but only with the text that its generator computed.
/// Any other text is refused before anything is written, per `design@check@fix-scope`.
#[test]
fn check_fix_refuses_a_write_of_bytes_no_generator_computed() {
    let index = "docs/principles.md";
    let (scratch, manifest, mut extensions) = configured_copy(
        "fix-foreign-bytes",
        Box::new(MisFixing {
            fix: Some(Fix::Write {
                path: PathBuf::from(index),
                text: "not what the generator writes\n".to_string(),
            }),
            message_finding: false,
        }),
    );
    let before = std::fs::read_to_string(scratch.path().join(index)).expect("the reading copy");
    let outcome =
        commands::check(&manifest, CheckMode::Fix, &[], &mut extensions).expect("the fix runs");
    assert_eq!(outcome.fixed, []);
    assert!(
        matches!(
            &outcome.end,
            CheckEnd::Refused(FixRefusal::NotAdmitted { path, .. }) if path == Path::new(index)
        ),
        "{:?}",
        outcome.end
    );
    assert_eq!(
        std::fs::read_to_string(scratch.path().join(index)).expect("the reading copy"),
        before
    );
}

/// An extension can raise a finding on a message without a place. `commits` still says which commit
/// it is about.
#[test]
fn commits_names_the_commit_of_a_message_finding_with_no_place() {
    let (scratch, manifest, mut extensions) = configured_copy(
        "commits-placeless",
        Box::new(MisFixing {
            fix: None,
            message_finding: true,
        }),
    );
    let root = scratch.path();
    let commit = |args: &[&str]| {
        let mut all = vec![
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "commit",
            "-q",
        ];
        all.extend_from_slice(args);
        git(root, &all);
    };
    commit(&["-m", "The base"]);
    commit(&["--allow-empty", "-m", "One"]);
    let outcome = commands::commits(&manifest, Some("HEAD~1..HEAD"), None, &[], &mut extensions)
        .expect("the run completes");
    let head = String::from_utf8(
        std::process::Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(root)
            .output()
            .expect("git runs")
            .stdout,
    )
    .expect("a name");
    assert_eq!(
        outcome
            .findings
            .iter()
            .map(|f| f.source().cloned())
            .collect::<Vec<_>>(),
        [Some(Source::Message {
            commit: Some(CommitId(head.trim().to_string())),
            region: None,
        })]
    );
}

/// Compares what a message quotes from note.txt, as in `quotes <word>`, with the file of the tree it
/// was prepared over.
struct QuotesTheNote;

struct TheNote(String);

impl Extension for QuotesTheNote {
    fn tables(&self) -> &'static [&'static str] {
        &[]
    }

    fn resolve(&mut self, _: &Manifest) -> Resolution {
        Resolution::default()
    }

    fn checks(&self) -> &'static [&'static str] {
        &["quotes"]
    }

    fn dump(&self, _: &Model) -> Vec<DumpRow> {
        Vec::new()
    }

    fn prepare(
        &mut self,
        _: &Manifest,
        _: &Model,
        tree: Tree<'_>,
        _: Purpose,
    ) -> Result<Box<dyn Prepared>, String> {
        let Tree::Snapshot(snapshot) = tree else {
            return Err("the test judges commits alone".to_string());
        };
        let note = PathBuf::from("note.txt");
        let text = snapshot
            .read(std::slice::from_ref(&note))
            .map_err(|e| e.to_string())?
            .remove(&note)
            .ok_or("note.txt is not UTF-8")?;
        Ok(Box::new(TheNote(text)))
    }
}

impl Prepared for TheNote {
    fn check(&self, _: &Model, _: &Manifest, _: &Inputs) -> ExtensionReport {
        ExtensionReport::default()
    }

    fn check_message(&self, message: &Document) -> Vec<Finding> {
        match message.text.trim().strip_prefix("quotes ") {
            Some(word) if word != self.0.trim() => vec![Finding::from(Custom::new(
                "quotes",
                "misquoted",
                None,
                format!("{word} is not in the note"),
                "quote the note",
            ))],
            _ => Vec::new(),
        }
    }

    fn generated(&self, _: &Model, _: &Manifest) -> Vec<knowledge_architect::extension::Generated> {
        Vec::new()
    }
}

/// Every message is judged by the extensions, and against the files of its own commit, although no
/// earlier commit is judged for its files. That is why a project that quotes a source can rely on
/// the messages of a whole branch, per `design@check@only-the-newest-files-are-judged`.
///
/// Where the extension cannot use a commit's own files, the newest ones stand in. The message can
/// then be right, and the line of the commit says so.
#[test]
fn an_extension_judges_each_message_against_the_files_of_its_own_commit() {
    let (scratch, manifest, mut extensions) =
        configured_copy("commits-quotes", Box::new(QuotesTheNote));
    let root = scratch.path();
    let commit = |message: &str, files: &[(&str, &[u8])]| {
        for (rel, bytes) in files {
            std::fs::write(root.join(rel), bytes).expect("a file");
        }
        git(root, &["add", "-A"]);
        let identity = ["-c", "user.name=t", "-c", "user.email=t@example.com"];
        git(
            root,
            &[&identity[..], &["commit", "-q", "-m", message]].concat(),
        );
    };
    commit("The base", &[("note.txt", b"zero")]);
    commit("quotes one", &[("note.txt", b"one")]);
    commit("quotes four", &[("note.txt", b"two")]);
    // The extension cannot read this note.
    commit("quotes three", &[("note.txt", b"thr\xe9")]);
    // The checker cannot read a document of this tree, so no extension is prepared over it.
    commit(
        "quotes five",
        &[("note.txt", b"five"), ("docs/latin1.md", b"# Caf\xe9\n")],
    );
    std::fs::remove_file(root.join("docs/latin1.md")).expect("the note leaves");
    commit("quotes four", &[("note.txt", b"four")]);

    let outcome = commands::commits(&manifest, Some("HEAD~5..HEAD"), None, &[], &mut extensions)
        .expect("the run completes");
    let causes: Vec<&[CommitCause]> = outcome
        .commits
        .iter()
        .map(|(_, verdict)| match verdict {
            CommitVerdict::Failed { causes } => causes.as_slice(),
            _ => &[],
        })
        .collect();
    let one = CommitCause::MessageFindings { findings: 1 };
    assert!(
        matches!(
            causes.as_slice(),
            [
                [],
                [misquoted],
                [unprepared, CommitCause::TreeUnread { reason, .. }],
                [stopped, CommitCause::TreeUnread { .. }],
                [],
            ] if [misquoted, unprepared, stopped] == [&one, &one, &one]
                && reason.contains("note.txt is not UTF-8")
        ),
        "{causes:#?}"
    );
}

/// The first check leads to a write, and then the extension cannot prepare for the final one. The
/// exit code has to be 1, because 2 would promise that nothing changed. See
/// `design@check@fix-exit-code-after-a-write`.
#[test]
fn check_fix_after_a_write_never_reports_could_not_run() {
    let scratch =
        tempfile::TempDir::with_prefix("klarch-fix-unpreparable-").expect("a scratch directory");
    let root = scratch.path();
    copy_tree(&mocks().join("dirhome"), root);
    git(root, &["init", "-q"]);
    git(root, &["add", "-A"]);
    let manifest = Manifest::load(root).expect("the copy's manifest");
    let mut extensions: Vec<Box<dyn Extension>> = vec![Box::<ListingThenFails>::default()];
    let outcome = cli::run(
        cli::Command::Check(cli::CheckArgs {
            fix: true,
            staged: false,
        }),
        &manifest,
        &[],
        &mut extensions,
    );
    assert_eq!(outcome, Ok(std::process::ExitCode::FAILURE));
    assert!(
        root.join("listing.md").exists(),
        "the file was written first"
    );
}

/// Claims the table `[rules]` and has no check.
#[derive(Default)]
struct ClaimsRules;

impl Extension for ClaimsRules {
    fn tables(&self) -> &'static [&'static str] {
        &["rules"]
    }

    fn resolve(&mut self, _: &Manifest) -> Resolution {
        Resolution::default()
    }

    fn checks(&self) -> &'static [&'static str] {
        &[]
    }

    fn dump(&self, _: &Model) -> Vec<DumpRow> {
        Vec::new()
    }

    fn prepare(
        &mut self,
        _: &Manifest,
        _: &Model,
        _: Tree<'_>,
        _: Purpose,
    ) -> Result<Box<dyn Prepared>, String> {
        Ok(Box::new(NowherePrepared))
    }
}

/// Writes the word of its table `[rules]` into word.md.
#[derive(Clone, Default)]
struct WritesItsWord {
    word: String,
}

impl Extension for WritesItsWord {
    fn tables(&self) -> &'static [&'static str] {
        &["rules"]
    }

    fn resolve(&mut self, manifest: &Manifest) -> Resolution {
        self.word = manifest
            .table("rules")
            .and_then(|rules| rules.get("word")?.as_str())
            .unwrap_or_default()
            .to_string();
        let mut resolution = Resolution::default();
        resolution.generated.push(PathBuf::from("word.md"));
        resolution
    }

    fn checks(&self) -> &'static [&'static str] {
        &[]
    }

    fn dump(&self, _: &Model) -> Vec<DumpRow> {
        Vec::new()
    }

    fn prepare(
        &mut self,
        _: &Manifest,
        _: &Model,
        _: Tree<'_>,
        _: Purpose,
    ) -> Result<Box<dyn Prepared>, String> {
        Ok(Box::new(self.clone()))
    }
}

impl Prepared for WritesItsWord {
    fn check(&self, _: &Model, _: &Manifest, _: &Inputs) -> ExtensionReport {
        ExtensionReport::default()
    }

    fn check_message(&self, _: &Document) -> Vec<Finding> {
        Vec::new()
    }

    fn generated(&self, _: &Model, _: &Manifest) -> Vec<knowledge_architect::extension::Generated> {
        vec![knowledge_architect::extension::Generated {
            rel: PathBuf::from("word.md"),
            text: format!("{}\n", self.word),
            action: "regenerate it",
        }]
    }
}

/// In a partial commit the staged manifest can hold another table than the one on disk. Both
/// commands read the staged tree and then come back to the working tree. If the extension kept the
/// staged table, they would call a file on disk stale that is current.
#[test]
fn an_extension_reads_the_working_table_again_after_the_staged_one() {
    let scratch = tempfile::TempDir::with_prefix("klarch-two-tables-").expect("a scratch");
    let root = scratch.path();
    copy_tree(&mocks().join("dirhome"), root);
    git(root, &["init", "-q"]);
    let path = root.join("knowledge-architect.toml");
    let text = std::fs::read_to_string(&path).expect("the copy's manifest");
    let write = |word: &str| {
        std::fs::write(&path, format!("{text}\n[rules]\nword = \"{word}\"\n")).expect("a manifest");
        std::fs::write(root.join("word.md"), format!("{word}\n")).expect("the generated file");
    };
    write("staged");
    git(root, &["add", "-A"]);
    write("working");
    let mut manifest = Manifest::load(root).expect("the copy's manifest");
    let mut extensions: Vec<Box<dyn Extension>> = vec![Box::<WritesItsWord>::default()];
    configure(&mut manifest, &mut extensions);

    let outcome = commands::index(&manifest, IndexMode::Staged, &[], &mut extensions)
        .expect("generate --staged runs");
    assert_eq!(outcome.out_of_date, Vec::<PathBuf>::new());

    // A file that both trees need alike gives `--fix` something to write.
    std::fs::remove_file(root.join("docs/principles.md")).expect("a generated file");
    let outcome =
        commands::check(&manifest, CheckMode::Fix, &[], &mut extensions).expect("check --fix runs");
    let CheckEnd::Judged(judgement) = &outcome.end else {
        panic!("{outcome:?}");
    };
    assert_eq!(outcome.fixed.len(), 1, "{outcome:?}");
    assert!(!judgement.report.failed(), "{judgement:?}");
}

/// `query` does not know the extensions, so `cli::run` has to configure the manifest before it
/// calls a command of it, per `design@query@a-function-takes-a-configured-manifest`. The test uses
/// `id` because it refuses a table that nobody claims. Most of those commands would answer either
/// way.
#[test]
fn a_command_over_the_record_reads_an_extensions_table_as_the_checker_does() {
    let scratch =
        tempfile::TempDir::with_prefix("klarch-query-table-").expect("a scratch directory");
    let root = scratch.path();
    copy_tree(&mocks().join("dirhome"), root);
    let path = root.join("knowledge-architect.toml");
    let text = std::fs::read_to_string(&path).expect("the copy's manifest");
    std::fs::write(&path, format!("{text}\n[rules]\nkept = true\n")).expect("the table is added");
    git(root, &["init", "-q"]);
    git(root, &["add", "-A"]);
    let manifest = Manifest::load(root).expect("the copy's manifest");
    let id = || {
        cli::Command::Id(cli::IdArgs {
            ids: vec!["a-free-id".to_string()],
        })
    };
    let mut extensions: Vec<Box<dyn Extension>> = vec![Box::new(ClaimsRules)];
    let with = cli::run(id(), &manifest, &[], &mut extensions);
    assert!(with.is_ok(), "{with:?}");
    let without = cli::run(id(), &manifest, &[], &mut []);
    assert!(without.is_err(), "no extension claims the table");
}

/// Generates a file in a directory that the tree does not hold.
#[derive(Default)]
struct ListingNowhere;

impl Extension for ListingNowhere {
    fn tables(&self) -> &'static [&'static str] {
        &[]
    }

    fn resolve(&mut self, _: &Manifest) -> Resolution {
        let mut resolution = Resolution::default();
        resolution
            .generated
            .push(PathBuf::from("nowhere/listing.md"));
        resolution
    }

    fn checks(&self) -> &'static [&'static str] {
        &[]
    }

    fn dump(&self, _: &Model) -> Vec<DumpRow> {
        Vec::new()
    }

    fn prepare(
        &mut self,
        _: &Manifest,
        _: &Model,
        _: Tree<'_>,
        _: Purpose,
    ) -> Result<Box<dyn Prepared>, String> {
        Ok(Box::new(NowherePrepared))
    }
}

struct NowherePrepared;

impl Prepared for NowherePrepared {
    fn check(&self, _: &Model, _: &Manifest, _: &Inputs) -> ExtensionReport {
        ExtensionReport::default()
    }

    fn check_message(&self, _: &Document) -> Vec<Finding> {
        Vec::new()
    }

    fn generated(&self, _: &Model, _: &Manifest) -> Vec<knowledge_architect::extension::Generated> {
        vec![knowledge_architect::extension::Generated {
            rel: PathBuf::from("nowhere/listing.md"),
            text: "listing\n".to_string(),
            action: "regenerate it",
        }]
    }
}

/// `check --fix` creates no directory for the file of an extension. It refuses with 2 and writes
/// nothing.
#[test]
fn check_fix_refuses_a_destination_whose_directory_is_missing() {
    let scratch =
        tempfile::TempDir::with_prefix("klarch-fix-nowhere-").expect("a scratch directory");
    let root = scratch.path();
    copy_tree(&mocks().join("dirhome"), root);
    git(root, &["init", "-q"]);
    git(root, &["add", "-A"]);
    let manifest = Manifest::load(root).expect("the copy's manifest");
    let mut extensions: Vec<Box<dyn Extension>> = vec![Box::new(ListingNowhere)];
    let outcome = cli::run(
        cli::Command::Check(cli::CheckArgs {
            fix: true,
            staged: false,
        }),
        &manifest,
        &[],
        &mut extensions,
    );
    assert_eq!(outcome, Ok(std::process::ExitCode::from(2)));
    assert!(!root.join("nowhere").exists());
}

/// A binary may take our commands and describe nothing of itself. Its help must then not show the
/// comment that we wrote for its author.
#[test]
fn a_binary_that_describes_nothing_shows_no_description() {
    use clap::{CommandFactory, Parser};

    #[derive(Parser)]
    struct Bare {
        #[command(subcommand)]
        command: cli::Command,
    }

    let command = Bare::command();
    assert_eq!(command.get_about(), None);
    assert_eq!(command.get_long_about(), None);
}

/// The author of an extension can pin a copied mock to `CHECKER_VERSION` instead of finding out the
/// version. In such a copy "fixture" is refused.
#[test]
fn a_copied_mock_pinned_to_the_exported_version_is_accepted() {
    // Our crates share one version, per `design@knowledge-architect@version-lockstep`, so the
    // version of this package is the library's. The refusal reads the constant too, so without this
    // line a wrong constant would pass.
    assert_eq!(
        knowledge_architect::CHECKER_VERSION,
        env!("CARGO_PKG_VERSION")
    );
    let mock = mocks().join("core");
    let text = std::fs::read_to_string(mock.join(knowledge_architect::MANIFEST_NAME))
        .expect("the mock's manifest");
    let scratch =
        tempfile::TempDir::with_prefix("klarch-api-version-").expect("a scratch directory");
    let root = scratch.path();
    assert!(text.contains("checker-version = \"fixture\""), "{text}");
    let write = |version: &str| {
        let pinned = text.replace(
            "checker-version = \"fixture\"",
            &format!("checker-version = \"{version}\""),
        );
        std::fs::write(root.join(knowledge_architect::MANIFEST_NAME), pinned)
            .expect("the copied manifest");
        Manifest::find(root).expect("the copied manifest parses")
    };
    assert!(cli::refuse_another_version(&write("fixture"), &[]).is_err());
    let accepted = cli::refuse_another_version(&write(knowledge_architect::CHECKER_VERSION), &[]);
    assert_eq!(accepted, Ok(()));
}

/// Generates the same file, but prepares over the checkout alone and refuses the index or a commit.
struct ListingCheckoutOnly;

impl Extension for ListingCheckoutOnly {
    fn tables(&self) -> &'static [&'static str] {
        &[]
    }

    fn resolve(&mut self, manifest: &Manifest) -> Resolution {
        Listing.resolve(manifest)
    }

    fn checks(&self) -> &'static [&'static str] {
        &[]
    }

    fn dump(&self, _: &Model) -> Vec<DumpRow> {
        Vec::new()
    }

    fn prepare(
        &mut self,
        _: &Manifest,
        _: &Model,
        tree: Tree<'_>,
        _: Purpose,
    ) -> Result<Box<dyn Prepared>, String> {
        match tree {
            Tree::Checkout(_) => Ok(Box::new(ListingPrepared)),
            Tree::Snapshot(_) => Err("this extension reads the checkout only".into()),
        }
    }
}

/// If the generated files of the staged tree cannot be computed, nobody can tell whether a fix
/// would spoil a partial commit. The run refuses and writes nothing, per
/// `design@check@fix-refuses-to-spoil-a-partial-commit`.
#[test]
fn check_fix_refuses_when_the_staged_side_cannot_be_computed() {
    let scratch =
        tempfile::TempDir::with_prefix("klarch-fix-no-snapshot-").expect("a scratch directory");
    let root = scratch.path();
    copy_tree(&mocks().join("dirhome"), root);
    git(root, &["init", "-q"]);
    git(root, &["add", "-A"]);
    git(
        root,
        &[
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "the base",
        ],
    );
    let readme = std::fs::read_to_string(root.join("README.md")).expect("the README");
    std::fs::write(root.join("README.md"), format!("{readme}\nStaged.\n")).expect("an edit");
    git(root, &["add", "README.md"]);
    let manifest = Manifest::load(root).expect("the copy's manifest");
    let mut extensions: Vec<Box<dyn Extension>> = vec![Box::new(ListingCheckoutOnly)];
    let outcome = cli::run(
        cli::Command::Check(cli::CheckArgs {
            fix: true,
            staged: false,
        }),
        &manifest,
        &[],
        &mut extensions,
    );
    assert_eq!(outcome, Ok(std::process::ExitCode::from(2)));
    assert!(
        !root.join("listing.md").exists(),
        "no generated file is written"
    );
}

/// `generate --staged` stages no file of an extension if the index does not hold its directory.
#[test]
fn index_staged_refuses_a_destination_whose_directory_is_not_staged() {
    let scratch = tempfile::TempDir::with_prefix("klarch-index-staged-nowhere-")
        .expect("a scratch directory");
    let root = scratch.path();
    copy_tree(&mocks().join("dirhome"), root);
    git(root, &["init", "-q"]);
    git(root, &["add", "-A"]);
    let manifest = Manifest::load(root).expect("the copy's manifest");
    let mut extensions: Vec<Box<dyn Extension>> = vec![Box::new(ListingNowhere)];
    let outcome = cli::run(
        cli::Command::Generate(cli::GenerateArgs { staged: true }),
        &manifest,
        &[],
        &mut extensions,
    );
    let error = outcome.expect_err("the destination is refused");
    assert!(
        error.contains(
            "nowhere: the directory this file is generated into is not in the staged tree"
        ),
        "{error}"
    );
    let staged = std::process::Command::new("git")
        .args(["ls-files", "nowhere"])
        .current_dir(root)
        .output()
        .expect("git runs");
    assert!(staged.stdout.is_empty(), "nothing is staged");
}

/// The arguments of `init` for a project at `path`, with no option.
fn init_args(path: &Path) -> cli::InitArgs {
    cli::InitArgs {
        path: Some(path.to_path_buf()),
        name: None,
        components: Vec::new(),
        rust: false,
        vcs: None,
    }
}

/// `init` and `new-component` end with a check. They have to apply the extensions to the manifest
/// they just wrote, or that check would report `listing.md` as missing.
#[test]
fn init_and_new_component_configure_the_manifest_they_wrote() {
    let scratch =
        tempfile::TempDir::with_prefix("klarch-init-extension-").expect("a scratch directory");
    let root = scratch.path().join("p");
    let mut extensions: Vec<Box<dyn Extension>> = vec![Box::new(Listing)];
    let code = cli::init(init_args(&root), &[], &[], &[], &mut extensions).expect("init runs");
    assert_eq!(code, std::process::ExitCode::SUCCESS);
    assert!(root.join("listing.md").is_file());

    let manifest = Manifest::load(&root).expect("the new project's manifest");
    let mut extensions: Vec<Box<dyn Extension>> = vec![Box::new(Listing)];
    let dir = root.join("svc");
    let code = cli::run(
        cli::Command::NewComponent(cli::NewComponentArgs {
            dir,
            description: "Test extension component".into(),
        }),
        &manifest,
        &[],
        &mut extensions,
    )
    .expect("new-component runs");
    assert_eq!(code, std::process::ExitCode::SUCCESS);

    let manifest = Manifest::load(&root).expect("the manifest with the new Component");
    let code = cli::run(
        cli::Command::Check(cli::CheckArgs {
            fix: false,
            staged: false,
        }),
        &manifest,
        &[],
        &mut extensions,
    )
    .expect("the check runs");
    assert_eq!(code, std::process::ExitCode::SUCCESS);
}

/// `new-component` compares its directory with the project's root. If the root was given as a
/// relative path and is not resolved first, the directory is refused as outside the project.
#[test]
fn new_component_accepts_a_relative_root() {
    // No relative path leads to another drive, and on Windows the temporary directory can be on
    // one. The scratch directory then goes into the target directory. It is a repository of its
    // own, since ours ignores the target directory.
    let cwd = std::env::current_dir().expect("the working directory");
    let scratch =
        tempfile::TempDir::with_prefix("klarch-relative-root-").expect("a scratch directory");
    let scratch = if scratch.path().components().next() == cwd.components().next() {
        scratch
    } else {
        tempfile::TempDir::with_prefix_in("klarch-relative-root-", env!("CARGO_TARGET_TMPDIR"))
            .expect("a scratch directory")
    };
    git(scratch.path(), &["init", "-q"]);
    let root = scratch.path().join("p");
    let code = cli::init(init_args(&root), &[], &[], &[], &mut []).expect("init runs");
    assert_eq!(code, std::process::ExitCode::SUCCESS);

    // The same root, relative to the working directory of the test.
    let named = |path: &Path| -> Vec<std::ffi::OsString> {
        path.components()
            .filter(|c| matches!(c, std::path::Component::Normal(_)))
            .map(|c| c.as_os_str().to_owned())
            .collect()
    };
    let relative: PathBuf = std::iter::repeat_n("..".into(), named(&cwd).len())
        .chain(named(&root))
        .collect();
    assert!(relative.is_relative() && relative.join("knowledge-architect.toml").is_file());
    let manifest = Manifest::load(&relative).expect("the manifest, from a relative root");
    let code = cli::run(
        cli::Command::NewComponent(cli::NewComponentArgs {
            description: "Test extension component".into(),
            dir: relative.join("svc"),
        }),
        &manifest,
        &[],
        &mut [],
    )
    .expect("new-component runs");
    assert_eq!(code, std::process::ExitCode::SUCCESS);
    assert!(root.join("svc/README.md").is_file());
}

/// A source file with one string that holds a citation. The string is data if the file lies in a
/// directory of checker source, and prose otherwise, per
/// `design@check@checker-source-literals-are-data`.
const TOOL: &str = "tool/src/lib.rs";

/// How the strings of [`TOOL`] were read.
fn tool_literals(model: &Model) -> String {
    model
        .documents()
        .iter()
        .filter(|d| d.rel == Path::new(TOOL))
        .map(|d| format!("{:?}\n", d.literals))
        .collect()
}

/// Reports how the strings of [`TOOL`] were read, through its `dump` and in the generated
/// `literals.md`.
#[derive(Default)]
struct ToolLiterals {
    dumped: std::sync::Arc<std::sync::Mutex<String>>,
}

impl Extension for ToolLiterals {
    fn tables(&self) -> &'static [&'static str] {
        &[]
    }

    fn resolve(&mut self, _: &Manifest) -> Resolution {
        let mut resolution = Resolution::default();
        resolution.generated.push(PathBuf::from("literals.md"));
        resolution
    }

    fn checks(&self) -> &'static [&'static str] {
        &[]
    }

    fn dump(&self, model: &Model) -> Vec<DumpRow> {
        *self.dumped.lock().expect("the record") = tool_literals(model);
        Vec::new()
    }

    fn prepare(
        &mut self,
        _: &Manifest,
        _: &Model,
        _: Tree<'_>,
        _: Purpose,
    ) -> Result<Box<dyn Prepared>, String> {
        Ok(Box::new(ToolLiteralsPrepared))
    }
}

struct ToolLiteralsPrepared;

impl Prepared for ToolLiteralsPrepared {
    fn check(&self, _: &Model, _: &Manifest, _: &Inputs) -> ExtensionReport {
        ExtensionReport::default()
    }

    fn check_message(&self, _: &Document) -> Vec<Finding> {
        Vec::new()
    }

    fn generated(
        &self,
        model: &Model,
        _: &Manifest,
    ) -> Vec<knowledge_architect::extension::Generated> {
        vec![knowledge_architect::extension::Generated {
            rel: PathBuf::from("literals.md"),
            text: tool_literals(model),
            action: "regenerate it",
        }]
    }
}

/// A copy of `dirhome` with [`TOOL`], staged. It is removed when dropped.
fn dirhome_with_a_tool(tag: &str) -> tempfile::TempDir {
    let scratch =
        tempfile::TempDir::with_prefix(format!("klarch-{tag}-")).expect("a scratch directory");
    let root = scratch.path();
    copy_tree(&mocks().join("dirhome"), root);
    std::fs::create_dir_all(root.join("tool/src")).expect("the tool's directory");
    std::fs::write(
        root.join(TOOL),
        "pub fn f() {\n    println!(\"{}\", \"`design@dirhome@dir-anchor`\");\n}\n",
    )
    .expect("the tool's source");
    git(root, &["init", "-q"]);
    git(root, &["add", "-A"]);
    scratch
}

/// `cli::run` has to pass the directories of checker source on. If it passed none, the program
/// would still build, and an extension would generate its file from another reading of the project.
/// The next two tests ask the same of `model` and `new-component`.
#[test]
fn run_hands_index_the_checker_directories() {
    let scratch = dirhome_with_a_tool("run-checker-index");
    let root = scratch.path();
    let manifest = Manifest::load(root).expect("the copy's manifest");
    let tool = root.join("tool");
    let index = |checker: &[&Path]| {
        let mut extensions: Vec<Box<dyn Extension>> = vec![Box::<ToolLiterals>::default()];
        let code = cli::run(
            cli::Command::Generate(cli::GenerateArgs { staged: false }),
            &manifest,
            checker,
            &mut extensions,
        )
        .expect("the index runs");
        assert_eq!(code, std::process::ExitCode::SUCCESS);
        std::fs::read_to_string(root.join("literals.md")).expect("the generated file")
    };
    assert_eq!(index(&[&tool]), "Data\n");
    assert_eq!(index(&[]), "Prose\n");
}

/// The same for `model`, seen through the `dump` of an extension.
#[test]
fn run_hands_model_the_checker_directories() {
    let scratch = dirhome_with_a_tool("run-checker-model");
    let root = scratch.path();
    let manifest = Manifest::load(root).expect("the copy's manifest");
    let tool = root.join("tool");
    let dumped = |checker: &[&Path]| {
        let extension = ToolLiterals::default();
        let record = extension.dumped.clone();
        let mut extensions: Vec<Box<dyn Extension>> = vec![Box::new(extension)];
        let code = cli::run(cli::Command::Model, &manifest, checker, &mut extensions)
            .expect("the model is dumped");
        assert_eq!(code, std::process::ExitCode::SUCCESS);
        let seen = record.lock().expect("the record");
        seen.clone()
    };
    assert_eq!(dumped(&[&tool]), "Data\n");
    assert_eq!(dumped(&[]), "Prose\n");
}

/// The same for `new-component`. The check it ends with reports the string only if its directory is
/// not given.
#[test]
fn run_hands_new_component_the_checker_directories() {
    let scratch =
        tempfile::TempDir::with_prefix("klarch-run-checker-new-").expect("a scratch directory");
    let root = scratch.path().join("p");
    let code = cli::init(init_args(&root), &[], &[], &[], &mut []).expect("init runs");
    assert_eq!(code, std::process::ExitCode::SUCCESS);
    std::fs::create_dir_all(root.join("tool/src")).expect("the tool's directory");
    std::fs::write(
        root.join(TOOL),
        "pub fn f() {\n    println!(\"{}\", \"`design@p@no-such-entry`\");\n}\n",
    )
    .expect("the tool's source");
    let tool = root.join("tool");
    let add = |dir: &str, checker: &[&Path]| {
        let manifest = Manifest::load(&root).expect("the project's manifest");
        cli::run(
            cli::Command::NewComponent(cli::NewComponentArgs {
                description: "Test extension component".into(),
                dir: root.join(dir),
            }),
            &manifest,
            checker,
            &mut [],
        )
        .expect("new-component runs")
    };
    assert_eq!(add("covered", &[&tool]), std::process::ExitCode::SUCCESS);
    assert_eq!(add("live", &[]), std::process::ExitCode::FAILURE);
}

/// Generates the file `listed` and raises one finding with `fix`, so that `check --fix` has nothing
/// else to refuse.
struct Fixing {
    listed: PathBuf,
    fix: Fix,
}

impl Extension for Fixing {
    fn tables(&self) -> &'static [&'static str] {
        &[]
    }

    fn resolve(&mut self, _: &Manifest) -> Resolution {
        let mut resolution = Resolution::default();
        resolution.generated.push(self.listed.clone());
        resolution
    }

    fn checks(&self) -> &'static [&'static str] {
        &["fixing"]
    }

    fn dump(&self, _: &Model) -> Vec<DumpRow> {
        Vec::new()
    }

    fn prepare(
        &mut self,
        _: &Manifest,
        _: &Model,
        _: Tree<'_>,
        _: Purpose,
    ) -> Result<Box<dyn Prepared>, String> {
        Ok(Box::new(FixingPrepared {
            listed: self.listed.clone(),
            fix: self.fix.clone(),
        }))
    }
}

struct FixingPrepared {
    listed: PathBuf,
    fix: Fix,
}

impl Prepared for FixingPrepared {
    fn check(&self, _: &Model, _: &Manifest, _: &Inputs) -> ExtensionReport {
        let mut report = ExtensionReport::default();
        report.findings.push(Finding::from(
            Custom::in_file(
                "fixing",
                "check",
                Path::new("README.md"),
                "a finding whose fix is under test",
                "nothing",
            )
            .with_fix(self.fix.clone()),
        ));
        report
    }

    fn check_message(&self, _: &Document) -> Vec<Finding> {
        Vec::new()
    }

    fn generated(&self, _: &Model, _: &Manifest) -> Vec<knowledge_architect::extension::Generated> {
        vec![knowledge_architect::extension::Generated {
            rel: self.listed.clone(),
            text: LISTED.to_string(),
            action: "regenerate it",
        }]
    }
}

/// What `Fixing` generates, and what the fixes of `write` hold.
const LISTED: &str = "listed\n";

/// Every file under `dir` with its bytes, except those of `.git`. Links are not followed.
fn files(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).expect("a readable directory") {
        let entry = entry.expect("an entry");
        let kind = entry.file_type().expect("a file type");
        if entry.file_name() == ".git" || kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            out.extend(files(&entry.path()));
        } else {
            out.push((entry.path(), std::fs::read(entry.path()).expect("a file")));
        }
    }
    out.sort();
    out
}

/// Runs `check --fix` with `Fixing` over a copy of `dirhome`, which `prepare` may change first. An
/// empty directory `outside` lies beside the copy. `listed` and `fix` are given the root of the
/// copy. Returns the exit code, and whether a file of either directory changed.
fn fix_with(
    tag: &str,
    listed: impl Fn(&Path) -> PathBuf,
    fix: impl Fn(&Path) -> Fix,
    prepare: impl Fn(&Path),
) -> (std::process::ExitCode, bool) {
    let scratch = tempfile::TempDir::with_prefix(format!("klarch-apply-{tag}-"))
        .expect("a scratch directory");
    let root = scratch.path().join("project");
    copy_tree(&mocks().join("dirhome"), &root);
    std::fs::create_dir_all(scratch.path().join("outside")).expect("a directory");
    prepare(&root);
    git(&root, &["init", "-q"]);
    git(&root, &["add", "-A"]);
    let before = files(scratch.path());
    let manifest = Manifest::load(&root).expect("the copy's manifest");
    let mut extensions: Vec<Box<dyn Extension>> = vec![Box::new(Fixing {
        listed: listed(&root),
        fix: fix(&root),
    })];
    configure(
        &mut Manifest::load(&root).expect("the manifest"),
        &mut extensions,
    );
    let code = cli::run(
        cli::Command::Check(cli::CheckArgs {
            fix: true,
            staged: false,
        }),
        &manifest,
        &[],
        &mut extensions,
    )
    .expect("the run reaches its outcome");
    (code, files(scratch.path()) != before)
}

fn write(path: &str) -> impl Fn(&Path) -> Fix + '_ {
    move |_| Fix::Write {
        path: PathBuf::from(path),
        text: LISTED.to_string(),
    }
}

fn plain(path: &str) -> impl Fn(&Path) -> PathBuf + '_ {
    move |_| PathBuf::from(path)
}

/// A fix that an extension asks for may only write a listed generated file, per
/// `design@check@fix-scope`. Removing one or writing another is refused with nothing written. The
/// last case shows that the same extension can write its own file. It ends with 1 because the
/// finding stays.
#[test]
fn apply_refuses_a_fix_of_an_unlisted_kind_or_file() {
    let none = |_: &Path| {};
    let remove = |_: &Path| Fix::Remove {
        path: PathBuf::from("listed.md"),
    };
    // The file is there and current, so its removal is the only fix of the run that names it.
    let present = |root: &Path| std::fs::write(root.join("listed.md"), LISTED).unwrap();
    assert_eq!(
        fix_with("remove", plain("listed.md"), remove, present),
        (std::process::ExitCode::from(2), false)
    );
    assert_eq!(
        fix_with("another", plain("listed.md"), write("README.md"), none),
        (std::process::ExitCode::from(2), false)
    );
    assert_eq!(
        fix_with("unlisted", plain("listed.md"), write("other.md"), none),
        (std::process::ExitCode::from(2), false)
    );
    assert_eq!(
        fix_with("admitted", plain("listed.md"), write("listed.md"), none),
        (std::process::ExitCode::FAILURE, true)
    );
}

/// An extension lists its own outputs, so it can name a path outside the project. A path that is
/// absolute or holds `..` or `.` is refused, with nothing written.
#[test]
fn apply_refuses_a_path_that_is_not_plain() {
    let none = |_: &Path| {};
    for (tag, path) in [("dotdot", "../outside/listed.md"), ("dot", "./listed.md")] {
        assert_eq!(
            fix_with(tag, plain(path), write(path), none),
            (std::process::ExitCode::from(2), false),
            "{path}"
        );
    }
    let absolute = |root: &Path| root.join("listed.md");
    assert_eq!(
        fix_with(
            "absolute",
            absolute,
            |root| Fix::Write {
                path: root.join("listed.md"),
                text: LISTED.to_string(),
            },
            none
        ),
        (std::process::ExitCode::from(2), false)
    );
}

/// Here the path is plain, but a directory on the way is a link that leads out of the project. The
/// write is refused.
#[test]
fn apply_refuses_a_path_through_a_symbolic_link() {
    // The link would stop the run in phase 2, so the manifest keeps it out of the walk.
    let linked = |root: &Path| {
        link_dir(root.join("../outside"), root.join("linked"));
        let manifest = root.join("knowledge-architect.toml");
        let text = std::fs::read_to_string(&manifest).expect("the manifest");
        let kept = text.replace("skip-files = []", "skip-files = [\"linked\"]");
        assert_ne!(kept, text, "the mock declares no skipped file");
        std::fs::write(manifest, kept).expect("the manifest");
    };
    assert_eq!(
        fix_with(
            "link",
            plain("linked/listed.md"),
            write("linked/listed.md"),
            linked
        ),
        (std::process::ExitCode::from(2), false)
    );
}

/// An extension cannot take over what people write, or what the tool depends on, by listing it as
/// its output. Case makes no difference.
///
/// `admitted` in `path@check@src/commands/apply.rs` lists such paths by hand, so a path added there
/// needs a line here. `.knowledge-architect/handbook-src`, `.knowledge-architect/history` and
/// `.git` are listed there and have none yet.
#[test]
fn generated_writes_preserve_project_inputs() {
    for path in [
        "AGENTS.md",
        "Agents.MD",
        ".Claude/Agents/Knowledge-Architect/x.md",
        ".gitignore",
        "knowledge-architect.toml",
        ".knowledge-architect/local.md",
        ".knowledge-architect/worktrees/session",
    ] {
        let result = fix_with("reserved", plain(path), write(path), |root| {
            if path.starts_with(".knowledge-architect/") {
                std::fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
            }
        });
        assert_eq!(result, (std::process::ExitCode::from(2), false), "{path}");
    }
}

/// A hard link gives the file a second name, outside the project. Writing into the file would
/// change it there too, and replacing it would separate the two. Every directory on the way is an
/// ordinary one, so looking for symbolic links is not enough.
#[test]
fn generated_writes_preserve_other_names() {
    let result = fix_with("alias", plain("listed.md"), write("listed.md"), |root| {
        let outside = root.parent().unwrap().join("outside/owned.txt");
        std::fs::write(&outside, "Keep my data.").unwrap();
        std::fs::hard_link(outside, root.join("listed.md")).unwrap();
    });
    assert_eq!(result, (std::process::ExitCode::from(2), false));
}
