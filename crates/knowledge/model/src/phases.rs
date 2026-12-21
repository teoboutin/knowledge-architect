//! Phases 1 to 3: whether the model is complete, so that what is computed over it can be trusted.
//!
//! Each of the three builds one input of the next, and the first that produces anything ends the
//! run, per `design@knowledge-architect@phases-gate-the-report`. They say whether the model can be
//! trusted, not whether the content conforms. A tool that needs the model and no check asks
//! [`complete_working_tree`].

use std::collections::HashSet;
use std::path::PathBuf;

use crate::entity::{Anchors, Entities};
use crate::finding::ModelFinding;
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

/// Where in the pipeline a finding is produced, and therefore what it undermines.
///
/// Each of the first three phases builds one input of the next — the manifest resolves into
/// a configuration, the walk and the parse into a model, the model into the entity table —
/// and every check of the last phase consumes the table and produces nothing another check
/// reads. So a finding raised in one phase makes every finding of a later phase unreliable
/// in both directions, missing and false, and a finding raised in the last undermines
/// nothing. A finding is classified by the place it is produced, never by a label at its
/// site: one added to a building step is gated because of where it is raised.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Phase {
    /// The manifest's declarations, resolved: every complaint `Manifest::parse` holds.
    Resolution = 1,
    /// The walk and the parse against the tree: `tree`.
    Tree = 2,
    /// The entity table's own findings: a definition where none may sit, an id nothing can
    /// spell, one id defined twice.
    Definitions = 3,
    /// Everything computed over a complete model.
    Content = 4,
}

impl Phase {
    /// The phase's number, 1 to 4, as a summary line names it.
    pub fn number(self) -> u8 {
        self as u8
    }

    /// The summary line a stop prints: what was reported, and what was not judged and why.
    pub fn stop_line(self, findings: usize) -> String {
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
/// A check is a pure function over the model, so the releases the last phase needs are not
/// needed here and a caller resolves them only once this returns `Ok`: a run that stops
/// earlier fetches nothing.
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

/// What a run reads from the working tree for phases 1 to 3 and the resolver, gathered once for
/// every caller, per `design@model@tree-inputs-gathered-here`.
///
/// A phase and the resolver are pure over the model, so the files and the git answers they read
/// are fetched here by the caller, per `design@check@model-then-checks`.
pub struct Gathered {
    survey: Survey,
    ignored: HashSet<String>,
    tracked_and_ignored: Vec<PathBuf>,
    local_document_ignored: Option<bool>,
    worktrees_ignored: bool,
}

impl Gathered {
    /// Read the working tree under the manifest's root: one survey, the two git batches, and,
    /// under the `claude` harness, whether git ignores the machine-local instruction file.
    ///
    /// # Errors
    ///
    /// Returns the reason as text when the run cannot go on: git refused one of its questions,
    /// the ignore batch, the listing of the files it both tracks and ignores, or the ignore
    /// question on the local instruction file. The error is could-not-run, never a finding.
    pub fn over(manifest: &Manifest, model: &Model) -> Result<Gathered, String> {
        // One listing answers every question a phase has about what is there.
        let survey = crate::survey::survey(manifest, model).map_err(|e| e.to_string())?;
        // Whether the ignore rules cover a path target is git's answer, taken in ONE batch over
        // every spelling a reference in this run could ask about: a process per reference
        // would be a process per pointer in the tree.
        let anchors = crate::entity::Anchors::of(manifest, model.listing());
        let queries = crate::resolver::ignore_queries(model, &anchors);
        let ignored = crate::git::ignored(manifest.root(), &queries).map_err(|e| e.to_string())?;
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

    /// The files of the installer's namespace, with what reading each gave: outside the walk, and
    /// empty when the project serves no harness. A file git lists and the disk does not hold reads
    /// as `Outside::Missing`. Phase 3 reads the copies through the model; no phase reads this.
    pub fn installed(&self) -> &[(PathBuf, crate::survey::Outside)] {
        &self.survey.installed
    }

    /// Whether the `.gitignore` files cover the machine-local instruction file at the root, as
    /// [`local_document_ignored`] asks it: `None` when the project serves no `claude` harness,
    /// which loads no such file. No phase reads this; the last phase does.
    pub fn local_document_ignored(&self) -> Option<bool> {
        self.local_document_ignored
    }

    /// Whether this project carries the effective anchored worktree rule.
    pub fn worktrees_ignored(&self) -> bool {
        self.worktrees_ignored
    }
}

/// The project carries this line even when an ancestor already ignores the directory.
pub const WORKTREES_RULE: &str = "/.knowledge-architect/worktrees/";

/// Check the project's own rule. The pool verifies its actual destination separately
/// when the project is nested below the principal worktree root.
///
/// # Errors
///
/// The ignore file cannot be read or Git refused the question.
pub fn worktrees_ignored(manifest: &Manifest) -> Result<bool, String> {
    crate::git::anchored_ignore_rule(manifest.root(), WORKTREES_RULE).map_err(|e| e.to_string())
}

/// Whether the `.gitignore` files cover the machine-local instruction file,
/// [`LOCAL_AGENT_DOCUMENT`](crate::manifest::LOCAL_AGENT_DOCUMENT), at the project's root: asked
/// only under the `claude` harness, `None` otherwise.
///
/// The rules are those a commit can hold, the `.gitignore` files of the repository the project
/// lies in, as the `git` crate's `gitignore_files_cover` asks them: the clone's exclude file and
/// the per-user excludes file cover nothing, and a rule matches in its own case whatever the clone
/// declares of its disk, so the answer turns on the working tree's files alone, never on what one
/// clone or one machine adds. A file the index holds is answered by the rules as one it does not
/// hold is; where they cover it, that state is the phase-2 finding of `design@model@tracked-and-ignored-is-a-finding` in a run over the
/// working tree or the index, so the last phase, which reads this answer, is not reached then.
///
/// # Errors
///
/// The reason as text, could-not-run, where git refuses the question.
pub fn local_document_ignored(manifest: &Manifest) -> Result<Option<bool>, String> {
    if manifest.shared_entry() {
        let covered = |path| {
            crate::git::gitignore_files_cover(manifest.root(), path).map_err(|e| e.to_string())
        };
        return Ok(Some(
            covered(".knowledge-architect/local.md")?
                && covered(".knowledge-architect/state/")?
                && if manifest.handbook() {
                    !covered(".knowledge-architect/handbook-src/methodology.toml")?
                        && !covered(".knowledge-architect/handbook-src/introduction.md")?
                        && !covered(".knowledge-architect/handbook-src/project.md")?
                        && !covered(".knowledge-architect/handbook/README.md")?
                        && !covered("AGENTS.md")?
                } else {
                    !covered(".knowledge-architect/methodology.toml")?
                },
        ));
    }
    if !manifest.installed_suite() {
        return Ok(None);
    }
    crate::git::gitignore_files_cover(manifest.root(), crate::manifest::LOCAL_AGENT_DOCUMENT)
        .map(Some)
        .map_err(|e| e.to_string())
}

/// Gather the working tree and refuse a model the foundation stops, or return the observations and checked indexes.
///
/// The gate of a tool that writes files over the model, or that answers from it: such a tool runs
/// no check, and its answer over an incomplete model could not be trusted.
///
/// # Errors
///
/// Returns the reason as text, could-not-run: git or the filesystem refused a read, as
/// [`Gathered::over`] says, or the foundation stopped, which the text says by the phase and the
/// command that reports what it found.
pub fn complete_working_tree<'a>(
    manifest: &'a Manifest,
    model: &'a Model,
) -> Result<(Gathered, CheckedStructure<'a>), String> {
    let gathered = Gathered::over(manifest, model)?;
    match foundation(model, manifest, &gathered.inputs()) {
        Ok(checked) => Ok((gathered, checked)),
        Err(stop) => Err(format!(
            "the model is incomplete: {}. `{} check` reports them. Nothing was \
             written.",
            stop.phase.stop_line(stop.findings.len()),
            manifest.command()
        )),
    }
}

#[cfg(test)]
mod phase_tests {
    use super::*;
    use crate::entity::EntityFinding;

    fn manifest(extra: &str) -> Manifest {
        let text = format!(
            "[project]\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n\n{extra}\n\
             [walk]\nskip-dirs = []\nskip-files = []\nexclude = []\n\n\
             "
        );
        Manifest::parse(std::path::Path::new("/nowhere"), &text).expect("a declaration")
    }

    /// The tree every component owes, in the file-shaped heading homes, with its design map.
    /// Directories are listed too: what exists is asked of `present`, and a checkout's
    /// listing holds a directory wherever a file sits under it.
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
        .chain(testing::PLANS_TREE.iter())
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
        // Both a refused row and a missing home: the complaint is what prints, alone, and
        // phase 2's missing home is not judged.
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
        // The shape the cascade entry was about: a location at the root's `docs/`, refused for
        // holding the root's homes, and a slug in the goals home that it would have owned. The
        // refusal is the one finding; nothing reports the slug misplaced against the location.
        // With no `legacy-records`, the retiring tripwire and rejected registers are no homes.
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
                        && registers == ["goal", "design", "grounding", "issue"]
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

    /// The claim: the findings of a run stopped at phase 3 are in the order of their source, the
    /// file's path, then the line, as a run's findings are, though the entity table raises a
    /// duplicate's findings after every document's own. Mutation checked: the sort of phase 3 in
    /// `foundation` removed; caught.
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

    /// The claim: a root CLAUDE.md a row of `[walk]` keeps out stops the run in phase 2, whichever
    /// row it is, since the model cannot read it and no row may waive its import of the primer;
    /// only declaring no harness does, and a root CLAUDE.md no row names owes nothing here, nor one
    /// the tree does not hold, which the required-documents finding reports alone. An extension's
    /// generated list keeps it out as a row does. Mutations checked: removing the finding from
    /// `tree::check` lets the run pass phase 2; dropping its `present` test reports the absent file
    /// as outside the walk; dropping its generated test lets the extension's case pass.
    #[test]
    fn a_root_claude_md_a_walk_row_keeps_out_stops_the_run_at_phase_two() {
        let declaring = |agents: &str, rows: &str| {
            let text = format!(
                "[project]\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n\n\
                 {agents}\n[walk]\n{rows}\n"
            );
            Manifest::parse_legacy(std::path::Path::new("/nowhere"), &text).expect("a declaration")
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

    /// The plans directory with no active plans.
    pub(crate) const PLANS_TREE: [&str; 3] =
        ["docs/plans", "docs/plans/README.md", "docs/plans/index.md"];

    /// The directories a flat listing implies: every path with an entry beneath it.
    ///
    /// A test states its tree as a list of paths, the way a checkout lists one, and the kinds
    /// follow from the shape. A test that needs a childless directory inserts it directly.
    pub(crate) fn implied_directories(present: &HashSet<PathBuf>) -> HashSet<PathBuf> {
        present
            .iter()
            .filter(|p| present.iter().any(|q| *q != **p && q.starts_with(p)))
            .cloned()
            .collect()
    }
}
