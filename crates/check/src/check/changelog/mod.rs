//! The changelog checks, opt-in: each finding over the changelog crates, their `Cargo.toml` and
//! their `CHANGELOG.md`, all of the last phase.
//!
//! The parse and every rendering are `model`'s, and raise nothing, so a tool that asks for a
//! complete model answers over a malformed entry; what they record is judged here. A project whose
//! manifest declares no `[changelog]` is asked nothing, per `design@check@changelog-opt-in`. The
//! bump check and the `include` check are
//! modules of their own, since each reads an external reference, Cargo's semver and Cargo's
//! `include` patterns.

mod bump;
pub(crate) mod finding;
mod include;

use crate::model::changelog::{
    no_place, parse, Changelog, Class, Crate, Heading, GENERATED_HEADER,
};
use crate::model::declared::ChangelogTable;
use crate::model::{Found, Manifest, Model};
use crate::Finding;
use std::path::Path;

use super::Inputs;
use finding::{ChangelogFinding, Preamble};

/// Every changelog finding, or none where the manifest declares no `[changelog]`.
pub(crate) fn check(model: &Model, manifest: &Manifest, inputs: &Inputs) -> Vec<Finding> {
    let Some(table) = manifest.changelog() else {
        return Vec::new();
    };
    let crates = model.changelog_crates();
    let assembled = crates.assembled(manifest);
    let mut out: Vec<Finding> = crates
        .trouble()
        .iter()
        .map(|trouble| {
            Found::in_file(
                ChangelogFinding::Cargo {
                    trouble: trouble.clone(),
                },
                trouble.file(),
            )
            .into()
        })
        .collect();
    let mut read: Vec<(&Crate, Changelog)> = Vec::new();
    for crate_ in crates.all() {
        let rel = crate_.changelog();
        let expected = Preamble {
            table: table.clone(),
            package: crate_.package.clone(),
            assembled: assembled.map(Path::to_path_buf),
        };
        match model.documents().iter().find(|d| d.rel == rel) {
            Some(doc) => {
                let log = parse(&doc.text);
                grammar(table, crate_, &log, &mut out);
                if log.preamble.trim_end() != expected.text() {
                    out.push(
                        Found::at(ChangelogFinding::PreambleDiffers { expected }, &rel, 1).into(),
                    );
                }
                read.push((crate_, log));
            }
            None if assembled == Some(rel.as_path()) => out.push(
                Found::in_file(
                    ChangelogFinding::AssembledIsACrateChangelog {
                        component: crate_.component.clone(),
                    },
                    &rel,
                )
                .into(),
            ),
            None => match crate::model::listing::keeping_row(&rel, manifest.walk())
                .filter(|_| inputs.present.contains(&rel))
            {
                Some(row) => out.push(
                    Found::in_file(
                        ChangelogFinding::ChangelogKeptOut {
                            row,
                            component: crate_.component.clone(),
                        },
                        &rel,
                    )
                    .into(),
                ),
                None => out.push(
                    Found::in_file(
                        ChangelogFinding::NoChangelog {
                            component: crate_.component.clone(),
                            expected,
                        },
                        &rel,
                    )
                    .into(),
                ),
            },
        }
    }
    if assembled.is_none() {
        out.extend(stale_assembled(table, crates.all(), model));
    }
    out.extend(bump::check(table, crates.all(), &read));
    out.extend(include::check(crates.all()));
    out
}

/// The finding of a file at the declared assembled path that opens with the generated header
/// where no file is assembled, with fewer than two changelog crates: no writer writes it again and
/// no other check compares it, so its stale text would stand judged by nothing, per
/// `design@check@generated-header-at-an-unassembled-path`. A crate's own changelog at that path is
/// judged by the grammar instead.
fn stale_assembled(table: &ChangelogTable, crates: &[Crate], model: &Model) -> Option<Finding> {
    let path = table.assembled();
    if crates.iter().any(|c| c.changelog() == path) {
        return None;
    }
    let doc = model.documents().iter().find(|d| d.rel == path)?;
    doc.text
        .trim_start_matches('\u{feff}')
        .starts_with(GENERATED_HEADER)
        .then(|| Found::in_file(ChangelogFinding::StaleAssembled, path).into())
}

/// The findings of the grammar over one crate's changelog: each unread line, a missing
/// `## Next release`, each section out of order or with no entry, and each entry whose tag the
/// version or the manifest refuses.
fn grammar(table: &ChangelogTable, crate_: &Crate, log: &Changelog, out: &mut Vec<Finding>) {
    let rel = crate_.changelog();
    let at = |kind: ChangelogFinding, line: u32| -> Finding { Found::at(kind, &rel, line).into() };
    for unread in &log.unread {
        out.push(at(ChangelogFinding::UnreadLine, unread.line));
    }
    if !log
        .sections
        .iter()
        .any(|s| s.heading == Heading::NextRelease)
    {
        out.push(at(
            ChangelogFinding::NoNextRelease,
            log.sections.first().map_or(1, |s| s.line),
        ));
    }
    let mut previous: Option<Heading> = None;
    for section in &log.sections {
        let in_order = match (previous, section.heading) {
            (None, _) => true,
            (Some(Heading::NextRelease), Heading::Version(_)) => true,
            (Some(Heading::Version(p)), Heading::Version(v)) => v < p,
            (_, Heading::NextRelease) => false,
        };
        if !in_order {
            out.push(at(
                ChangelogFinding::OutOfOrder {
                    section: section.heading,
                },
                section.line,
            ));
        }
        previous = Some(section.heading);
        let unclassed =
            matches!(section.heading, Heading::Version(v) if table.unclassed().contains(&v));
        if section.entries.is_empty() && section.heading != Heading::NextRelease {
            out.push(at(
                ChangelogFinding::EmptySection {
                    section: section.heading,
                },
                section.line,
            ));
        }
        if unclassed {
            continue;
        }
        // An entry the assembled file has no place for is stated by its cause's texts, `model`'s,
        // which the writers' refusal states too, per `design@model@cause-words-in-the-resolver`.
        for entry in &section.entries {
            if let Some(cause) = no_place(table, &crate_.component, section.heading, entry) {
                out.push(at(ChangelogFinding::NoPlace { cause }, entry.line));
            }
            let Some(tag) = &entry.tag else {
                continue;
            };
            if Class::parse(&tag.class).is_none() {
                out.push(at(
                    ChangelogFinding::NoClass {
                        word: tag.class.clone(),
                    },
                    entry.line,
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::changelog::{CargoTrouble, Version};
    use crate::model::{WalkList, WalkRow};
    use std::collections::{HashMap, HashSet};
    use std::path::PathBuf;

    /// The preamble of the crate `package` under the table of `findings_over`, with no file
    /// assembled.
    fn preamble(package: &str) -> String {
        format!(
            "# Changelog of {package}\n\nThis file holds the entries of this crate only.\n\n\
             Categories, in order: M."
        )
    }

    /// The changelog findings of a project of the Components `a` and `b`, its manifest's
    /// `[changelog]` table holding `table` beside `categories = ["M"]`, each file of `files`
    /// present and each Markdown one walked, but those `skip` lists, in the order the check
    /// produces them.
    fn findings_over(table: &str, skip: &[&str], files: &[(&str, &str)]) -> Vec<Finding> {
        let skips = skip
            .iter()
            .map(|s| format!("\"{s}\""))
            .collect::<Vec<_>>()
            .join(", ");
        let manifest = Manifest::parse(
            Path::new("/nowhere"),
            &format!(
                "[project]\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = [\"a\", \"b\"]\n\n\
                 [walk]\nskip-dirs = []\nskip-files = [{skips}]\n\n[changelog]\ncategories = [\"M\"]\n{table}"
            ),
        )
        .expect("a declaration");
        let texts: HashMap<PathBuf, String> = files
            .iter()
            .map(|(p, t)| (PathBuf::from(p), t.to_string()))
            .collect();
        let listing: Vec<PathBuf> = texts.keys().cloned().collect();
        let crates = crate::model::changelog::changelog_crates(&manifest, &listing, &|rel| {
            texts
                .get(rel)
                .cloned()
                .ok_or_else(|| std::io::ErrorKind::NotFound.into())
        });
        let walked = texts
            .iter()
            .filter(|(p, _)| p.extension().is_some_and(|e| e == "md"))
            .filter(|(p, _)| !skip.iter().any(|s| Path::new(s) == p.as_path()))
            .map(|(p, t)| (p.clone(), t.clone()))
            .collect();
        let mut model = Model::from_documents(walked);
        model.set_changelog_crates(crates);
        let present: HashSet<PathBuf> = listing.iter().cloned().collect();
        let inputs = Inputs {
            committed: &HashMap::new(),
            configs: &HashMap::new(),
            configs_not_text: &HashSet::new(),
            generated_unreadable: &HashSet::new(),
            present: &present,
            directories: &HashSet::new(),
            outside: &[],
            ignored: &HashSet::new(),
            tracked_and_ignored: &[],
            refused: &[],
            links: &[],
            installed: &[],
            shipped: &[],
            unlisted_shipped: &[],
            worktrees_ignored: true,
            local_document_ignored: None,
            local_document_committed: false,
            compare_entry: true,
        };
        check(&model, &manifest, &inputs)
    }

    /// The finding `kind` at the one-based `line` of `file`.
    fn at(kind: ChangelogFinding, file: &str, line: u32) -> Finding {
        Found::at(kind, file, line).into()
    }

    /// The finding `kind` about `file` as a whole.
    fn in_file(kind: ChangelogFinding, file: &str) -> Finding {
        Found::in_file(kind, file).into()
    }

    fn version(text: &str) -> Heading {
        Heading::Version(Version::parse(text).expect("a version"))
    }

    const PUBLISHED_A: &str = "[package]\nname = \"pa\"\nversion = \"0.1.0\"\n";

    /// The findings over the one crate `a`, whose changelog holds `body` below its preamble.
    fn grammar_of(body: &str) -> Vec<Finding> {
        let log = format!("{}\n\n{body}", preamble("pa"));
        findings_over(
            "",
            &[],
            &[("a/Cargo.toml", PUBLISHED_A), ("a/CHANGELOG.md", &log)],
        )
    }

    /// The claim: a changelog with no `## Next release` is a finding at its first version heading,
    /// and an empty one is none, nor a finding of a section with no entry. Mutations checked, each
    /// caught: in `grammar`, `.any(|s| s.heading == Heading::NextRelease)` made `.any(|s| s.heading
    /// == Heading::NextRelease || true)`; and `if section.entries.is_empty() && section.heading !=
    /// Heading::NextRelease {` made `if section.entries.is_empty() {`.
    #[test]
    fn next_release_is_required_and_may_be_empty() {
        assert_eq!(
            grammar_of("## 0.1.0\n\n- M, minor: the first\n"),
            [at(ChangelogFinding::NoNextRelease, "a/CHANGELOG.md", 7)]
        );
        assert!(
            grammar_of("## Next release\n\n## 0.1.0\n\n- M, minor: the first\n").is_empty(),
            "an empty Next release is no finding"
        );
    }

    /// The claim: a `## Next release` after a version heading, or a second one, is out of order,
    /// and a version written twice is out of order at its second heading, since each released
    /// version is written once. Mutations checked, each caught: in `grammar`,
    /// `(_, Heading::NextRelease) => false,` made `=> true,`; and
    /// `(Some(Heading::Version(p)), Heading::Version(v)) => v < p,` made `=> v <= p,`.
    #[test]
    fn a_next_release_after_a_version_and_a_version_twice_are_out_of_order() {
        assert_eq!(
            grammar_of(
                "## Next release\n\n- M, patch: a fix\n\n## 0.1.0\n\n- M, minor: the first\n\n\
                 ## Next release\n\n- M, patch: another\n"
            ),
            [at(
                ChangelogFinding::OutOfOrder {
                    section: Heading::NextRelease
                },
                "a/CHANGELOG.md",
                15
            )]
        );
        assert_eq!(
            grammar_of(
                "## Next release\n\n## 0.2.0\n\n- M, minor: an addition\n\n## 0.2.0\n\n- M, minor: again\n"
            ),
            [at(
                ChangelogFinding::OutOfOrder {
                    section: version("0.2.0")
                },
                "a/CHANGELOG.md",
                13
            )]
        );
    }

    /// The claim: an assembled path that is a crate's changelog, where that file is not there, is
    /// a finding saying so, never that the crate holds no changelog. Mutation checked: in
    /// `check`, `None if assembled == Some(rel.as_path()) => out.push(` made
    /// `None if false => out.push(`; caught.
    #[test]
    fn an_assembled_path_that_is_a_crate_s_changelog_is_named_as_such() {
        let b_log = format!("{}\n\n## Next release\n", preamble("pb"));
        let found = findings_over(
            "assembled = \"a/CHANGELOG.md\"\n",
            &[],
            &[
                ("a/Cargo.toml", PUBLISHED_A),
                (
                    "b/Cargo.toml",
                    "[package]\nname = \"pb\"\nversion = \"0.1.0\"\n",
                ),
                ("b/CHANGELOG.md", &b_log),
            ],
        );
        assert!(
            found.contains(&in_file(
                ChangelogFinding::AssembledIsACrateChangelog {
                    component: "a".to_string()
                },
                "a/CHANGELOG.md"
            )),
            "{found:#?}"
        );
        assert!(
            !found.iter().any(|f| matches!(
                f,
                Finding::Changelog(Found {
                    kind: ChangelogFinding::NoChangelog { .. },
                    ..
                })
            )),
            "{found:#?}"
        );
    }

    /// The claim: a crate whose changelog the tree does not hold is a finding at that path,
    /// carrying the preamble the manifest determines, which its repair quotes; and one whose
    /// preamble differs from it is a finding at its first line carrying the same. Mutations
    /// checked, each caught: in `check`, `if log.preamble.trim_end() != expected.text() {` made
    /// `if false {`; and `assembled: assembled.map(Path::to_path_buf),` made `assembled: None,`.
    #[test]
    fn a_missing_or_differing_changelog_carries_the_expected_preamble() {
        let files = |a_log: &str| {
            let b_log = "# Changelog of pb\n\nThis file holds the entries of this crate only. \
                 The changelog of the whole project is CHANGELOG.md in its repository.\n\n\
                 Categories, in order: M.\n\n## Next release\n"
                .to_string();
            let mut files = vec![
                ("a/Cargo.toml", PUBLISHED_A.to_string()),
                (
                    "b/Cargo.toml",
                    "[package]\nname = \"pb\"\nversion = \"0.1.0\"\n".to_string(),
                ),
                ("b/CHANGELOG.md", b_log),
            ];
            if !a_log.is_empty() {
                files.push(("a/CHANGELOG.md", a_log.to_string()));
            }
            let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
            findings_over("", &[], &files)
        };
        let manifest_table = Manifest::parse(
            Path::new("/nowhere"),
            "[project]\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = [\"a\", \"b\"]\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n[changelog]\ncategories = [\"M\"]\n",
        )
        .expect("a declaration")
        .changelog()
        .expect("the table")
        .clone();
        let expected = Preamble {
            table: manifest_table,
            package: "pa".to_string(),
            assembled: Some(PathBuf::from("CHANGELOG.md")),
        };
        assert_eq!(
            files(""),
            [in_file(
                ChangelogFinding::NoChangelog {
                    component: "a".to_string(),
                    expected: expected.clone(),
                },
                "a/CHANGELOG.md"
            )]
        );
        assert_eq!(
            files(&format!("{}\n\n## Next release\n", preamble("pa"))),
            [at(
                ChangelogFinding::PreambleDiffers { expected },
                "a/CHANGELOG.md",
                1
            )]
        );
    }

    /// The claim: a `Cargo.toml` that a `[walk]` row keeps out, a listed Component with no
    /// `Cargo.toml`, and one whose `Cargo.toml` declares no package are each a finding at that
    /// file carrying the trouble the read recorded, the row named by its list and its path.
    /// Mutation checked: in `check`, `trouble.file(),` made `std::path::Path::new("Cargo.toml"),`; caught.
    #[test]
    fn a_cargo_toml_the_checks_cannot_use_is_a_finding_naming_why() {
        assert_eq!(
            findings_over("", &["a/Cargo.toml"], &[("a/Cargo.toml", PUBLISHED_A)],),
            [in_file(
                ChangelogFinding::Cargo {
                    trouble: CargoTrouble::KeptOut {
                        file: PathBuf::from("a/Cargo.toml"),
                        row: WalkRow {
                            list: WalkList::SkipFiles,
                            path: PathBuf::from("a/Cargo.toml"),
                        },
                    }
                },
                "a/Cargo.toml"
            )]
        );
        assert_eq!(
            findings_over(
                "components = [\"a\", \"b\"]\n",
                &[],
                &[("b/Cargo.toml", "[workspace]\n")],
            ),
            [
                in_file(
                    ChangelogFinding::Cargo {
                        trouble: CargoTrouble::Missing {
                            file: PathBuf::from("a/Cargo.toml")
                        }
                    },
                    "a/Cargo.toml"
                ),
                in_file(
                    ChangelogFinding::Cargo {
                        trouble: CargoTrouble::NoPackage {
                            file: PathBuf::from("b/Cargo.toml")
                        }
                    },
                    "b/Cargo.toml"
                ),
            ]
        );
    }

    /// The claim: with fewer than two changelog crates, a walked file at the declared assembled
    /// path that opens with the generated header is a finding naming its deletion, and a
    /// hand-written one is none, nor a crate's own changelog at that path, which the grammar
    /// judges. Mutations checked, each caught: in `check`, `if assembled.is_none() {` made
    /// `if false {`; and in `stale_assembled`, `if crates.iter().any(|c| c.changelog() == path)
    /// {` made `if false {`.
    #[test]
    fn a_generated_file_at_the_assembled_path_with_nothing_assembled_is_a_finding() {
        let a_log = format!("{}\n\n## Next release\n", preamble("pa"));
        let files = |all: &str| {
            findings_over(
                "",
                &[],
                &[
                    ("a/Cargo.toml", PUBLISHED_A),
                    ("a/CHANGELOG.md", &a_log),
                    ("CHANGELOG.md", all),
                ],
            )
        };
        assert_eq!(
            files(&format!(
                "{GENERATED_HEADER} `klarch index`\n\n## Next release\n"
            )),
            [in_file(ChangelogFinding::StaleAssembled, "CHANGELOG.md")]
        );
        assert!(files("# Changes\n\nWritten by hand.\n").is_empty());
        let own = findings_over(
            "assembled = \"a/CHANGELOG.md\"\n",
            &[],
            &[
                ("a/Cargo.toml", PUBLISHED_A),
                (
                    "a/CHANGELOG.md",
                    &format!("{GENERATED_HEADER} `klarch index`\n\n## Next release\n"),
                ),
            ],
        );
        assert!(
            !own.iter().any(|f| matches!(
                f,
                Finding::Changelog(Found {
                    kind: ChangelogFinding::StaleAssembled,
                    ..
                })
            )),
            "{own:#?}"
        );
    }
}
