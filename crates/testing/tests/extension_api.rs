//! An extension written against the library's public paths alone, run as an extension's own
//! tests run it.
//!
//! The claim is that the public API suffices to write an extension and to test it over a mock
//! project: configure it, gather the inputs, run phases 1 to 3, then the last phase with the
//! extension prepared. An integration test is compiled as a separate crate, so a public item
//! this file needs that the facade leaves private is a compile error here.

mod links;

use std::path::{Path, PathBuf};

use knowledge_architect::document::Observation;
use knowledge_architect::extension::{
    configure, DumpRow, Extension, ExtensionReport, Inputs, Prepared, Purpose, Resolution, Tree,
};
use knowledge_architect::{cli, Custom, Document, Finding, Fix, Manifest, Model};
use knowledge_architect_check::commands::{
    self, CheckEnd, CheckMode, FixedFile, IndexMode, IndexOutcome, IndexState,
};
use knowledge_architect_check::{CommitId, Source};
use knowledge_architect_testing::{foundation, run_with, CHECKS};
use links::link_dir;

/// The mock projects of this crate. A test here runs in process, and no command refuses a pin there.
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
        // Exhaustive on purpose: a new tree kind must make an extension say how it reads it.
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
        // Each line of a summary starts with a newline, as `check`'s lines do.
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
    let root = mocks().join("dirhome");
    let mut manifest = Manifest::load(&root).expect("the mock project's manifest");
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

    // The line the heading is on, read from the file rather than from the model, so the
    // observation's line number is what is checked.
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
    // `changelog` runs where the manifest declares `[changelog]` alone, which dirhome does not.
    let mut checks: Vec<&str> = CHECKS
        .iter()
        .copied()
        .filter(|c| *c != "changelog")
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

/// An extension that generates one file, `listing.md`: the number of walked documents.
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

/// The same generated file, from an extension that prepares for the first check of a run and
/// cannot prepare for any later one.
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

/// Copy `from` into `to`, recursively.
fn copy_tree(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).expect("the destination");
    for entry in std::fs::read_dir(from).expect("a readable directory") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("a copy");
        }
    }
}

/// Run git in `dir`, with the per-user ignore file pinned away, as the binary tests do.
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

/// The claim: `check --fix` writes an extension's generated file,
/// prepared for the index, and the check that follows, prepared for the check, finds it current.
/// Mutation checked: leaving the extensions out of the generated list leaves the file missing,
/// and the run fails.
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

/// The claim: `index --staged` says in its outcome what it did with an extension's generated
/// file, staged and its working copy out of date on a first run, then already current. Mutation
/// checked: `(rel, IndexState::Staged)` made `(rel, IndexState::Rewritten)` where `index_staged`
/// extends its files; caught.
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

/// The claim: `check --fix` lists in its outcome the extension's file it wrote, beside the
/// judgement of the final check. Mutation checked: `FixedFile::Regenerated(rel)` made
/// `FixedFile::Installed(rel)` where `into_working_tree` records a generated file it wrote; caught.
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

/// An extension whose check raises one finding carrying `fix`, and whose message check raises
/// one finding with no place where `message_finding`.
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

/// The claim: an extension's fix that writes a generated file with bytes its generator did not
/// compute is refused before any write, whoever raised it, per `design@check@safe-fix-definition`.
/// Mutation checked: in `admitted`, `if listed == text {` made `if true {`; caught.
#[test]
fn check_fix_refuses_a_write_of_bytes_no_generator_computed() {
    let index = "docs/open-issues/index.md";
    let (scratch, manifest, mut extensions) = configured_copy(
        "fix-foreign-bytes",
        Box::new(MisFixing {
            fix: Some(Fix::Write {
                path: PathBuf::from(index),
                text: "not a listing\n".to_string(),
            }),
            message_finding: false,
        }),
    );
    let before = std::fs::read_to_string(scratch.path().join(index)).expect("the index");
    let outcome =
        commands::check(&manifest, CheckMode::Fix, &[], &mut extensions).expect("the fix runs");
    assert_eq!(outcome.fixed, []);
    assert!(
        matches!(&outcome.end, CheckEnd::Refused(why) if why.contains(index)),
        "{:?}",
        outcome.end
    );
    assert_eq!(
        std::fs::read_to_string(scratch.path().join(index)).expect("the index"),
        before
    );
}

/// The claim: in `commits`, an extension's message finding with no place is a finding of its
/// commit's message as a whole, so it names its commit. Mutation checked: the arm of `relabelled`
/// that sets the source of a finding with none removed; caught.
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

/// The claim: once `check --fix` has written a file, a final check that cannot run exits 1, not
/// 2, since 2 promises a caller an untouched tree. The extension prepares for the first check,
/// whose findings carry the fix, and refuses the final one. Mutation checked: passing the final check's
/// error through makes `cli::run` return it, which a binary exits 2 on.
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

/// An extension that claims a table and holds no check.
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

/// The claim: a command of `query`, which links no extension, reads a project with an extension's table
/// as the binary that registers the extension reads it, since `cli::run` configures the manifest before
/// it dispatches, per `design@query@a-function-takes-a-configured-manifest`.
/// `id` is the command that gates on phase 1: with the extension it answers, and with none it refuses the table.
/// Mutation checked: `configure` removed from `cli::run` refuses the table with the extension too.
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

/// An extension whose generated file sits in a directory the tree does not hold.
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

/// The claim: a generated destination in a directory the tree does not hold makes the run exit 2
/// with nothing written, and no directory is created for it: the registers check, not a writer,
/// reports a missing home. Mutation checked: creating the missing directory before the write
/// fails it. Dropping the refusal alone survives, since the write then fails with the same code;
/// the refusal's own contribution is a message naming the directory.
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

/// The claim: a binary that flattens `check`'s commands and describes nothing of itself shows no
/// description, rather than the doc comment `check` writes for a binary's author.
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

/// The claim: a copy of a mock project outside its library's directory, where `"fixture"` is
/// refused, is accepted when its manifest pins `CHECKER_VERSION`, so a test names the version
/// from the library it links rather than from a manifest of its repository.
#[test]
fn a_copied_mock_pinned_to_the_exported_version_is_accepted() {
    // This package and the library's carry one version, per
    // `design@knowledge-architect@version-lockstep`, so its package version is the library's. The refusal
    // reads the constant as well, so without this line a wrong constant would pass.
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

/// The same generated file, from an extension that prepares over the checkout and refuses a
/// snapshot.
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

/// The claim: where the index differs from HEAD and the staged tree's generated files cannot be
/// computed for a reason other than an unmerged index or a staged stop, `check --fix` refuses,
/// exit 2, and writes no generated file, rather than skipping the comparison in silence.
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

/// The claim: `index --staged` refuses, staging nothing, a generated file whose directory the
/// staged tree does not hold, as `index` refuses one the working tree does not hold.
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

/// `init`'s arguments for a project at `path`, with no flag.
fn init_args(path: &Path) -> cli::InitArgs {
    cli::InitArgs {
        path: Some(path.to_path_buf()),
        name: None,
        components: Vec::new(),
        rust: false,
        command: None,
        vcs: None,
    }
}

/// The claims: `init` and `new-component`, run by a binary that registers an extension, configure
/// the manifest they wrote before the walk of the check they end with, so an extension's generated
/// file is outside that walk and current, and a check run afterwards agrees with theirs. Mutation
/// checked: removing the call of `configure` from `finish` makes `init` exit 1, reporting
/// `listing.md` missing; skipping it only once the Component `svc` exists makes `new-component`
/// exit 1 with the same finding.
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

/// The claim: `new-component` over a manifest loaded from a relative root adds the Component, as
/// over the same root given absolute. Mutation checked: comparing DIR with the root as loaded,
/// unresolved, refuses it as outside the project.
#[test]
fn new_component_accepts_a_relative_root() {
    // On the drive of the working directory, since no relative path leads to another one: the
    // temporary directory where it is on that drive, else the target directory, where the
    // temporary directory can be on another drive on Windows. Not the target directory first:
    // in a slot of the worktree pool it lies under `.git/klarch/`, a git directory, where `init`
    // refuses a project. A repository of its own, since this one ignores the target directory.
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

    // The same root, relative to the working directory the test runs in.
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

/// The tool's source the tests of the checker directories plant: one unbound string literal,
/// which the walk reads as data under a checker directory and as prose elsewhere, per
/// `design@check@checker-source-literals-are-data`.
const TOOL: &str = "tool/src/lib.rs";

/// How the walk read the string literals of [`TOOL`], one line per walked copy.
fn tool_literals(model: &Model) -> String {
    model
        .documents()
        .iter()
        .filter(|d| d.rel == Path::new(TOOL))
        .map(|d| format!("{:?}\n", d.literals))
        .collect()
}

/// An extension that reports how the walk read the literals of [`TOOL`]: its `dump` records it,
/// and it generates `literals.md` holding it.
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

/// A copy of `dirhome` under the temporary directory, `tag` naming it, with [`TOOL`] citing an
/// entry, every file staged. It is removed when dropped.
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

/// The claim: `cli::run` hands `index` the checker directories it is given, so an extension
/// generates its file over a walk that reads the literals under one of them as data; with none,
/// as prose. Mutation checked: in `run` of `path@cli@src/cli/mod.rs`,
/// `commands::index(manifest, mode, checker, extensions)` made
/// `commands::index(manifest, mode, &[], extensions)`; caught.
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

/// The claim: `cli::run` hands `model` the checker directories it is given, so the model it
/// dumps, which an extension's `dump` receives, reads the literals under one of them as data; with
/// none, as prose. Mutation checked: in `run` of `path@cli@src/cli/mod.rs`,
/// `Command::Model => commands::model(manifest, checker, extensions),` made
/// `Command::Model => commands::model(manifest, &[], extensions),`; caught.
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

/// The claim: `cli::run` hands `new-component` the checker directories it is given, so the check
/// it ends with reads a literal under one of them as data, and a reference in it that names no
/// entry is no finding; with none, it is, and the run exits 1. Mutation checked: in `run` of
/// `path@cli@src/cli/mod.rs`,
/// `knowledge_architect_create::new_component(manifest, &args.dir, checker, extensions)` made
/// `knowledge_architect_create::new_component(manifest, &args.dir, &[], extensions)`; caught.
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

/// An extension that generates one file at `listed` and whose check reports one finding carrying
/// `fix`, so a fix of an extension's `Custom` reaches `check --fix` with nothing else to refuse it.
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

/// What `Fixing` generates, and what its write fixes hold.
const LISTED: &str = "listed\n";

/// Every file under `dir`, `.git` left out, with its bytes, without following a link.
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

/// Run `check --fix` over a copy of `dirhome` beside an empty directory `outside`, with `Fixing`
/// listing `listed` and fixing by `fix`, each given the copy's root; `prepare` shapes the copy
/// first. The exit code, and whether any file of the copy or of `outside` changed.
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

/// The claim, per `design@check@fix-scope`: `check --fix` refuses, exit 2 with nothing written, a fix
/// of an extension's `Custom` that is not a write of a listed generated file: a removal of one, and
/// a write of a file the run does not list. The same extension with a write of its listed file
/// writes it, exit 1 since its finding stays. Mutations checked: `holds(&listed.generated)` made
/// `true` in `admitted` of `path@check@src/commands/apply.rs` writes the unlisted file; the
/// `Fix::Remove` arm made to accept any path removes the generated one.
#[test]
fn apply_refuses_a_fix_of_an_unlisted_kind_or_file() {
    let none = |_: &Path| {};
    let remove = |_: &Path| Fix::Remove {
        path: PathBuf::from("listed.md"),
    };
    // Current, so the generated check carries no write of it, which would refuse the set as a
    // second fix of one file.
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

/// The claim: `check --fix` refuses, exit 2 with nothing written, a fix whose path is not a plain
/// path under the root, though the extension lists that very path as generated: with `..`, with
/// `.`, and absolute. Mutation checked: the `plain` test of `admitted` made `true` writes outside
/// the project through `..`.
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

/// The claim: `check --fix` refuses, exit 2 with nothing written, a fix whose path goes through a
/// symbolic link on disk, here a directory of the project that links to one outside it. Mutation
/// checked: the loop over `refuse_a_link` in `apply` of `path@check@src/commands/apply.rs` removed
/// writes the file outside the project.
#[test]
fn apply_refuses_a_path_through_a_symbolic_link() {
    // The walk reads no document through a link, so the manifest keeps it out, as its finding says.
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

/// Listing a destination cannot transfer ownership of project guidance
/// or private data. Mutation removes the reserved-path comparison.
#[test]
fn generated_writes_preserve_project_inputs() {
    for path in [
        "AGENTS.md",
        "Agents.MD",
        ".Claude/Agents/Knowledge-Architect/x.md",
        ".gitignore",
        "knowledge-architect.toml",
        ".knowledge-architect/local.md",
        ".knowledge-architect/methodology.toml",
        ".knowledge-architect/STATE/file",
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

/// A hard link would overwrite another file even though every ancestor
/// is a plain directory. Mutation bypasses the link-count refusal.
#[cfg(any(unix, windows))]
#[test]
fn generated_writes_preserve_other_names() {
    let result = fix_with("alias", plain("listed.md"), write("listed.md"), |root| {
        let outside = root.parent().unwrap().join("outside/owned.txt");
        std::fs::write(&outside, "Keep my data.").unwrap();
        std::fs::hard_link(outside, root.join("listed.md")).unwrap();
    });
    assert_eq!(result, (std::process::ExitCode::from(2), false));
}
