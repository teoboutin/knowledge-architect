//! The last phase: the installed agent configuration against what this version ships.
//!
//! Under the `claude` harness, each shipped file must be present at its install path with the
//! text of its template rendered for the project, line endings apart; no file of the installer's namespace may be
//! one this version does not ship; and the root CLAUDE.md's first line must import the primer when
//! the primer is shipped. The decisions are `design@check@installed-files-compared-by-bytes`,
//! `design@check@primer-import-line`, `design@check@import-on-first-line` and `design@check@agents-table`. The repair of a missing, differing or unshipped file is the
//! install, after the step a cause needs first: moving out what a directory in an installed
//! file's way holds and removing it, removing an ignore rule over a missing one, or renaming a
//! project's own file out of the namespace. A deletion awaiting staging and an import line not on
//! the first line each name their own. So does a machine-local instruction file at the root that
//! the `.gitignore` files do not cover, whose repair is the line in `.gitignore`, and one a judged
//! commit holds, whose repair is an edit of the branch's history.
//!
//! **The last phase, since nothing else reads these findings and the model is complete without
//! them.** The installed bytes are read from the survey and the model holds the copies for
//! definitions alone, so a stale copy leaves it right, and a missing one leaves it right about the
//! tree as it is, per `design@knowledge-architect@phases-gate-the-report`.

pub(crate) mod finding;

use std::path::{Path, PathBuf};

use self::finding::{AgentsFinding, Shipper};
use super::Inputs;
use crate::agents::{imports_primer, PRIMER};
use crate::currency::current;
use crate::model::declared::{Pin, AGENT_DOCUMENT, LOCAL_AGENT_DOCUMENT};
use crate::model::listing::Outside;
use crate::model::{Fix, Found, Manifest, Model};
use crate::Finding;

/// The finding on a shipped file git does not list, with the install's write as its fix unless the
/// working tree holds a directory in its place, which no fix replaces, or an ignored copy that
/// already holds the shipped text, which a write would not change.
fn unlisted(
    mut finding: Found<AgentsFinding>,
    inputs: &Inputs,
    rel: &Path,
    expected: &str,
) -> Finding {
    let on_disk = inputs
        .unlisted_shipped
        .iter()
        .find(|(p, _)| p == rel)
        .map(|(_, state)| state);
    match on_disk {
        Some(Outside::Directory) => {}
        Some(Outside::Text(text)) if current(text, expected) => {}
        _ => {
            finding.fix = Some(Fix::Write {
                path: rel.to_path_buf(),
                text: expected.to_string(),
            })
        }
    }
    finding.into()
}

/// The finding of `kind` on the file `rel` as a whole, carrying `fix` where there is one.
fn on_file(kind: AgentsFinding, rel: &Path, fix: Option<Fix>) -> Finding {
    Found {
        fix,
        ..Found::in_file(kind, rel)
    }
    .into()
}

fn check_entry(out: &mut Vec<Finding>, model: &Model, manifest: &Manifest, inputs: &Inputs) {
    use knowledge_architect_methodology::{introduction, Introduction, Project};
    let entry = Path::new("AGENTS.md");
    let current = model
        .documents()
        .iter()
        .find(|doc| doc.rel == entry)
        .is_some_and(|doc| {
            !inputs.compare_entry
                || introduction(manifest.command(), &doc.text) == Ok(Introduction::Current)
        });
    if !current {
        out.push(on_file(AgentsFinding::Introduction, entry, None));
    }
    let rules = inputs
        .outside
        .iter()
        .find(|(path, _)| path == Path::new(".gitignore"))
        .and_then(|(_, state)| state.text())
        .unwrap_or_default()
        .trim_start_matches('\u{feff}');
    if inputs.local_document_ignored == Some(false)
        || [
            "/.knowledge-architect/state/",
            "/.knowledge-architect/local.md",
            "/.knowledge-architect/worktrees/",
        ]
        .iter()
        .any(|rule| !rules.lines().any(|line| line == *rule))
    {
        out.push(on_file(
            AgentsFinding::PrivateRules,
            Path::new(".gitignore"),
            None,
        ));
    }
    for path in inputs.present {
        if [
            ".knowledge-architect/state",
            ".knowledge-architect/local.md",
            ".knowledge-architect/worktrees",
        ]
        .iter()
        .any(|private| {
            path.components()
                .map(|p| p.as_os_str().to_ascii_lowercase())
                .eq(Path::new(private).iter())
        }) {
            out.push(on_file(AgentsFinding::PrivatePath, path, None));
        }
    }
    let source = Path::new(".knowledge-architect/methodology.toml");
    if inputs.present.contains(source) {
        let result = match inputs.outside.iter().find(|(p, _)| p == source) {
            Some((_, Outside::Text(text))) => Project::parse(text).map(|_| ()),
            _ => Err("expected a readable UTF-8 methodology source".into()),
        };
        if let Err(reason) = result {
            out.push(on_file(AgentsFinding::Guidance(reason), source, None));
        }
    }
}

pub(crate) fn check(model: &Model, manifest: &Manifest, inputs: &Inputs) -> Vec<Finding> {
    let mut out = Vec::new();
    if !inputs.worktrees_ignored {
        out.push(on_file(
            AgentsFinding::WorktreesNotIgnored,
            Path::new(".gitignore"),
            None,
        ));
    }
    if manifest.shared_entry() {
        check_entry(&mut out, model, manifest, inputs);
        return out;
    }
    if !manifest.installed_suite() {
        return out;
    }
    // Under the `"self"` pin the text compared is what this build ships, which can differ from
    // the release its package version names, so the message names the build, not a version.
    let shipper = match manifest.pin() {
        Some(Pin::OwnBuild) => Shipper::ThisBuild,
        _ => Shipper::ThisVersion,
    };
    let installed = |rel: &Path| inputs.installed.iter().find(|(p, _)| p == rel);
    for (rel, expected) in inputs.shipped {
        // The install's repair as data, which `check --fix` applies: the shipped bytes.
        let write = || {
            Some(Fix::Write {
                path: rel.clone(),
                text: expected.clone(),
            })
        };
        match installed(rel).map(|(_, state)| state) {
            // Listed and gone from the working tree: deleted by hand, with the deletion unstaged.
            Some(Outside::Missing) => out.push(on_file(
                AgentsFinding::ShippedDeletedUnstaged { shipper },
                rel,
                write(),
            )),
            None => out.push(unlisted(
                Found::in_file(AgentsFinding::ShippedNotListed { shipper }, rel),
                inputs,
                rel,
                expected,
            )),
            // The install and `check --fix` never replace a directory: no fix.
            Some(Outside::Directory) => out.push(on_file(
                AgentsFinding::ShippedDirectory { shipper },
                rel,
                None,
            )),
            Some(Outside::Text(text)) if current(text, expected) => {}
            Some(_) => out.push(on_file(
                AgentsFinding::ShippedDiffers { shipper },
                rel,
                write(),
            )),
        }
    }
    for (rel, state) in inputs.installed {
        if inputs.shipped.iter().any(|(s, _)| s == rel) {
            continue;
        }
        if *state == Outside::Missing {
            // The install removed it and git still lists it: the deletion awaits staging.
            out.push(on_file(AgentsFinding::UnshippedDeletedUnstaged, rel, None));
            continue;
        }
        // Git lists a file the install removes, so its removal is a fix; anything else in its
        // place, a directory or a file that cannot be read, is no file the install removes.
        let fix = match state {
            Outside::Text(_) | Outside::Binary => Some(Fix::Remove { path: rel.clone() }),
            _ => None,
        };
        out.push(on_file(AgentsFinding::Unshipped { shipper }, rel, fix));
    }
    if inputs.shipped.iter().any(|(s, _)| s == Path::new(PRIMER)) {
        let root = PathBuf::from(AGENT_DOCUMENT);
        match model.documents().iter().find(|d| d.rel == root) {
            Some(doc) if !imports_primer(&doc.text) => {
                out.push(on_file(AgentsFinding::PrimerNotImported, &root, None))
            }
            Some(_) => {}
            // A root CLAUDE.md the walk keeps out is phase 2's, in `tree`, and a missing one is
            // the required-documents finding of the same phase.
            None => {}
        }
    }
    // **The machine-local instruction file stays out of every commit.** The harness loads it
    // beside the root CLAUDE.md on one machine alone, so a commit that held it would deliver one
    // machine's facts to every clone. The rules asked are the `.gitignore` files, which a commit
    // holds: neither the clone's exclude file nor one developer's global file passes a project,
    // nor a rule that matches only on a disk that folds case, so the verdict is the same on every
    // clone of the same files. The file need not exist, since what is judged is that the next one
    // written is ignored, and a file the index holds is answered by the rules too: where they
    // cover it, a run over the working tree or the index stops at the phase-2 finding on a tracked
    // and ignored file. A commit holds no index, so a commit whose tree holds the file is a finding
    // of its own, whatever the rules say. The decisions are `design@check@local-file-ignored`,
    // `design@check@local-file-asked-of-gitignore-files` and
    // `design@check@local-file-committed-is-a-finding`.
    if inputs.local_document_committed {
        out.push(on_file(
            AgentsFinding::LocalFileCommitted,
            Path::new(LOCAL_AGENT_DOCUMENT),
            None,
        ));
    }
    if inputs.local_document_ignored == Some(false) {
        out.push(on_file(
            AgentsFinding::LocalFileNotIgnored,
            Path::new(LOCAL_AGENT_DOCUMENT),
            None,
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::RenderContext;
    use crate::CHECKER_VERSION;
    use std::collections::{HashMap, HashSet};

    fn manifest(extra: &str) -> Manifest {
        let text = format!(
            "[project]\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n{extra}\n\
             [walk]\nskip-dirs = []\nskip-files = []\nexclude = []\n"
        );
        Manifest::parse(Path::new("/nowhere"), &text).expect("a declaration")
    }

    fn run(
        manifest: &Manifest,
        claude_md: &str,
        installed: &[(&str, Outside)],
        shipped: &[(&str, &str)],
    ) -> Vec<Finding> {
        run_local(manifest, claude_md, installed, shipped, None, false, true)
    }

    /// Each fix the check attaches, as the path and whether it writes, in the findings' order.
    fn fixes_of(
        installed: &[(&str, Outside)],
        unlisted: &[(&str, Outside)],
        shipped: &[(&str, &str)],
    ) -> Vec<(String, bool)> {
        let model =
            Model::from_documents(vec![(PathBuf::from("CLAUDE.md"), IMPORTING.to_string())]);
        let owned = |list: &[(&str, Outside)]| -> Vec<(PathBuf, Outside)> {
            list.iter()
                .map(|(p, s)| (PathBuf::from(p), s.clone()))
                .collect()
        };
        let (installed, unlisted_shipped) = (owned(installed), owned(unlisted));
        let shipped: Vec<(PathBuf, String)> = shipped
            .iter()
            .map(|(p, t)| (PathBuf::from(p), t.to_string()))
            .collect();
        let empty_set = HashSet::new();
        let empty_map = HashMap::new();
        let inputs = Inputs {
            committed: &empty_map,
            configs: &empty_map,
            configs_not_text: &HashSet::new(),
            generated_unreadable: &HashSet::new(),
            present: &empty_set,
            directories: &empty_set,
            outside: &[],
            ignored: &HashSet::new(),
            tracked_and_ignored: &[],
            refused: &[],
            links: &[],
            installed: &installed,
            shipped: &shipped,
            unlisted_shipped: &unlisted_shipped,
            worktrees_ignored: true,
            local_document_ignored: None,
            local_document_committed: false,
            compare_entry: true,
        };
        check(&model, &manifest(""), &inputs)
            .iter()
            .filter_map(Finding::fix)
            .map(|fix| {
                (
                    fix.path().to_string_lossy().into_owned(),
                    matches!(fix, Fix::Write { .. }),
                )
            })
            .collect()
    }

    /// The claim, per `design@check@fix-scope`: the fixes are what the check reports and the
    /// install would repair, and nothing else. A shipped copy that is missing, differs or is
    /// listed as deleted or binary is written; a copy differing only by its line endings is not;
    /// an unshipped file git lists as text or binary is removed, and one it lists as deleted or
    /// as a directory is not. Mutations checked: comparing raw bytes writes the CRLF copy; the
    /// `Outside::Binary` arm dropped from the removal's match keeps the binary stray; the
    /// `Missing` arm left without its fix keeps the deleted copy missing.
    #[test]
    fn the_fixes_are_what_the_check_reports_and_nothing_else() {
        let found = fixes_of(
            &[
                (
                    ".claude/agents/knowledge-architect-a.md",
                    Outside::Text("one\r\ntwo\r\n".into()),
                ),
                (
                    ".claude/agents/knowledge-architect-b.md",
                    Outside::Text("edited\n".into()),
                ),
                (
                    ".claude/agents/knowledge-architect-binary.md",
                    Outside::Binary,
                ),
                (
                    ".claude/agents/knowledge-architect-deleted.md",
                    Outside::Missing,
                ),
                (
                    ".claude/agents/knowledge-architect-directory.md",
                    Outside::Directory,
                ),
                (
                    ".claude/agents/knowledge-architect-old.md",
                    Outside::Text("unshipped".into()),
                ),
                (
                    ".claude/agents/knowledge-architect-blob.bin",
                    Outside::Binary,
                ),
                (
                    ".claude/agents/knowledge-architect-gone.md",
                    Outside::Missing,
                ),
                (
                    ".claude/agents/knowledge-architect-nested",
                    Outside::Directory,
                ),
            ],
            &[],
            &[
                (".claude/agents/knowledge-architect-a.md", "one\ntwo\n"),
                (".claude/agents/knowledge-architect-b.md", "b\n"),
                (".claude/agents/knowledge-architect-binary.md", "text\n"),
                (".claude/agents/knowledge-architect-deleted.md", "deleted\n"),
                (".claude/agents/knowledge-architect-directory.md", "dir\n"),
            ],
        );
        let writes = |p: &str| (format!(".claude/agents/knowledge-architect-{p}"), true);
        let removes = |p: &str| (format!(".claude/agents/knowledge-architect-{p}"), false);
        assert_eq!(
            found,
            vec![
                writes("b.md"),
                writes("binary.md"),
                writes("deleted.md"),
                removes("old.md"),
                removes("blob.bin"),
            ]
        );
    }

    /// The claim, per `design@check@fix-scope`: a shipped file git does not list is written where
    /// the working tree holds nothing, a stale copy, or a symbolic link, which `apply` then refuses;
    /// it is not written where the working tree holds a directory, or a copy that already holds the
    /// shipped text up to its line endings. Mutations checked: the `Directory` arm of `unlisted`
    /// made a write writes over the directory; `current` made a byte comparison rewrites the
    /// current CRLF copy; the fall-through arm made no fix keeps the stale copy.
    #[test]
    fn a_shipped_file_git_does_not_list_is_written_unless_a_directory_or_its_text_stands_there() {
        let shipped = [
            (".claude/agents/knowledge-architect-missing.md", "m\n"),
            (".claude/agents/knowledge-architect-current.md", "current\n"),
            (".claude/agents/knowledge-architect-stale.md", "fresh\n"),
            (".claude/agents/knowledge-architect-directory.md", "dir\n"),
            (".claude/agents/knowledge-architect-link.md", "link\n"),
        ];
        let found = fixes_of(
            &[],
            &[
                (
                    ".claude/agents/knowledge-architect-missing.md",
                    Outside::Missing,
                ),
                (
                    ".claude/agents/knowledge-architect-current.md",
                    Outside::Text("current\r\n".into()),
                ),
                (
                    ".claude/agents/knowledge-architect-stale.md",
                    Outside::Text("stale\n".into()),
                ),
                (
                    ".claude/agents/knowledge-architect-directory.md",
                    Outside::Directory,
                ),
                (
                    ".claude/agents/knowledge-architect-link.md",
                    Outside::Unreadable("a symbolic link".into()),
                ),
            ],
            &shipped,
        );
        let writes = |p: &str| (format!(".claude/agents/knowledge-architect-{p}"), true);
        assert_eq!(
            found,
            vec![writes("missing.md"), writes("stale.md"), writes("link.md")]
        );
    }

    fn run_local(
        manifest: &Manifest,
        claude_md: &str,
        installed: &[(&str, Outside)],
        shipped: &[(&str, &str)],
        local_document_ignored: Option<bool>,
        local_document_committed: bool,
        worktrees_ignored: bool,
    ) -> Vec<Finding> {
        let model =
            Model::from_documents(vec![(PathBuf::from("CLAUDE.md"), claude_md.to_string())]);
        let installed: Vec<(PathBuf, Outside)> = installed
            .iter()
            .map(|(p, s)| (PathBuf::from(p), s.clone()))
            .collect();
        let shipped: Vec<(PathBuf, String)> = shipped
            .iter()
            .map(|(p, t)| (PathBuf::from(p), t.to_string()))
            .collect();
        let empty_set = HashSet::new();
        let empty_map = HashMap::new();
        let inputs = Inputs {
            committed: &empty_map,
            configs: &empty_map,
            configs_not_text: &std::collections::HashSet::new(),
            generated_unreadable: &std::collections::HashSet::new(),
            present: &empty_set,
            directories: &empty_set,
            outside: &[],
            ignored: &HashSet::new(),
            tracked_and_ignored: &[],
            refused: &[],
            links: &[],
            installed: &installed,
            shipped: &shipped,
            unlisted_shipped: &[],
            worktrees_ignored,
            local_document_ignored,
            local_document_committed,
            compare_entry: true,
        };
        check(&model, manifest, &inputs)
    }

    const SKILL: &str = ".claude/skills/knowledge-architect-a/SKILL.md";
    const IMPORTING: &str = "@.claude/knowledge-architect/PRIMER.md\n\n# P\n";

    /// Pool coverage applies even when no harness installs a file.
    /// Mutation caught by replacing the missing rule condition with `false`.
    #[test]
    fn the_pool_rule_is_independent_of_the_harness() {
        let project = manifest("[agents]\nharness = []");
        let found = run_local(&project, "", &[], &[], None, false, false);
        assert_eq!(
            kinds(&found),
            [(".gitignore", AgentsFinding::WorktreesNotIgnored)]
        );
        assert!(texts(&AgentsFinding::WorktreesNotIgnored)
            .1
            .contains("/.knowledge-architect/worktrees/"));
    }

    /// The claim: an installed set equal to the shipped one, with the primer imported, passes.
    /// Mutation: comparing against the template instead of the rendered text, or requiring the
    /// import line when nothing is shipped, each fails one of the cases below.
    #[test]
    fn a_matching_installed_set_passes() {
        let m = manifest("");
        let shipped = [(SKILL, "run `klarch check`"), (PRIMER, "primer")];
        let installed = [
            (SKILL, Outside::Text("run `klarch check`".into())),
            (PRIMER, Outside::Text("primer".into())),
        ];
        assert!(run(&m, IMPORTING, &installed, &shipped).is_empty());
        assert!(
            run(&m, "# P\n", &[], &[]).is_empty(),
            "nothing shipped, nothing owed"
        );
    }

    /// The kind of an `agents` finding, which the check raises alone.
    fn kind(finding: &Finding) -> &AgentsFinding {
        match finding {
            Finding::Agents(found) => &found.kind,
            other => panic!("not a finding of `agents`: {other:?}"),
        }
    }

    /// The file of each finding and its kind, in the findings' order.
    fn kinds(found: &[Finding]) -> Vec<(&str, AgentsFinding)> {
        found
            .iter()
            .map(|f| {
                let path = f.path().expect("a path").to_str().expect("UTF-8");
                (path, kind(f).clone())
            })
            .collect()
    }

    /// The texts of `kind` under the command `klarch`, over the working tree.
    fn texts(kind: &AgentsFinding) -> (String, String) {
        kind.texts(&RenderContext::default())
    }

    /// The claim: under the `"self"` pin, the three findings on the installed set name this
    /// build as what ships, since the text compared is the build's and its package version names
    /// a release whose text can differ; under a version or the fixture pin they name the version.
    /// Mutation: naming the version whatever the pin fails the first half.
    #[test]
    fn the_self_pin_names_the_build_as_what_ships() {
        let shipped = [(SKILL, "fresh"), (PRIMER, "primer")];
        let old = ".claude/agents/knowledge-architect-old.md";
        let installed = [
            (SKILL, Outside::Text("edited".into())),
            (old, Outside::Text("old".into())),
        ];
        let by = |shipper| {
            vec![
                (SKILL, AgentsFinding::ShippedDiffers { shipper }),
                (PRIMER, AgentsFinding::ShippedNotListed { shipper }),
                (old, AgentsFinding::Unshipped { shipper }),
            ]
        };
        let own = Manifest::parse(
            Path::new("/nowhere"),
            "[project]\nchecker-version = \"self\"\nname = \"p\"\ncomponents = []\n\
             [walk]\nskip-dirs = []\nskip-files = []\nexclude = []\n",
        )
        .expect("a declaration");
        let found = run(&own, IMPORTING, &installed, &shipped);
        assert_eq!(kinds(&found), by(Shipper::ThisBuild), "{found:?}");
        let pinned = Manifest::parse(
            Path::new("/nowhere"),
            &format!(
                "[project]\nchecker-version = \"{}\"\nname = \"p\"\ncomponents = []\n\
                 [walk]\nskip-dirs = []\nskip-files = []\nexclude = []\n",
                CHECKER_VERSION
            ),
        )
        .expect("a declaration");
        let found = run(&pinned, IMPORTING, &installed, &shipped);
        assert_eq!(kinds(&found), by(Shipper::ThisVersion), "a version pin");
        let found = run(&manifest(""), IMPORTING, &installed, &shipped);
        assert_eq!(kinds(&found), by(Shipper::ThisVersion), "the fixture pin");
    }

    /// The claim: each finding on the installed set names what ships as its shipper brick says,
    /// this build or the version that runs, and never the other. Mutation: `Shipper::ThisBuild`
    /// rendered as the version fails.
    #[test]
    fn the_shipper_names_the_build_or_the_version() {
        let version = format!("version {CHECKER_VERSION}");
        for shipper in [Shipper::ThisBuild, Shipper::ThisVersion] {
            for kind in [
                AgentsFinding::ShippedDeletedUnstaged { shipper },
                AgentsFinding::ShippedNotListed { shipper },
                AgentsFinding::ShippedDirectory { shipper },
                AgentsFinding::ShippedDiffers { shipper },
                AgentsFinding::Unshipped { shipper },
            ] {
                let (what, _) = texts(&kind);
                let (named, other) = match shipper {
                    Shipper::ThisBuild => ("this build", version.as_str()),
                    Shipper::ThisVersion => (version.as_str(), "this build"),
                };
                assert!(what.contains(named), "{kind:?}: {what}");
                assert!(!what.contains(other), "{kind:?}: {what}");
            }
        }
    }

    /// The claim: a root CLAUDE.md whose import line is not exactly its first line is one finding
    /// on that file, the text handed to the check as it was read. Mutation: trimming the text's
    /// start at the call site loses the first two findings.
    #[test]
    fn an_import_line_off_the_first_line_is_one_finding() {
        let m = manifest("");
        let shipped = [(PRIMER, "primer")];
        let installed = [(PRIMER, Outside::Text("primer".into()))];
        for text in [
            "    @.claude/knowledge-architect/PRIMER.md\n",
            "\n@.claude/knowledge-architect/PRIMER.md\n",
            "# P\n\n@.claude/knowledge-architect/PRIMER.md\n",
        ] {
            let found = run(&m, text, &installed, &shipped);
            assert_eq!(
                kinds(&found),
                [("CLAUDE.md", AgentsFinding::PrimerNotImported)],
                "{text:?}"
            );
        }
        let (what, action) = texts(&AgentsFinding::PrimerNotImported);
        assert!(what.contains("on its first line"), "{what}");
        assert!(
            action.contains("`@.claude/knowledge-architect/PRIMER.md`"),
            "{action}"
        );
    }

    /// The claim: each defect of the installed set is one finding on its own path: a missing
    /// shipped file, a differing one, an unshipped file in the namespace, and a root CLAUDE.md
    /// that does not import the shipped primer; each but the last is repaired by the install.
    /// Mutation: deleting any of the four branches loses its finding.
    #[test]
    fn each_defect_of_the_installed_set_is_one_finding() {
        let m = manifest("");
        let shipped = [(SKILL, "fresh"), (PRIMER, "primer")];
        let old = ".claude/agents/knowledge-architect-old.md";
        let installed = [
            (SKILL, Outside::Text("edited".into())),
            (old, Outside::Text("old".into())),
        ];
        let found = run(&m, "# P\n", &installed, &shipped);
        let shipper = Shipper::ThisVersion;
        assert_eq!(
            kinds(&found),
            [
                (SKILL, AgentsFinding::ShippedDiffers { shipper }),
                (PRIMER, AgentsFinding::ShippedNotListed { shipper }),
                (old, AgentsFinding::Unshipped { shipper }),
                ("CLAUDE.md", AgentsFinding::PrimerNotImported),
            ],
            "{found:?}"
        );
        for f in &found[..3] {
            let (what, action) = texts(kind(f));
            assert!(action.contains("install-agent-skills"), "{what}: {action}");
        }
        let (differs, _) = texts(kind(&found[0]));
        assert!(differs.contains("differs"), "{differs}");
        let (unlisted, _) = texts(kind(&found[1]));
        assert!(unlisted.contains("no installed copy"), "{unlisted}");
        let (unshipped, _) = texts(kind(&found[2]));
        assert!(unshipped.contains("does not ship"), "{unshipped}");
    }

    /// The claim: a shipped file git does not list names the repair of each cause that needs a
    /// step before the install, an untracked directory in its place and an ignore rule over it,
    /// since the install alone clears neither. Mutation: the action without the ignore rule's
    /// removal fails.
    #[test]
    fn an_unlisted_shipped_file_names_the_step_each_cause_needs() {
        let found = run(&manifest(""), IMPORTING, &[], &[(SKILL, "x")]);
        let kind = AgentsFinding::ShippedNotListed {
            shipper: Shipper::ThisVersion,
        };
        assert_eq!(kinds(&found), [(SKILL, kind.clone())], "{found:?}");
        let (_, action) = texts(&kind);
        let install = action.find("install-agent-skills").expect("the install");
        for step in ["remove it", "remove the rule"] {
            let at = action
                .find(step)
                .unwrap_or_else(|| panic!("{step}: {action}"));
            assert!(at < install, "{step} comes before the install: {action}");
        }
    }

    /// The claim: a directory where git lists an installed file, and an untracked directory in
    /// a shipped file's place, are each repaired by moving out what the directory holds before
    /// its removal and the install, so the repair deletes nothing the project wrote. Mutations:
    /// the listed file's action made "remove the directory, then <install>", and the unlisted
    /// file's clause cut to "remove it", each fail.
    #[test]
    fn a_directory_in_an_installed_file_s_place_is_emptied_before_its_removal() {
        let shipper = Shipper::ThisVersion;
        let found = run(
            &manifest(""),
            IMPORTING,
            &[(SKILL, Outside::Directory)],
            &[(SKILL, "x")],
        );
        assert_eq!(
            kinds(&found),
            [(SKILL, AgentsFinding::ShippedDirectory { shipper })],
            "{found:?}"
        );
        assert_eq!(found[0].fix(), None, "no fix replaces a directory");
        assert_eq!(
            texts(kind(&found[0])).1,
            "move out what the directory holds, then remove it, then run \
             `klarch install-agent-skills`"
        );
        let found = run(&manifest(""), IMPORTING, &[], &[(SKILL, "x")]);
        assert_eq!(
            kinds(&found),
            [(SKILL, AgentsFinding::ShippedNotListed { shipper })],
            "{found:?}"
        );
        assert!(
            texts(kind(&found[0]))
                .1
                .contains("stands in its place, move out what it holds, then remove it;"),
            "{found:?}"
        );
    }

    /// The claim: an unshipped file of the namespace names the rename of a project's own file
    /// before the install, which would remove it, and names the namespace. Mutation: the action
    /// naming the install alone fails.
    #[test]
    fn an_unshipped_file_names_the_rename_before_the_install() {
        let stray = ".claude/skills/knowledge-architect-mine/SKILL.md";
        let found = run(
            &manifest(""),
            "# P\n",
            &[(stray, Outside::Text("mine".into()))],
            &[],
        );
        assert_eq!(
            kinds(&found),
            [(
                stray,
                AgentsFinding::Unshipped {
                    shipper: Shipper::ThisVersion
                }
            )],
            "{found:?}"
        );
        let (_, action) = texts(kind(&found[0]));
        let rename = action.find("rename it").expect("the rename");
        let install = action.find("install-agent-skills").expect("the install");
        assert!(rename < install, "{action}");
        assert!(action.contains("`knowledge-architect-`"), "{action}");
    }

    /// The claim: under the `claude` harness, a local instruction file the ignore rules do not
    /// cover is one finding on its path, naming the line in `.gitignore`; covered, or not asked,
    /// it is none. Mutation: the guard made `!= Some(true)` reports the case nobody asked.
    #[test]
    fn an_unignored_local_instruction_file_is_one_finding() {
        let m = manifest("");
        let found = run_local(&m, "# P\n", &[], &[], Some(false), false, true);
        assert_eq!(
            kinds(&found),
            [("CLAUDE.local.md", AgentsFinding::LocalFileNotIgnored)],
            "{found:?}"
        );
        let (_, action) = texts(&AgentsFinding::LocalFileNotIgnored);
        assert!(
            action.starts_with("add the line `CLAUDE.local.md` to the .gitignore"),
            "{action}"
        );
        assert!(run_local(&m, "# P\n", &[], &[], Some(true), false, true).is_empty());
        assert!(run_local(&m, "# P\n", &[], &[], None, false, true).is_empty());
    }

    /// The claim: a judged commit that holds the local instruction file is one finding on its
    /// path, naming the history edit, even where the ignore rules cover the file. Mutation: the
    /// guard `if inputs.local_document_committed` made `if false`; caught.
    #[test]
    fn a_commit_that_holds_the_local_instruction_file_is_one_finding() {
        let m = manifest("");
        let found = run_local(&m, "# P\n", &[], &[], Some(true), true, true);
        assert_eq!(
            kinds(&found),
            [("CLAUDE.local.md", AgentsFinding::LocalFileCommitted)],
            "{found:?}"
        );
        let (what, action) = texts(&AgentsFinding::LocalFileCommitted);
        assert!(what.starts_with("this commit holds"), "{what}");
        assert!(action.contains("history"), "{action}");
    }

    /// The claim: under `harness = []` nothing about the agent configuration is checked.
    #[test]
    fn no_harness_checks_nothing() {
        let m = manifest("\n[agents]\nharness = []\n");
        let installed = [(SKILL, Outside::Text("anything".into()))];
        assert!(run(&m, "# P\n", &installed, &[(PRIMER, "primer")]).is_empty());
    }

    /// The claim: the repair names the command the render context declares, in each finding the
    /// install repairs. Mutation: the install's command made the literal `klarch` fails.
    #[test]
    fn the_repair_names_the_declared_command() {
        let context = RenderContext {
            command: "cargo klarch".to_string(),
            judged: crate::model::Judged::WorkingTree,
        };
        let shipper = Shipper::ThisVersion;
        for kind in [
            AgentsFinding::ShippedDeletedUnstaged { shipper },
            AgentsFinding::ShippedNotListed { shipper },
            AgentsFinding::ShippedDirectory { shipper },
            AgentsFinding::ShippedDiffers { shipper },
            AgentsFinding::Unshipped { shipper },
        ] {
            let (_, action) = kind.texts(&context);
            assert!(
                action.contains("`cargo klarch install-agent-skills`"),
                "{kind:?}: {action}"
            );
        }
    }

    /// The claim: a shipped file git lists and the working tree does not hold is reported as such,
    /// with the install's write as its fix; an unshipped file of the namespace git lists as deleted
    /// is a deletion to stage, with no fix; a binary file of the namespace is reported as
    /// unshipped; and CRLF line endings in an installed copy do not make it differ. Mutations:
    /// passing a `Missing` state silently, skipping a non-text stray, or comparing without
    /// normalising line endings each fail one case.
    #[test]
    fn missing_binary_and_crlf_states_are_judged() {
        let m = manifest("");
        let shipper = Shipper::ThisVersion;
        let found = run(&m, "# P\n", &[(SKILL, Outside::Missing)], &[(SKILL, "x\n")]);
        assert_eq!(
            kinds(&found),
            [(SKILL, AgentsFinding::ShippedDeletedUnstaged { shipper })],
            "{found:?}"
        );
        assert_eq!(
            found[0].fix(),
            Some(&Fix::Write {
                path: PathBuf::from(SKILL),
                text: "x\n".to_string()
            })
        );
        assert!(
            texts(kind(&found[0]))
                .0
                .contains("the working tree does not hold it"),
            "{found:?}"
        );
        let stray = ".claude/agents/knowledge-architect-blob.md";
        let found = run(&m, "# P\n", &[(stray, Outside::Binary)], &[]);
        assert_eq!(
            kinds(&found),
            [(stray, AgentsFinding::Unshipped { shipper })],
            "{found:?}"
        );
        let found = run(&m, "# P\n", &[(stray, Outside::Missing)], &[]);
        assert_eq!(
            kinds(&found),
            [(stray, AgentsFinding::UnshippedDeletedUnstaged)],
            "{found:?}"
        );
        assert_eq!(found[0].fix(), None);
        assert_eq!(
            texts(kind(&found[0])),
            (
                "this file of the installer's namespace is deleted, and the deletion is not \
                 staged"
                    .to_string(),
                "stage the deletion".to_string()
            )
        );
        let crlf = [(SKILL, Outside::Text("a\r\nb\r\n".into()))];
        assert!(run(&m, "# P\n", &crlf, &[(SKILL, "a\nb\n")]).is_empty());
    }
}
