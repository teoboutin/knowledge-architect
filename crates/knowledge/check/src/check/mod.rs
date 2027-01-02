//! The checks of the last phase. Each is a function from the model to findings.
//!
//! No check may read a file, start a process or use the network. What it needs from there, the
//! caller gathers in [`Inputs`]. This is why a commit, the index and a model built in a test can be
//! judged by the same checks.

pub(crate) mod agents;
pub(crate) mod changelog;
pub(crate) mod citation_free;
pub(crate) mod finding;
pub(crate) mod generated;
pub(crate) mod handbook;
pub(crate) mod lists;
pub(crate) mod references;
pub(crate) mod registers;
pub(crate) mod versions;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::extension::{Generated, Prepared};
use crate::model::foundation::TreeInputs;
pub use crate::model::foundation::{Phase, Stop};
use crate::model::table::{Anchors, Entities};
use crate::model::{Manifest, Model};
use crate::Finding;

/// What a run looked at, so that a reader can tell finding nothing from looking at nothing.
///
/// If a run stops before the last phase, every count is zero but `walked` and `checker_files`.
#[derive(Debug, Default)]
pub struct Structure {
    /// The components, the root included.
    pub components: usize,
    /// The locations that the manifest declares.
    pub locations: usize,
    /// The pairs of an anchor and a register whose home was checked.
    pub instances: usize,
    /// The entries whose shape was checked, in registers that keep each entry as a file or a
    /// document.
    pub entries: usize,
    /// The entries that a reference can name.
    pub entities: usize,
    /// The references judged, of every kind.
    pub references: usize,
    /// The relative Markdown links judged.
    pub links: usize,
    /// The files the walk read, whether the run passed or stopped. Two machines that judge the same
    /// commit should agree on it, per `design@check@summary-prints-the-walked-file-count`.
    pub walked: usize,
    /// The directories of the checker's own source, whose strings are read as data. Set even if the
    /// run stopped.
    pub checker_sources: Vec<std::path::PathBuf>,
    /// The Rust files read under `checker_sources`. Set even if the run stopped.
    pub checker_files: usize,
}

/// Run phases 1 to 3 over what a check reads.
///
/// # Errors
///
/// Returns the [`Stop`] of the first phase that finds anything, and does not run the later ones.
/// Phase 1 judges the manifest, phase 2 the tree against the manifest, and phase 3 the definitions
/// of entries.
pub fn foundation(model: &Model, manifest: &Manifest, inputs: &Inputs) -> Result<(), Stop> {
    crate::model::foundation::foundation(model, manifest, &inputs.tree()).map(drop)
}

/// What a run found and counted.
#[derive(Debug)]
pub struct Report {
    /// The phase that the run reached. It is `Content` if everything was judged. Otherwise the run
    /// stopped there.
    pub phase: Phase,
    /// The findings of the phase that stopped the run, or those of the last phase and every
    /// extension. If the project has no handbook, a run stopped in phase 2 or 3 starts with the
    /// finding that asks for it, except over a commit.
    pub findings: Vec<Finding>,
    /// What the run looked at.
    pub structure: Structure,
    /// The names of the last phase's checks, those in `not_run` included. The built-in ones come
    /// first, then each extension's.
    pub checks: Vec<&'static str>,
    /// The checks of extensions that had nothing to read. They are printed as not run, since a
    /// count of zero would look like a clean result.
    pub not_run: Vec<&'static str>,
    /// Each extension's part of the summary, in the order the extensions were registered.
    pub summaries: Vec<String>,
    /// The length of AGENTS.md in bytes, if the project serves Codex and Codex could soon cut the
    /// file. This is no finding. The limit can have been raised in Codex, and we do not read its
    /// configuration.
    pub long_instructions: Option<usize>,
}

impl Report {
    /// Whether the run raised any finding. The exit code follows it.
    pub fn failed(&self) -> bool {
        !self.findings.is_empty()
    }

    /// The report of a run that stopped. Every phase read the walk, so its counts are kept.
    ///
    /// A project without a handbook is asked to adopt one here too, since adopting it comes before
    /// most of the repairs that the other findings ask for. It is not asked while phase 1 has
    /// findings, because `setup` refuses such a manifest.
    pub(crate) fn stopped(
        stop: Stop,
        model: &Model,
        manifest: &Manifest,
        compare_entry: bool,
    ) -> Self {
        let adoption = match stop.phase {
            Phase::Resolution => None,
            _ => agents::adoption(manifest, compare_entry),
        };
        let structure = Structure {
            walked: model.documents().len(),
            checker_sources: model.checker_sources().to_vec(),
            checker_files: model.checker_files(),
            ..Structure::default()
        };
        Report {
            phase: stop.phase,
            findings: adoption
                .into_iter()
                .chain(stop.findings.into_iter().map(Finding::from))
                .collect(),
            structure,
            checks: Vec::new(),
            not_run: Vec::new(),
            summaries: Vec::new(),
            long_instructions: None,
        }
    }
}

/// Everything a check needs and may not fetch for itself.
///
/// Outside this crate, get one from [`crate::commands::Gathered`]. A new input then breaks no
/// caller.
// Non-exhaustive per `design@knowledge-architect@few-public-types-are-non-exhaustive`.
#[non_exhaustive]
pub struct Inputs<'a> {
    /// The text of each generated file in the tree judged, by project-relative path.
    pub committed: &'a HashMap<PathBuf, String>,
    /// The text of each `register.toml` beside a register, by project-relative path. A
    /// `[walk]` row can keep one from the walk, and its options hold all the same.
    pub configs: &'a HashMap<PathBuf, String>,
    /// The `register.toml` files that are not UTF-8, for which `configs` has no text.
    pub(crate) configs_not_text: &'a HashSet<PathBuf>,
    /// The generated files that exist and could not be read as UTF-8 text. A generated file that is
    /// neither here nor in `committed` is absent.
    pub(crate) generated_unreadable: &'a HashSet<PathBuf>,
    /// Every file and directory in the tree judged, project-relative. That is the working tree for
    /// `check`, the index for `check --staged` and the commit for `commits`.
    pub present: &'a HashSet<PathBuf>,
    /// Those of `present` that are directories.
    pub directories: &'a HashSet<PathBuf>,
    /// The files the walk does not read, with what reading each gave. One that could not be read is
    /// a finding of phase 2. Files that the manifest excludes are not among them, since they belong
    /// to other projects.
    pub outside: &'a [(PathBuf, crate::model::listing::Outside)],
    /// The path spellings that the ignore rules cover, among all those a reference of this run
    /// could ask about, as `git::ignore_query` spells them.
    ///
    /// The answer comes from the rules and not from the disk. A reference to a build output then
    /// gets the same verdict in a fresh clone and after a build, per
    /// `design@model@ignored-targets-are-not-asserted`.
    pub ignored: &'a HashSet<String>,
    /// The files that Git both tracks and ignores. Each is a finding.
    pub tracked_and_ignored: &'a [PathBuf],
    /// The files whose name the walk refuses. Each is a finding.
    pub refused: &'a [PathBuf],
    /// The symlinks and submodules that no `[walk]` row keeps out. Each is a finding.
    pub links: &'a [crate::git::Entry],
    /// Whether the project's own ignore rule covers its worktree directory.
    pub(crate) worktrees_ignored: bool,
    /// What `foundation::local_document_ignored` answered. `Some(false)` means that the rules miss the
    /// private file or hide the handbook. `None` if there was nothing to ask.
    pub(crate) local_document_ignored: Option<bool>,
    /// Whether somebody can still change the tree judged. Only then is its handbook compared with
    /// today's edition, or its adoption asked for. False for a commit.
    pub(crate) compare_entry: bool,
}

pub(crate) use crate::model::Judged;

impl<'a> Inputs<'a> {
    /// What phases 1 to 3 and the resolver read. The other inputs are for the last phase alone.
    pub(crate) fn tree(&self) -> TreeInputs<'a> {
        TreeInputs {
            present: self.present,
            directories: self.directories,
            outside: self.outside,
            ignored: self.ignored,
            tracked_and_ignored: self.tracked_and_ignored,
            refused: self.refused,
            links: self.links,
        }
    }
}

/// The built-in checks of the last phase, by the names the `checked:` line prints.
///
/// A report leaves out `changelog` if the manifest has no `[changelog]` table, and `versions` if no
/// lock file holds a crate it compares. An extension brings its own, per
/// `design@check@extensions-compiled-into-the-binary`.
// A new check needs a call in `run` and its name here, at the same place in the order. The compiler
// asks for neither. Use the name that `Finding::check` returns. `family_rank` in
// `commands::history` repeats the order for `commits`.
pub const CHECKS: [&str; 7] = [
    "agents",
    "generated",
    "registers",
    "lists",
    "references",
    "changelog",
    "versions",
];

/// Run the built-in checks of the last phase. The model must have passed `foundation`.
pub(crate) fn run(
    model: &Model,
    manifest: &Manifest,
    inputs: &Inputs,
    extension_files: &[Generated],
) -> Report {
    let mut findings = Vec::new();
    let mut structure = Structure::default();
    // The order of the calls is the order in which the user reads the families, per
    // `design@check@findings-ordered-where-collected`.
    findings.extend(family(agents::check(manifest, inputs)));
    findings.extend(family(generated::check(
        model,
        manifest,
        inputs,
        extension_files,
    )));
    let anchors = Anchors::of(manifest, inputs.present);
    let entities = Entities::build(model, &anchors);
    {
        let (mut found, counts) = registers::check(model, manifest, inputs);
        found.extend(registers::internal_headings(&entities, &anchors));
        findings.extend(family(found));
        structure.components = counts.components;
        structure.locations = counts.locations;
        structure.instances = counts.instances;
        structure.entries = counts.entries;
    }
    findings.extend(family(lists::check(model)));
    {
        let (found, c) = references::check(model, manifest, inputs, &anchors, &entities);
        findings.extend(family(found));
        structure.entities = c.entities;
        structure.references = c.references;
        structure.links = c.links;
    }
    findings.extend(family(changelog::check(model, manifest, inputs)));
    let versions = versions::check(manifest, inputs);
    let compared_versions = versions.is_some();
    findings.extend(family(versions.unwrap_or_default()));
    structure.walked = model.documents().len();
    structure.checker_sources = model.checker_sources().to_vec();
    structure.checker_files = model.checker_files();

    Report {
        phase: Phase::Content,
        findings,
        structure,
        checks: CHECKS
            .iter()
            .copied()
            .filter(|c| match *c {
                "changelog" => manifest.changelog().is_some(),
                "versions" => compared_versions,
                _ => true,
            })
            .collect(),
        not_run: Vec::new(),
        summaries: Vec::new(),
        long_instructions: long_instructions(manifest, inputs.committed),
    }
}

/// How many bytes of project instructions Codex reads by default, per
/// `grounding@methodology@handbook-file-reads`.
pub(crate) const CODEX_READS: usize = 32_768;

/// The value of [`Report::long_instructions`], for the generated files of a tree.
pub(crate) fn long_instructions<'a>(
    manifest: &Manifest,
    generated: impl IntoIterator<Item = (&'a PathBuf, &'a String)>,
) -> Option<usize> {
    // A goal or a component adds about 100 bytes, so this leaves room for some 25 of them.
    const NEAR: usize = 30_000;
    if !manifest.harnesses().contains(&"codex") {
        return None;
    }
    let (_, text) = generated
        .into_iter()
        .find(|(rel, _)| *rel == Path::new("AGENTS.md"))?;
    (text.len() > NEAR).then_some(text.len())
}

/// Sort the findings of one family by place. The families themselves keep the order of their calls.
fn family(mut findings: Vec<Finding>) -> Vec<Finding> {
    crate::model::sort_by_source(&mut findings, Finding::source);
    findings
}

/// Run the last phase, with the built-in checks and then those of each extension, into one report.
/// The model must have passed [`foundation`].
pub fn run_with(
    model: &Model,
    manifest: &Manifest,
    inputs: &Inputs,
    extensions: &[(&[&'static str], &dyn Prepared)],
) -> Report {
    let files: Vec<Generated> = extensions
        .iter()
        .flat_map(|(_, p)| p.generated(model, manifest))
        .collect();
    let mut report = run(model, manifest, inputs, &files);
    for (checks, prepared) in extensions {
        let theirs = prepared.check(model, manifest, inputs);
        report.checks.extend(checks.iter().copied());
        report.findings.extend(family(theirs.findings));
        report.not_run.extend(theirs.not_run);
        report.summaries.push(theirs.summary);
    }
    report
}

#[cfg(test)]
pub(crate) mod testing {
    use std::collections::HashSet;
    use std::path::PathBuf;

    pub(crate) const WORK_TREE: [&str; 3] =
        ["docs/work", "docs/work/README.md", "docs/work/index.md"];

    /// The directories that a list of paths implies. Add an empty directory by hand if a test needs
    /// one.
    pub(crate) fn implied_directories(present: &HashSet<PathBuf>) -> HashSet<PathBuf> {
        present
            .iter()
            .filter(|p| present.iter().any(|q| *q != **p && q.starts_with(p)))
            .cloned()
            .collect()
    }
}
