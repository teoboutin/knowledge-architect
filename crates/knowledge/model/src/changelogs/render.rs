//! The texts the manifest determines: a crate's preamble and the assembled file of the whole
//! project. Nothing here writes a file.
//!
//! What the assembled file leaves out is decided here too, beside the layout. `super::refusal`
//! reads it, so that a writer stops before it drops anything.

use std::path::{Path, PathBuf};

use super::{parse, Changelog, ChangelogTable, Entry, Heading, Section, Tag, Version};
use crate::finding::slashed;
use crate::manifest::Manifest;
use crate::model::Model;

/// The prefix that distinguishes the assembled changelog from a hand-written file. If you change
/// it, every file generated before counts as hand-written, and the writers refuse to replace it.
pub const GENERATED_HEADER: &str = "**Generated — do not edit.**";

/// The preamble that the changelog of `package` should open with. `assembled` is the path of the
/// assembled changelog, where there is one. See `design@check@category-order-in-preamble`.
///
/// [`read_preamble`] reads these sentences back, also from crates already published. If you change
/// one, change it there too and keep reading the old one.
pub fn expected_preamble(
    table: &ChangelogTable,
    package: &str,
    assembled: Option<&Path>,
) -> String {
    let mut out =
        format!("# Changelog of {package}\n\nThis file holds the entries of this crate only.");
    if let Some(path) = assembled {
        let path = slashed(path);
        let named = match table.assembled_url() {
            Some(url) => format!("[{path}]({url})"),
            None => path,
        };
        out.push_str(&format!(
            " The changelog of the whole project is {named} in its repository."
        ));
    }
    out.push_str(&format!(
        "\n\nCategories, in order: {}.",
        table.categories().join(", ")
    ));
    if !table.unclassed().is_empty() {
        let versions: Vec<String> = table.unclassed().iter().map(Version::to_string).collect();
        out.push_str(&format!(
            "\n\nVersions with no category and no class: {}.",
            versions.join(", ")
        ));
    }
    out
}

/// The text of the assembled changelog. `crates` holds the Component name, the package name and the
/// parsed file of each crate, in the order the manifest declares them. `command` is what the header
/// tells the reader to run, as in `<command> generate`.
///
/// An entry or a line without a place is left out in silence. Ask [`refusal`](fn@super::refusal)
/// before you write the result.
pub fn assembled_text(
    table: &ChangelogTable,
    crates: &[(&str, &str, &Changelog)],
    command: &str,
) -> String {
    // `klarch changelog` prints the same layout, with a table for each crate.
    let tabled: Vec<(&str, &str, &ChangelogTable, &Changelog)> = crates
        .iter()
        .map(|(component, package, log)| (*component, *package, table, *log))
        .collect();
    format!(
        "{GENERATED_HEADER} `{command} generate`\n{}",
        assembled_body_by_table(&tabled)
    )
}

/// Arrange the entries of several crates under versions, categories and package names, without the
/// generated header. Each crate has a table of its own, which places its entries. See
/// `design@model@assembled-changelog-layout`.
///
/// `crates` holds the Component name, the package name, the table and the parsed file of each. The
/// categories come in the order in which the tables first name them, so those of the first crate
/// lead.
///
/// `Next release` comes first and then the versions from the highest. Under a version, the crates
/// whose table lists it as `unclassed` come before the categories. An empty level is left out, and
/// so the text is empty where no entry has a place.
///
/// The text also leaves out the entries that [`unplaced`] names, the lines of
/// [`Changelog::unread`] and the preambles.
pub fn assembled_body_by_table(crates: &[(&str, &str, &ChangelogTable, &Changelog)]) -> String {
    let mut categories: Vec<&String> = Vec::new();
    for category in crates
        .iter()
        .flat_map(|(_, _, table, _)| table.categories())
    {
        if !categories.contains(&category) {
            categories.push(category);
        }
    }
    let mut versions: Vec<Heading> = Vec::new();
    for (_, _, _, log) in crates {
        for section in &log.sections {
            if !versions.contains(&section.heading) {
                versions.push(section.heading);
            }
        }
    }
    versions.sort_by(|a, b| match (a, b) {
        (Heading::NextRelease, Heading::NextRelease) => std::cmp::Ordering::Equal,
        (Heading::NextRelease, _) => std::cmp::Ordering::Less,
        (_, Heading::NextRelease) => std::cmp::Ordering::Greater,
        (Heading::Version(x), Heading::Version(y)) => y.cmp(x),
    });
    let mut out = String::new();
    for version in versions {
        let entries = |component: &str,
                       table: &ChangelogTable,
                       log: &Changelog,
                       category: Option<&str>|
         -> Vec<String> {
            log.sections
                .iter()
                .filter(|s| s.heading == version)
                .flat_map(|s| &s.entries)
                .filter_map(
                    |e| match (category, place(table, component, version, e).ok()?) {
                        (None, Place::Unclassed) => Some(format!("- {}", e.raw)),
                        (Some(c), Place::Under(tag)) if tag.category == c => {
                            Some(format!("- {}: {}", tag.class, tag.text))
                        }
                        _ => None,
                    },
                )
                .collect()
        };
        let mut body = String::new();
        for (component, package, table, log) in crates {
            if is_unclassed(table, version) {
                body.push_str(&block(package, &entries(component, table, log, None)));
            }
        }
        for category in &categories {
            let mut under = String::new();
            // A crate whose table lists the version as unclassed has no entry under a category, so
            // its block is empty.
            for (component, package, table, log) in crates {
                under.push_str(&block(
                    package,
                    &entries(component, table, log, Some(category)),
                ));
            }
            if !under.is_empty() {
                body.push_str(&format!("\n### {category}\n{under}"));
            }
        }
        if !body.is_empty() {
            let name = match version {
                Heading::NextRelease => super::NEXT_RELEASE.to_string(),
                Heading::Version(v) => v.to_string(),
            };
            out.push_str(&format!("\n## {name}\n{body}"));
        }
    }
    out
}

/// Where the assembled file writes an entry.
enum Place<'e> {
    /// In a version `unclassed` lists, with no category level, as written.
    Unclassed,
    /// Under its tag's category.
    Under(&'e Tag),
}

/// Whether `unclassed` lists the version `heading` names.
fn is_unclassed(table: &ChangelogTable, heading: Heading) -> bool {
    matches!(heading, Heading::Version(v) if table.unclassed().contains(&v))
}

/// Where the assembled file writes `entry` of `component`'s changelog, in the section `heading`
/// names, or why it has no place for it.
///
/// The layout, the writers' refusal, the `changelog` check and `klarch changelog` all decide
/// through this function. With a second version of the rule, a writer could drop an entry that its
/// refusal let through. See `design@model@assembled-file-not-overwritten`.
fn place<'e>(
    table: &ChangelogTable,
    component: &str,
    heading: Heading,
    entry: &'e Entry,
) -> Result<Place<'e>, NoPlace> {
    if is_unclassed(table, heading) {
        return Ok(Place::Unclassed);
    }
    let Some(tag) = &entry.tag else {
        return Err(NoPlace::Untagged { section: heading });
    };
    if !table.categories().contains(&tag.category) {
        return Err(NoPlace::Undeclared {
            category: tag.category.clone(),
            declared: table.categories().to_vec(),
        });
    }
    if !table.admits(&tag.category, component) {
        return Err(NoPlace::Restricted {
            category: tag.category.clone(),
            admitted: table
                .restricted_to(&tag.category)
                .unwrap_or_default()
                .to_vec(),
            component: component.to_string(),
        });
    }
    Ok(Place::Under(tag))
}

/// Why the assembled file has no place for an entry, with what [`NoPlace::texts`] needs to say so.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum NoPlace {
    /// The entry has no tag, in a version `[changelog] unclassed` does not list.
    Untagged {
        /// What the section's heading names.
        section: Heading,
    },
    /// The entry's category is none `[changelog] categories` declares.
    Undeclared {
        /// The entry's category.
        category: String,
        /// The categories `[changelog] categories` declares, in their order.
        declared: Vec<String>,
    },
    /// The entry's category is declared, and `[changelog.category-components]` does not admit it
    /// for `component`.
    Restricted {
        /// The entry's category.
        category: String,
        /// The Components the category's row admits, in the row's order; empty where the row
        /// admits none.
        admitted: Vec<String>,
        /// The Component whose changelog holds the entry.
        component: String,
    },
}

impl NoPlace {
    /// What is wrong with the entry and how to repair it, as the `changelog` check and the writers
    /// print them. The caller adds the file and the line. See
    /// `design@model@cause-words-in-the-resolver`.
    pub fn texts(&self) -> (String, String) {
        match self {
            NoPlace::Untagged { section } => (
                format!(
                    "the entry carries no category and no class, and `{section}` is no version \
                     [changelog] unclassed lists"
                ),
                "open it `- <category>, <class>: `, a declared category and one of patch, minor \
                 and major"
                    .to_string(),
            ),
            NoPlace::Undeclared { category, declared } => (
                format!("`{category}` is no category [changelog] categories declares"),
                format!(
                    "tag the entry with a declared category, {}, or declare it in [changelog] \
                     categories",
                    declared.join(", ")
                ),
            ),
            // An empty list of Components would show the reader nothing. No changelog admits the
            // entry, so moving it is no repair.
            NoPlace::Restricted {
                category,
                admitted,
                component,
            } if admitted.is_empty() => (
                format!(
                    "the category `{category}` is admitted for no Component by \
                     [changelog.category-components], and this is the changelog of `{component}`"
                ),
                "add this Component to the category's row".to_string(),
            ),
            NoPlace::Restricted {
                category,
                admitted,
                component,
            } => (
                format!(
                    "the category `{category}` is restricted to {} by \
                     [changelog.category-components], and this is the changelog of `{component}`",
                    admitted
                        .iter()
                        .map(|c| format!("`{c}`"))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                "move the entry to the changelog of a Component its category admits, or add this \
                 Component to the category's row"
                    .to_string(),
            ),
        }
    }
}

/// Why the assembled file has no place for `entry` of `component`'s changelog, in the section
/// `heading` names, or `None` where it writes it.
pub fn no_place(
    table: &ChangelogTable,
    component: &str,
    heading: Heading,
    entry: &Entry,
) -> Option<NoPlace> {
    place(table, component, heading, entry).err()
}

/// The first line of each entry of `section`, in `component`'s changelog, that the layout has no
/// place for, in the order of the file. [`assembled_body_by_table`] leaves these out.
pub fn unplaced(table: &ChangelogTable, component: &str, section: &Section) -> Vec<u32> {
    section
        .entries
        .iter()
        .filter(|e| place(table, component, section.heading, e).is_err())
        .map(|e| e.line)
        .collect()
}

/// What [`read_preamble`] found in a crate's preamble.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadPreamble {
    /// The categories in their order, and the unclassed versions. Every category is admitted for
    /// every crate, since a preamble says nothing of `[changelog.category-components]`.
    pub table: ChangelogTable,
    /// The one-based lines that were not read, in the order of the file.
    pub unread: Vec<u32>,
}

/// The start and the end of the line that lists the categories. [`expected_preamble`] spells this
/// sentence again, and the others that [`read_preamble`] looks for.
const CATEGORIES: (&str, &str) = ("Categories, in order: ", ".");
/// The start and the end of the line that lists the unclassed versions.
const UNCLASSED: (&str, &str) = ("Versions with no category and no class: ", ".");
/// The sentence that opens the line saying whose entries the file holds.
const OWN_ENTRIES: &str = "This file holds the entries of this crate only.";

/// Read what a preamble states, for a reader without the manifest of the crate's publisher. This is
/// the inverse of [`expected_preamble`]. See `design@check@category-order-in-preamble`.
///
/// Only the first line of each kind is read, and only if it has the whole shape
/// [`expected_preamble`] writes. Any other line goes to [`ReadPreamble::unread`], even a sound one
/// whose kind was met before in a broken line. White space at the end of a line is ignored, so a
/// blank line is fine. White space at its start is not.
///
/// Everything the manifest admits has to read back. That is why a repeated unclassed version and an
/// assembled path that starts with white space are accepted.
///
/// A preamble without the line of the categories gives a table with none. No entry of a classed
/// version has a place then.
pub fn read_preamble(preamble: &str) -> ReadPreamble {
    const TITLE: &str = "# Changelog of ";
    const WHOLE: (&str, &str) = (
        " The changelog of the whole project is ",
        " in its repository.",
    );
    // No Cargo package name holds white space. The end of the line is already trimmed.
    let named = |name: &str| !name.is_empty() && name.trim_start() == name;
    let mut categories: Option<Vec<String>> = None;
    let mut unclassed: Option<Vec<Version>> = None;
    // Whether a line of each kind was met, in the order of the openings below. The last arm of the
    // `match` takes every kind from the fourth on.
    let mut seen = [false; 4];
    let mut unread = Vec::new();
    for (i, line) in preamble.split('\n').enumerate() {
        let line = line.trim_end();
        let kind = [TITLE, OWN_ENTRIES, CATEGORIES.0, UNCLASSED.0]
            .iter()
            .position(|opening| line.starts_with(opening));
        let read = match kind {
            None => line.is_empty(),
            // This marks the kind as met, so every later line of it is unread.
            Some(k) if std::mem::replace(&mut seen[k], true) => false,
            Some(0) => named(&line[TITLE.len()..]),
            Some(1) => {
                let rest = &line[OWN_ENTRIES.len()..];
                rest.is_empty()
                    || rest
                        .strip_prefix(WHOLE.0)
                        .and_then(|r| r.strip_suffix(WHOLE.1))
                        .is_some_and(|name| !name.is_empty())
            }
            Some(2) => {
                categories = listed(line, CATEGORIES, false)
                    .map(|list| list.iter().map(|c| c.to_string()).collect());
                categories.is_some()
            }
            Some(_) => {
                unclassed = listed(line, UNCLASSED, true)
                    .and_then(|list| list.into_iter().map(Version::parse).collect());
                unclassed.is_some()
            }
        };
        if !read {
            // The preamble opens the file, so its `i`th line is the file's line `i + 1`.
            unread.push(i as u32 + 1);
        }
    }
    ReadPreamble {
        table: ChangelogTable::with_no_manifest(
            categories.unwrap_or_default(),
            unclassed.unwrap_or_default(),
        ),
        unread,
    }
}

/// The items of a list that starts with `shape.0`, ends with `shape.1` and joins them with `, `.
/// `None` where `line` is no such list, or an item is one the manifest refuses as a category:
/// empty, padded, or holding a `,` or a `:`. A repeated item is refused too unless `repeats`.
fn listed<'l>(line: &'l str, shape: (&str, &str), repeats: bool) -> Option<Vec<&'l str>> {
    let list = line.strip_prefix(shape.0)?.strip_suffix(shape.1)?;
    // A table that declares no category is written `Categories, in order: .`.
    if list.is_empty() {
        return Some(Vec::new());
    }
    let items: Vec<&str> = list.split(", ").collect();
    let well_formed = items.iter().enumerate().all(|(i, item)| {
        !item.is_empty()
            && item.trim() == *item
            && !item.contains([',', ':'])
            && (repeats || !items[..i].contains(item))
    });
    well_formed.then_some(items)
}

/// A line of a crate's changelog the assembled file omits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Omitted {
    /// A line of the preamble that the expected one lacks, at this one-based line.
    Preamble(u32),
    /// A line the parse could not read, at this one-based line.
    Unread(u32),
    /// An entry the assembled file has no place for, at its first line, with why.
    Entry(u32, NoPlace),
}

/// The first line of `component`'s changelog that the assembled file would leave out, or `None`.
/// The preamble is searched first, then the unread lines, then the entries.
///
/// A preamble line that `expected` lacks belongs to the project. It may be an entry below a
/// misspelt version heading. White space that ends a line is ignored. A preamble that lacks a line
/// of `expected` loses nothing, and the `changelog` check reports it.
pub(crate) fn omitted(
    table: &ChangelogTable,
    component: &str,
    expected: &str,
    log: &Changelog,
) -> Option<Omitted> {
    let known: Vec<&str> = expected.split('\n').map(str::trim_end).collect();
    if let Some(i) = log
        .preamble
        .split('\n')
        .position(|line| !known.contains(&line.trim_end()))
    {
        // The preamble opens the file, so its `i`th line is the file's line `i + 1`.
        return Some(Omitted::Preamble(i as u32 + 1));
    }
    if let Some(unread) = log.unread.first() {
        return Some(Omitted::Unread(unread.line));
    }
    log.sections.iter().find_map(|section| {
        section.entries.iter().find_map(|e| {
            place(table, component, section.heading, e)
                .err()
                .map(|cause| Omitted::Entry(e.line, cause))
        })
    })
}

/// One crate's level: its heading and its entries, or nothing where it has none.
fn block(package: &str, entries: &[String]) -> String {
    if entries.is_empty() {
        return String::new();
    }
    // Use the package name. A reader outside the project may never have seen the Component's.
    format!("\n#### {package}\n\n{}\n", entries.join("\n"))
}

/// The changelog of each changelog crate, after its Component and its package. A crate whose file
/// the walk does not hold gets an empty one, with no sign that something is missing.
/// `super::refusal` stops a writer where a `[walk]` row is the reason.
pub(super) fn parsed(model: &Model) -> Vec<(String, String, Changelog)> {
    model
        .changelog_crates()
        .all()
        .iter()
        .map(|c| {
            let rel = c.changelog();
            let log = model
                .documents()
                .iter()
                .find(|d| d.rel == rel)
                .map(|d| parse(&d.text))
                .unwrap_or_default();
            (c.component.clone(), c.package.clone(), log)
        })
        .collect()
}

/// The path and the text of the assembled changelog, or `None` where none is assembled. Ask
/// [`refusal`](fn@super::refusal) before you write it.
pub fn assembled_file(manifest: &Manifest, model: &Model) -> Option<(PathBuf, String)> {
    let table = manifest.changelog()?;
    let path = model.changelog_crates().assembled(manifest)?;
    let logs = parsed(model);
    let crates: Vec<(&str, &str, &Changelog)> = logs
        .iter()
        .map(|(c, p, l)| (c.as_str(), p.as_str(), l))
        .collect();
    Some((
        path.to_path_buf(),
        assembled_text(table, &crates, manifest.command()),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(extra: &str) -> ChangelogTable {
        let manifest = Manifest::parse(
            Path::new("/nowhere"),
            &format!(
                "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = [\"a\", \"b\"]\n\n\
                 [walk]\nskip-dirs = []\nskip-files = []\n\n[changelog]\n\
                 categories = [\"Migration\", \"New features\", \"Workflow\"]\nunclassed = [\"0.1.0\"]\n{extra}"
            ),
        )
        .expect("a declaration");
        manifest.changelog().expect("the table").clone()
    }

    const A: &str = "# Changelog of pa\n\n## Next release\n\n- New features, minor: a feature\n  over two lines\n\
        - Migration, major: a break\n\n## 0.2.0\n\n- Migration, patch: an old fix\n\n## 0.1.0\n\n- the first\n";
    const B: &str = "# Changelog of pb\n\n## Next release\n\n- Migration, minor: b moves\n- Workflow, patch: b's workflow\n\n\
        ## 0.3.0\n\n- New features, minor: b adds\n";

    /// Versions run from the highest down, and a category comes before the crates. An unclassed
    /// version has no categories.
    #[test]
    fn the_assembled_layout_is_version_then_category_then_crate() {
        let t = table("");
        let (a, b) = (parse(A), parse(B));
        let text = assembled_text(&t, &[("a", "pa", &a), ("b", "pb", &b)], "klarch");
        let want = "**Generated — do not edit.** `klarch generate`\n\
            \n## Next release\n\
            \n### Migration\n\n#### pa\n\n- major: a break\n\n#### pb\n\n- minor: b moves\n\
            \n### New features\n\n#### pa\n\n- minor: a feature\n  over two lines\n\
            \n### Workflow\n\n#### pb\n\n- patch: b's workflow\n\
            \n## 0.3.0\n\n### New features\n\n#### pb\n\n- minor: b adds\n\
            \n## 0.2.0\n\n### Migration\n\n#### pa\n\n- patch: an old fix\n\
            \n## 0.1.0\n\n#### pa\n\n- the first\n";
        assert_eq!(text, want);
    }

    /// Read the assembled text back, as the package, the version, the category and the text of each
    /// entry.
    fn read_back(text: &str) -> Vec<(String, String, Option<String>, String)> {
        let mut out = Vec::new();
        let (mut version, mut category, mut package) = (String::new(), None, String::new());
        let mut last: Option<usize> = None;
        for line in text.lines() {
            if let Some(v) = line.strip_prefix("## ") {
                (version, category, last) = (v.to_string(), None, None);
            } else if let Some(c) = line.strip_prefix("### ") {
                (category, last) = (Some(c.to_string()), None);
            } else if let Some(p) = line.strip_prefix("#### ") {
                (package, last) = (p.to_string(), None);
            } else if let Some(e) = line.strip_prefix("- ") {
                let e = match &category {
                    Some(c) => format!("{c}, {e}"),
                    None => e.to_string(),
                };
                out.push((package.clone(), version.clone(), category.clone(), e));
                last = Some(out.len() - 1);
            } else if let (Some(i), true) = (last, line.starts_with(' ') || line.is_empty()) {
                out[i].3.push('\n');
                out[i].3.push_str(line);
            }
        }
        for entry in &mut out {
            entry.3 = entry.3.trim_end_matches('\n').to_string();
        }
        out
    }

    /// No part of an entry is lost or changed on the way, a blank line inside it included.
    #[test]
    fn the_rendering_round_trips() {
        let t = table("");
        let a = parse(&format!(
            "{A}\n## Next release\n\n- Workflow, patch: kept \n\n  after a blank\n"
        ));
        let b = parse(B);
        let text = assembled_text(&t, &[("a", "pa", &a), ("b", "pb", &b)], "klarch");
        let mut back = read_back(&text);
        let mut want = Vec::new();
        for (package, log) in [("pa", &a), ("pb", &b)] {
            for section in &log.sections {
                let version = match section.heading {
                    Heading::NextRelease => "Next release".to_string(),
                    Heading::Version(v) => v.to_string(),
                };
                let unclassed = version == "0.1.0";
                for entry in &section.entries {
                    let category =
                        (!unclassed).then(|| entry.tag.as_ref().unwrap().category.clone());
                    want.push((
                        package.to_string(),
                        version.clone(),
                        category,
                        entry.raw.clone(),
                    ));
                }
            }
        }
        back.sort();
        want.sort();
        assert_eq!(back, want);
    }

    /// A misspelt version heading leaves its entries in the preamble, where a writer would lose
    /// them. Trailing white space or a missing expected line loses nothing.
    #[test]
    fn a_preamble_line_the_manifest_s_lacks_is_omitted() {
        let t = table("");
        let expected = expected_preamble(&t, "pa", None);
        let body = "## Next release\n\n- Migration, patch: a fix\n";
        let omits = |text: &str| omitted(&t, "a", &expected, &parse(text));
        assert_eq!(omits(&format!("{expected}\n\n{body}")), None);
        let trailing = expected.replace("only.", "only.  ");
        assert_eq!(omits(&format!("{trailing}\n\n{body}")), None);
        let lacking = expected.replace("This file holds the entries of this crate only.\n\n", "");
        assert_ne!(lacking, expected);
        assert_eq!(omits(&format!("{lacking}\n\n{body}")), None);
        assert_eq!(
            omits(&format!("{expected}\n\nAn extra line.\n\n{body}stray\n")),
            Some(Omitted::Preamble(9))
        );
        let misspelled = format!("{expected}\n\n{}", body.replace("release", "Release"));
        assert_eq!(omits(&misspelled), Some(Omitted::Preamble(9)));
    }

    /// The preamble mentions the assembled changelog only where there is one, and links it only
    /// where the manifest gives an address.
    #[test]
    fn the_preamble_is_the_manifest_s() {
        let t = table("");
        assert_eq!(
            expected_preamble(&t, "pa", Some(Path::new("docs/CHANGES.md"))),
            "# Changelog of pa\n\nThis file holds the entries of this crate only. The changelog of \
             the whole project is docs/CHANGES.md in its repository.\n\nCategories, in order: \
             Migration, New features, Workflow.\n\nVersions with no category and no class: 0.1.0."
        );
        let linked = table("assembled-url = \"https://example.org/c\"\n");
        assert!(
            expected_preamble(&linked, "pa", Some(Path::new("CHANGELOG.md")))
                .contains("is [CHANGELOG.md](https://example.org/c) in its repository.")
        );
        assert!(!expected_preamble(&t, "pa", None).contains("whole project"));
    }

    /// Whatever the manifest admits reads back. Otherwise a dependent project would be told of a
    /// broken preamble that its publisher's check had passed. A line that `expected_preamble` never
    /// writes is reported by its number in the file.
    #[test]
    fn the_preamble_reads_back() {
        let declared = table("");
        let linked = table("assembled-url = \"https://example.org/c\"\n");
        let bare = ChangelogTable::with_no_manifest(vec!["Only".to_string()], Vec::new());
        let none = ChangelogTable::with_no_manifest(Vec::new(), Vec::new());
        let v = |t: &str| Version::parse(t).expect("a version");
        // The manifest admits a repeated version.
        let repeated = ChangelogTable::with_no_manifest(Vec::new(), vec![v("0.1.0"), v("0.1.0")]);
        for t in [&declared, &linked, &bare, &none, &repeated] {
            // The manifest admits a path that starts with white space, or holds nothing else.
            for assembled in [
                None,
                Some(Path::new("docs/CHANGES.md")),
                Some(Path::new(" C.md")),
                Some(Path::new(" ")),
            ] {
                let text = expected_preamble(t, "pa", assembled);
                let read = read_preamble(&text);
                assert_eq!(read.unread, Vec::<u32>::new(), "{text}");
                assert_eq!(read.table.categories(), t.categories(), "{text}");
                assert_eq!(read.table.unclassed(), t.unclassed(), "{text}");
            }
        }
        let text = expected_preamble(&declared, "pa", None);
        assert_eq!(text.lines().count(), 7, "{text}");
        let bad = format!(
            "{text}\nAn extra line.\nCategories, in order: A.\n# Changelog of pb\n\
             This file holds the entries of this crate only. And more."
        );
        assert_eq!(read_preamble(&bad).unread, [8, 9, 10, 11]);
        assert_eq!(
            read_preamble(&bad).table.categories(),
            declared.categories(),
            "the first list stands"
        );
        for line in [
            "Categories, in order: A,  B.",
            "Categories, in order: A, A.",
            "Categories, in order: A, , B.",
            "Categories, in order: A,B.",
            "Categories, in order: A",
            "Versions with no category and no class: 0.1.",
            "# Changelog of ",
        ] {
            let read = read_preamble(&format!("# Changelog of pa\n\n{line}"));
            assert_eq!(read.unread, [3], "{line}");
        }
    }

    /// Each kind of line is read once, and only in its whole shape. A second list could otherwise
    /// replace the one the publisher wrote. In the fourth case the broken first line still counts,
    /// so the sound one after it is unread.
    #[test]
    fn each_kind_of_line_is_read_once_in_its_whole_shape() {
        let v = |t: &str| Version::parse(t).expect("a version");
        let own = "This file holds the entries of this crate only.";
        let versions = "Versions with no category and no class:";
        for (text, unread, unclassed) in [
            (
                format!("# Changelog of pa\n\n{own}\n{own}"),
                vec![4],
                vec![],
            ),
            (
                format!("{own} The changelog of the whole project is  in its repository."),
                vec![1],
                vec![],
            ),
            (
                format!("{versions} 0.1.0.\n{versions} 0.2.0."),
                vec![2],
                vec![v("0.1.0")],
            ),
            (
                format!("{versions} 0.1.\n{versions} 0.2.0."),
                vec![1, 2],
                vec![],
            ),
            (
                format!("{versions} 0.1.0, 0.1.0."),
                vec![],
                vec![v("0.1.0"), v("0.1.0")],
            ),
            (
                format!("{own} The changelog of the whole project is CHANGES.md"),
                vec![1],
                vec![],
            ),
            (
                format!("{own} The changelog is C.md in its repository."),
                vec![1],
                vec![],
            ),
            (format!("{versions} 0.1.0.   \t"), vec![], vec![v("0.1.0")]),
            ("  Categories, in order: A.".to_string(), vec![1], vec![]),
            (" # Changelog of pa".to_string(), vec![1], vec![]),
            ("Categories, in order: A: B.".to_string(), vec![1], vec![]),
            ("# Changelog of  pa".to_string(), vec![1], vec![]),
            ("# Changelog of".to_string(), vec![1], vec![]),
        ] {
            let read = read_preamble(&text);
            assert_eq!(read.unread, unread, "{text}");
            assert_eq!(read.table.unclassed(), unclassed, "{text}");
        }
    }

    /// Crates from different projects can use the same words differently. An entry is placed by the
    /// table of its own crate, and a version is unclassed only for a crate that lists it.
    #[test]
    fn each_crate_is_placed_by_its_own_table() {
        let v = |t: &str| Version::parse(t).expect("a version");
        let a_table = ChangelogTable::with_no_manifest(vec!["A".to_string()], Vec::new());
        let b_table = ChangelogTable::with_no_manifest(vec!["B".to_string()], vec![v("0.1.0")]);
        let a = parse(
            "# Changelog of a\n\n## 0.2.0\n\n- A, minor: a two.\n- B, minor: a lists no B.\n\n\
             ## 0.1.0\n\n- A, minor: a one.\n",
        );
        let b =
            parse("# Changelog of b\n\n## 0.2.0\n\n- B, patch: b two.\n\n## 0.1.0\n\n- b one\n");
        let text = assembled_body_by_table(&[("a", "a", &a_table, &a), ("b", "b", &b_table, &b)]);
        assert_eq!(
            text,
            "\n## 0.2.0\n\n### A\n\n#### a\n\n- minor: a two.\n\n### B\n\n#### b\n\n- patch: b two.\n\
             \n## 0.1.0\n\n#### b\n\n- b one\n\n### A\n\n#### a\n\n- minor: a one.\n"
        );
        assert_eq!(unplaced(&a_table, "a", &a.sections[0]), [6]);
    }

    /// The first entry without a place is named, in the order of the file.
    #[test]
    fn the_first_entry_with_no_place_is_omitted() {
        let t = table("");
        let expected = expected_preamble(&t, "pa", None);
        let log = parse(&format!(
            "{expected}\n\n## Next release\n\n- Other, patch: first.\n- Other, patch: second.\n"
        ));
        let first = log.sections[0].entries[0].line;
        assert_eq!(
            omitted(&t, "a", &expected, &log),
            Some(Omitted::Entry(
                first,
                NoPlace::Undeclared {
                    category: "Other".to_string(),
                    declared: t.categories().to_vec(),
                }
            ))
        );
    }
}
