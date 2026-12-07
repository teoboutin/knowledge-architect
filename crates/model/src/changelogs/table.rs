//! The manifest's `[changelog]` table: which Components hold a changelog, the categories, the
//! versions with no category and no class, and where the assembled file is written.
//!
//! **The table is opt-in**: a manifest that declares none is asked nothing of its changelogs, per
//! `design@check@changelog-opt-in`. It is a built-in table, so the name `changelog` is taken from
//! every extension, per `design@model@an-extension-claims-its-manifest-tables`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::Version;
use crate::finding::ModelFinding;
use crate::manifest::{
    normalise_one, CategoryRefusal, ChangelogList, ManifestFinding, PreambleKey,
};

/// The table as written. `categories` is required: the categories are the project's, so none is
/// compiled in, per `design@check@changelog-opt-in`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct Declared {
    #[serde(default)]
    components: Vec<String>,
    #[serde(default)]
    assembled: Option<PathBuf>,
    #[serde(default)]
    assembled_url: Option<String>,
    categories: Vec<String>,
    #[serde(default)]
    unclassed: Vec<String>,
    #[serde(default)]
    category_components: BTreeMap<String, Vec<String>>,
}

/// The table, resolved: each name it gives checked against the Components and the categories, and
/// each one refused left out, so it declares nothing.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ChangelogTable {
    components: Vec<String>,
    assembled: PathBuf,
    assembled_url: Option<String>,
    categories: Vec<String>,
    unclassed: Vec<Version>,
    category_components: BTreeMap<String, Vec<String>>,
}

/// Where the assembled file is written when `assembled` is absent.
const DEFAULT_ASSEMBLED: &str = "CHANGELOG.md";

impl ChangelogTable {
    /// The Components `components` lists, in the manifest's order of the Components; empty where
    /// it lists none, and the changelog crates are then those Cargo would publish.
    pub fn components(&self) -> &[String] {
        &self.components
    }

    /// The path of the assembled file, spelled as git lists it: `assembled`, or `CHANGELOG.md`.
    pub fn assembled(&self) -> &Path {
        &self.assembled
    }

    /// The link the preamble gives for the assembled file, where `assembled-url` sets one; `None`
    /// also where the value holds a line break, which the manifest's complaints then report, since
    /// a refused value declares nothing.
    pub fn assembled_url(&self) -> Option<&str> {
        self.assembled_url.as_deref()
    }

    /// The categories, in their declared order, which is the assembled file's.
    pub fn categories(&self) -> &[String] {
        &self.categories
    }

    /// The versions whose entries carry no category and no class.
    pub fn unclassed(&self) -> &[Version] {
        &self.unclassed
    }

    /// Whether the Component `component`'s changelog may hold an entry of `category`: the
    /// category is declared, and `[changelog.category-components]` names `component` for it or
    /// does not name the category.
    pub fn admits(&self, category: &str, component: &str) -> bool {
        self.categories.iter().any(|c| c == category)
            && self
                .category_components
                .get(category)
                .is_none_or(|list| list.iter().any(|c| c == component))
    }

    /// The Components a category is restricted to, where `[changelog.category-components]` names
    /// it.
    pub fn restricted_to(&self, category: &str) -> Option<&[String]> {
        self.category_components.get(category).map(Vec::as_slice)
    }

    /// The table of a crate read with no manifest of its publisher: `categories` in their order,
    /// each admitted for every crate, since a preamble states no
    /// `[changelog.category-components]`, and `unclassed`; no Component is listed, and the
    /// assembled path is the default, which no reader of such a table writes.
    pub(super) fn with_no_manifest(
        categories: Vec<String>,
        unclassed: Vec<Version>,
    ) -> ChangelogTable {
        ChangelogTable {
            components: Vec::new(),
            assembled: PathBuf::from(DEFAULT_ASSEMBLED),
            assembled_url: None,
            categories,
            unclassed,
            category_components: BTreeMap::new(),
        }
    }
}

/// Resolve the table against the project's Component names, `names` in the manifest's order, the
/// root's first, holding a complaint of phase 1 for each name it cannot act on.
pub(crate) fn resolve(
    declared: &Declared,
    names: &[String],
    complaints: &mut Vec<ModelFinding>,
) -> ChangelogTable {
    let mut complain = |kind: ManifestFinding| complaints.push(kind.on_manifest());
    let known =
        |list: ChangelogList, component: &str, complain: &mut dyn FnMut(ManifestFinding)| {
            let found = names.iter().any(|n| n == component);
            if !found {
                complain(ManifestFinding::ChangelogUnknownComponent {
                    component: component.to_string(),
                    list,
                });
            }
            found
        };
    // In the manifest's order of the Components, whatever order the list writes them in: that is
    // the order of the assembled file's crates, per
    // `design@model@assembled-crates-in-the-manifest-s-order`.
    let listed: Vec<&String> = declared
        .components
        .iter()
        .filter(|c| known(ChangelogList::Components, c, &mut complain))
        .collect();
    let components: Vec<String> = names
        .iter()
        .filter(|n| listed.contains(n))
        .cloned()
        .collect();

    let mut categories: Vec<String> = Vec::new();
    for category in &declared.categories {
        // An entry writes its category before `, <class>: `, and the preamble lists them joined by
        // `, `, so a category holding either separator could be read back as another, per
        // `design@model@changelog-entry-categories`; a line break would write a line of its own
        // into the preamble, per `design@model@preamble-values-hold-no-line-break`.
        let why = if category.trim().is_empty() {
            Some(CategoryRefusal::Empty)
        } else if category.trim() != category {
            Some(CategoryRefusal::Padded)
        } else if category.contains([',', ':', '\n', '\r']) {
            Some(CategoryRefusal::Separator)
        } else if categories.contains(category) {
            Some(CategoryRefusal::Twice)
        } else {
            None
        };
        match why {
            Some(why) => complain(ManifestFinding::BadCategory {
                category: category.clone(),
                why,
            }),
            None => categories.push(category.clone()),
        }
    }

    let mut unclassed = Vec::new();
    for text in &declared.unclassed {
        match Version::parse(text) {
            Some(version) => unclassed.push(version),
            None => complain(ManifestFinding::UnclassedNoVersion { text: text.clone() }),
        }
    }

    let mut category_components = BTreeMap::new();
    for (category, list) in &declared.category_components {
        if !categories.contains(category) {
            complain(ManifestFinding::UndeclaredRestrictedCategory {
                category: category.clone(),
            });
            continue;
        }
        let kept: Vec<String> = list
            .iter()
            .filter(|c| {
                known(
                    ChangelogList::CategoryComponents(category.clone()),
                    c,
                    &mut complain,
                )
            })
            .cloned()
            .collect();
        category_components.insert(category.clone(), kept);
    }

    // The preamble writes `assembled` and `assembled-url` into one sentence and is read back line
    // by line, so a line feed in either would write a line of its own, which the read takes by
    // its shape, and a lone carriage return one that a CommonMark renderer shows, per
    // `design@model@preamble-values-hold-no-line-break`. The complaint shows the value as
    // written, its line break escaped by `ModelFinding`.
    let mut one_line = |key: PreambleKey, value: &str| {
        let holds = value.contains(['\n', '\r']);
        if holds {
            complaints.push(
                ManifestFinding::PreambleLineBreak {
                    key,
                    value: value.to_string(),
                }
                .on_manifest(),
            );
        }
        !holds
    };
    let assembled_url = declared
        .assembled_url
        .clone()
        .filter(|url| one_line(PreambleKey::AssembledUrl, url));
    let written_one_line = declared
        .assembled
        .as_ref()
        .is_none_or(|path| one_line(PreambleKey::Assembled, &path.to_string_lossy()));

    // A path refused here, per `design@model@assembled-path-taken-by-no-other-file`, is a
    // complaint of phase 1, which stops every run before a check or a writer reads the table, so
    // the default it falls back to is never acted on.
    let mut assembled = declared
        .assembled
        .clone()
        .unwrap_or_else(|| PathBuf::from(DEFAULT_ASSEMBLED));
    if !written_one_line || !normalise_one("[changelog] assembled", &mut assembled, complaints) {
        assembled = PathBuf::from(DEFAULT_ASSEMBLED);
    } else if assembled.as_os_str().is_empty() {
        complaints.push(ManifestFinding::AssembledAtRoot.on_manifest());
        assembled = PathBuf::from(DEFAULT_ASSEMBLED);
    }

    ChangelogTable {
        components,
        assembled,
        assembled_url,
        categories,
        unclassed,
        category_components,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::tests::kind;

    fn resolved(text: &str) -> (ChangelogTable, Vec<ModelFinding>) {
        let declared: Declared = toml::from_str(text).expect("the table deserialises");
        let names: Vec<String> = ["root", "alpha", "beta"]
            .iter()
            .map(|n| n.to_string())
            .collect();
        let mut complaints = Vec::new();
        let table = resolve(&declared, &names, &mut complaints);
        (table, complaints)
    }

    /// The claim, the names the table gives are checked: a Component it lists is kept in the
    /// manifest's order, and one it cannot name is a complaint that declares nothing. Mutation
    /// checked: in `resolve`, `.filter(|n| listed.contains(n))` made `.filter(|_| true)`; caught.
    #[test]
    fn the_listed_components_are_kept_in_the_manifest_s_order() {
        let (table, complaints) =
            resolved("categories = [\"A\"]\ncomponents = [\"beta\", \"alpha\", \"gamma\"]\n");
        assert_eq!(table.components(), ["alpha", "beta"]);
        assert_eq!(
            complaints.iter().map(kind).collect::<Vec<_>>(),
            [ManifestFinding::ChangelogUnknownComponent {
                component: "gamma".to_string(),
                list: ChangelogList::Components,
            }]
        );
    }

    /// The claim: a Component a row of `[changelog.category-components]` cannot name is a
    /// complaint that names that row, in its brick and its text, and the row keeps its other
    /// Components. Mutations checked, each caught: in `resolve`,
    /// `ChangelogList::CategoryComponents(category.clone())` made `ChangelogList::Components`; in
    /// `ManifestFinding::texts`, `format!("category-components {category}")` made
    /// `"components".to_string()`.
    #[test]
    fn an_unknown_component_of_a_category_s_row_names_the_row() {
        let (table, complaints) =
            resolved("categories = [\"A\"]\n\n[category-components]\nA = [\"nope\", \"beta\"]\n");
        assert_eq!(table.restricted_to("A"), Some(&["beta".to_string()][..]));
        assert_eq!(
            complaints.iter().map(kind).collect::<Vec<_>>(),
            [ManifestFinding::ChangelogUnknownComponent {
                component: "nope".to_string(),
                list: ChangelogList::CategoryComponents("A".to_string()),
            }]
        );
        let (what, _) = complaints[0].texts(&crate::finding::RenderContext::default());
        assert!(what.contains("[changelog] category-components A"), "{what}");
    }

    /// The claim, the defaults and the refusals of the other keys: `assembled` defaults to
    /// `CHANGELOG.md`, and is spelled as git lists it; a category that could be read back as
    /// another, an unclassed text that is no version and a restriction of an undeclared category
    /// are each a complaint. Mutation checked: in `resolve`, the arm
    /// `category.contains([',', ':', '\n', '\r'])` made `false`; caught.
    #[test]
    fn each_key_is_resolved_or_refused() {
        let (table, complaints) = resolved("categories = [\"A\", \"B\"]\n");
        assert_eq!(table.assembled(), Path::new("CHANGELOG.md"));
        assert!(complaints.is_empty(), "{complaints:?}");
        let (table, complaints) = resolved(
            "categories = [\"A\", \"B, C\", \"A\"]\nunclassed = [\"0.1.0\", \"one\"]\n\
             assembled = \"./docs/CHANGES.md\"\n\n[category-components]\nZ = [\"alpha\"]\nB = [\"nope\", \"beta\"]\n",
        );
        assert_eq!(table.categories(), ["A"]);
        assert_eq!(table.unclassed(), [Version::parse("0.1.0").unwrap()]);
        assert_eq!(table.assembled(), Path::new("docs/CHANGES.md"));
        assert!(table.restricted_to("Z").is_none());
        let undeclared = |category: &str| ManifestFinding::UndeclaredRestrictedCategory {
            category: category.to_string(),
        };
        assert_eq!(
            complaints.iter().map(kind).collect::<Vec<_>>(),
            [
                ManifestFinding::BadCategory {
                    category: "B, C".to_string(),
                    why: CategoryRefusal::Separator,
                },
                ManifestFinding::BadCategory {
                    category: "A".to_string(),
                    why: CategoryRefusal::Twice,
                },
                ManifestFinding::UnclassedNoVersion {
                    text: "one".to_string(),
                },
                undeclared("B"),
                undeclared("Z"),
            ]
        );
    }

    /// The claim: a category that is empty, and one that opens or ends with white space, are each
    /// a complaint saying which, and declare nothing, since no entry's tag could name it as
    /// declared. Mutations checked, each caught: in `resolve`,
    /// `let why = if category.trim().is_empty() {` made `let why = if false {`; and
    /// `} else if category.trim() != category {` made `} else if false {`.
    #[test]
    fn an_empty_or_padded_category_is_refused() {
        for (category, why) in [
            ("", CategoryRefusal::Empty),
            ("  ", CategoryRefusal::Empty),
            (" A", CategoryRefusal::Padded),
            ("A ", CategoryRefusal::Padded),
        ] {
            let (table, complaints) = resolved(&format!("categories = [\"{category}\"]\n"));
            assert!(table.categories().is_empty(), "{category:?}: {table:?}");
            assert_eq!(
                complaints.iter().map(kind).collect::<Vec<_>>(),
                [ManifestFinding::BadCategory {
                    category: category.to_string(),
                    why
                }],
                "{category:?}"
            );
        }
    }

    /// The claim: an `assembled` path that names the root, empty or `.`, is a complaint, as one
    /// that leaves the project is. Mutation checked: in `resolve`, the arm
    /// `} else if assembled.as_os_str().is_empty() {` made `} else if false {`; caught.
    #[test]
    fn an_assembled_path_naming_the_root_is_refused() {
        for path in ["", ".", "./", "../x.md"] {
            let (_, complaints) =
                resolved(&format!("categories = [\"A\"]\nassembled = \"{path}\"\n"));
            assert_eq!(complaints.len(), 1, "{path:?}: {complaints:?}");
        }
    }

    /// The claim: an `assembled-url` holding a line break is a complaint that shows the value as
    /// written, its line break escaped, and leaves the preamble with no link. Mutation checked: in
    /// `resolve`, `let holds = value.contains(['\n', '\r']);` made `let holds = false;`; caught.
    #[test]
    fn an_assembled_url_holding_a_line_break_is_refused() {
        let (table, complaints) = resolved(
            "categories = [\"A\"]\nassembled-url = \"https://x\\nCategories, in order: Evil.\"\n",
        );
        assert_eq!(table.assembled_url(), None);
        let shown: Vec<String> = complaints.iter().map(ToString::to_string).collect();
        assert_eq!(
            shown,
            ["knowledge-architect.toml  `https://x\\nCategories, in order: Evil.` in [changelog] \
              assembled-url holds a line break\n    \u{2192} write the URL on one line; the preamble \
              would read the text after the line break as a line of its own, and the key declares \
              nothing until then"]
        );
    }

    /// The claim: an `assembled-url` holding a lone carriage return, with no line feed, is refused
    /// as one holding a line feed is, since a CommonMark renderer ends a line there. Mutation
    /// checked: in `resolve`, `let holds = value.contains(['\n', '\r']);` made
    /// `let holds = value.contains('\n');`; caught.
    #[test]
    fn an_assembled_url_holding_a_lone_carriage_return_is_refused() {
        let (table, complaints) =
            resolved("categories = [\"A\"]\nassembled-url = \"https://x\\rY\"\n");
        assert_eq!(table.assembled_url(), None);
        assert_eq!(
            complaints.iter().map(kind).collect::<Vec<_>>(),
            [ManifestFinding::PreambleLineBreak {
                key: PreambleKey::AssembledUrl,
                value: "https://x\rY".to_string(),
            }]
        );
    }

    /// The claim: a category holding a `:`, a line feed or a lone carriage return is a complaint
    /// saying so, and declares nothing, a `,` being the case of `each_key_is_resolved_or_refused`.
    /// Mutations checked, each caught: in `resolve`, `category.contains([',', ':', '\n', '\r'])`
    /// made `category.contains([',', '\n', '\r'])`, made `category.contains([',', ':', '\r'])`
    /// and made `category.contains([',', ':', '\n'])`.
    #[test]
    fn a_category_holding_a_colon_or_a_line_break_is_refused() {
        for (category, read) in [("A: B", "A: B"), ("A\\nB", "A\nB"), ("A\\rB", "A\rB")] {
            let (table, complaints) = resolved(&format!("categories = [\"{category}\"]\n"));
            assert!(table.categories().is_empty(), "{category:?}: {table:?}");
            assert_eq!(
                complaints.iter().map(kind).collect::<Vec<_>>(),
                [ManifestFinding::BadCategory {
                    category: read.to_string(),
                    why: CategoryRefusal::Separator,
                }],
                "{category:?}"
            );
        }
    }

    /// The claim: an `assembled` path holding a line break is a complaint that shows the path as
    /// written, its line break escaped, and declares nothing, the default path standing in for it.
    /// Mutation checked: in `resolve`, `if !written_one_line || !normalise_one(` made
    /// `if false || !normalise_one(`; caught, since the path is then kept.
    #[test]
    fn an_assembled_path_holding_a_line_break_is_refused() {
        let (table, complaints) =
            resolved("categories = [\"A\"]\nassembled = \"docs/CHANGES\\r\\nx.md\"\n");
        assert_eq!(table.assembled(), Path::new("CHANGELOG.md"));
        let shown: Vec<String> = complaints.iter().map(ToString::to_string).collect();
        assert_eq!(
            shown,
            ["knowledge-architect.toml  `docs/CHANGES\\r\\nx.md` in [changelog] assembled holds a \
              line break\n    \u{2192} write the path on one line; the preamble would read the text \
              after the line break as a line of its own, and the key declares nothing until then"]
        );
    }

    /// The claim, a category restricted by `[changelog.category-components]` is admitted in the
    /// Components it lists alone, an unrestricted one in every Component, and an undeclared one in
    /// none. Mutation checked: in `admits`, `.is_none_or(` made `.is_some_and(`; caught.
    #[test]
    fn a_category_is_admitted_where_the_table_admits_it() {
        let (table, _) =
            resolved("categories = [\"A\", \"W\"]\n\n[category-components]\nW = [\"beta\"]\n");
        assert!(table.admits("A", "alpha"));
        assert!(table.admits("W", "beta"));
        assert!(!table.admits("W", "alpha"));
        assert!(!table.admits("Z", "alpha"));
    }
}
