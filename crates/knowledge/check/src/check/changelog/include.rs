//! Whether the package of each changelog crate would hold its `CHANGELOG.md`, per
//! `design@check@changelog-include-check`.
//!
//! We follow what Cargo does, per `grounding@cargo-reader@file-patterns`. It packages the files
//! named by `readme` and `license-file` whatever the patterns say. It reads `exclude` only if
//! `include` is unset or empty. If it refuses a pattern of either list, it packages nothing.

use knowledge_architect_cargo_reader::{exclude_matches, include_matches};

use super::finding::ChangelogFinding;
use crate::model::changelog::{Crate, CHANGELOG_FILE};
use crate::model::Found;
use crate::Finding;

pub(super) fn check(crates: &[Crate]) -> Vec<Finding> {
    crates.iter().filter_map(finding).collect()
}

fn finding(c: &Crate) -> Option<Finding> {
    let changelog = c.changelog();
    let named = |path: &Option<std::path::PathBuf>| path.as_ref() == Some(&changelog);
    let excluded = c
        .exclude
        .as_ref()
        .map(|patterns| exclude_matches(patterns, CHANGELOG_FILE));
    let included = c
        .include
        .as_ref()
        .filter(|patterns| !patterns.is_empty())
        .map(|patterns| include_matches(patterns, CHANGELOG_FILE));
    // Look for a refused pattern before anything else. Even a changelog named as `readme` is not
    // packaged then.
    let refused = [&included, &excluded]
        .into_iter()
        .flatten()
        .find_map(|r| r.as_ref().err());
    if let Some(error) = refused {
        return Some(finding_at(
            c,
            ChangelogFinding::PatternRefused {
                package: c.package.clone(),
                error: error.to_string(),
            },
        ));
    }
    if named(&c.readme) || named(&c.license_file) {
        return None;
    }
    let package = c.package.clone();
    match (included, excluded) {
        (Some(Ok(false)), _) => Some(finding_at(
            c,
            ChangelogFinding::IncludeLeavesOut { package },
        )),
        (None, Some(Ok(true))) => Some(finding_at(
            c,
            ChangelogFinding::ExcludeLeavesOut { package },
        )),
        _ => None,
    }
}

fn finding_at(c: &Crate, kind: ChangelogFinding) -> Finding {
    Found::in_file(kind, c.manifest()).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn with(include: Option<&[&str]>, exclude: Option<&[&str]>) -> Crate {
        named_with("pa", include, exclude)
    }

    fn named_with(package: &str, include: Option<&[&str]>, exclude: Option<&[&str]>) -> Crate {
        let list = |p: &[&str]| p.iter().map(|s| s.to_string()).collect();
        Crate {
            component: "a".to_string(),
            dir: PathBuf::from("a"),
            package: package.to_string(),
            inherits_version: true,
            include: include.map(list),
            exclude: exclude.map(list),
            readme: None,
            license_file: None,
        }
    }

    fn found(crates: &[Crate]) -> Vec<Finding> {
        check(crates)
    }

    fn at_manifest(kind: ChangelogFinding) -> Finding {
        Found::in_file(kind, "a/Cargo.toml").into()
    }

    fn include_of(package: &str) -> Finding {
        at_manifest(ChangelogFinding::IncludeLeavesOut {
            package: package.to_string(),
        })
    }

    fn exclude_of(package: &str) -> Finding {
        at_manifest(ChangelogFinding::ExcludeLeavesOut {
            package: package.to_string(),
        })
    }

    fn refused(reason: &str) -> Finding {
        at_manifest(ChangelogFinding::PatternRefused {
            package: "pa".to_string(),
            error: reason.to_string(),
        })
    }

    /// An empty `include` counts as none for Cargo, and it then packages the changelog by default.
    #[test]
    fn an_include_that_packages_no_changelog_is_a_finding() {
        assert_eq!(
            found(&[
                named_with("p1", Some(&["/src/**"]), None),
                named_with("p2", Some(&["/src/**", "/CHANGELOG.md"]), None),
                named_with("p3", None, None),
                named_with("p4", Some(&[]), None),
            ]),
            [include_of("p1")]
        );
    }

    /// An empty `include` does not stop Cargo from reading `exclude`. One with patterns does.
    #[test]
    fn an_exclude_that_leaves_out_the_changelog_is_a_finding() {
        assert_eq!(
            found(&[
                with(None, Some(&["/CHANGELOG.md"])),
                with(Some(&[]), Some(&["*.md"])),
                with(None, Some(&["*.md", "!/CHANGELOG.md"])),
                with(Some(&["/CHANGELOG.md"]), Some(&["/CHANGELOG.md"])),
            ]),
            [exclude_of("pa"), exclude_of("pa"),]
        );
    }

    /// The changelog of `elsewhere` is not packaged, because its `readme` names another
    /// CHANGELOG.md.
    #[test]
    fn a_changelog_named_as_readme_or_license_file_is_packaged() {
        let readme = Crate {
            readme: Some(PathBuf::from("a/CHANGELOG.md")),
            ..with(Some(&["/src/**"]), None)
        };
        let license = Crate {
            license_file: Some(PathBuf::from("a/CHANGELOG.md")),
            ..with(None, Some(&["/CHANGELOG.md"]))
        };
        let elsewhere = Crate {
            readme: Some(PathBuf::from("CHANGELOG.md")),
            ..with(Some(&["/src/**"]), None)
        };
        assert_eq!(found(&[readme, license, elsewhere]), [include_of("pa")]);
    }

    /// A refused `exclude` stops packaging even beside a good `include`, where Cargo would
    /// otherwise not read it.
    #[test]
    fn a_pattern_cargo_refuses_is_a_finding() {
        assert_eq!(
            found(&[
                with(Some(&["{CHANGELOG.md"]), None),
                with(Some(&["/CHANGELOG.md"]), Some(&["{x"])),
            ]),
            [
                refused("the pattern `{CHANGELOG.md` opens with `{` a group it never closes"),
                refused("the pattern `{x` opens with `{` a group it never closes"),
            ]
        );
    }
}
