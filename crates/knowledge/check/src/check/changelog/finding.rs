//! The findings of the family `changelog` and their texts, per
//! `design@knowledge-architect@a-finding-is-an-enum-of-kinds`.
//!
//! The variants can change in any release. Outside this project, read a finding through the methods
//! of [`Finding`](crate::Finding).
//!
//! The writers refuse for some of the same causes. Their words belong in `model`, with
//! [`CargoTrouble`] and [`NoPlace`], so that both say the same.

use std::path::{Path, PathBuf};

use crate::model::changelog::{
    expected_preamble, CargoTrouble, Class, Heading, NoPlace, Unread, Version, CHANGELOG_FILE,
    KEPT_OUT_CHANGELOG_REPAIR, NEXT_RELEASE,
};
use crate::model::declared::ChangelogTable;
use crate::model::{slashed, RenderContext, WalkRow};

/// A finding of the family `changelog`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ChangelogFinding {
    /// The lines above a crate's first version heading differ from the preamble that the manifest
    /// gives.
    PreambleDiffers {
        /// The preamble that the manifest gives.
        expected: Preamble,
    },
    /// `[changelog] assembled` names the changelog of a crate.
    AssembledIsACrateChangelog {
        /// The crate's Component.
        component: String,
    },
    /// A `[walk]` row keeps out a changelog that exists.
    ChangelogKeptOut {
        /// The row.
        row: WalkRow,
        /// The crate's Component.
        component: String,
    },
    /// A changelog crate holds no changelog.
    NoChangelog {
        /// The crate's Component.
        component: String,
        /// The preamble that the manifest gives, to open the file with.
        expected: Preamble,
    },
    /// A file at the path of the assembled changelog still has the generated header, although the
    /// project no longer assembles one.
    StaleAssembled,
    /// The changelog checks cannot use a Component's `Cargo.toml`.
    Cargo {
        /// What stands in the way.
        trouble: CargoTrouble,
    },
    /// A line of a crate's changelog is no entry, no version heading and no continuation.
    UnreadLine,
    /// A crate's changelog holds no `## Next release`.
    NoNextRelease,
    /// A section is out of order, or appears twice.
    OutOfOrder {
        /// What the section's heading names.
        section: Heading,
    },
    /// A released section holds no entry.
    EmptySection {
        /// What the section's heading names.
        section: Heading,
    },
    /// An entry that the assembled changelog would leave out.
    NoPlace {
        /// Why it would be left out.
        cause: NoPlace,
    },
    /// An entry's tag has an unknown word where the class goes.
    NoClass {
        /// That word, as written.
        word: String,
    },
    /// A version does not follow the next lower one by the highest class of its entries.
    Bump {
        /// The version judged.
        version: Version,
        /// The next lower version.
        previous: Version,
        /// The highest class of its entries.
        class: Class,
        /// If all crates share one version, the first Component in the manifest's order whose entry
        /// carries the class. `None` if each file is judged alone.
        carrier: Option<String>,
        /// The versions the class gives after `previous`. Empty if the number to raise is already
        /// the largest.
        admitted: Vec<Version>,
    },
    /// Cargo refuses a pattern in a crate's `include` or `exclude`, and then packages nothing.
    PatternRefused {
        /// The package.
        package: String,
        /// The error of `cargo-reader`, which names the pattern.
        error: String,
    },
    /// A crate's `include` packages no changelog.
    IncludeLeavesOut {
        /// The package.
        package: String,
    },
    /// A crate's `exclude` leaves out its changelog.
    ExcludeLeavesOut {
        /// The package.
        package: String,
    },
}

/// What the preamble of one crate is written from, by [`expected_preamble`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Preamble {
    /// The manifest's `[changelog]` table.
    pub table: ChangelogTable,
    /// The crate's package name.
    pub package: String,
    /// The assembled file's path, where one is assembled.
    pub assembled: Option<PathBuf>,
}

impl Preamble {
    /// The preamble itself.
    pub fn text(&self) -> String {
        expected_preamble(&self.table, &self.package, self.assembled.as_deref())
    }
}

impl ChangelogFinding {
    /// What is wrong and what to do about it. The context changes nothing here.
    pub fn texts(&self, _: &RenderContext) -> (String, String) {
        match self {
            ChangelogFinding::PreambleDiffers { expected } => (
                "the preamble, the lines above the first version heading, differs from the one \
                 the manifest determines"
                    .to_string(),
                format!(
                    "replace the lines above the first version heading with these, which \
                     `check --fix` does not write, since the file is hand-written:\n\n{}\n",
                    expected.text()
                ),
            ),
            ChangelogFinding::AssembledIsACrateChangelog { component } => (
                format!("the assembled changelog's path is the changelog of `{component}`"),
                "set `[changelog] assembled` to a path no crate's changelog takes".to_string(),
            ),
            ChangelogFinding::ChangelogKeptOut { row, component } => (
                format!(
                    "{row} keeps out the changelog of `{component}`, which the changelog checks \
                     read"
                ),
                KEPT_OUT_CHANGELOG_REPAIR.to_string(),
            ),
            ChangelogFinding::NoChangelog {
                component,
                expected,
            } => (
                format!("the changelog crate `{component}` holds no {CHANGELOG_FILE}"),
                format!(
                    "write it, opening with the preamble the manifest determines:\n\n{}\n",
                    expected.text()
                ),
            ),
            ChangelogFinding::StaleAssembled => (
                "the file opens with the generated header, and no changelog is assembled, since \
                 the project has fewer than two changelog crates"
                    .to_string(),
                "delete the file: the assembled changelog is generated only where two changelog \
                 crates or more are read"
                    .to_string(),
            ),
            ChangelogFinding::Cargo { trouble } => cargo_texts(trouble),
            ChangelogFinding::UnreadLine => (
                "the line is no entry, no version heading and no continuation of an entry"
                    .to_string(),
                Unread::REPAIR.to_string(),
            ),
            ChangelogFinding::NoNextRelease => (
                format!("the changelog holds no `## {NEXT_RELEASE}`"),
                format!(
                    "write `## {NEXT_RELEASE}` below the preamble, above the first version \
                     heading: it may hold no entry"
                ),
            ),
            ChangelogFinding::OutOfOrder { section } => (
                format!("the section `## {section}` is out of order"),
                "order the sections: `## Next release` first, then each released version once, \
                 in descending order"
                    .to_string(),
            ),
            ChangelogFinding::EmptySection { section } => (
                format!("the section `## {section}` holds no entry"),
                "remove the heading: a crate's changelog holds a section for each version with an \
                 entry in that crate alone"
                    .to_string(),
            ),
            ChangelogFinding::NoPlace { cause } => cause.texts(),
            ChangelogFinding::NoClass { word } => (
                format!("`{word}` is no class: the classes are patch, minor and major"),
                "write the class as one of patch, minor and major, Cargo's semver classes"
                    .to_string(),
            ),
            ChangelogFinding::Bump {
                version,
                previous,
                class,
                carrier,
                admitted,
            } => bump_texts(*version, *previous, *class, carrier.as_deref(), admitted),
            ChangelogFinding::PatternRefused { package, error } => (
                format!(
                    "`cargo package` lists no file of `{package}`, since {error}, which Cargo \
                     refuses"
                ),
                "correct the pattern: close each `{` and each `[` range, and escape no character \
                 at its end"
                    .to_string(),
            ),
            ChangelogFinding::IncludeLeavesOut { package } => (
                format!(
                    "the `include` of `{package}` packages no {CHANGELOG_FILE}, so the published \
                     crate ships no changelog of its own"
                ),
                format!("add `\"/{CHANGELOG_FILE}\"` at the end of the crate's `include`"),
            ),
            ChangelogFinding::ExcludeLeavesOut { package } => (
                format!(
                    "the `exclude` of `{package}` leaves out its {CHANGELOG_FILE}, so the \
                     published crate ships no changelog of its own"
                ),
                format!(
                    "remove the pattern that covers it, or add `\"!/{CHANGELOG_FILE}\"` at the end \
                     of the crate's `exclude`"
                ),
            ),
        }
    }
}

/// The texts of a `Cargo.toml` that the checks cannot use. The repair comes from `model`, because
/// the writers' refusal gives it too.
fn cargo_texts(trouble: &CargoTrouble) -> (String, String) {
    let shown = |file: &Path| slashed(file);
    match trouble {
        CargoTrouble::Unreadable { file, reason } => (
            format!(
                "the changelog checks cannot read `{}`: {reason}",
                shown(file)
            ),
            format!(
                "{}; until then its Component is judged no changelog crate",
                trouble.repair()
            ),
        ),
        CargoTrouble::KeptOut { file, row } => (
            format!(
                "{row} keeps out `{}`, which the changelog checks read",
                shown(file)
            ),
            trouble.repair().to_string(),
        ),
        CargoTrouble::Missing { file } => (
            format!(
                "`{}` is not there, and [changelog] components lists its Component",
                shown(file)
            ),
            trouble.repair().to_string(),
        ),
        CargoTrouble::NoPackage { file } => (
            format!(
                "`{}` declares no package, and [changelog] components lists its Component",
                shown(file)
            ),
            trouble.repair().to_string(),
        ),
    }
}

fn bump_texts(
    version: Version,
    previous: Version,
    class: Class,
    carrier: Option<&str>,
    admitted: &[Version],
) -> (String, String) {
    let gives = if admitted.is_empty() {
        "no version, since the number it bumps is the largest a version holds".to_string()
    } else {
        admitted
            .iter()
            .map(|v| {
                // Lower patch numbers may belong to releases without an entry, so do not insist on
                // this one.
                let same_series = (v.major, v.minor) == (previous.major, previous.minor);
                let higher = if same_series {
                    ", or a higher patch number"
                } else {
                    ""
                };
                format!("`{v}`{higher}")
            })
            .collect::<Vec<_>>()
            .join(" or ")
    };
    // The finding sits in the first crate that holds the version. The entry with the highest class
    // can be in another, so name that one.
    let (class_of, action) = match carrier {
        Some(carrier) => (
            format!(
                "the highest class of its entries over every changelog crate, {}, in `{carrier}`",
                class.word()
            ),
            "give the release the version its highest class over every changelog crate implies, \
             or correct the class of the entry that is wrong",
        ),
        None => (
            format!("the highest class of its entries, {}", class.word()),
            "give the release the version its highest class implies, or correct the class of the \
             entry that is wrong",
        ),
    };
    (
        format!("`{version}` follows `{previous}`, and {class_of}, gives {gives}"),
        action.to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::changelog::CargoUnreadable;
    use crate::model::{Manifest, WalkList};

    fn table() -> ChangelogTable {
        Manifest::parse(
            Path::new("/nowhere"),
            "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = [\"a\"]\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n[changelog]\ncategories = [\"M\"]\n",
        )
        .expect("a declaration")
        .changelog()
        .expect("the table")
        .clone()
    }

    fn what(kind: ChangelogFinding) -> String {
        kind.texts(&RenderContext::default()).0
    }

    /// The texts are compared whole, so that one which stops naming its crate, file or cause is
    /// noticed.
    #[test]
    fn each_kind_states_its_bricks() {
        let cargo = PathBuf::from("a/Cargo.toml");
        let package = || "pa".to_string();
        for (kind, statement) in [
            (
                ChangelogFinding::NoNextRelease,
                "the changelog holds no `## Next release`",
            ),
            (
                ChangelogFinding::OutOfOrder {
                    section: Heading::NextRelease,
                },
                "the section `## Next release` is out of order",
            ),
            (
                ChangelogFinding::EmptySection {
                    section: Heading::Version(v("0.2.0")),
                },
                "the section `## 0.2.0` holds no entry",
            ),
            (
                ChangelogFinding::AssembledIsACrateChangelog {
                    component: "x".to_string(),
                },
                "the assembled changelog's path is the changelog of `x`",
            ),
            (
                ChangelogFinding::ChangelogKeptOut {
                    row: WalkRow {
                        list: WalkList::SkipDirs,
                        path: PathBuf::from("b"),
                    },
                    component: "c".to_string(),
                },
                "[walk] skip-dirs `b` keeps out the changelog of `c`, which the changelog checks \
                 read",
            ),
            (
                ChangelogFinding::NoChangelog {
                    component: "a".to_string(),
                    expected: Preamble {
                        table: table(),
                        package: package(),
                        assembled: None,
                    },
                },
                "the changelog crate `a` holds no CHANGELOG.md",
            ),
            (
                ChangelogFinding::Cargo {
                    trouble: CargoTrouble::KeptOut {
                        file: cargo.clone(),
                        row: WalkRow {
                            list: WalkList::SkipFiles,
                            path: cargo.clone(),
                        },
                    },
                },
                "[walk] skip-files `a/Cargo.toml` keeps out `a/Cargo.toml`, which the changelog \
                 checks read",
            ),
            (
                ChangelogFinding::Cargo {
                    trouble: CargoTrouble::Missing {
                        file: cargo.clone(),
                    },
                },
                "`a/Cargo.toml` is not there, and [changelog] components lists its Component",
            ),
            (
                ChangelogFinding::Cargo {
                    trouble: CargoTrouble::NoPackage {
                        file: cargo.clone(),
                    },
                },
                "`a/Cargo.toml` declares no package, and [changelog] components lists its \
                 Component",
            ),
            (
                ChangelogFinding::Cargo {
                    trouble: CargoTrouble::Unreadable {
                        file: cargo.clone(),
                        reason: CargoUnreadable::NotText,
                    },
                },
                "the changelog checks cannot read `a/Cargo.toml`: its bytes cannot be read as \
                 UTF-8 text",
            ),
            (
                ChangelogFinding::StaleAssembled,
                "the file opens with the generated header, and no changelog is assembled, since \
                 the project has fewer than two changelog crates",
            ),
            (
                ChangelogFinding::NoClass {
                    word: "minr".to_string(),
                },
                "`minr` is no class: the classes are patch, minor and major",
            ),
            (
                ChangelogFinding::PatternRefused {
                    package: package(),
                    error: "the pattern `{x` opens with `{` a group it never closes".to_string(),
                },
                "`cargo package` lists no file of `pa`, since the pattern `{x` opens with `{` a \
                 group it never closes, which Cargo refuses",
            ),
            (
                ChangelogFinding::IncludeLeavesOut { package: package() },
                "the `include` of `pa` packages no CHANGELOG.md, so the published crate ships no \
                 changelog of its own",
            ),
            (
                ChangelogFinding::ExcludeLeavesOut { package: package() },
                "the `exclude` of `pa` leaves out its CHANGELOG.md, so the published crate ships \
                 no changelog of its own",
            ),
        ] {
            assert_eq!(what(kind), statement);
        }
    }

    fn v(text: &str) -> Version {
        Version::parse(text).expect("a version")
    }

    /// The second release is judged alone, so its texts must not send the reader to other crates.
    /// Its class gives no version, and the text has to say so instead of ending in an empty list.
    #[test]
    fn a_bump_names_what_its_class_admits_and_who_carries_it() {
        let (what, action) = bump_texts(
            v("0.4.1"),
            v("0.3.0"),
            Class::Major,
            Some("a"),
            &[v("0.4.0"), v("1.0.0")],
        );
        assert_eq!(
            what,
            "`0.4.1` follows `0.3.0`, and the highest class of its entries over every changelog \
             crate, major, in `a`, gives `0.4.0` or `1.0.0`"
        );
        assert!(action.contains("over every changelog crate"), "{action}");
        let (what, action) = bump_texts(v("1.0.1"), v("1.0.0"), Class::Minor, None, &[]);
        assert_eq!(
            what,
            "`1.0.1` follows `1.0.0`, and the highest class of its entries, minor, gives no \
             version, since the number it bumps is the largest a version holds"
        );
        assert!(!action.contains("every changelog crate"), "{action}");
        let patch = [v("0.2.1")];
        let (what, _) = bump_texts(v("0.3.0"), v("0.2.0"), Class::Patch, None, &patch);
        assert!(what.ends_with("gives `0.2.1`, or a higher patch number"));
    }
}
