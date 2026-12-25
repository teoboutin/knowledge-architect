//! Whether a writer may write the assembled changelog.
//! `design@model@assembled-file-not-overwritten` explains when it may not.
//!
//! What the assembled file leaves out is decided in `super::render`, by the function that also
//! places the entries. Do not work it out a second time here.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use super::render::{expected_preamble, omitted, parsed, Omitted};
use super::{CargoTrouble, Unread, GENERATED_HEADER, KEPT_OUT_CHANGELOG_REPAIR};
use crate::finding::slashed;
use crate::manifest::Manifest;
use crate::model::Model;

/// Why no writer may write the assembled file, with the repair.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    /// What stands in the way, naming the file and the line.
    pub why: String,
    /// The repair. For an entry without a place it can name the manifest's categories.
    pub repair: String,
}

const HAND_WRITTEN_REPAIR: &str = "move the file away, or set `[changelog] assembled` to another \
     path, and run again; a file without the generated header is not this tool's to replace";

const PREAMBLE_REPAIR: &str =
    "move the line below its version heading, as an entry, or remove it, \
     so the lines above the first version heading are those the changelog check gives, and run \
     again; a misspelled version heading leaves every line below it above the first one";

const DIRECTORY_REPAIR: &str = "move out what the directory holds, then remove it, and run again";

/// The tree a writer is about to change, as the caller read it for [`refusal`].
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

/// Whether the file at the assembled path belongs to the project, going by its text: it does not
/// open with [`GENERATED_HEADER`]. A byte-order mark before the header is ignored.
pub fn hand_written(text: &str) -> bool {
    !text
        .trim_start_matches('\u{feff}')
        .starts_with(GENERATED_HEADER)
}

/// Why the assembled changelog must not be written over this tree, or `None`. Every writer of the
/// generated files asks this before it writes, so that none of them is more permissive. See
/// `design@model@assembled-file-not-overwritten`.
///
/// It refuses in these cases:
///
/// - A directory stands at the assembled path, or a file that is [`hand_written`] or not text.
/// - A changelog crate could not be read. [`Crates::trouble`](super::Crates::trouble) names its
///   `Cargo.toml`, or a `[walk]` row keeps out a `CHANGELOG.md` that the tree holds.
/// - A changelog holds a line that the assembled file would leave out. That is a line of its
///   preamble that the expected one lacks, an unread line, or an entry with a
///   [`NoPlace`](super::NoPlace).
///
/// Only the first obstacle is returned. Nothing is refused where nothing is assembled. A missing
/// `CHANGELOG.md`, and a preamble that lacks an expected line, leave nothing out.
pub fn refusal(manifest: &Manifest, model: &Model, tree: WrittenTree) -> Option<Refused> {
    let table = manifest.changelog()?;
    let path = model.changelog_crates().assembled(manifest)?;
    // Ask this before `unreadable`, which holds a directory too. The next refusal would call it a
    // file without our header.
    if tree.directories.contains(path) {
        return Some(Refused {
            why: format!(
                "{}: a directory stands at the assembled changelog's path. Nothing was written.",
                slashed(path)
            ),
            repair: DIRECTORY_REPAIR.to_string(),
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
            repair: HAND_WRITTEN_REPAIR.to_string(),
        });
    }
    // The assembled file would leave out every entry of such a crate. Every kind of trouble counts,
    // also a listed Component whose `Cargo.toml` is missing or declares no package.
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
            repair: format!("{}, and run again", trouble.repair()),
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
                repair: format!("{KEPT_OUT_CHANGELOG_REPAIR}, and run again"),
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
                    PREAMBLE_REPAIR.to_string(),
                ),
                Omitted::Unread(line) => (
                    format!(
                        "{rel}:{line}: the line is no entry, no version heading and no \
                         continuation of an entry, and the assembled changelog would omit it. \
                         Nothing was written."
                    ),
                    format!("{}, and run again", Unread::REPAIR),
                ),
                Omitted::Entry(line, cause) => {
                    let (what, repair) = cause.texts();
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// A project of two changelog crates, `a` and `b`, with the texts `logs` below a sound
    /// preamble. The category `W` is restricted to `b`, and `0.1.0` is unclassed.
    fn project(logs: [&str; 2]) -> (Manifest, Model) {
        project_with(logs, "", None)
    }

    /// The same, with `skip_files` as the `[walk] skip-files` list, and `c_cargo` as the
    /// `Cargo.toml` of the third Component, `c`, if there is one.
    fn project_with(logs: [&str; 2], skip_files: &str, c_cargo: Option<&str>) -> (Manifest, Model) {
        project_under(logs, skip_files, c_cargo, "\"b\"")
    }

    /// The same, with `W` admitted for the Components of `w_row`.
    fn project_under(
        logs: [&str; 2],
        skip_files: &str,
        c_cargo: Option<&str>,
        w_row: &str,
    ) -> (Manifest, Model) {
        let manifest = Manifest::parse(
            Path::new("/nowhere"),
            &format!(
                "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = [\"a\", \"b\", \"c\"]\n\n\
                 [walk]\nskip-dirs = []\nskip-files = [{skip_files}]\n\n[changelog]\ncategories = [\"A\", \"W\"]\n\
                 unclassed = [\"0.1.0\"]\n\n[changelog.category-components]\nW = [{w_row}]\n"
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
        refused_under("\"b\"", logs, unreadable)
    }

    /// The refusal over `logs`, with `W` admitted for the Components of `w_row`.
    fn refused_under(w_row: &str, logs: [&str; 2], unreadable: &[&str]) -> Option<Refused> {
        let (manifest, model) = project_under(logs, "", None, w_row);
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

    /// A byte-order mark does not turn a generated file into one the project wrote. Any other text
    /// before the header does, even a space.
    #[test]
    fn a_byte_order_mark_before_the_generated_header_is_not_hand_written() {
        let generated = format!("{GENERATED_HEADER} `klarch generate`\n");
        assert!(!hand_written(&generated));
        assert!(!hand_written(&format!("\u{feff}{generated}")));
        assert!(hand_written(&format!(" {generated}")));
    }

    /// Bytes that are not text cannot open with our header, so the file belongs to the project.
    #[test]
    fn a_file_that_is_not_text_at_the_assembled_path_is_refused() {
        assert_eq!(refused([CLEAN, CLEAN], &[]), None);
        let refused = refused([CLEAN, CLEAN], &["CHANGELOG.md"]).expect("a refusal");
        assert_eq!(refused.repair, HAND_WRITTEN_REPAIR);
    }

    /// An entry without a tag has a place in an unclassed version, so it must not stop a writer.
    #[test]
    fn an_untagged_entry_of_an_unclassed_version_is_no_refusal() {
        let log = "## Next release\n\n- A, patch: a fix\n\n## 0.1.0\n\n- the first release\n";
        assert_eq!(refused([log, log], &[]), None);
    }

    /// The statement without its `<file>:<line>: ` prefix, and the repair.
    fn told(refused: Option<Refused>, prefix: &str) -> (String, String) {
        let refused = refused.expect("a refusal");
        let why = refused
            .why
            .strip_prefix(prefix)
            .unwrap_or_else(|| panic!("{prefix}: {}", refused.why));
        (why.to_string(), refused.repair)
    }

    /// The end of every refusal over a line the assembled file would omit.
    const OMITS: &str = ", and the assembled changelog would omit it. Nothing was written.";

    /// The refusal names every Component the category admits, so that the author can choose where
    /// to move the entry.
    #[test]
    fn an_entry_of_a_category_its_crate_is_not_admitted_to_is_refused() {
        let restricted = "## Next release\n\n- W, patch: a workflow change\n";
        assert_eq!(refused([CLEAN, restricted], &[]), None);
        assert_eq!(
            told(
                refused_under("\"b\", \"c\"", [restricted, CLEAN], &[]),
                "a/CHANGELOG.md:11: "
            ),
            (
                format!(
                    "the category `W` is restricted to `b`, `c` by \
                     [changelog.category-components], and this is the changelog of `a`{OMITS}"
                ),
                "move the entry to the changelog of a Component its category admits, or add this \
                 Component to the category's row"
                    .to_string(),
            )
        );
    }

    /// An empty list of Components would tell the author nothing. Moving the entry would not help
    /// either, so the repair is to widen the row.
    #[test]
    fn an_entry_of_a_category_its_row_admits_for_no_component_is_refused_so() {
        let restricted = "## Next release\n\n- W, patch: a workflow change\n";
        assert_eq!(
            told(
                refused_under("", [restricted, CLEAN], &[]),
                "a/CHANGELOG.md:11: "
            ),
            (
                format!(
                    "the category `W` is admitted for no Component by \
                     [changelog.category-components], and this is the changelog of `a`{OMITS}"
                ),
                "add this Component to the category's row".to_string(),
            )
        );
    }

    /// Each cause has a statement and a repair of its own. The entry without a tag names its
    /// version, `Next release` included.
    #[test]
    fn an_omitted_entry_is_refused_with_the_statement_and_the_repair_of_its_case() {
        let undeclared = "## Next release\n\n- X, patch: a change\n";
        assert_eq!(
            told(refused([undeclared, CLEAN], &[]), "a/CHANGELOG.md:11: "),
            (
                format!("`X` is no category [changelog] categories declares{OMITS}"),
                "tag the entry with a declared category, A, W, or declare it in [changelog] \
                 categories"
                    .to_string(),
            )
        );
        let untagged_repair = "open it `- <category>, <class>: `, a declared category and one of \
                               patch, minor and major";
        let untagged = "## Next release\n\n- A, patch: a fix\n\n## 0.2.0\n\n- a change\n";
        assert_eq!(
            told(refused([CLEAN, untagged], &[]), "b/CHANGELOG.md:15: "),
            (
                format!(
                    "the entry carries no category and no class, and `0.2.0` is no version \
                     [changelog] unclassed lists{OMITS}"
                ),
                untagged_repair.to_string(),
            )
        );
        let untagged_next = "## Next release\n\n- a change\n";
        assert_eq!(
            told(refused([CLEAN, untagged_next], &[]), "b/CHANGELOG.md:11: "),
            (
                format!(
                    "the entry carries no category and no class, and `Next release` is no \
                     version [changelog] unclassed lists{OMITS}"
                ),
                untagged_repair.to_string(),
            )
        );
    }

    /// The refusal states the repair itself, because `generate` runs no check it could refer to.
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
        assert_eq!(
            refused.repair,
            "repair the `Cargo.toml` as the reason says, and run again"
        );
    }

    /// The refusal names the row to change. A `CHANGELOG.md` the tree does not hold has no entries
    /// to lose.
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
        assert_eq!(
            refused.repair,
            "remove the row, or narrow it so it no longer covers the file: a crate's changelog is \
             read for its structure, and run again"
        );
    }

    /// The repair lists every form the line could take, because `generate` runs no check it could
    /// refer to.
    #[test]
    fn an_unread_line_is_refused_with_the_repair_of_such_a_line() {
        let stray = "## Next release\n\n- A, patch: a fix\n\nstray text no entry holds\n";
        let refused = refused([stray, CLEAN], &[]).expect("a refusal");
        assert!(
            refused
                .why
                .starts_with("a/CHANGELOG.md:13: the line is no entry"),
            "{}",
            refused.why
        );
        assert_eq!(
            refused.repair,
            "write it as an entry, `- <category>, <class>: <text>`, indent it under the entry it \
             continues, write it as a version heading, `## Next release` or \
             `## <major>.<minor>.<patch>` with no leading zero, no pre-release and no build \
             metadata, or remove it; an entry's category is its first tag, so a crate's changelog \
             holds no subsection heading, and run again"
        );
    }

    /// The path is among the unreadable ones too, as it is when a command reads the tree.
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
