//! Whether each released version follows from the changes its changelog entries announce, per
//! `design@check@changelog-bump-check`.
//!
//! If every changelog crate inherits the workspace version, their entries are judged together, and
//! one crate's file may skip a version. Otherwise each file is judged alone. Only changelogs are
//! read. A version in the packages or the Git history that has no heading stays unseen.

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::finding::ChangelogFinding;
use crate::model::changelog::{Changelog, Class, Crate, Heading, Version};
use crate::model::declared::ChangelogTable;
use crate::model::Found;
use crate::Finding;

/// One version, over the files judged together: its highest class with the Component that carries
/// it, or `None` if no entry has a class, and the place of its heading. If several crates qualify,
/// the first in the manifest's order is taken for each.
struct Released {
    class: Option<(Class, String)>,
    file: PathBuf,
    line: u32,
}

/// `crates` is every changelog crate. `read` leaves out those whose changelog could not be read.
pub(super) fn check(
    table: &ChangelogTable,
    crates: &[Crate],
    read: &[(&Crate, Changelog)],
) -> Vec<Finding> {
    // Ask every changelog crate, also one whose file is missing. A crate with a version of its own
    // ends the lockstep even if we cannot read its changelog.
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
                // With `>=`, the finding would name the last crate that carries the class instead
                // of the first.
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
            // A release without an entry has no heading, and we take it for a patch. A higher patch
            // number is therefore no mistake, as long as this class raises the third number.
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

    /// Both files together release 0.1.0, 0.2.0, 0.2.1, 0.3.0, 0.4.1 and 0.5.0. A major change
    /// after 0.3.0 gives 0.4.0, and a patch after 0.4.1 gives 0.4.2, so the last two are wrong. In
    /// 0.3.0 the minor entry is in A and the patch in B, which catches a class taken from the last
    /// crate read.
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

    /// B alone goes from 0.1.0 to 0.2.1, 0.3.0 and 0.5.0 with patches only. Each step is a finding.
    /// None names a carrier, since the reader sees only one file.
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

    /// A number too low would bring a new feature to users who accept only patches.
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

    /// Under `0.0.z` every class raises the third number, so every class may skip numbers.
    /// Elsewhere only a patch may, so a minor change does not lead from 1.2.4 to 1.3.1.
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

    /// Judged like the others, 0.1.0 would be a finding, since a patch after 0.0.9 gives 0.0.10.
    #[test]
    fn an_unclassed_version_and_the_oldest_are_not_judged() {
        let a = crate_("a", true);
        let log = parse("# a\n\n## 0.1.0\n\n- M, patch: tagged in an unclassed version\n\n## 0.0.9\n\n- M, patch: the oldest\n");
        assert!(found(&[(&a, log)]).is_empty());
    }

    /// The changelog of `c` is not read. It has a version of its own, so A and B must still be
    /// judged alone.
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

    /// If the lowest class won, the patch in 0.3.0 would ask for 0.2.1. The section 1.0.0 shows
    /// that a major change may leave 0.x.
    #[test]
    fn a_version_s_class_is_the_highest_of_its_entries() {
        let a = crate_("a", true);
        let log = parse(
            "# a\n\n## 1.0.0\n\n- M, major: stable\n\n## 0.3.0\n\n- M, patch: a fix\n- M, major: a break\n\n\
             ## 0.2.0\n\n- M, major: a break\n",
        );
        assert!(found(&[(&a, log)]).is_empty());
    }

    /// Both crates hold the same version with the same class. The finding names the first, so that
    /// it does not depend on which file was read last.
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

    /// The finding sits in A, whose own entry is only a patch. It has to name `b`, or the reader
    /// would look for the minor change in the wrong file. B lives in crates/b, to tell its name
    /// from its directory.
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
