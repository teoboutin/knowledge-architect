//! Check the handbook, extension outputs and assembled changelog for drift.
//!
//! A generated file that drifts is worse than no generated file: thaum's `bumping-rules` skill
//! calls the rule index, which thaum's rules extension generates, *the work list* for a
//! release, and a stale work list decides what a renumbering breaks.
//!
//! **The comparison is against a string.** Nothing here writes the file and restores it, so a
//! run that dies half-way leaves the tree exactly as it found it. Line endings are left out of it, per
//! `design@check@generated-text-compared-without-line-endings`.

pub(crate) mod finding;

use std::path::Path;

use self::finding::{GeneratedFinding, GeneratedRepair};

use crate::currency::{current, lf};
use crate::extension::Generated;

use crate::model::Manifest;
use crate::model::Model;
use crate::model::{Fix, Found};
use crate::Finding;

use super::{Inputs, Judged};

/// Use the same ownership check for generation, historical rewrites and fixes.
pub(crate) fn collections(
    model: &Model,
    manifest: &Manifest,
    inputs: &Inputs,
) -> Result<Vec<(&'static Path, String)>, String> {
    use crate::model::table::{Anchors, Entities, Foundations, FOUNDATIONS_NOTICE};
    let anchors = Anchors::of(manifest, model.listing());
    let entities = Entities::build(model, &anchors);
    let readings = Foundations::read(&anchors, &entities)?;
    let mut files = Vec::new();
    for (path, text) in readings.generated() {
        if manifest
            .extension_generated()
            .iter()
            .any(|other| other == path)
            || model.changelog_crates().assembled(manifest) == Some(path)
        {
            return Err(format!("another generator claims {}", path.display()));
        }
        if inputs.directories.contains(path)
            || inputs.generated_unreadable.contains(path)
            || inputs
                .committed
                .get(path)
                .is_some_and(|s| s.lines().next() != Some(FOUNDATIONS_NOTICE))
        {
            return Err(format!("{} is not a generated reading copy. Preserve any authored guidance in its design subjects and move the original aside before generation",path.display()));
        }
        files.push((path, text));
    }
    Ok(files)
}

/// Compare the reading copies, handbook, extension outputs and assembled changelog.
pub(crate) fn check(
    model: &Model,
    manifest: &Manifest,
    inputs: &Inputs,
    extension_files: &[Generated],
) -> Vec<Finding> {
    let mut findings = Vec::new();

    // Historical trees keep the map they shipped and may predate descriptions.
    if inputs.compare_entry {
        for (component, name) in manifest.missing_descriptions() {
            findings.push(
                Found::in_file(
                    GeneratedFinding::Description {
                        component,
                        name: name.to_owned(),
                    },
                    Path::new(crate::model::MANIFEST_NAME),
                )
                .into(),
            );
        }
    }

    for file in extension_files {
        compare(
            &file.rel,
            &file.text,
            inputs,
            GeneratedRepair::Extension(file.action),
            true,
            &mut findings,
        );
    }
    match collections(model, manifest, inputs) {
        Ok(files) => {
            for (path, text) in files {
                compare(
                    path,
                    &text,
                    inputs,
                    GeneratedRepair::Index,
                    true,
                    &mut findings,
                );
            }
        }
        Err(problem) => findings.push(
            Found::in_file(
                GeneratedFinding::Foundations(problem),
                Path::new(crate::model::MANIFEST_NAME),
            )
            .into(),
        ),
    }
    // A hand-written changelog must be moved aside before generation.
    if let Some((rel, expected)) = crate::model::changelog::assembled_file(manifest, model) {
        let hand_written = inputs.generated_unreadable.contains(&rel)
            || inputs
                .committed
                .get(&rel)
                .is_some_and(|text| crate::model::changelog::hand_written(text));
        let repair = if hand_written {
            GeneratedRepair::MoveAwayThenIndex
        } else {
            GeneratedRepair::Index
        };
        compare(
            &rel,
            &expected,
            inputs,
            repair,
            !hand_written,
            &mut findings,
        );
    }
    if manifest.handbook() {
        let config = Path::new(".knowledge-architect/handbook-src/methodology.toml");
        if inputs.compare_entry {
            match super::handbook::edition(
                manifest,
                model,
                inputs,
                extension_files.iter().map(|f| &f.rel),
            ) {
                Ok(edition) => {
                    for path in super::handbook::retired(manifest, inputs, edition.keys()) {
                        let mut found = Found::in_file(GeneratedFinding::Retired, &path);
                        found.fix = Some(Fix::Remove { path });
                        findings.push(found.into());
                    }
                    for (path, text) in edition {
                        compare(
                            &path,
                            &text,
                            inputs,
                            GeneratedRepair::Handbook,
                            true,
                            &mut findings,
                        );
                    }
                }
                Err(reason) => {
                    findings.push(Found::in_file(GeneratedFinding::Handbook(reason), config).into())
                }
            }
        } else {
            let pages = inputs
                .committed
                .iter()
                .filter(|(p, _)| {
                    crate::model::handbook::classify(manifest, p)
                        == Some(crate::model::handbook::Kind::Generated)
                })
                .map(|(p, t)| (p.clone(), t.clone()))
                .collect();
            if let Err(reason) =
                crate::model::handbook::navigation(&pages, |p| inputs.present.contains(p))
            {
                findings.push(Found::in_file(GeneratedFinding::Handbook(reason), config).into());
            }
            for rel in [
                "AGENTS.md",
                ".knowledge-architect/handbook/README.md",
                ".knowledge-architect/handbook-src/introduction.md",
                ".knowledge-architect/handbook-src/project.md",
                ".knowledge-architect/handbook-src/methodology.toml",
            ] {
                let path = Path::new(rel);
                if !inputs.present.contains(path) || inputs.directories.contains(path) {
                    findings.push(
                        Found::in_file(
                            GeneratedFinding::Handbook(format!(
                                "missing historical handbook file {rel}"
                            )),
                            path,
                        )
                        .into(),
                    );
                }
            }
        }
    }
    findings
}

/// Choose the writer for the tree judged. Under a staged check, repairing
/// the working copy alone would leave the finding standing.
pub(crate) fn index_repair(context: &crate::model::RenderContext) -> String {
    let command = &context.command;
    match context.judged {
        Judged::WorkingTree | Judged::Commit => format!("run `{command} generate`"),
        Judged::Index => format!("run `{command} generate --staged`"),
    }
}

/// The repair of a generated file whose path holds a directory: no writer of a generated file
/// replaces a directory, so it is removed before `action`.
///
/// Git lists no empty directory, so the directory always holds a file, and the run may judge it,
/// as an entry where it is markdown under a register's home. Its removal alone would delete what
/// the same run asks to repair, so the repair moves out what it holds first.
pub(crate) fn directory_action(action: &str) -> String {
    format!("move out what the directory holds, then remove it, then {action}")
}

/// Whether `finding` is one this family raised on a generated file: missing, unreadable, a
/// directory in its place, or out of date.
pub(crate) fn is_generated_finding(finding: &Finding) -> bool {
    matches!(
        finding,
        Finding::Generated(Found {
            kind: GeneratedFinding::Retired
                | GeneratedFinding::Missing { .. }
                | GeneratedFinding::Unreadable { .. }
                | GeneratedFinding::Directory { .. }
                | GeneratedFinding::OutOfDate { .. },
            ..
        })
    )
}

/// Compare one generated file with `expected`, the text it would be generated as.
///
/// A file that differs by its line endings alone is current, as `current` says, and the line of one
/// that differs otherwise is counted over the two texts with their line endings made one.
///
/// Where `writable`, a finding the writers repair carries their write as its fix: a file missing,
/// unreadable or out of date. A directory in its place carries none, since no writer replaces a
/// directory, and neither does a file the writers refuse to replace, which the caller says.
fn compare(
    path: &Path,
    expected: &str,
    inputs: &Inputs,
    repair: GeneratedRepair,
    writable: bool,
    out: &mut Vec<Finding>,
) {
    let committed = inputs.committed.get(path).map(String::as_str);
    let fixed = |found: Found<GeneratedFinding>| -> Finding {
        Found {
            fix: writable.then(|| Fix::Write {
                path: path.to_path_buf(),
                text: expected.to_string(),
            }),
            ..found
        }
        .into()
    };
    match committed {
        // The caller reads the file as UTF-8 text and holds no copy where the read failed: a
        // listed directory, a file the caller found and could not read, and otherwise a file
        // that is absent, git listing it or not.
        None if inputs.directories.contains(path) => {
            out.push(Found::in_file(GeneratedFinding::Directory { repair }, path).into())
        }
        None if inputs.generated_unreadable.contains(path) => out.push(fixed(Found::in_file(
            GeneratedFinding::Unreadable { repair },
            path,
        ))),
        None => out.push(fixed(Found::in_file(
            GeneratedFinding::Missing { repair },
            path,
        ))),
        Some(on_disk) if !current(on_disk, expected) => {
            let line = first_difference(&lf(on_disk), &lf(expected));
            out.push(fixed(Found::at(
                GeneratedFinding::OutOfDate { repair },
                path,
                line,
            )));
        }
        Some(_) => {}
    }
}

/// The first line where the committed file and the regenerated one disagree.
///
/// A file-level *this is stale* sends a reader to diff the whole thing; a line sends them to
/// the change. Both files are generated, so the first disagreement is where the content
/// actually moved. The texts hold LF line endings, so a carriage return left in one is content:
/// `str::lines` would drop it and count past the line.
fn first_difference(a: &str, b: &str) -> u32 {
    let mut n = 1;
    for (x, y) in a.split('\n').zip(b.split('\n')) {
        if x != y {
            return n;
        }
        n += 1;
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_indexes_are_no_longer_generated() {
        use crate::model::Manifest;
        use std::collections::{HashMap, HashSet};
        use std::path::PathBuf;
        let text = "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n[walk]\nskip-dirs = []\nskip-files = []\n";
        let manifest = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
        let model =
            Model::from_documents(vec![("docs/design/README.md".into(), "# Design".into())]);
        let committed = HashMap::new();
        let configs = HashMap::new();
        let present: HashSet<PathBuf> = HashSet::new();
        let directories: HashSet<PathBuf> = [PathBuf::from("docs/open-issues")].into();
        let inputs = Inputs {
            committed: &committed,
            configs: &configs,
            configs_not_text: &std::collections::HashSet::new(),
            generated_unreadable: &std::collections::HashSet::new(),
            present: &present,
            directories: &directories,
            outside: &[],
            ignored: &HashSet::new(),
            tracked_and_ignored: &[],
            refused: &[],
            links: &[],
            worktrees_ignored: true,
            local_document_ignored: None,
            local_document_committed: false,
            compare_entry: true,
        };
        let found: Vec<String> = check(&model, &manifest, &inputs, &[])
            .iter()
            .map(|f| f.location())
            .collect();
        assert_eq!(found, ["docs/principles.md", "docs/assumptions.md"]);
    }

    /// Exercise the generated-file comparison independently of the generator.
    fn on_the_index(present: &[&str], unreadable: &[&str]) -> Vec<Finding> {
        use std::collections::{HashMap, HashSet};
        use std::path::PathBuf;
        let committed = HashMap::new();
        let configs = HashMap::new();
        let present: HashSet<PathBuf> = present.iter().map(PathBuf::from).collect();
        let mut directories = crate::check::testing::implied_directories(&present);
        directories.insert(PathBuf::from("docs/open-issues"));
        let unreadable: HashSet<PathBuf> = unreadable.iter().map(PathBuf::from).collect();
        let inputs = Inputs {
            committed: &committed,
            configs: &configs,
            configs_not_text: &std::collections::HashSet::new(),
            generated_unreadable: &unreadable,
            present: &present,
            directories: &directories,
            outside: &[],
            ignored: &HashSet::new(),
            tracked_and_ignored: &[],
            refused: &[],
            links: &[],
            worktrees_ignored: true,
            local_document_ignored: None,
            local_document_committed: false,
            compare_entry: true,
        };
        let mut findings = Vec::new();
        compare(
            Path::new("docs/changes.md"),
            "expected",
            &inputs,
            GeneratedRepair::Index,
            true,
            &mut findings,
        );
        findings
    }

    /// The claim: a generated file the caller holds no text for is told apart by the listing and
    /// by the caller's read: a listed directory is named as one, with its removal before the
    /// regeneration, since no writer replaces a directory; a file the caller found and could not
    /// read is unreadable; and any other is missing, whether git lists it or not, as git lists a
    /// file deleted from the working tree until the deletion is staged. Each statement counts as
    /// this family's. Mutations: dropping the directory arm or the unreadable arm each fail one
    /// case, and the unreadable arm keyed on `inputs.present` in place of
    /// `inputs.generated_unreadable` fails the listed absent file's. A directory carries no fix,
    /// since no writer replaces one, and the others the index's write: the directory's finding
    /// built with the fix the others carry fails.
    #[test]
    fn a_generated_file_not_read_is_named_by_what_the_listing_holds() {
        let index = "docs/changes.md";
        let repair = GeneratedRepair::Index;
        let cases = [
            (
                vec![],
                vec![],
                GeneratedFinding::Missing {
                    repair: repair.clone(),
                },
                "the generated file is missing",
                "run `klarch generate`",
            ),
            (
                vec![index],
                vec![],
                GeneratedFinding::Missing {
                    repair: repair.clone(),
                },
                "the generated file is missing",
                "run `klarch generate`",
            ),
            (
                vec![index],
                vec![index],
                GeneratedFinding::Unreadable {
                    repair: repair.clone(),
                },
                "the generated file cannot be read as UTF-8 text",
                "run `klarch generate`",
            ),
            (
                vec![index, "docs/changes.md/a.md"],
                vec![],
                GeneratedFinding::Directory {
                    repair: repair.clone(),
                },
                "a directory stands where the generated file belongs",
                "move out what the directory holds, then remove it, then run `klarch generate`",
            ),
        ];
        for (present, unreadable, kind, what, action) in cases {
            let found = on_the_index(&present, &unreadable);
            assert_eq!(found.len(), 1, "{present:?}: {found:?}");
            assert_eq!(
                found[0].path().expect("a path"),
                Path::new(index),
                "{found:?}"
            );
            let Finding::Generated(on) = &found[0] else {
                panic!("not a finding of `generated`: {found:?}");
            };
            assert_eq!(on.kind, kind, "{present:?}");
            assert_eq!(
                found[0].texts(&crate::model::RenderContext::default()),
                (what.to_string(), action.to_string()),
                "{present:?}"
            );
            assert!(is_generated_finding(&found[0]), "{found:?}");
            let directory = matches!(on.kind, GeneratedFinding::Directory { .. });
            assert_eq!(
                found[0].fix().is_none(),
                directory,
                "{present:?}: {found:?}"
            );
        }
    }

    /// The claim: the repair of a generated file is what its writer gives: an extension's action as
    /// it gave it, `index` in the form the tree judged takes under the declared command, and, over
    /// an assembled changelog the writers refuse to replace, the file moved away before `index`; a
    /// directory in the file's place puts its removal first. Mutations: `GeneratedRepair::Index`
    /// rendered as `run `klarch generate`` whatever the context, and the move made to follow `index`,
    /// each fail.
    #[test]
    fn the_repair_is_the_writer_s_under_the_context() {
        let staged = crate::model::RenderContext {
            command: "cargo klarch".to_string(),
            judged: Judged::Index,
        };
        let commit = crate::model::RenderContext {
            command: "cargo klarch".to_string(),
            judged: Judged::Commit,
        };
        let action = |repair: GeneratedRepair, context| {
            GeneratedFinding::OutOfDate { repair }.texts(context).1
        };
        assert_eq!(
            action(GeneratedRepair::Extension("run `rules-index`"), &staged),
            "run `cargo klarch generate --staged`. run `rules-index`"
        );
        assert_eq!(
            action(GeneratedRepair::Index, &staged),
            "run `cargo klarch generate --staged`"
        );
        assert_eq!(
            action(GeneratedRepair::Index, &commit),
            "run `cargo klarch generate`"
        );
        assert_eq!(
            action(GeneratedRepair::MoveAwayThenIndex, &staged),
            "move the file away, or set `[changelog] assembled` to another path, then run \
             `cargo klarch generate --staged`: a file without the generated header is not this \
             tool's to replace"
        );
        assert_eq!(
            GeneratedFinding::Directory {
                repair: GeneratedRepair::Index
            }
            .texts(&commit)
            .1,
            "move out what the directory holds, then remove it, then run `cargo klarch generate`"
        );
    }

    /// The file [`compared`] compares.
    fn path_of_compared() -> std::path::PathBuf {
        std::path::PathBuf::from("docs/index.md")
    }

    /// The findings on one generated file that holds `on_disk` and would be generated as
    /// `expected`, which its writers may replace.
    fn compared(on_disk: &str, expected: &str) -> Vec<Finding> {
        compared_as(on_disk, expected, true)
    }

    /// The claim: a generated file out of date carries its writers' write as its fix where they
    /// may replace it, and none where the caller says they refuse to, as over an assembled
    /// changelog written by hand. Mutation: `writable.then(` in `compare` made `true.then(`, caught.
    #[test]
    fn a_file_the_writers_refuse_to_replace_carries_no_fix() {
        let replaced = compared_as("stale\n", "current\n", true);
        assert_eq!(
            replaced[0].fix(),
            Some(&Fix::Write {
                path: path_of_compared(),
                text: "current\n".to_string(),
            }),
            "{replaced:?}"
        );
        let kept = compared_as("stale\n", "current\n", false);
        assert_eq!(kept.len(), 1, "{kept:?}");
        assert_eq!(kept[0].fix(), None, "{kept:?}");
    }

    /// The findings on one generated file that holds `on_disk` and would be generated as
    /// `expected`, `writable` saying whether its writers may replace it.
    fn compared_as(on_disk: &str, expected: &str, writable: bool) -> Vec<Finding> {
        use std::collections::{HashMap, HashSet};
        use std::path::PathBuf;

        let path = &path_of_compared();
        let committed: HashMap<PathBuf, String> = [(path.to_owned(), on_disk.to_owned())].into();
        let configs = HashMap::new();
        let present: HashSet<PathBuf> = HashSet::new();
        let inputs = Inputs {
            committed: &committed,
            configs: &configs,
            configs_not_text: &HashSet::new(),
            generated_unreadable: &HashSet::new(),
            present: &present,
            directories: &HashSet::new(),
            outside: &[],
            ignored: &HashSet::new(),
            tracked_and_ignored: &[],
            refused: &[],
            links: &[],
            worktrees_ignored: true,
            local_document_ignored: None,
            local_document_committed: false,
            compare_entry: true,
        };
        let mut out = Vec::new();
        compare(
            path,
            expected,
            &inputs,
            GeneratedRepair::Extension("regenerate"),
            writable,
            &mut out,
        );
        out
    }

    /// The claim: a generated file that differs from what it would be generated as by its line
    /// endings alone is current, whichever of the two holds CRLF, and one that differs otherwise is
    /// out of date at the line that differs, line endings apart. Mutations: normalising only one
    /// side of the comparison, or of the texts the line is counted over, each fail it.
    #[test]
    fn a_generated_file_that_differs_by_line_endings_alone_is_current() {
        let lf = "a\nb\nc\n";
        let crlf = "a\r\nb\r\nc\r\n";
        for (on_disk, expected) in [(lf, lf), (crlf, lf), (lf, crlf), (crlf, crlf)] {
            assert_eq!(compared(on_disk, expected), [], "{on_disk:?} {expected:?}");
        }
        for (on_disk, expected) in [
            ("a\r\nB\r\nc\r\n", lf),
            ("a\nB\nc\n", crlf),
            // A carriage return that ends no line is content.
            ("a\nb\r\r\nc\n", lf),
        ] {
            let found = compared(on_disk, expected);
            assert_eq!(found.len(), 1, "{on_disk:?}: {found:?}");
            let Finding::Generated(on) = &found[0] else {
                panic!("not a finding of `generated`: {found:?}");
            };
            assert_eq!(
                on.kind,
                GeneratedFinding::OutOfDate {
                    repair: GeneratedRepair::Extension("regenerate")
                }
            );
            assert_eq!(
                on.fix,
                Some(Fix::Write {
                    path: path_of_compared(),
                    text: expected.to_string()
                })
            );
            assert_eq!(found[0].line(), Some(2), "{on_disk:?} {expected:?}");
        }
    }

    #[test]
    fn the_first_differing_line_is_reported() {
        assert_eq!(first_difference("a\nb\nc", "a\nB\nc"), 2);
        // A file that is a prefix of the other differs at the line past the shorter one.
        assert_eq!(first_difference("a\nb", "a\nb\nc"), 3);
        assert_eq!(first_difference("same", "same"), 2);
    }
}
