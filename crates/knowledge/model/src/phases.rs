//! Establish structural prerequisites for the checks.
//!
//! Each phase builds one input of the next. Stop at the first phase with
//! findings. See `design@check@phases-gate-the-report`. A successful
//! [`complete_working_tree`] still allows unresolved relationships.
//! See `design@knowledge@validity-for-exploration`.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::entity::{Anchors, Entities};
use crate::finding::{Judged, ModelFinding, RenderContext};
use crate::manifest::Manifest;
use crate::model::Model;
use crate::survey::Survey;

/// What phases 1 to 3 and the resolver read, read from the tree being judged.
pub struct TreeInputs<'a> {
    /// Every path that exists in the tree, files and directories, project-relative.
    pub present: &'a HashSet<PathBuf>,
    /// The subset of `present` that is directories.
    pub directories: &'a HashSet<PathBuf>,
    /// Files the walk does not cover, with what reading each gave.
    pub outside: &'a [(PathBuf, crate::survey::Outside)],
    /// The spellings the ignore rules cover, keyed by `git::ignore_query`, over
    /// [`ignore_queries`](crate::resolver::ignore_queries). A target left out reads as not ignored,
    /// so the resolver reports it as missing.
    pub ignored: &'a HashSet<String>,
    /// The files git both tracks and ignores.
    pub tracked_and_ignored: &'a [PathBuf],
    /// The files the walk refuses by name.
    pub refused: &'a [PathBuf],
    /// The listing's symlink and gitlink entries no walk row keeps.
    pub links: &'a [crate::git::Entry],
}

impl TreeInputs<'_> {
    /// Whether the ignore rules cover `target`, which the writer claims to be a directory if
    /// `claims_dir`.
    ///
    /// Git applies a rule such as `build/` to `build` only once that directory exists. So a target
    /// cited without a slash is also ignored if it would be as a directory. Otherwise the answer
    /// would change with the first build. See `design@model@ignored-targets-are-not-asserted`. A
    /// target that the tree holds is what it is, and the rule for a directory does not cover a file
    /// of that name.
    pub fn ignores(&self, target: &Path, claims_dir: bool) -> bool {
        let covered = |directory| {
            self.ignored
                .contains(&crate::git::ignore_query(target, directory))
        };
        covered(claims_dir) || !claims_dir && !self.present.contains(target) && covered(true)
    }
}

/// The part of a run that raises a finding. Each of the first three builds an input of the next, so
/// after a finding there the later phases could miss findings and report false ones. No other check
/// reads what a check of the last phase produces.
///
/// A finding is classified by where it is raised and carries no label of its own. One added to an
/// early phase therefore stops the run there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Phase {
    /// The manifest's declarations, resolved: every complaint `Manifest::parse` holds.
    Resolution = 1,
    /// The walk and the parse against the tree: `tree`.
    Tree = 2,
    /// The entity table's own findings: a definition where none may sit, an id nothing can spell,
    /// one id defined twice.
    Definitions = 3,
    /// Everything computed over a complete model.
    Content = 4,
}

impl Phase {
    /// The phase's number, 1 to 4, as a summary line names it.
    pub fn number(self) -> u8 {
        self as u8
    }

    /// The summary line of a stop: how much was found, and which phases were not judged and why.
    pub fn stop_line(self, findings: usize) -> String {
        // A new phase has to be added here by hand.
        let later: Vec<String> = [Phase::Tree, Phase::Definitions, Phase::Content]
            .into_iter()
            .filter(|p| *p > self)
            .map(|p| p.number().to_string())
            .collect();
        let later = match later.as_slice() {
            [one] => format!("phase {one} was"),
            [head @ .., last] => format!("phases {} and {last} were", head.join(", ")),
            [] => String::new(),
        };
        format!(
            "phase {}: {findings} finding(s); {later} not judged, because their findings would \
             be computed over a model these leave incomplete",
            self.number()
        )
    }
}

/// A run that ended before the last phase: the phase that produced something, and what.
#[derive(Debug)]
pub struct Stop {
    /// The phase that produced something.
    pub phase: Phase,
    /// What it produced.
    pub findings: Vec<ModelFinding>,
}

/// The indexes accepted by phases 1 to 3, borrowing the exact inputs they describe.
///
/// The check is relative to the supplied tree observations. Success establishes
/// neither content validity (including applicability and links) nor freshness
/// after filesystem changes. Contributions and model edits require mutable
/// access, so the view cannot be used across those changes.
#[derive(Debug)]
pub struct CheckedStructure<'a> {
    model: &'a Model,
    manifest: &'a Manifest,
    anchors: Anchors,
    entities: Entities,
}

impl CheckedStructure<'_> {
    /// Documents used to build the entity table.
    pub fn model(&self) -> &Model {
        self.model
    }

    /// The declaration used to interpret those documents.
    pub fn manifest(&self) -> &Manifest {
        self.manifest
    }

    /// The anchors of the observed tree.
    pub fn anchors(&self) -> &Anchors {
        &self.anchors
    }

    /// Definitions with no structural conflicts.
    pub fn entities(&self) -> &Entities {
        &self.entities
    }
}

/// Phases 1 to 3, in order. The first that produces anything ends the run.
///
/// Nothing is fetched here. Resolve what only the last phase needs, such as releases, once this
/// returns `Ok`.
///
/// # Errors
///
/// Returns the [`Stop`] of the first of phases 1 to 3 that produces a finding: the manifest's
/// complaints, then the findings of the walk and the parse, then the entity table's definition
/// findings.
pub fn foundation<'a>(
    model: &'a Model,
    manifest: &'a Manifest,
    inputs: &TreeInputs,
) -> Result<CheckedStructure<'a>, Stop> {
    let complaints = manifest.complaints();
    if !complaints.is_empty() {
        return Err(Stop {
            phase: Phase::Resolution,
            findings: complaints.to_vec(),
        });
    }
    let mut findings = crate::tree::check(model, manifest, inputs);
    crate::finding::sort_by_source(&mut findings, ModelFinding::source);
    if !findings.is_empty() {
        return Err(Stop {
            phase: Phase::Tree,
            findings,
        });
    }
    let anchors = Anchors::of(manifest, inputs.present);
    let entities = Entities::build(model, &anchors);
    let mut findings = entities.definition_findings().to_vec();
    crate::finding::sort_by_source(&mut findings, ModelFinding::source);
    if !findings.is_empty() {
        return Err(Stop {
            phase: Phase::Definitions,
            findings,
        });
    }
    Ok(CheckedStructure {
        model,
        manifest,
        anchors,
        entities,
    })
}

/// What phases 1 to 3 and the resolver need from the working tree, gathered once for every caller,
/// per `design@model@tree-inputs-gathered-here`. They read no file and start no process themselves.
pub struct Gathered {
    survey: Survey,
    ignored: HashSet<String>,
    tracked_and_ignored: Vec<PathBuf>,
    local_document_ignored: Option<bool>,
    worktrees_ignored: bool,
}

impl Gathered {
    /// Read the working tree under the manifest's root: one survey, and every question about
    /// ignored files.
    ///
    /// # Errors
    ///
    /// Returns the reason as text where Git refused one of its questions or the root's `.gitignore`
    /// could not be read. The run could not be made, so this is never a finding.
    pub fn over(manifest: &Manifest, model: &Model) -> Result<Gathered, String> {
        let survey = crate::survey::survey(manifest, model).map_err(|e| e.to_string())?;
        // One batch for every spelling a reference could ask about. A process per reference would
        // be a process per pointer in the project.
        let anchors = crate::entity::Anchors::of(manifest, model.listing());
        let queries = crate::resolver::ignore_queries(model, &anchors);
        let ignored = crate::git::ignored_by_exact_case(manifest.root(), &queries)
            .map_err(|e| e.to_string())?;
        let tracked_and_ignored =
            crate::git::tracked_and_ignored(manifest.root()).map_err(|e| e.to_string())?;
        let local_document_ignored = local_document_ignored(manifest)?;
        Ok(Gathered {
            survey,
            ignored,
            tracked_and_ignored,
            local_document_ignored,
            worktrees_ignored: worktrees_ignored(manifest)?,
        })
    }

    /// What phases 1 to 3 and the resolver read, borrowed from what was gathered.
    pub fn inputs(&self) -> TreeInputs<'_> {
        TreeInputs {
            present: &self.survey.present,
            directories: &self.survey.directories,
            outside: &self.survey.outside,
            ignored: &self.ignored,
            tracked_and_ignored: &self.tracked_and_ignored,
            refused: &self.survey.refused,
            links: &self.survey.links,
        }
    }

    /// The instruction files that versions up to 0.12.0 installed, with what reading each gave.
    /// Empty unless the project still has that layout. A file Git lists and the disk does not hold
    /// reads as `Outside::Missing`. No phase reads this, since phase 3 reads the copies through the
    /// model.
    pub fn installed(&self) -> &[(PathBuf, crate::survey::Outside)] {
        &self.survey.installed
    }

    /// The answer of the function [`local_document_ignored`]. No phase before the last reads it.
    pub fn local_document_ignored(&self) -> Option<bool> {
        self.local_document_ignored
    }

    /// Whether this project carries the effective anchored worktree rule.
    pub fn worktrees_ignored(&self) -> bool {
        self.worktrees_ignored
    }
}

/// The project carries this line even when an ancestor already ignores the directory.
///
/// `require_allocation` in the worktree pool asks for the same line, and does not depend on this crate.
/// Change both.
pub const WORKTREES_RULE: &str = "/.knowledge-architect/worktrees/";

/// The line that keeps the instructions for one machine out of commits.
pub const LOCAL_DOCUMENT_RULE: &str = "/.knowledge-architect/local.md";

/// The lines of `.gitignore` that keep what belongs to one machine out of a project with the handbook.
///
/// For a new one, also extend `command.rs` in `klarch`, where `init` picks its rules by name, and the
/// paths that `apply.rs` in the checker protects.
pub const PRIVATE_RULES: [&str; 2] = [WORKTREES_RULE, LOCAL_DOCUMENT_RULE];

/// Check the project's own rule. The pool verifies its actual destination separately
/// when the project is nested below the principal worktree root.
///
/// # Errors
///
/// The ignore file cannot be read or Git refused the question.
pub fn worktrees_ignored(manifest: &Manifest) -> Result<bool, String> {
    crate::git::anchored_ignore_rule(manifest.root(), WORKTREES_RULE).map_err(|e| e.to_string())
}

/// Whether the `.gitignore` files keep the machine-local instruction file out of commits.
///
/// With the handbook the file is local.md in .knowledge-architect/, and the answer is also `false`
/// if the rules cover one of the handbook's files that has to be committed. In the layout of
/// versions up to 0.12.0 it is [`LOCAL_AGENT_DOCUMENT`](crate::manifest::LOCAL_AGENT_DOCUMENT). The
/// answer is `None` for a project with neither.
///
/// The clone's exclude file and the user's own rules do not count, and case matters on every disk,
/// so every clone of the same files gets the same answer. A file the index already holds is judged
/// by the rules too. If they cover it, a run over the working tree or the index has already stopped
/// at the finding of `design@model@tracked-and-ignored-is-a-finding`.
///
/// # Errors
///
/// The reason as text where Git refuses the question.
pub fn local_document_ignored(manifest: &Manifest) -> Result<Option<bool>, String> {
    if manifest.handbook() {
        // The first alone has to be covered. The others are the files of the handbook that have to be
        // committed, listed here by hand.
        let asked = [
            &LOCAL_DOCUMENT_RULE[1..],
            ".knowledge-architect/handbook-src/methodology.toml",
            ".knowledge-architect/handbook-src/introduction.md",
            ".knowledge-architect/handbook-src/project.md",
            ".knowledge-architect/handbook/README.md",
            "AGENTS.md",
        ]
        .map(String::from);
        let covered = crate::git::covered_by_gitignore_files(manifest.root(), &asked)
            .map_err(|e| e.to_string())?;
        return Ok(Some(covered.len() == 1 && covered.contains(&asked[0])));
    }
    if !manifest.installed_suite() {
        return Ok(None);
    }
    crate::git::gitignore_files_cover(manifest.root(), crate::manifest::LOCAL_AGENT_DOCUMENT)
        .map(Some)
        .map_err(|e| e.to_string())
}

/// Gather the working tree and run phases 1 to 3. Returns the observations and the checked indexes.
///
/// Call it before answering from the model or writing files over it, in a tool that runs no check.
/// An incomplete model would otherwise go unnoticed.
///
/// # Errors
///
/// Returns the reason as text where a read failed, as [`Gathered::over`] says, or where one of the
/// phases found something. The text then names the phase, the command that reports the findings and
/// the first of them, with its repair.
pub fn complete_working_tree<'a>(
    manifest: &'a Manifest,
    model: &'a Model,
) -> Result<(Gathered, CheckedStructure<'a>), String> {
    let gathered = Gathered::over(manifest, model)?;
    match foundation(model, manifest, &gathered.inputs()) {
        Ok(checked) => Ok((gathered, checked)),
        // Readers and writers both print this, so "answered or written" has to be true of either.
        Err(stop) => {
            let context = RenderContext {
                command: manifest.command().to_string(),
                judged: Judged::WorkingTree,
            };
            let first = stop.findings.first().map(|f| f.rendered(&context));
            Err(format!(
                "the model is incomplete: {}. Nothing was answered or written. `{} check` reports \
                 them, starting with:\n{}",
                stop.phase.stop_line(stop.findings.len()),
                manifest.command(),
                first.unwrap_or_default()
            ))
        }
    }
}

#[cfg(test)]
mod phase_tests {
    use super::*;
    use crate::entity::EntityFinding;

    fn manifest(extra: &str) -> Manifest {
        let text = format!(
            "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n\n{extra}\n\
             [walk]\nskip-dirs = []\nskip-files = []\nexclude = []\n\n\
             "
        );
        Manifest::parse(std::path::Path::new("/nowhere"), &text).expect("a declaration")
    }

    /// The files a project owes, with the directories above them, since a survey lists both.
    fn complete_tree() -> HashSet<PathBuf> {
        [
            "docs",
            "docs/open-issues",
            "README.md",
            "CLAUDE.md",
            "docs/design",
            "docs/design/README.md",
            "docs/design/general.md",
            "docs/goals.md",
            "docs/tripwires.md",
            "docs/rejected.md",
            "docs/open-issues/README.md",
            "docs/open-issues/index.md",
        ]
        .iter()
        .chain(testing::WORK_TREE.iter())
        .map(PathBuf::from)
        .collect()
    }

    /// A model whose design holds the area `general` with this text, beside `others`.
    fn designed(area: &str, others: &[(&str, &str)]) -> Model {
        let map = "# Design\n\n- `design-area@p@general`\n";
        let design = [
            ("docs/design/README.md", map),
            ("docs/design/general.md", area),
        ];
        Model::from_documents(
            design
                .iter()
                .chain(others)
                .map(|(rel, text)| (PathBuf::from(rel), text.to_string()))
                .collect(),
        )
    }

    /// An area holding one sound subject, `decision-one`.
    const SOUND: &str = "# General\n\n## A decision `subject:decision-one`\n### Details\n";

    fn foundation_over<'a>(
        manifest: &'a Manifest,
        present: HashSet<PathBuf>,
        model: &'a Model,
    ) -> Result<CheckedStructure<'a>, Stop> {
        let directories = testing::implied_directories(&present);
        let inputs = TreeInputs {
            present: &present,
            directories: &directories,
            outside: &[],
            ignored: &HashSet::new(),
            tracked_and_ignored: &[],
            refused: &[],
            links: &[],
        };
        foundation(model, manifest, &inputs)
    }

    #[test]
    fn a_complaint_stops_the_run_at_phase_one_before_the_tree_is_read() {
        // The missing home is a finding of phase 2, which must not appear beside the complaint.
        let m = manifest("[locations.up]\npath = \"docs/../docs\"\nregisters = [\"issue\"]\n");
        let mut present = complete_tree();
        present.remove(&PathBuf::from("docs/goals.md"));
        let stop = foundation_over(&m, present, &Model::from_documents(Vec::new()))
            .expect_err("the run stops");
        assert_eq!(stop.phase, Phase::Resolution);
        assert_eq!(stop.findings.len(), 1, "{:#?}", stop.findings);
        assert!(
            matches!(
                crate::manifest::tests::kind(&stop.findings[0]),
                crate::ManifestFinding::PathRefused {
                    why: crate::PathRefusal::ParentSegment,
                    ..
                }
            ),
            "{:#?}",
            stop.findings
        );
    }

    #[test]
    fn every_complaint_prints_at_phase_one() {
        let m = manifest(
            "[locations.up]\npath = \"docs/../docs\"\nregisters = [\"issue\"]\n\n\
             [locations.abs]\npath = \"/abs\"\nregisters = [\"issue\"]\n",
        );
        let stop = foundation_over(&m, complete_tree(), &Model::from_documents(Vec::new()))
            .expect_err("the run stops");
        assert_eq!(stop.phase, Phase::Resolution);
        assert_eq!(stop.findings.len(), 2, "{:#?}", stop.findings);
    }

    #[test]
    fn a_location_holding_the_root_s_homes_is_the_one_finding_and_owns_no_slug() {
        // The refused location would have owned the slug in the goals home. Reporting that slug as
        // misplaced would tell the author to move it, when the manifest is what needs the repair.
        let m = manifest("[locations.papers]\npath = \"docs\"\nregisters = [\"issue\"]\n");
        let model = designed(
            SOUND,
            &[("docs/goals.md", "# Goals\n\n### A goal `##goal-one`\n")],
        );
        let stop = foundation_over(&m, complete_tree(), &model).expect_err("the run stops");
        assert_eq!(stop.phase, Phase::Resolution, "{:#?}", stop.findings);
        assert_eq!(stop.findings.len(), 1, "{:#?}", stop.findings);
        assert!(
            matches!(
                crate::manifest::tests::kind(&stop.findings[0]),
                crate::ManifestFinding::AnchorHoldsHomes { inner, registers, .. }
                    if inner.name == "papers"
                        && registers == ["goal", "design", "grounding", "issue", "work"]
            ),
            "{:#?}",
            stop.findings
        );
    }

    #[test]
    fn a_definition_defect_stops_the_run_at_phase_three_and_a_complete_tree_passes() {
        let m = manifest("");
        let model = designed(
            SOUND,
            &[("docs/goals.md", "# Goals\n\n#### Too deep `##too-deep`\n")],
        );
        let stop = foundation_over(&m, complete_tree(), &model).expect_err("the run stops");
        assert_eq!(stop.phase, Phase::Definitions, "{:#?}", stop.findings);
        assert!(
            matches!(
                &stop.findings[0],
                ModelFinding::Entities(found)
                    if matches!(&found.kind, EntityFinding::MisplacedSlug { id, .. } if id == "too-deep")
            ),
            "{:#?}",
            stop.findings
        );
        // An unsound design hierarchy stops the run there too.
        let unmarked = designed("# General\n\n## No identifier\n", &[]);
        let stop = foundation_over(&m, complete_tree(), &unmarked).expect_err("the run stops");
        assert_eq!(stop.phase, Phase::Definitions, "{:#?}", stop.findings);
        assert!(
            matches!(
                stop.findings.as_slice(),
                [ModelFinding::Entities(found)]
                    if matches!(&found.kind, EntityFinding::SubjectStructure { .. })
            ),
            "{:#?}",
            stop.findings
        );
        let clean = designed(SOUND, &[]);
        let checked = foundation_over(&m, complete_tree(), &clean).unwrap();
        assert_eq!(checked.anchors().root_name(), "p");
        assert_eq!(checked.entities().by_id()["decision-one"].len(), 1);
        assert!(std::ptr::eq(checked.model(), &clean));
        assert!(std::ptr::eq(checked.manifest(), &m));
    }

    /// The entity table raises duplicates after the findings of every document, so the report has
    /// to sort them by file and line.
    #[test]
    fn the_stop_at_phase_three_keeps_the_order_of_the_sources() {
        let m = manifest("");
        let model = designed(
            SOUND,
            &[
                (
                    "docs/goals.md",
                    "# Goals\n\n### One `##one-twice`\n\n### Two `##one-twice`\n",
                ),
                (
                    "docs/notes.md",
                    "# Notes\n\nA slug `##stray-slug` mid-line.\n",
                ),
            ],
        );
        let stop = foundation_over(&m, complete_tree(), &model).expect_err("the run stops");
        assert_eq!(stop.phase, Phase::Definitions, "{:#?}", stop.findings);
        let sources: Vec<(String, u32)> = stop
            .findings
            .iter()
            .map(|f| {
                let source = f.source().expect("a source");
                let path = source.path().expect("a file").display().to_string();
                (path, source.line().unwrap_or(0))
            })
            .collect();
        let mut sorted = sources.clone();
        sorted.sort();
        assert_eq!(sources.len(), 3, "{:#?}", stop.findings);
        assert_eq!(sources, sorted);
    }

    /// The model cannot read a root CLAUDE.md that the walk leaves out, so the run stops, whether a
    /// row or an extension's generated list leaves it out. It does not stop for a project that
    /// serves no harness. A file that does not exist is reported as a missing document and not also
    /// as outside the walk.
    #[test]
    fn a_root_claude_md_a_walk_row_keeps_out_stops_the_run_at_phase_two() {
        let declaring = |agents: &str, rows: &str| {
            let text = format!(
                "[project]\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n\n\
                 {agents}\n[walk]\n{rows}\n"
            );
            Manifest::parse(std::path::Path::new("/nowhere"), &text).expect("a declaration")
        };
        let outside_the_walk = |f: &ModelFinding| {
            matches!(
                f,
                ModelFinding::Tree(tree)
                    if matches!(tree.kind, crate::TreeFinding::RootInstructionsOutsideWalk { .. })
            )
        };
        let says = |manifest: &Manifest| {
            foundation_over(manifest, complete_tree(), &designed(SOUND, &[]))
                .err()
                .map(|stop| {
                    assert_eq!(stop.phase, Phase::Tree, "{:#?}", stop.findings);
                    stop.findings.iter().any(outside_the_walk)
                })
        };
        let skip_file = "skip-dirs = []\nskip-files = [\"CLAUDE.md\"]\nexclude = []";
        let exclude = "skip-dirs = []\nskip-files = []\nexclude = [\"CLAUDE.md\"]";
        let none = "skip-dirs = []\nskip-files = []\nexclude = []";
        assert_eq!(says(&declaring("", skip_file)), Some(true));
        assert_eq!(says(&declaring("", exclude)), Some(true));
        assert_eq!(says(&declaring("", none)), None);
        assert_ne!(
            says(&declaring("[agents]\nharness = []\n", skip_file)),
            Some(true)
        );
        let mut absent = complete_tree();
        absent.remove(&PathBuf::from("CLAUDE.md"));
        let stop = foundation_over(
            &declaring("", skip_file),
            absent,
            &Model::from_documents(Vec::new()),
        )
        .expect_err("the required document is missing");
        assert!(
            !stop.findings.iter().any(outside_the_walk),
            "{:#?}",
            stop.findings
        );
        let mut generated = declaring("", none);
        crate::contribution::contribute(
            &mut generated,
            crate::contribution::Contribution {
                generated: vec![PathBuf::from("CLAUDE.md")],
                ..Default::default()
            },
        );
        assert_eq!(says(&generated), Some(true));
    }

    #[test]
    fn the_stop_line_names_the_phase_and_what_was_not_judged() {
        assert_eq!(
            Phase::Resolution.stop_line(2),
            "phase 1: 2 finding(s); phases 2, 3 and 4 were not judged, because their findings \
             would be computed over a model these leave incomplete"
        );
        assert!(Phase::Tree
            .stop_line(1)
            .starts_with("phase 2: 1 finding(s); phases 3 and 4 were"));
        assert!(Phase::Definitions
            .stop_line(1)
            .starts_with("phase 3: 1 finding(s); phase 4 was"));
    }
}

#[cfg(test)]
pub(crate) mod testing {
    use std::collections::HashSet;
    use std::path::PathBuf;

    /// The directory of working documents with none in it.
    pub(crate) const WORK_TREE: [&str; 3] =
        ["docs/work", "docs/work/README.md", "docs/work/index.md"];

    /// The directories a flat listing implies: every path with an entry beneath it. A test that
    /// needs a childless directory inserts it itself.
    pub(crate) fn implied_directories(present: &HashSet<PathBuf>) -> HashSet<PathBuf> {
        present
            .iter()
            .filter(|p| present.iter().any(|q| *q != **p && q.starts_with(p)))
            .cloned()
            .collect()
    }
}
