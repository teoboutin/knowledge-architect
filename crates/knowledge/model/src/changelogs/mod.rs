//! The changelogs a project keeps for its crates: the manifest's `[changelog]` table, the crates
//! that hold one, the parse of a file, its preamble and the assembled file.
//! `design-area@model@changelogs` explains them.
//!
//! Only a mistake in the manifest's own table is a finding here. The parse records what it could
//! not read, and `check` judges that in its last phase, so a malformed entry never keeps a tool
//! from a complete model. See `design@model@changelog-entry-categories`.

mod crates;
mod parse;
mod refusal;
mod render;
mod table;

pub use crates::{
    read as changelog_crates, CargoTrouble, CargoUnreadable, Crate, Crates,
    KEPT_OUT_CHANGELOG_REPAIR,
};
pub use parse::{parse, Changelog, Entry, Heading, Section, Tag, Unread};
pub use refusal::{hand_written, refusal, Refused, WrittenTree};
pub use render::{
    assembled_body_by_table, assembled_file, assembled_text, expected_preamble, no_place,
    read_preamble, unplaced, NoPlace, ReadPreamble, GENERATED_HEADER,
};
pub use table::ChangelogTable;
pub(crate) use table::{resolve, Declared};

use std::fmt;

/// The name of a crate's changelog, in the crate's directory.
pub const CHANGELOG_FILE: &str = "CHANGELOG.md";

/// The heading of the section of the entries not yet released.
pub const NEXT_RELEASE: &str = "Next release";

/// A released version: three numbers joined by `.`, with no leading zero, pre-release or build
/// metadata. See `design@model@changelog-version-is-a-release-version`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    /// The first number.
    pub major: u64,
    /// The second number.
    pub minor: u64,
    /// The third number.
    pub patch: u64,
}

impl Version {
    /// The version `text` spells, or `None` where it is anything but three numbers joined by `.`. A
    /// leading zero, as in `01.2.3`, a sign and a number above `u64::MAX` are refused too.
    pub fn parse(text: &str) -> Option<Version> {
        let mut parts = text.split('.');
        let mut number = || -> Option<u64> {
            let part = parts.next()?;
            if part.is_empty()
                || !part.bytes().all(|b| b.is_ascii_digit())
                || (part.len() > 1 && part.starts_with('0'))
            {
                return None;
            }
            part.parse().ok()
        };
        let version = Version {
            major: number()?,
            minor: number()?,
            patch: number()?,
        };
        parts.next().is_none().then_some(version)
    }

    /// The versions a release of the class `class` may take after this one, as Cargo reads the
    /// three numbers. See `design@check@changelog-bump-check`.
    ///
    /// - At `1.0.0` and above, a major change bumps the first number, a minor one the second and a
    ///   patch the third.
    /// - Under `0.y.z` with `y` at least 1, a major change bumps `y` or gives `1.0.0`. A minor one
    ///   bumps `y` and a patch `z`.
    /// - Under `0.0.z`, every class bumps `z`. A major change may also give `0.1.0` or `1.0.0`.
    ///
    /// Each bump resets the numbers after it. The bump comes first in the list and the alternatives
    /// follow. A number at `u64::MAX` cannot be bumped, so its version is missing and the list can
    /// be empty.
    pub fn successors(self, class: Class) -> Vec<Version> {
        let next = |n: u64| n.checked_add(1);
        let first = |major| Version {
            major,
            minor: 0,
            patch: 0,
        };
        let second = |minor| Version {
            minor,
            patch: 0,
            ..self
        };
        let third = |patch| Version { patch, ..self };
        let stable = first(1);
        match (class, self.major, self.minor) {
            (Class::Major, 1.., _) => next(self.major).map(first).into_iter().collect(),
            (Class::Minor, 1.., _) => next(self.minor).map(second).into_iter().collect(),
            (Class::Major, 0, 1..) => next(self.minor)
                .map(second)
                .into_iter()
                .chain([stable])
                .collect(),
            (Class::Minor, 0, 1..) => next(self.minor).map(second).into_iter().collect(),
            (Class::Major, 0, 0) => next(self.patch)
                .map(third)
                .into_iter()
                .chain([second(1), stable])
                .collect(),
            (Class::Patch, _, _) | (Class::Minor, 0, 0) => {
                next(self.patch).map(third).into_iter().collect()
            }
        }
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// The bump class of an entry, in the terms of Cargo's semver. The variants go from the smallest
/// step to the largest, since the class of a release is the maximum of its entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Class {
    /// A fix, compatible both ways.
    Patch,
    /// An addition, compatible with what came before.
    Minor,
    /// A change a consumer can meet as breaking.
    Major,
}

impl Class {
    /// The class `word` names, or `None` where it names none.
    pub fn parse(word: &str) -> Option<Class> {
        match word {
            "patch" => Some(Class::Patch),
            "minor" => Some(Class::Minor),
            "major" => Some(Class::Major),
            _ => None,
        }
    }

    /// The word an entry writes it with.
    pub fn word(self) -> &'static str {
        match self {
            Class::Patch => "patch",
            Class::Minor => "minor",
            Class::Major => "major",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(text: &str) -> Version {
        Version::parse(text).expect("a version")
    }

    fn vs(texts: &[&str]) -> Vec<Version> {
        texts.iter().map(|t| v(t)).collect()
    }

    /// Before `1.0.0` a major change may take a larger step than its bump. Without that, a project
    /// could not reach its first stable release.
    #[test]
    fn each_class_admits_the_versions_cargo_s_semver_reads() {
        assert_eq!(v("1.2.3").successors(Class::Major), vs(&["2.0.0"]));
        assert_eq!(v("1.2.3").successors(Class::Minor), vs(&["1.3.0"]));
        assert_eq!(v("1.2.3").successors(Class::Patch), vs(&["1.2.4"]));
        assert_eq!(v("0.2.3").successors(Class::Major), vs(&["0.3.0", "1.0.0"]));
        assert_eq!(v("0.2.3").successors(Class::Minor), vs(&["0.3.0"]));
        assert_eq!(v("0.2.3").successors(Class::Patch), vs(&["0.2.4"]));
        assert_eq!(
            v("0.0.3").successors(Class::Major),
            vs(&["0.0.4", "0.1.0", "1.0.0"])
        );
        assert_eq!(v("0.0.3").successors(Class::Minor), vs(&["0.0.4"]));
        assert_eq!(v("0.0.3").successors(Class::Patch), vs(&["0.0.4"]));
    }

    /// A bump at `u64::MAX` neither panics nor wraps, and the other versions the class admits
    /// remain.
    #[test]
    fn a_bump_past_the_largest_number_gives_no_version() {
        let max = u64::MAX;
        assert_eq!(v(&format!("{max}.0.0")).successors(Class::Major), vs(&[]));
        assert_eq!(v(&format!("1.{max}.0")).successors(Class::Minor), vs(&[]));
        assert_eq!(v(&format!("1.0.{max}")).successors(Class::Patch), vs(&[]));
        assert_eq!(
            v(&format!("0.{max}.0")).successors(Class::Major),
            vs(&["1.0.0"])
        );
        assert_eq!(v(&format!("0.{max}.0")).successors(Class::Minor), vs(&[]));
        assert_eq!(
            v(&format!("0.0.{max}")).successors(Class::Major),
            vs(&["0.1.0", "1.0.0"])
        );
        assert_eq!(Version::parse("0.18446744073709551616.0"), None);
    }

    /// Cargo refuses a leading zero. `u64::from_str` reads a sign, so `+1.2.3` shows that the
    /// digits are tested.
    #[test]
    fn a_version_is_three_numbers() {
        assert_eq!(v("0.10.0").to_string(), "0.10.0");
        for text in [
            "0.10",
            "0.10.0.1",
            "0.10.x",
            "v0.1.0",
            "0.1.0-rc.1",
            "",
            "1..0",
            "01.2.3",
            "1.02.3",
            "1.2.03",
            "1.2.00",
            "+1.2.3",
            "1.+2.3",
        ] {
            assert_eq!(Version::parse(text), None, "{text}");
        }
        assert!(v("0.10.0") > v("0.9.9"));
        assert_eq!(v("0.0.0").to_string(), "0.0.0");
        assert_eq!(v("10.20.30").to_string(), "10.20.30");
    }
}
