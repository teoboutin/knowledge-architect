//! The bump check: each released version follows the next lower one by its highest class, as
//! Cargo's semver reads the three numbers, per `design@check@changelog-bump-check` and
//! `grounding@check@version-compatibility`.
//!
//! **It reads the tree alone**: the versions are those the changelogs hold, and no history is
//! read. Under the lockstep, where every changelog crate sets `version.workspace = true`, those
//! whose changelog is missing or kept out included, the versions are those every crate's file
//! holds together, and a version's class is the highest among its entries over every crate, so a
//! crate's file may skip a version; otherwise each crate's file is judged alone. A version
//! `[changelog] unclassed` lists, and the oldest, are not judged, and `Next release` carries no
//! version. A release follows where its version is one of those its class admits after the next
//! lower version, `Version::successors`, or a higher patch where that is a patch: a patch released
//! without an entry has no heading, so the number after it is no mistake.

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::finding::ChangelogFinding;
use crate::model::changelog::{Changelog, Class, Crate, Heading, Version};
use crate::model::declared::ChangelogTable;
use crate::model::Found;
use crate::Finding;

/// One version over the files judged together: its highest class with the first crate in the
/// manifest's order whose entries there carry it, the Component's name, or `None` where no entry
/// carries a class; and where its heading is first met, the first crate in the manifest's order
/// that holds it.
struct Released {
    class: Option<(Class, String)>,
    file: PathBuf,
    line: u32,
}

/// The bump findings over the changelogs read, `crates` being every changelog crate.
pub(super) fn check(
    table: &ChangelogTable,
    crates: &[Crate],
    read: &[(&Crate, Changelog)],
) -> Vec<Finding> {
    let lockstep = !crates.is_empty() && crates.iter().all(|c| c.inherits_version);
    let groups: Vec<Vec<&(&Crate, Changelog)>> = if lockstep {
        vec![read.iter().collect()]
    } else {
        read.iter().map(|r| vec![r]).collect()
    };
    let mut out = Vec::new();
    for group in groups {
        let mut versions: BTreeMap<Version, Released> = BTreeMap::new();
        for (crate_, log) in group {
            for section in &log.sections {
                let Heading::Version(version) = section.heading else {
                    continue;
                };
                let highest = section
                    .entries
                    .iter()
                    .filter_map(|e| e.tag.as_ref().and_then(|t| Class::parse(&t.class)))
                    .max();
                let released = versions.entry(version).or_insert(Released {
                    class: None,
                    file: crate_.changelog(),
                    line: section.line,
                });
                // Strictly higher alone, so the crate named is the first in the manifest's order
                // whose entries carry the highest class, whatever the crates after it hold.
                if let Some(highest) = highest {
                    if released
                        .class
                        .as_ref()
                        .is_none_or(|(class, _)| highest > *class)
                    {
                        released.class = Some((highest, crate_.component.clone()));
                    }
                }
            }
        }
        let ordered: Vec<(&Version, &Released)> = versions.iter().collect();
        for pair in ordered.windows(2) {
            let ((previous, _), (version, released)) = (pair[0], pair[1]);
            if table.unclassed().contains(version) {
                continue;
            }
            let Some((class, carrier)) = &released.class else {
                continue;
            };
            let class = *class;
            let admitted = previous.successors(class);
            // A release that announces nothing leaves no heading, and is a patch.
            let after_silent_patches = admitted.iter().any(|a| {
                let series = |v: &Version| (v.major, v.minor);
                series(a) == series(previous) && series(version) == series(a)
            });
            if !admitted.contains(version) && !after_silent_patches {
                out.push(
                    Found::at(
                        ChangelogFinding::Bump {
                            version: *version,
                            previous: *previous,
                            class,
                            carrier: lockstep.then(|| carrier.clone()),
                            admitted,
                        },
                        &released.file,
                        released.line,
                    )
                    .into(),
                );
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::changelog::parse;
    use std::path::Path;

    fn table() -> ChangelogTable {
        let manifest = crate::model::Manifest::parse(
            Path::new("/nowhere"),
            "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = [\"a\", \"b\"]\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n[changelog]\ncategories = [\"M\"]\nunclassed = [\"0.1.0\"]\n",
        )
        .expect("a declaration");
        manifest.changelog().expect("the table").clone()
    }

    fn crate_(component: &str, inherits_version: bool) -> Crate {
        Crate {
            component: component.to_string(),
            dir: PathBuf::from(component),
            package: format!("p{component}"),
            inherits_version,
            include: None,
            exclude: None,
            readme: None,
            license_file: None,
        }
    }

    fn found(read: &[(&Crate, Changelog)]) -> Vec<Finding> {
        let crates: Vec<Crate> = read.iter().map(|(c, _)| (*c).clone()).collect();
        found_over(&crates, read)
    }

    fn found_over(crates: &[Crate], read: &[(&Crate, Changelog)]) -> Vec<Finding> {
        check(&table(), crates, read)
    }

    fn v(text: &str) -> Version {
        Version::parse(text).expect("a version")
    }

    /// The bump finding at `file:line`: `version` after `previous` by `class`, carried, under the
    /// lockstep, by `carrier`, the class admitting `admitted`.
    fn bump(
        file: &str,
        line: u32,
        (version, previous): (&str, &str),
        class: Class,
        carrier: Option<&str>,
        admitted: &[&str],
    ) -> Finding {
        Found::at(
            ChangelogFinding::Bump {
                version: v(version),
                previous: v(previous),
                class,
                carrier: carrier.map(str::to_string),
                admitted: admitted.iter().map(|a| v(a)).collect(),
            },
            file,
            line,
        )
        .into()
    }

    const A: &str = "# a\n\n## 0.4.1\n\n- M, major: a breaks\n\n## 0.3.0\n\n- M, minor: a adds\n\n\
        ## 0.2.0\n\n- M, minor: a adds\n\n## 0.1.0\n\n- the first\n";
    const B: &str = "# b\n\n## 0.5.0\n\n- M, patch: b fixes\n\n## 0.3.0\n\n- M, patch: b fixes\n\n## 0.2.1\n\n- M, patch: b fixes\n\n## 0.1.0\n\n- the first\n";

    /// The claim: under the lockstep, the versions of every file together, each judged by
    /// its highest class over every crate, under 0.x as Cargo reads it; a version that follows by
    /// less or by more is a finding, one that follows exactly is none, and a crate's file may skip
    /// a version. Over A and B: 0.2.0 by minor from 0.1.0, 0.2.1 by patch, 0.3.0 by minor; 0.4.1
    /// by major gives 0.4.0, less; 0.5.0 by patch gives 0.4.2, more. Mutations checked, each
    /// caught: in `check`,
    /// `if released.class.as_ref().is_none_or(|(class, _)| highest > *class) {` made `if true {`,
    /// so the last crate's class wins, which 0.3.0, minor in A and patch in B, shows; and
    /// `let lockstep = !crates.is_empty() && ...` made `let lockstep = false;`.
    #[test]
    fn under_the_lockstep_every_file_is_judged_together() {
        let (a, b) = (crate_("a", true), crate_("b", true));
        let read = [(&a, parse(A)), (&b, parse(B))];
        assert_eq!(
            found(&read),
            [
                bump(
                    "a/CHANGELOG.md",
                    3,
                    ("0.4.1", "0.3.0"),
                    Class::Major,
                    Some("a"),
                    &["0.4.0", "1.0.0"]
                ),
                bump(
                    "b/CHANGELOG.md",
                    3,
                    ("0.5.0", "0.4.1"),
                    Class::Patch,
                    Some("b"),
                    &["0.4.2"]
                ),
            ]
        );
    }

    /// The claim: where a crate does not inherit the workspace version, each file is
    /// judged alone: B alone has 0.2.1 by patch from 0.1.0, which gives 0.1.1, then 0.3.0 by patch
    /// from 0.2.1, and 0.5.0 by patch from 0.3.0, each finding naming no carrying crate.
    /// Mutations checked, each caught: `read.iter().map(|r| vec![r]).collect()` made
    /// `vec![read.iter().collect()]`; and `carrier: lockstep.then(|| carrier.clone()),` made
    /// `carrier: Some(carrier.clone()),`.
    #[test]
    fn otherwise_each_file_is_judged_alone() {
        let (a, b) = (crate_("a", true), crate_("b", false));
        let read = [(&a, parse(A)), (&b, parse(B))];
        assert_eq!(
            found(&read),
            [
                bump(
                    "a/CHANGELOG.md",
                    3,
                    ("0.4.1", "0.3.0"),
                    Class::Major,
                    None,
                    &["0.4.0", "1.0.0"]
                ),
                bump(
                    "b/CHANGELOG.md",
                    11,
                    ("0.2.1", "0.1.0"),
                    Class::Patch,
                    None,
                    &["0.1.1"]
                ),
                bump(
                    "b/CHANGELOG.md",
                    7,
                    ("0.3.0", "0.2.1"),
                    Class::Patch,
                    None,
                    &["0.2.2"]
                ),
                bump(
                    "b/CHANGELOG.md",
                    3,
                    ("0.5.0", "0.3.0"),
                    Class::Patch,
                    None,
                    &["0.3.1"]
                ),
            ]
        );
    }

    /// The claim, the other direction: a release numbered below what its highest class gives is a
    /// finding, at 1.0 and above as under it: 1.2.1 by minor from 1.2.0 gives 1.3.0. Mutation
    /// checked: `if !admitted.contains(version)` made `if admitted.iter().all(|a| version > a)`;
    /// caught.
    #[test]
    fn a_release_numbered_below_its_class_is_a_finding() {
        let a = crate_("a", true);
        let log =
            parse("# a\n\n## 1.2.1\n\n- M, minor: an addition\n\n## 1.2.0\n\n- M, patch: a fix\n");
        assert_eq!(
            found(&[(&a, log)]),
            [bump(
                "a/CHANGELOG.md",
                3,
                ("1.2.1", "1.2.0"),
                Class::Minor,
                Some("a"),
                &["1.3.0"]
            )]
        );
    }

    /// The claim: a patch released without an entry leaves no heading, so a later patch may skip its
    /// number, as may any class under `0.0.z`, whose step is the third number. A minor or a major
    /// step skips none. Mutations checked, each caught: `!after_silent_patches` made `true`; and
    /// `series(a) == series(previous)` made `true`, which lets 1.3.1 follow 1.2.4 by minor.
    #[test]
    fn a_patch_may_skip_the_numbers_of_releases_without_an_entry() {
        let a = crate_("a", true);
        let after = |class: &str, version: &str, previous: &str| {
            let log = format!(
                "# a\n\n## {version}\n\n- M, {class}: a change\n\n## {previous}\n\n- M, patch: the oldest\n"
            );
            found(&[(&a, parse(&log))]).len()
        };
        for (class, version, previous) in [
            ("patch", "0.2.2", "0.2.0"),
            ("patch", "1.2.9", "1.2.4"),
            ("minor", "0.0.5", "0.0.3"),
            ("major", "0.0.5", "0.0.3"),
            ("minor", "1.3.0", "1.2.4"),
        ] {
            assert_eq!(after(class, version, previous), 0, "{version}");
        }
        for (class, version, previous) in [
            ("patch", "0.3.1", "0.2.0"),
            ("minor", "1.3.1", "1.2.4"),
            ("minor", "1.2.6", "1.2.4"),
            ("major", "4.0.0", "2.0.0"),
        ] {
            assert_eq!(after(class, version, previous), 1, "{version}");
        }
    }

    /// The claim, the oldest version and an unclassed one are not judged: 0.0.9, the oldest, has
    /// none before it, and 0.1.0, which `unclassed` lists, would follow it by patch as 0.0.10.
    /// Mutation checked: `if table.unclassed().contains(version)` made `if false`; caught.
    #[test]
    fn an_unclassed_version_and_the_oldest_are_not_judged() {
        let a = crate_("a", true);
        let log = parse("# a\n\n## 0.1.0\n\n- M, patch: tagged in an unclassed version\n\n## 0.0.9\n\n- M, patch: the oldest\n");
        assert!(found(&[(&a, log)]).is_empty());
    }

    /// The claim: the lockstep is decided over every changelog crate, its changelog read or not, so
    /// where a crate whose changelog is not read, `c`, does not inherit the workspace version, the
    /// files of A and B, which both inherit it, are each judged alone. Mutation checked:
    /// `!crates.is_empty() && crates.iter().all(|c| c.inherits_version)` made `!read.is_empty() &&
    /// read.iter().all(|(c, _)| c.inherits_version)`; caught.
    #[test]
    fn the_lockstep_is_decided_over_every_changelog_crate() {
        let (a, b, c) = (crate_("a", true), crate_("b", true), crate_("c", false));
        let read = [(&a, parse(A)), (&b, parse(B))];
        assert_eq!(
            found_over(&[a.clone(), b.clone(), c], &read),
            [
                bump(
                    "a/CHANGELOG.md",
                    3,
                    ("0.4.1", "0.3.0"),
                    Class::Major,
                    None,
                    &["0.4.0", "1.0.0"]
                ),
                bump(
                    "b/CHANGELOG.md",
                    11,
                    ("0.2.1", "0.1.0"),
                    Class::Patch,
                    None,
                    &["0.1.1"]
                ),
                bump(
                    "b/CHANGELOG.md",
                    7,
                    ("0.3.0", "0.2.1"),
                    Class::Patch,
                    None,
                    &["0.2.2"]
                ),
                bump(
                    "b/CHANGELOG.md",
                    3,
                    ("0.5.0", "0.3.0"),
                    Class::Patch,
                    None,
                    &["0.3.1"]
                ),
            ]
        );
    }

    /// The claim: a version's class is the highest among the entries of its section, and a
    /// release of `1.0.0` from `0.x` by a major class follows. After 0.2.0, a patch then a major
    /// entry: 0.3.0 follows by major, where the lowest class, patch, would give 0.2.1. Mutation
    /// checked: in `check`, `.max();` made `.min();`; caught.
    #[test]
    fn a_version_s_class_is_the_highest_of_its_entries() {
        let a = crate_("a", true);
        let log = parse(
            "# a\n\n## 1.0.0\n\n- M, major: stable\n\n## 0.3.0\n\n- M, patch: a fix\n- M, major: a break\n\n\
             ## 0.2.0\n\n- M, major: a break\n",
        );
        assert!(found(&[(&a, log)]).is_empty());
    }

    /// The claim: under the lockstep, a finding on a version that two crates hold sits at its
    /// heading in the first crate of the manifest's order, and where both carry the highest class
    /// it names the first. Mutations checked, each caught: in `check`,
    /// `for (crate_, log) in group {` made `for (crate_, log) in group.into_iter().rev() {`; and
    /// `highest > *class` made `highest >= *class`, so the last crate carrying the class is named.
    #[test]
    fn a_lockstep_finding_sits_in_the_first_crate_that_holds_the_version() {
        let (a, b) = (crate_("a", true), crate_("b", true));
        let log =
            "# x\n\n## 0.2.1\n\n- M, minor: an addition\n\n## 0.2.0\n\n- M, minor: an addition\n";
        assert_eq!(
            found(&[(&a, parse(log)), (&b, parse(log))]),
            [bump(
                "a/CHANGELOG.md",
                3,
                ("0.2.1", "0.2.0"),
                Class::Minor,
                Some("a"),
                &["0.3.0"]
            )]
        );
    }

    /// The claim: under the lockstep, where the crates hold different classes under one version,
    /// the finding, at the first crate that holds the version, names the highest class over every
    /// crate and the crate whose entry carries it, by its Component's name, not the class of the
    /// file it sits in, nor the crate's directory. A holds 0.2.1 by patch and B, in the directory
    /// crates/b, by minor: the finding sits in A and names minor in `b`. Mutations checked, each
    /// caught: in `check`, `released.class = Some((highest, crate_.component.clone()));` made
    /// `released.class = Some((highest, released.class.as_ref().map_or(crate_.component.clone(), |(_, c)| c.clone())));`,
    /// so the first crate to carry any class is named; and `crate_.component.clone()` there made
    /// `crate_.dir.display().to_string()`, so the directory is named.
    #[test]
    fn a_lockstep_finding_names_the_crate_whose_entry_carries_the_class() {
        let a = crate_("a", true);
        let b = Crate {
            dir: PathBuf::from("crates/b"),
            ..crate_("b", true)
        };
        let a_log = "# a\n\n## 0.2.1\n\n- M, patch: a fix\n\n## 0.2.0\n\n- M, minor: an addition\n";
        let b_log =
            "# b\n\n## 0.2.1\n\n- M, minor: an addition\n\n## 0.2.0\n\n- M, minor: an addition\n";
        assert_eq!(
            found(&[(&a, parse(a_log)), (&b, parse(b_log))]),
            [bump(
                "a/CHANGELOG.md",
                3,
                ("0.2.1", "0.2.0"),
                Class::Minor,
                Some("b"),
                &["0.3.0"]
            )]
        );
    }
}
