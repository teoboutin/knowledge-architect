//! Compare every generated file with what would be generated now. Someone reading a stale one would
//! take it for current.
//!
//! The comparison happens in memory and writes nothing. It ignores line endings, per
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

/// The reading copies of the principles and assumptions, each with its path and text. An error
/// tells of a problem in the sources, of another generator that claims a path, or of something
/// there that we did not generate. `check` reports it, and the writers have to refuse then, so they
/// call this function too.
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

pub(crate) fn check(
    model: &Model,
    manifest: &Manifest,
    inputs: &Inputs,
    extension_files: &[Generated],
) -> Vec<Finding> {
    let mut findings = Vec::new();

    // An old commit keeps the map it was made with, which may have no descriptions.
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
    // While a crate's `Cargo.toml` cannot be used, `assembled_file` leaves out that crate's entries
    // and `generate` refuses. The changelog check reports the `Cargo.toml`. See
    // `design@model@changelog-crates-are-listed-or-published`.
    let assembled = crate::model::changelog::assembled_file(manifest, model)
        .filter(|_| model.changelog_crates().trouble().is_empty());
    if let Some((rel, expected)) = assembled {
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

/// The command that writes the generated files of the tree judged. For a staged check, writing the
/// working copy alone would leave the finding standing.
pub(crate) fn index_repair(context: &crate::model::RenderContext) -> String {
    let command = &context.command;
    match context.judged {
        Judged::WorkingTree | Judged::Commit => format!("run `{command} generate`"),
        Judged::Index => format!("run `{command} generate --staged`"),
    }
}

/// The repair of a generated file when a directory stands at its path. No writer replaces a
/// directory.
///
/// Git lists no empty directory, so this one holds files, and the same run may ask to repair one of
/// them. Tell the user to move them out before the directory goes.
pub(crate) fn directory_action(action: &str) -> String {
    format!("move out what the directory holds, then remove it, then {action}")
}

/// Whether `finding` is about one generated file. `commits` counts these, to tell a user that the
/// same file fails in several commits. Add a new kind of that sort here, since the compiler does
/// not ask for it.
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

/// Compare one generated file with `expected`, what would be generated now.
///
/// Pass `writable` as false for a file that the writers refuse to replace. Its finding then carries
/// no fix, or `check --fix` would overwrite it. Neither does the finding on a directory.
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
        // `committed` has no text for a directory, for a file that could not be read and for an
        // absent one. The listing cannot tell the last two apart, since Git still lists a file
        // whose deletion is not staged.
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

/// The first line where the two texts differ. Pass texts with LF line endings only. A carriage
/// return that is left counts as content, which `str::lines` would drop.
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

    /// The findings on docs/changes.md when the caller holds no text for it.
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

    /// The second case is a file that Git still lists after somebody deleted it from the working
    /// tree. It is missing, not unreadable. A directory gets no fix, since no writer replaces one.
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

    /// A staged check has to name `generate --staged`, under the command the project declares. A
    /// file or a directory in the way must be moved before the command runs.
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

    fn path_of_compared() -> std::path::PathBuf {
        std::path::PathBuf::from("docs/index.md")
    }

    /// The findings on a file that holds `on_disk`, which the writers may replace.
    fn compared(on_disk: &str, expected: &str) -> Vec<Finding> {
        compared_as(on_disk, expected, true)
    }

    /// With a fix, `check --fix` would overwrite a changelog somebody wrote by hand.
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

    /// The findings on a file that holds `on_disk` where `expected` would be generated.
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

    /// Git for Windows normally converts line endings on checkout, and a fresh clone must pass. The
    /// line of a real difference must not shift with them.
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
        // The shorter text ends first, so the difference is on the next line.
        assert_eq!(first_difference("a\nb", "a\nb\nc"), 3);
        assert_eq!(first_difference("same", "same"), 2);
    }
}
