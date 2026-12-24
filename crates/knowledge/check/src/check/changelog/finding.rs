//! The findings of the family `changelog`: one variant per kind, its bricks as fields, and the texts
//! each renders, per `design@knowledge-architect@a-finding-is-an-enum-of-kinds`.
//!
//! Internal, as the text a variant renders is: a consumer reads a finding through
//! [`Finding`](crate::Finding)'s methods, and an extension builds only its `Custom`.
//!
//! The causes `model` records of the changelog crates, [`CargoTrouble`] and [`NoPlace`], are
//! bricks of the variants that report them, and `model` states their words, which the writers'
//! refusal states too, per `design@model@cause-words-in-the-resolver`.

use std::path::{Path, PathBuf};

use crate::model::changelog::{
    expected_preamble, CargoTrouble, Class, Heading, NoPlace, Unread, Version, CHANGELOG_FILE,
    KEPT_OUT_CHANGELOG_REPAIR, NEXT_RELEASE,
};
use crate::model::declared::ChangelogTable;
use crate::model::{slashed, RenderContext, WalkRow};

/// A finding of the family `changelog`, one variant per kind.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ChangelogFinding {
    /// A crate's preamble, the lines above its first version heading, differs from the one the
    /// manifest determines.
    PreambleDiffers {
        /// The preamble the manifest determines.
        expected: Preamble,
    },
    /// The declared assembled path is the changelog of a crate, and no file is there.
    AssembledIsACrateChangelog {
        /// The crate's Component.
        component: String,
    },
    /// A `[walk]` row keeps out a crate's changelog, which the tree holds.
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
        /// The preamble the manifest determines, which the file opens with.
        expected: Preamble,
    },
    /// A file at the declared assembled path opens with the generated header, and no changelog is
    /// assembled.
    StaleAssembled,
    /// A Component's `Cargo.toml` gives the changelog checks nothing they can use.
    Cargo {
        /// Why, as the read recorded it.
        trouble: CargoTrouble,
    },
    /// A line of a crate's changelog is no entry, no version heading and no continuation.
    UnreadLine,
    /// A crate's changelog holds no `## Next release`.
    NoNextRelease,
    /// A section is out of order.
    OutOfOrder {
        /// What the section's heading names.
        section: Heading,
    },
    /// A released section holds no entry.
    EmptySection {
        /// What the section's heading names.
        section: Heading,
    },
    /// The assembled file has no place for an entry.
    NoPlace {
        /// Why, as the rule of what the assembled file keeps decides it.
        cause: NoPlace,
    },
    /// An entry's tag writes a word that is no class.
    NoClass {
        /// The word in the class's place, as the entry writes it.
        word: String,
    },
    /// A released version does not follow the next lower one by its highest class.
    Bump {
        /// The version judged.
        version: Version,
        /// The next lower version.
        previous: Version,
        /// The highest class of its entries.
        class: Class,
        /// Under the lockstep, the Component whose entry carries the class, the first in the
        /// manifest's order; `None` where each crate's file is judged alone.
        carrier: Option<String>,
        /// The versions the class admits after `previous`, empty where it admits none.
        admitted: Vec<Version>,
    },
    /// Cargo refuses a pattern of a crate's `include` or `exclude`, so it packages nothing.
    PatternRefused {
        /// The package.
        package: String,
        /// `cargo-reader`'s error, naming the pattern and why Cargo refuses it.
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

/// The preamble the manifest determines for one crate, as [`expected_preamble`] renders it from
/// these bricks.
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
    /// Its text.
    pub fn text(&self) -> String {
        expected_preamble(&self.table, &self.package, self.assembled.as_deref())
    }
}

impl ChangelogFinding {
    /// What is wrong, and what to do about it, as the run that judged `context`'s tree prints
    /// them. No context changes them.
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

/// The texts of a `Cargo.toml` the read could not use: the statement names the file and the cause,
/// and the repair is the one [`CargoTrouble::repair`] gives, which the writers' refusal states too.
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

/// The texts of a release that does not follow the next lower version by its highest class.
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
                // A patch released without an entry has no heading, so this number may be taken.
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
    // Under the lockstep the class is the highest over every crate, and the finding sits in the
    // first crate holding the version, which may hold a lower one, so the statement names the
    // crate whose entry carries it.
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

    /// The statement of `kind`.
    fn what(kind: ChangelogFinding) -> String {
        kind.texts(&RenderContext::default()).0
    }

    /// The claim: each kind's statement names its bricks, as the checks' tests read them before
    /// the kinds were variants: the section, the Component, the row and the `Cargo.toml`, the
    /// package, and the error `cargo-reader` gave. Mutations checked, each caught: in `texts`,
    /// `the changelog of `{component}`")` made `the changelog of `a`")`, `keeps out the changelog
    /// of `{component}`, which` made `` `{row}` `` in its place, and `since {error}, which Cargo`
    /// made `since the pattern, which Cargo`; in `cargo_texts`, `cannot read `{}`: {reason}"` made
    /// `cannot read `{}`"`, and the statement of `Missing` made that of `NoPackage`; in `model`,
    /// `Heading`'s `Display` of `NextRelease` made `"next"`, and `CargoUnreadable`'s of `NotText`
    /// made `"its bytes"`.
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

    /// The claim: a bump's statement names each version its class admits, joined by `or`, or says
    /// that it admits none; under the lockstep it names the class over every changelog crate and
    /// the Component that carries it, and its repair says so, while a file judged alone names
    /// neither. Mutations checked, each caught: in `bump_texts`, `let gives = if
    /// admitted.is_empty() {` made `let gives = if false {`; `.join(" or ")` made `.join(", ")`;
    /// and `match carrier {` made `match carrier.filter(|_| false) {`.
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
        // The number that a patch gives may belong to a release without an entry.
        let patch = [v("0.2.1")];
        let (what, _) = bump_texts(v("0.3.0"), v("0.2.0"), Class::Patch, None, &patch);
        assert!(what.ends_with("gives `0.2.1`, or a higher patch number"));
    }
}
