//! The writers' refusal: whether `index`, `index --staged` and `check --fix` may write the
//! assembled changelog over the tree each writes.
//!
//! A module of its own, not `super::render`: its reference is what a writer may lose,
//! `principle@a-tool-s-writes-lose-nothing-the-project-wrote` and
//! `design@check@fix-before-the-checks`, where the layout's is the assembled file's heads. What
//! the assembled file omits is `super::render`'s rule, read here through `omitted`, so the
//! refusal and the layout cannot disagree on it.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use super::render::{expected_preamble, omitted, parsed, Omitted};
use super::{CargoTrouble, GENERATED_HEADER};
use crate::finding::slashed;
use crate::manifest::Manifest;
use crate::model::Model;

/// Why no writer may write the assembled file, with the repair.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    /// What stands in the way, naming the file and the line.
    pub why: String,
    /// The repair.
    pub repair: &'static str,
}

/// The repair of a hand-written file at the assembled file's path.
const HAND_WRITTEN_REPAIR: &str = "move the file away, or set `[changelog] assembled` to another \
     path, and run again; a file without the generated header is not this tool's to replace";

/// The repair of a line the parse could not read, which the assembled file would omit.
const OMITTED_REPAIR: &str = "repair the line as the changelog check reports it, and run again";

/// The repair of an entry with no tag in a version `[changelog] unclassed` does not list.
const UNTAGGED_REPAIR: &str = "open it `- <category>, <class>: `, a declared category and one of \
     patch, minor and major, and run again";

/// The repair of an entry whose category `[changelog] categories` does not declare.
const UNDECLARED_REPAIR: &str =
    "tag the entry with a declared category, or declare it in [changelog] categories, and run \
     again";

/// The repair of an entry whose category `[changelog.category-components]` restricts to other
/// Components.
const RESTRICTED_REPAIR: &str = "move the entry to the changelog of a Component its category \
     admits, or add this Component to the category's row, and run again";

/// The repair of a line of a crate's preamble that the preamble the manifest determines lacks.
const PREAMBLE_REPAIR: &str =
    "move the line below its version heading, as an entry, or remove it, \
     so the lines above the first version heading are those the changelog check gives, and run \
     again; a misspelled version heading leaves every line below it above the first one";

/// The repair of a directory at the assembled file's path, which no writer replaces.
const DIRECTORY_REPAIR: &str = "move out what the directory holds, then remove it, and run again";

/// The repair of a changelog crate's file the changelog checks cannot read.
const UNREAD_FILE_REPAIR: &str = "repair the file as the changelog check reports it, and run again";

/// What the tree a writer writes holds, as the gathering read it, which [`refusal`] judges.
#[derive(Clone, Copy, Debug)]
pub struct WrittenTree<'a> {
    /// The tree's listing, every file it holds.
    pub present: &'a HashSet<PathBuf>,
    /// Every directory the tree holds.
    pub directories: &'a HashSet<PathBuf>,
    /// The tree's text of each generated path it holds as a text file.
    pub committed: &'a HashMap<PathBuf, String>,
    /// Each generated path the tree holds whose bytes could not be read as text.
    pub unreadable: &'a HashSet<PathBuf>,
}

/// Whether `text`, the text of the file at the assembled file's path, is not this tool's to
/// replace: it does not open with [`GENERATED_HEADER`], a byte-order mark aside.
pub fn hand_written(text: &str) -> bool {
    !text
        .trim_start_matches('\u{feff}')
        .starts_with(GENERATED_HEADER)
}

/// Whether a writer of the generated files, `index`, `index --staged` or `check --fix`, may write
/// the assembled file of the tree it writes, or why not, per
/// `principle@a-tool-s-writes-lose-nothing-the-project-wrote`,
/// `design@check@fix-before-the-checks` and `design@model@assembled-file-not-overwritten`: one
/// function, so the three refuse alike.
///
/// It refuses where a directory stands at the path, in that tree, and where a file there is
/// [`hand_written`] or not text; where the changelog checks cannot read a changelog crate's file:
/// a `Cargo.toml` that [`Crates::trouble`](super::Crates::trouble) names, or a `CHANGELOG.md` that
/// the tree holds and a `[walk]` row keeps out; and where a changelog holds a line the
/// assembled file would omit: a line of its preamble that the preamble the manifest determines
/// lacks, an unread line, or an entry whose category the manifest does not declare for its crate,
/// an entry with no tag in a classed version included. A preamble that lacks a line of the
/// expected one is no refusal. Nothing is refused
/// where nothing is assembled. A changelog crate whose tree holds no `CHANGELOG.md` is no refusal:
/// it has no entry to omit.
pub fn refusal(manifest: &Manifest, model: &Model, tree: WrittenTree) -> Option<Refused> {
    let table = manifest.changelog()?;
    let path = model.changelog_crates().assembled(manifest)?;
    if tree.directories.contains(path) {
        return Some(Refused {
            why: format!(
                "{}: a directory stands at the assembled changelog's path. Nothing was written.",
                slashed(path)
            ),
            repair: DIRECTORY_REPAIR,
        });
    }
    let committed = tree.committed.get(path);
    if tree.unreadable.contains(path) || committed.is_some_and(|text| hand_written(text)) {
        return Some(Refused {
            why: format!(
                "{}: the file at the assembled changelog's path does not open with the generated \
                 header, so writing it would lose what it holds. Nothing was written.",
                slashed(path)
            ),
            repair: HAND_WRITTEN_REPAIR,
        });
    }
    // **A file the changelog checks cannot read refuses as an unread line does**: the assembled
    // file would omit what it holds, a crate's whole entries where its `Cargo.toml` cannot be read
    // or its `CHANGELOG.md` is kept out, per `design@model@assembled-file-not-overwritten`.
    // Every kind of trouble counts: a `Cargo.toml` that is missing or declares no package, where
    // `[changelog] components` lists its Component, leaves that crate out as an unreadable one does.
    if let Some(trouble) = model.changelog_crates().trouble().first() {
        let why = match trouble {
            CargoTrouble::Unreadable { file, reason } => format!(
                "{}: the changelog checks cannot read it, {reason}",
                slashed(file)
            ),
            CargoTrouble::KeptOut { file, row } => format!("{}: {row} keeps it out", slashed(file)),
            CargoTrouble::Missing { file } => format!(
                "{}: it is not there, and [changelog] components lists its Component",
                slashed(file)
            ),
            CargoTrouble::NoPackage { file } => format!(
                "{}: it declares no package, and [changelog] components lists its Component",
                slashed(file)
            ),
        };
        return Some(Refused {
            why: format!(
                "{why}; the assembled changelog would omit that crate's entries. Nothing was \
                 written."
            ),
            repair: UNREAD_FILE_REPAIR,
        });
    }
    for crate_ in model.changelog_crates().all() {
        let rel = crate_.changelog();
        let row =
            crate::walk::keeping_row(&rel, manifest.walk()).filter(|_| tree.present.contains(&rel));
        if let Some(row) = row {
            return Some(Refused {
                why: format!(
                    "{}: {row} keeps it out; the assembled changelog would omit its entries. \
                     Nothing was written.",
                    slashed(&rel)
                ),
                repair: UNREAD_FILE_REPAIR,
            });
        }
    }
    model
        .changelog_crates()
        .all()
        .iter()
        .zip(parsed(model))
        .find_map(|(crate_, (component, package, log))| {
            let rel = slashed(&crate_.changelog());
            let expected = expected_preamble(table, &package, Some(path));
            let (why, repair) = match omitted(table, &component, &expected, &log)? {
                Omitted::Preamble(line) => (
                    format!(
                        "{rel}:{line}: the line is above the first version heading and is no line \
                         of the preamble the manifest determines, and the assembled changelog \
                         would omit it. Nothing was written."
                    ),
                    PREAMBLE_REPAIR,
                ),
                Omitted::Unread(line) => (
                    format!(
                        "{rel}:{line}: the line is no entry, no version heading and no \
                         continuation of an entry, and the assembled changelog would omit it. \
                         Nothing was written."
                    ),
                    OMITTED_REPAIR,
                ),
                Omitted::Entry(line) => {
                    let (what, repair) = unplaced_entry(table, &component, &log, line);
                    (
                        format!(
                            "{rel}:{line}: {what}, and the assembled changelog would omit it. \
                             Nothing was written."
                        ),
                        repair,
                    )
                }
            };
            Some(Refused { why, repair })
        })
}

/// Why the entry at `line` of `component`'s changelog `log`, one the assembled file has no place
/// for, has none, with its repair: it carries no tag, its category is not declared, or its
/// category is restricted to other Components; these are the three cases `render::place` leaves
/// out.
///
/// **The statements and the repairs are those of the `changelog` check's findings on the same
/// entries**, fn `grammar` of `path@check@src/check/changelog/mod.rs`, so a reader of `index`,
/// which runs no check, reads what the check would report: a change to one is made to both. Two
/// departures, each forced by [`Refused::repair`] being a `&'static str`: the declared categories,
/// which the check's repair lists, are in the statement here, and each repair ends with "and run
/// again", as every repair of this module does.
fn unplaced_entry(
    table: &super::ChangelogTable,
    component: &str,
    log: &super::Changelog,
    line: u32,
) -> (String, &'static str) {
    let found = log.sections.iter().find_map(|section| {
        section
            .entries
            .iter()
            .find(|e| e.line == line)
            .map(|e| (section.heading, e))
    });
    // `omitted` names the first line of an entry of `log`, so the entry is found; the arm below
    // keeps a statement true of every case should it not be.
    let Some((heading, entry)) = found else {
        return (
            format!("the entry has no place for `{component}`"),
            OMITTED_REPAIR,
        );
    };
    let Some(tag) = &entry.tag else {
        let name = match heading {
            super::Heading::NextRelease => super::NEXT_RELEASE.to_string(),
            super::Heading::Version(v) => v.to_string(),
        };
        return (
            format!(
                "the entry carries no category and no class, and `{name}` is no version \
                 [changelog] unclassed lists"
            ),
            UNTAGGED_REPAIR,
        );
    };
    if !table.categories().contains(&tag.category) {
        return (
            format!(
                "`{}` is no category [changelog] categories declares, which declares {}",
                tag.category,
                table.categories().join(", ")
            ),
            UNDECLARED_REPAIR,
        );
    }
    let to = table.restricted_to(&tag.category).unwrap_or_default();
    (
        format!(
            "the category `{}` is restricted to {} by [changelog.category-components], and this \
             is the changelog of `{component}`",
            tag.category,
            to.iter()
                .map(|c| format!("`{c}`"))
                .collect::<Vec<_>>()
                .join(", "),
        ),
        RESTRICTED_REPAIR,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// A project of two changelog crates, `a` and `b`, whose manifest declares the categories `A`
    /// and `W`, `W` restricted to `b`, and `0.1.0` unclassed; each crate's changelog is the text
    /// `logs` gives.
    fn project(logs: [&str; 2]) -> (Manifest, Model) {
        project_with(logs, "", None)
    }

    /// The same, `skip_files` the `[walk] skip-files` row, and a third Component `c`, listed with
    /// no changelog, whose `Cargo.toml` is `c_cargo` where given.
    fn project_with(logs: [&str; 2], skip_files: &str, c_cargo: Option<&str>) -> (Manifest, Model) {
        let manifest = Manifest::parse(
            Path::new("/nowhere"),
            &format!(
                "[project]\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = [\"a\", \"b\", \"c\"]\n\n\
                 [walk]\nskip-dirs = []\nskip-files = [{skip_files}]\n\n[changelog]\ncategories = [\"A\", \"W\"]\n\
                 unclassed = [\"0.1.0\"]\n\n[changelog.category-components]\nW = [\"b\"]\n"
            ),
        )
        .expect("a declaration");
        let mut cargo: HashMap<PathBuf, String> = ["a", "b"]
            .iter()
            .map(|c| {
                (
                    PathBuf::from(c).join("Cargo.toml"),
                    format!("[package]\nname = \"p{c}\"\nversion = \"0.1.0\"\n"),
                )
            })
            .collect();
        if let Some(text) = c_cargo {
            cargo.insert(PathBuf::from("c/Cargo.toml"), text.to_string());
        }
        let listing: Vec<PathBuf> = cargo.keys().cloned().collect();
        let crates = super::super::changelog_crates(&manifest, &listing, &|rel| {
            cargo
                .get(rel)
                .cloned()
                .ok_or_else(|| std::io::ErrorKind::NotFound.into())
        });
        assert_eq!(crates.all().len(), 2, "{crates:?}");
        let table = manifest.changelog().expect("the table");
        let assembled = crates.assembled(&manifest);
        let log = |package: &str, body: &str| {
            format!("{}\n\n{body}", expected_preamble(table, package, assembled))
        };
        let mut model = Model::from_documents(vec![
            (PathBuf::from("a/CHANGELOG.md"), log("pa", logs[0])),
            (PathBuf::from("b/CHANGELOG.md"), log("pb", logs[1])),
        ]);
        model.set_changelog_crates(crates);
        (manifest, model)
    }

    fn refused(logs: [&str; 2], unreadable: &[&str]) -> Option<Refused> {
        let (manifest, model) = project(logs);
        let unreadable: HashSet<PathBuf> = unreadable.iter().map(PathBuf::from).collect();
        let none = HashSet::new();
        refusal(
            &manifest,
            &model,
            WrittenTree {
                present: &none,
                directories: &none,
                committed: &HashMap::new(),
                unreadable: &unreadable,
            },
        )
    }

    const CLEAN: &str = "## Next release\n\n- A, patch: a fix\n";

    /// The claim: a file at the assembled path that opens with the generated header after a
    /// byte-order mark is this tool's, and one that holds the header after any other text is not.
    /// Mutation checked: in `hand_written`, `.trim_start_matches('\u{feff}')` removed; caught.
    #[test]
    fn a_byte_order_mark_before_the_generated_header_is_not_hand_written() {
        let generated = format!("{GENERATED_HEADER} `klarch index`\n");
        assert!(!hand_written(&generated));
        assert!(!hand_written(&format!("\u{feff}{generated}")));
        assert!(hand_written(&format!(" {generated}")));
    }

    /// The claim: a file at the assembled path whose bytes are not text is refused as one without
    /// the generated header, since it is not this tool's to replace. Mutation checked: in
    /// `refusal`, `if tree.unreadable.contains(path) || committed` made `if committed`; caught.
    #[test]
    fn a_file_that_is_not_text_at_the_assembled_path_is_refused() {
        assert_eq!(refused([CLEAN, CLEAN], &[]), None);
        let refused = refused([CLEAN, CLEAN], &["CHANGELOG.md"]).expect("a refusal");
        assert_eq!(refused.repair, HAND_WRITTEN_REPAIR);
    }

    /// The claim: an entry with no tag in a version `unclassed` lists is written, so no writer
    /// refuses over it. Mutation checked: in `render::place`, the early
    /// `return Some(Place::Unclassed);` made `return None;`; caught.
    #[test]
    fn an_untagged_entry_of_an_unclassed_version_is_no_refusal() {
        let log = "## Next release\n\n- A, patch: a fix\n\n## 0.1.0\n\n- the first release\n";
        assert_eq!(refused([log, log], &[]), None);
    }

    /// The claim: an entry of a declared category that `[changelog.category-components]` does not
    /// admit for its crate is refused, naming its line, the Components the category's row admits
    /// and the crate's Component, with the repair that moves the entry or widens the row; in the
    /// crate it admits, it is none. Mutation checked: in `render::place`,
    /// `.filter(|tag| table.admits(&tag.category, component))` made
    /// `.filter(|tag| table.categories().contains(&tag.category))`; caught.
    #[test]
    fn an_entry_of_a_category_its_crate_is_not_admitted_to_is_refused() {
        let restricted = "## Next release\n\n- W, patch: a workflow change\n";
        assert_eq!(refused([CLEAN, restricted], &[]), None);
        let refused = refused([restricted, CLEAN], &[]).expect("a refusal");
        assert_eq!(
            refused,
            Refused {
                why: "a/CHANGELOG.md:11: the category `W` is restricted to `b` by \
                      [changelog.category-components], and this is the changelog of `a`, and the \
                      assembled changelog would omit it. Nothing was written."
                    .to_string(),
                repair: RESTRICTED_REPAIR,
            }
        );
    }

    /// The claim: an entry the assembled file would omit is refused with the statement and the
    /// repair of its own case: one whose category `[changelog] categories` does not declare is
    /// told so, with the declared categories, and one with no tag in a classed version is told
    /// that, naming the version, each with its own repair, never the statement or the repair of a
    /// restricted category. Mutations checked, each caught: in `unplaced_entry`,
    /// `if !table.categories().contains(&tag.category) {` made `if false {`, and the untagged
    /// case's repair `UNTAGGED_REPAIR,` made `OMITTED_REPAIR,`.
    #[test]
    fn an_omitted_entry_is_refused_with_the_statement_and_the_repair_of_its_case() {
        let undeclared = "## Next release\n\n- X, patch: a change\n";
        assert_eq!(
            refused([undeclared, CLEAN], &[]),
            Some(Refused {
                why: "a/CHANGELOG.md:11: `X` is no category [changelog] categories declares, \
                      which declares A, W, and the assembled changelog would omit it. Nothing was \
                      written."
                    .to_string(),
                repair: UNDECLARED_REPAIR,
            })
        );
        let untagged = "## Next release\n\n- A, patch: a fix\n\n## 0.2.0\n\n- a change\n";
        assert_eq!(
            refused([CLEAN, untagged], &[]),
            Some(Refused {
                why: "b/CHANGELOG.md:15: the entry carries no category and no class, and `0.2.0` \
                      is no version [changelog] unclassed lists, and the assembled changelog \
                      would omit it. Nothing was written."
                    .to_string(),
                repair: UNTAGGED_REPAIR,
            })
        );
    }

    /// The claim: a changelog crate's `Cargo.toml` that the changelog checks cannot read refuses
    /// the writers, since the assembled file would omit that crate's entries. Mutation checked: in
    /// `refusal`, `if let Some(trouble) = model.changelog_crates().trouble().first()` made
    /// `if let Some(trouble) = None::<&CargoTrouble>`; caught.
    #[test]
    fn a_cargo_toml_the_checks_cannot_read_is_refused() {
        let (manifest, model) = project_with([CLEAN, CLEAN], "", Some("[package\n"));
        let none = HashSet::new();
        let tree = WrittenTree {
            present: &none,
            directories: &none,
            committed: &HashMap::new(),
            unreadable: &none,
        };
        let refused = refusal(&manifest, &model, tree).expect("a refusal");
        assert!(refused.why.starts_with("c/Cargo.toml: "), "{}", refused.why);
        assert_eq!(refused.repair, UNREAD_FILE_REPAIR);
    }

    /// The claim: a crate's `CHANGELOG.md` that the tree holds and a `[walk]` row keeps out refuses
    /// the writers, naming the row, and one the tree does not hold is no refusal, as a missing
    /// file omits nothing. Mutations checked, each caught: in `refusal`,
    /// `.filter(|_| tree.present.contains(&rel));` made `.filter(|_| true);`, and the value of
    /// `row`, `crate::walk::keeping_row(&rel, manifest.walk())` with that filter, made
    /// `None::<String>`.
    #[test]
    fn a_changelog_a_walk_row_keeps_out_is_refused_where_the_tree_holds_it() {
        let (manifest, model) = project_with([CLEAN, CLEAN], "\"b/CHANGELOG.md\"", None);
        let refuse = |present: &[&str]| {
            let present: HashSet<PathBuf> = present.iter().map(PathBuf::from).collect();
            let none = HashSet::new();
            let tree = WrittenTree {
                present: &present,
                directories: &none,
                committed: &HashMap::new(),
                unreadable: &none,
            };
            refusal(&manifest, &model, tree)
        };
        assert_eq!(refuse(&["a/CHANGELOG.md"]), None);
        let refused = refuse(&["a/CHANGELOG.md", "b/CHANGELOG.md"]).expect("a refusal");
        assert!(
            refused
                .why
                .starts_with("b/CHANGELOG.md: [walk] skip-files `b/CHANGELOG.md`"),
            "{}",
            refused.why
        );
    }

    /// The claim: a directory at the assembled path is refused as a directory, with the repair
    /// that removes it, not as a file without the generated header. Mutation checked: in
    /// `refusal`, `if tree.directories.contains(path) {` made `if false {`; caught.
    #[test]
    fn a_directory_at_the_assembled_path_is_refused_as_one() {
        let (manifest, model) = project([CLEAN, CLEAN]);
        let at = HashSet::from([PathBuf::from("CHANGELOG.md")]);
        let none = HashSet::new();
        let tree = WrittenTree {
            present: &none,
            directories: &at,
            committed: &HashMap::new(),
            unreadable: &at,
        };
        let refused = refusal(&manifest, &model, tree).expect("a refusal");
        assert_eq!(refused.repair, DIRECTORY_REPAIR);
        assert!(
            refused.why.contains("a directory stands"),
            "{}",
            refused.why
        );
    }
}
