//! The writers' refusal: whether `generate`, `generate --staged` and `check --fix` may write the
//! assembled changelog over the tree each writes.
//!
//! A module of its own, not `super::render`: its reference is what a writer may lose,
//! `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote` and
//! `design@check@fixes-after-a-full-check`, where the layout's is the assembled file's heads. What
//! the assembled file omits, and why it has no place for an entry, is `super::render`'s rule,
//! read here through `omitted`, so the refusal and the layout cannot disagree on either.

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
    /// The repair: for an entry the assembled file has no place for, the text of its cause,
    /// which can name the manifest's categories.
    pub repair: String,
}

/// The repair of a hand-written file at the assembled file's path.
const HAND_WRITTEN_REPAIR: &str = "move the file away, or set `[changelog] assembled` to another \
     path, and run again; a file without the generated header is not this tool's to replace";

/// The repair of a line of a crate's preamble that the preamble the manifest determines lacks.
const PREAMBLE_REPAIR: &str =
    "move the line below its version heading, as an entry, or remove it, \
     so the lines above the first version heading are those the changelog check gives, and run \
     again; a misspelled version heading leaves every line below it above the first one";

/// The repair of a directory at the assembled file's path, which no writer replaces.
const DIRECTORY_REPAIR: &str = "move out what the directory holds, then remove it, and run again";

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

/// Whether a writer of the generated files, `generate`, `generate --staged` or `check --fix`, may write
/// the assembled file of the tree it writes, or why not, per
/// `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`,
/// `design@check@fixes-after-a-full-check` and `design@model@assembled-file-not-overwritten`: one
/// function, so the three refuse alike.
///
/// It refuses where a directory stands at the path, in that tree, and where a file there is
/// [`hand_written`] or not text; where the changelog checks cannot read a changelog crate's file:
/// a `Cargo.toml` that [`Crates::trouble`](super::Crates::trouble) names, or a `CHANGELOG.md` that
/// the tree holds and a `[walk]` row keeps out; and where a changelog holds a line the
/// assembled file would omit: a line of its preamble that the preamble the manifest determines
/// lacks, an unread line, or an entry it has no place for: one with no tag in a version
/// `[changelog] unclassed` does not list, one whose category `[changelog] categories` does not
/// declare, or one whose category `[changelog.category-components]` does not admit for its
/// crate, each stated with its repair as the `changelog` check states it, by
/// [`NoPlace::texts`](super::NoPlace::texts). A preamble that lacks a line of the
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

// The doc comments of the tests name Rust items in prose, per
// `issue@model@a-rust-item-named-in-prose-has-no-checked-form`.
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
        project_under(logs, skip_files, c_cargo, "\"b\"")
    }

    /// The same, `w_row` the Components `[changelog.category-components]` admits `W` for.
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

    /// The refusal over `logs`, `W` admitted for the Components of `w_row`.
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

    /// The claim: a file at the assembled path that opens with the generated header after a
    /// byte-order mark is this tool's, and one that holds the header after any other text is not.
    /// Mutation checked: in `hand_written`, `.trim_start_matches('\u{feff}')` removed; caught.
    #[test]
    fn a_byte_order_mark_before_the_generated_header_is_not_hand_written() {
        let generated = format!("{GENERATED_HEADER} `klarch generate`\n");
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

    /// The refusal `refused` is, its statement and its repair, the `<file>:<line>: ` prefix
    /// aside.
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

    /// The claim: an entry of a declared category that `[changelog.category-components]` does not
    /// admit for its crate is refused, naming its line, the Components the category's row admits,
    /// joined by `, `, and the crate's Component, with the repair that moves the entry or widens
    /// the row; in the crate it admits, it is none. Mutations checked, each caught: in
    /// `render::place`, `if !table.admits(&tag.category, component) {` made `if false {`; in
    /// `NoPlace::texts`, `.join(", ")` made `.join(" ")`, which the row of two Components shows;
    /// and the restricted arm's repair, `"move the entry to the changelog of a Component its
    /// category admits, or add this ..."`, made the repair of the empty row's arm.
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

    /// The claim: an entry of a category whose `[changelog.category-components]` row admits no
    /// Component is refused saying so in words, with the one repair that can be done, adding the
    /// crate's Component to the row, and no empty list of Components. Mutation checked: in
    /// `NoPlace::texts`, the guard `} if admitted.is_empty() => (` made `} if false => (`; caught.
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

    /// The claim: an entry the assembled file would omit is refused with the statement and the
    /// repair of its own case: one whose category `[changelog] categories` does not declare is
    /// told so, its repair naming the declared categories, and one with no tag in a classed
    /// version is told that, naming the version, `Next release` included, each with its own
    /// repair, never the statement or the repair of a restricted category. Mutations checked, each
    /// caught: in `render::place`, `if !table.categories().contains(&tag.category) {` made
    /// `if false {`; the untagged entry's `NoPlace::Untagged { section: heading }` made
    /// `NoPlace::Untagged { section: Heading::NextRelease }`; and in `NoPlace::texts`, the declared
    /// categories' `declared.join(", ")` made `String::new()`.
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

    /// The claim: a changelog crate's `Cargo.toml` that the changelog checks cannot read refuses
    /// the writers, since the assembled file would omit that crate's entries, and the refusal
    /// states the repair of that trouble itself, since `index` runs no check. Mutations checked,
    /// each caught: in `refusal`, `if let Some(trouble) = model.changelog_crates().trouble().first()`
    /// made `if let Some(trouble) = None::<&CargoTrouble>`; and in `CargoTrouble::repair`, the
    /// repair of `Unreadable` made that of `Missing`.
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

    /// The claim: a crate's `CHANGELOG.md` that the tree holds and a `[walk]` row keeps out refuses
    /// the writers, naming the row and the repair of the row, and one the tree does not hold is no
    /// refusal, as a missing file omits nothing. Mutations checked, each caught: in `refusal`,
    /// `.filter(|_| tree.present.contains(&rel));` made `.filter(|_| true);`, and the value of
    /// `row`, `crate::walk::keeping_row(&rel, manifest.walk())` with that filter, made
    /// `None::<String>`; and the repair, `format!("{KEPT_OUT_CHANGELOG_REPAIR}, and run again")`,
    /// made `format!("{}, and run again", Unread::REPAIR)`.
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

    /// The claim: a line of a crate's changelog that is no entry, no version heading and no
    /// continuation refuses the writers with the repair of such a line itself, which names each
    /// form the line could take, since `index` runs no check whose finding it could point to.
    /// Mutation checked: in `refusal`, the `Omitted::Unread` arm's repair made
    /// `"run again".to_string()`; caught.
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
