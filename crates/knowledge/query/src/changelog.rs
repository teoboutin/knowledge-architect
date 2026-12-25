//! `changelog`: what changed in a project's dependencies over a range of versions, read from the
//! sources that Cargo fetched. See `design-area@query@upgrades`.
//!
//! [`changelog`] runs Cargo, reads the files and prints. The rest works on values, and is tested
//! without a Cargo project.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::cargo_reader::{run_metadata, MetadataPackage};
use crate::model::changelog::{
    assembled_body_by_table, parse, read_preamble, unplaced, Changelog, Heading, Version,
    CHANGELOG_FILE,
};
use crate::model::declared::ChangelogTable;
use crate::output::outln;
use crate::Manifest;

/// The versions to print: those above `from` and, if `to` is given, up to `to` included.
///
/// `Next release` is in no range, since nobody can depend on it yet. One range applies to every
/// package read, which assumes that they share their version numbers. See
/// `design@query@changelog-range-excludes-the-old-pin`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VersionRange {
    from: Version,
    to: Option<Version>,
}

impl VersionRange {
    /// The versions above `from`, up to `to` included if it is given.
    ///
    /// # Errors
    ///
    /// `to` is not above `from`. The empty result would read as an upgrade that needs no work.
    pub fn new(from: Version, to: Option<Version>) -> Result<VersionRange, String> {
        match to {
            Some(to) if to <= from => Err(format!(
                "the range's end {to} is not above its start {from}, so it holds no version"
            )),
            _ => Ok(VersionRange { from, to }),
        }
    }

    /// The start, which is excluded.
    pub fn from(&self) -> Version {
        self.from
    }

    /// The end, which is included, if there is one.
    pub fn to(&self) -> Option<Version> {
        self.to
    }

    /// Whether the range holds the section under `heading`.
    pub fn contains(&self, heading: Heading) -> bool {
        match heading {
            Heading::NextRelease => false,
            Heading::Version(v) => v > self.from && self.to.is_none_or(|to| v <= to),
        }
    }
}

/// What to read and print with [`changelog`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangelogRequest {
    /// The package whose entries come first under each heading.
    pub package: String,
    /// The versions to print.
    pub range: VersionRange,
    /// Further packages to read. If empty, `package` brings every package with its `repository`.
    pub packages: Vec<String>,
}

/// Print what changed in the packages a project depends on, over a range of versions.
///
/// If you have just edited the required version, run `cargo fetch` first. `cargo metadata` runs
/// here with `--locked` and `--offline`, so it changes nothing in the project, uses no network, and
/// fails while Cargo.lock is out of date. See
/// `design@query@changelog-runs-cargo-locked-and-offline`.
///
/// Cargo resolves the graph of the Cargo.toml at the root of the project. A package in a
/// subdirectory that this graph does not hold is not found. See
/// `design@query@changelog-reads-the-root-s-graph`.
///
/// If `request.packages` is empty, this reads every package of the graph whose `repository` is
/// spelled like that of `request.package`, or that package alone if it has none. Otherwise it reads
/// `request.package` and those. The project's own packages belong to the graph too. Where it holds
/// several versions of a package, the newest is read. See
/// `design@query@changelog-selects-by-repository`.
///
/// Entries are grouped by version, then category, then package. Listed below them is what could not
/// be read, wherever it stands, and each entry of the range without a valid category. Each comes
/// with its file and, if the file was read, its line. See
/// `design@query@changelog-reports-what-it-cannot-print`. The printed text may change in any
/// release.
///
/// Exits 0 if nothing is listed below, even if no entry is in the range, and 1 otherwise.
///
/// # Errors
///
/// Nothing was printed. `klarch` prints the message and exits 2.
///
/// - The root holds no Cargo.toml, or its path is not UTF-8.
/// - Cargo failed. The message holds Cargo's own and advises `cargo fetch`.
/// - The graph does not hold a package that the request names.
pub fn changelog(manifest: &Manifest, request: &ChangelogRequest) -> Result<ExitCode, String> {
    let root = manifest.root();
    let cargo_toml = root.join("Cargo.toml");
    if !cargo_toml.is_file() {
        return Err(format!(
            "the project holds no Cargo project at its root, {}: `changelog` reads the dependency \
             graph `cargo metadata` resolves from the root's Cargo.toml",
            root.display()
        ));
    }
    let cargo_toml = cargo_toml
        .to_str()
        .ok_or_else(|| format!("the path {} is not UTF-8", cargo_toml.display()))?;
    // Keep both. `--offline` alone can write Cargo.lock, and `--locked` alone can download.
    let flags = ["--manifest-path", cargo_toml, "--locked", "--offline"];
    let metadata = run_metadata(root, &flags).map_err(|e| {
        format!(
            "{e}\n       where the pin was just edited, run `cargo fetch` first, which \
             fetches the new version and updates the lock file, then run this command again"
        )
    })?;
    let selected = select(&metadata.packages, &request.package, &request.packages)?;
    let read: Vec<Read> = selected
        .iter()
        .map(|package| {
            let file = package
                .manifest_path
                .parent()
                .unwrap_or(Path::new(""))
                .join(CHANGELOG_FILE);
            let text = std::fs::read_to_string(&file).map_err(|e| e.to_string());
            Read {
                package: package.name.clone(),
                file,
                text,
            }
        })
        .collect();
    let (text, code) = output(&assemble(&request.range, &read));
    outln!("{text}");
    Ok(ExitCode::from(code))
}

/// The text to print, without a final line break, and the exit code.
fn output(assembled: &Assembled) -> (String, u8) {
    // The layout puts a blank line above each version, the first included.
    let body = assembled.body.strip_prefix('\n').unwrap_or(&assembled.body);
    let body = body.trim_end_matches('\n');
    let nothing_listed = assembled.unheld.is_empty();
    // Only an empty range with nothing listed means that the upgrade needs no work. So `assemble`
    // must list each file and line it could not read, since these may hide entries.
    let mut text = match (body.is_empty(), nothing_listed) {
        (false, _) => body.to_string(),
        (true, true) => "No entry of the selected changelogs is in the range.".to_string(),
        (true, false) => {
            "Nothing of the range is printed; what the layout cannot hold is listed below."
                .to_string()
        }
    };
    if nothing_listed {
        return (text, 0);
    }
    text.push_str("\n\nNot printed, since the layout has no place for it:");
    for line in &assembled.unheld {
        text.push('\n');
        text.push_str(line);
    }
    (text, 1)
}

/// The packages to read, each once in its newest version. The named one comes first and the others
/// follow by name.
fn select<'m>(
    packages: &'m [MetadataPackage],
    named: &str,
    extra: &[String],
) -> Result<Vec<&'m MetadataPackage>, String> {
    // The newest file also holds the sections of earlier versions. A pre-release ranks below every
    // release, since no heading of a changelog can name one.
    let mut newest: BTreeMap<&str, &MetadataPackage> = BTreeMap::new();
    for package in packages {
        let rank = |p: &MetadataPackage| Version::parse(&p.version);
        match newest.get(package.name.as_str()) {
            Some(held) if rank(held) >= rank(package) => {}
            _ => {
                newest.insert(&package.name, package);
            }
        }
    }
    let absent = |name: &str| {
        format!(
            "`{name}` is no package of the project's resolved dependency graph: name a package \
             that `cargo metadata` lists in the project, as its `Cargo.toml` depends on it"
        )
    };
    // No published file states the order in which the publisher lists its crates. See
    // `design@query@changelog-places-each-crate-by-its-own-preamble`.
    let first = *newest.get(named).ok_or_else(|| absent(named))?;
    let mut out = vec![first];
    let mut take = |package: &'m MetadataPackage| {
        if !out.iter().any(|p| p.name == package.name) {
            out.push(package);
        }
    };
    if !extra.is_empty() {
        let mut names: Vec<&str> = extra.iter().map(String::as_str).collect();
        names.sort_unstable();
        for name in names {
            take(newest.get(name).ok_or_else(|| absent(name))?);
        }
    } else if let Some(repository) = &first.repository {
        // The map iterates by package name, which is the order of the output.
        for package in newest.values() {
            if package.repository.as_ref() == Some(repository) {
                take(package);
            }
        }
    }
    Ok(out)
}

/// One selected package's changelog, as read from the disk.
struct Read {
    package: String,
    file: PathBuf,
    /// Or why the file could not be read.
    text: Result<String, String>,
}

/// What [`assemble`] could arrange, and what it could not.
struct Assembled {
    /// An assembled changelog without its header.
    body: String,
    /// One line per file, line or entry, in the order of the crates and then of the file.
    unheld: Vec<String>,
}

/// Arrange the entries of the range and list what has no place.
///
/// Every entry read from the range must end up in one of the two. It does because
/// `assembled_body_by_table` and `unplaced` apply one rule to the same table, the one in the
/// crate's own opening lines. With a merged table, an entry misfiled in one crate would pass
/// because another crate has that category.
///
/// Unread lines are listed even outside the range. One can be a damaged version heading, whose
/// entries then seem to belong to the section above. See
/// `design@query@changelog-reports-what-it-cannot-print`.
fn assemble(range: &VersionRange, crates: &[Read]) -> Assembled {
    // One list per crate keeps the lines in the order of the crates, although two loops add to
    // them.
    let mut unheld: Vec<Vec<String>> = vec![Vec::new(); crates.len()];
    let mut read_logs: Vec<(usize, ChangelogTable, Changelog)> = Vec::new();
    for (i, read) in crates.iter().enumerate() {
        let file = read.file.display();
        let text = match &read.text {
            Ok(text) => text,
            Err(why) => {
                unheld[i].push(format!("{file}: cannot be read: {why}"));
                continue;
            }
        };
        // `parse` ends a line at a line feed alone. It could take such a file for one long opening
        // and lose its entries without a word.
        if text.replace("\r\n", "").contains('\r') {
            unheld[i].push(format!(
                "{file}: not read: it holds a carriage return that no line feed follows, and a \
                 line ends at a line feed alone"
            ));
            continue;
        }
        let log = parse(text);
        let preamble = read_preamble(&log.preamble);
        for line in preamble.unread {
            unheld[i].push(format!(
                "{file}:{line}: a line of the preamble of no shape the read takes"
            ));
        }
        read_logs.push((i, preamble.table, log));
    }
    // `assembled_body_by_table` drops the entries of a category missing here, and `unplaced` does
    // not list them. So take every category of every crate. In the order of first appearance, those
    // of the package the caller named come first.
    let mut categories: Vec<String> = Vec::new();
    for (_, table, _) in &read_logs {
        for category in table.categories() {
            if !categories.contains(category) {
                categories.push(category.clone());
            }
        }
    }
    let mut ranged: Vec<(&str, ChangelogTable, Changelog)> = Vec::new();
    for (i, table, log) in read_logs {
        let read = &crates[i];
        let (package, file) = (read.package.as_str(), read.file.display());
        let mut lines: Vec<(u32, String)> = log
            .unread
            .iter()
            .map(|unread| {
                (
                    unread.line,
                    format!("{file}:{}: a line the parse could not read", unread.line),
                )
            })
            .collect();
        let sections: Vec<_> = log
            .sections
            .into_iter()
            .filter(|s| range.contains(s.heading))
            .collect();
        for section in &sections {
            for line in unplaced(&table, package, section) {
                lines.push((
                    line,
                    format!(
                        "{file}:{line}: an entry with no category its preamble lists, or with no \
                         tag in a classed version"
                    ),
                ));
            }
        }
        lines.sort_by_key(|(line, _)| *line);
        unheld[i].extend(lines.into_iter().map(|(_, text)| text));
        ranged.push((
            package,
            table,
            Changelog {
                sections,
                ..Changelog::default()
            },
        ));
    }
    // A single crate gets this layout too, although
    // `design@model@assembled-changelog-from-two-crates` starts at two. The package name stands in
    // for the component, which the package does not state and which no table read from a preamble
    // restricts.
    let crates: Vec<(&str, &str, &ChangelogTable, &Changelog)> =
        ranged.iter().map(|(p, t, l)| (*p, *p, t, l)).collect();
    Assembled {
        body: assembled_body_by_table(&categories, &crates),
        unheld: unheld.concat(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(text: &str) -> Version {
        Version::parse(text).expect("a version")
    }

    fn package(name: &str, version: &str, repository: Option<&str>) -> MetadataPackage {
        MetadataPackage {
            name: name.to_string(),
            version: version.to_string(),
            manifest_path: PathBuf::from(format!("/registry/{name}-{version}/Cargo.toml")),
            repository: repository.map(str::to_string),
        }
    }

    const R: Option<&str> = Some("https://example.org/ka");

    fn graph() -> Vec<MetadataPackage> {
        vec![
            package("consumer", "0.1.0", None),
            package("ka-mutate", "0.2.0", R),
            package("knowledge-architect", "0.2.0", R),
            package("other", "1.0.0", Some("https://example.org/other")),
            package("ka-gates", "0.2.0", R),
            package("knowledge-architect", "0.1.0", R),
            package("lone", "0.3.0", None),
        ]
    }

    fn names(selected: &[&MetadataPackage]) -> Vec<String> {
        selected
            .iter()
            .map(|p| format!("{}@{}", p.name, p.version))
            .collect()
    }

    /// The migrations of a package left out here are missed by whoever upgrades. The graph is out
    /// of order and holds `knowledge-architect` twice.
    #[test]
    fn the_selection_is_the_repository_s_packages_or_the_named_set() {
        let graph = graph();
        let by_repository = select(&graph, "knowledge-architect", &[]).unwrap();
        assert_eq!(
            names(&by_repository),
            [
                "knowledge-architect@0.2.0",
                "ka-gates@0.2.0",
                "ka-mutate@0.2.0"
            ]
        );
        assert_eq!(names(&select(&graph, "lone", &[]).unwrap()), ["lone@0.3.0"]);
        let named = select(
            &graph,
            "lone",
            &["other".to_string(), "consumer".to_string()],
        )
        .unwrap();
        assert_eq!(
            names(&named),
            ["lone@0.3.0", "consumer@0.1.0", "other@1.0.0"]
        );
        let named = select(
            &graph,
            "knowledge-architect",
            &["ka-gates".to_string(), "knowledge-architect".to_string()],
        )
        .unwrap();
        assert_eq!(
            names(&named),
            ["knowledge-architect@0.2.0", "ka-gates@0.2.0"]
        );
        for (named, extra) in [("absent", vec![]), ("lone", vec!["absent".to_string()])] {
            let refusal = select(&graph, named, &extra).expect_err("refused");
            assert!(refusal.contains("`absent` is no package"), "{refusal}");
        }
    }

    /// `0.10.0` sorts before `0.9.0` as text, and the graph can list either first. A pre-release
    /// ranks last, even with higher numbers.
    #[test]
    fn a_package_at_several_versions_is_read_in_its_newest() {
        for order in [["0.10.0", "0.9.0"], ["0.9.0", "0.10.0"]] {
            let graph: Vec<_> = order.iter().map(|v| package("p", v, None)).collect();
            assert_eq!(names(&select(&graph, "p", &[]).unwrap()), ["p@0.10.0"]);
        }
        let graph = vec![
            package("p", "1.0.0-rc.1", None),
            package("p", "0.9.0", None),
        ];
        assert_eq!(names(&select(&graph, "p", &[]).unwrap()), ["p@0.9.0"]);
    }

    /// The start is excluded, since the project has already dealt with the changes of that version.
    #[test]
    fn the_range_is_open_below_and_closed_above() {
        let range = VersionRange::new(v("0.1.0"), Some(v("0.3.0"))).unwrap();
        let held = |r: &VersionRange, t: &str| r.contains(Heading::Version(v(t)));
        assert!(!held(&range, "0.1.0"));
        assert!(held(&range, "0.2.0"));
        assert!(held(&range, "0.3.0"));
        assert!(!held(&range, "0.3.1"));
        assert!(!range.contains(Heading::NextRelease));
        let open = VersionRange::new(v("0.1.0"), None).unwrap();
        assert!(held(&open, "9.0.0"));
        assert!(!held(&open, "0.1.0"));
        assert!(!open.contains(Heading::NextRelease));
        for to in ["0.1.0", "0.0.9"] {
            assert!(VersionRange::new(v("0.1.0"), Some(v(to))).is_err(), "{to}");
        }
    }

    fn preamble(package: &str) -> String {
        format!(
            "# Changelog of {package}\n\nThis file holds the entries of this crate only.\n\n\
             Categories, in order: Migration, New features."
        )
    }

    fn read(package: &str, body: &str) -> Read {
        Read {
            package: package.to_string(),
            file: PathBuf::from(format!("/r/{package}/CHANGELOG.md")),
            text: Ok(format!("{}\n\n{body}", preamble(package))),
        }
    }

    /// Entries outside the range would send somebody to do work that the upgrade does not need.
    #[test]
    fn the_layout_holds_the_range_s_sections_alone() {
        let a = read(
            "a",
            "## Next release\n\n- Migration, major: not yet.\n\n## 0.3.0\n\n- Migration, minor: a three.\n\n\
             ## 0.2.0\n\n- New features, minor: a two.\n\n## 0.1.0\n\n- Migration, minor: a one.\n",
        );
        let b = read(
            "b",
            "## Next release\n\n## 0.3.0\n\n- Migration, patch: b three.\n",
        );
        let range = VersionRange::new(v("0.1.0"), Some(v("0.3.0"))).unwrap();
        let Assembled { body, unheld, .. } = assemble(&range, &[a, b]);
        assert_eq!(
            body,
            "\n## 0.3.0\n\n### Migration\n\n#### a\n\n- minor: a three.\n\n#### b\n\n- patch: b three.\n\
             \n## 0.2.0\n\n### New features\n\n#### a\n\n- minor: a two.\n"
        );
        assert_eq!(unheld, Vec::<String>::new());
    }

    /// An entry or a line that vanishes here is a change that nobody hears of. The stray line below
    /// the range is listed too, since it could be a damaged version heading. The misfiled entry
    /// below the range is not.
    #[test]
    fn what_the_layout_cannot_hold_is_reported() {
        let mut a = read(
            "a",
            "## 0.3.0\n\n- Migration, minor: kept.\n- Workflow, patch: no such category.\nstray text\n\n\
             ## 0.1.0\n\nstray text below the range\n- Workflow, patch: below the range.\n",
        );
        if let Ok(text) = &mut a.text {
            *text = text.replace("only.\n", "only.\nA line of no shape.\n");
        }
        let missing = Read {
            package: "m".to_string(),
            file: PathBuf::from("/r/m/CHANGELOG.md"),
            text: Err("No such file or directory (os error 2)".to_string()),
        };
        let range = VersionRange::new(v("0.1.0"), None).unwrap();
        let Assembled { body, unheld, .. } = assemble(&range, &[a, missing]);
        assert_eq!(
            body,
            "\n## 0.3.0\n\n### Migration\n\n#### a\n\n- minor: kept.\n"
        );
        assert_eq!(
            unheld,
            [
                "/r/a/CHANGELOG.md:4: a line of the preamble of no shape the read takes",
                "/r/a/CHANGELOG.md:11: an entry with no category its preamble lists, or with no \
                 tag in a classed version",
                "/r/a/CHANGELOG.md:12: a line the parse could not read",
                "/r/a/CHANGELOG.md:16: a line the parse could not read",
                "/r/m/CHANGELOG.md: cannot be read: No such file or directory (os error 2)",
            ]
        );
    }

    /// The date keeps `0.3.0` from being read as a version, so its entry falls under `0.4.0`,
    /// outside the range. The unread line is the only sign of it.
    #[test]
    fn a_misspelled_version_heading_under_a_bounded_range_is_reported() {
        let a = read(
            "a",
            "## 0.4.0\n\n- Migration, minor: a four.\n\n## 0.3.0 (2026-01-01)\n\n\
             - Migration, major: a three.\n\n## 0.2.0\n\n- Migration, minor: a two.\n",
        );
        let range = VersionRange::new(v("0.2.0"), Some(v("0.3.0"))).unwrap();
        let Assembled { body, unheld, .. } = assemble(&range, &[a]);
        assert_eq!(body, "");
        assert_eq!(
            unheld,
            ["/r/a/CHANGELOG.md:11: a line the parse could not read"]
        );
    }

    /// `b` files an entry under a category that only `a` has, and only `a` lists `0.2.0` as a
    /// version without categories. With one table for both, either the misfiled entry would be
    /// printed or `b` would lose its category.
    #[test]
    fn each_crate_is_placed_by_its_own_preamble() {
        let b = Read {
            package: "b".to_string(),
            file: PathBuf::from("/r/b/CHANGELOG.md"),
            text: Ok("# Changelog of b\n\nCategories, in order: Breaking.\n\n\
                      ## 0.2.0\n\n- Breaking, major: b breaks.\n- Migration, minor: b lists no Migration.\n"
                .to_string()),
        };
        let a = Read {
            package: "a".to_string(),
            file: PathBuf::from("/r/a/CHANGELOG.md"),
            text: Ok("# Changelog of a\n\nCategories, in order: Migration.\n\n\
                      Versions with no category and no class: 0.2.0.\n\n## 0.2.0\n\n- a unclassed\n"
                .to_string()),
        };
        let range = VersionRange::new(v("0.1.0"), None).unwrap();
        let Assembled { body, unheld, .. } = assemble(&range, &[b, a]);
        assert_eq!(
            body,
            "\n## 0.2.0\n\n#### a\n\n- a unclassed\n\n### Breaking\n\n#### b\n\n- major: b breaks.\n"
        );
        assert_eq!(
            unheld,
            ["/r/b/CHANGELOG.md:8: an entry with no category its preamble lists, or with no tag in a \
              classed version"]
        );
    }

    /// If nothing is printed, a reader has to know whether there is nothing to do or whether
    /// something could not be read.
    #[test]
    fn the_output_is_the_layout_then_what_it_cannot_hold() {
        let made = |body: &str, unheld: &[&str]| Assembled {
            body: body.to_string(),
            unheld: unheld.iter().map(|l| l.to_string()).collect(),
        };
        let body = "\n## 0.2.0\n\n#### a\n\n- one\n";
        assert_eq!(
            output(&made(body, &[])),
            ("## 0.2.0\n\n#### a\n\n- one".to_string(), 0)
        );
        assert_eq!(
            output(&made("", &[])),
            (
                "No entry of the selected changelogs is in the range.".to_string(),
                0
            )
        );
        assert_eq!(
            output(&made("", &["/r/a:9: x"])),
            (
                "Nothing of the range is printed; what the layout cannot hold is listed below.\n\n\
                 Not printed, since the layout has no place for it:\n/r/a:9: x"
                    .to_string(),
                1
            )
        );
        // The file that was not read may hold entries of the range.
        assert_eq!(
            output(&made("", &["/r/a: not read"])),
            (
                "Nothing of the range is printed; what the layout cannot hold is listed below.\n\n\
                 Not printed, since the layout has no place for it:\n/r/a: not read"
                    .to_string(),
                1
            )
        );
        assert_eq!(
            output(&made(body, &["/r/a:3: x", "/r/b: y"])),
            (
                "## 0.2.0\n\n#### a\n\n- one\n\nNot printed, since the layout has no place for \
                 it:\n/r/a:3: x\n/r/b: y"
                    .to_string(),
                1
            )
        );
    }

    /// The two crates list their shared categories in opposite orders, and `b` has one more. The
    /// order of `a` wins, and the category that only `b` has comes last.
    #[test]
    fn the_categories_are_the_union_in_the_order_of_first_appearance() {
        let crate_of = |package: &str, categories: &str, body: &str| Read {
            package: package.to_string(),
            file: PathBuf::from(format!("/r/{package}/CHANGELOG.md")),
            text: Ok(format!(
                "# Changelog of {package}\n\nCategories, in order: {categories}.\n\n{body}"
            )),
        };
        let a = crate_of(
            "a",
            "Migration, New features",
            "## 0.2.0\n\n- New features, minor: a adds.\n- Migration, minor: a moves.\n",
        );
        let b = crate_of(
            "b",
            "Workflow, New features, Migration",
            "## 0.2.0\n\n- Workflow, patch: b works.\n- Migration, patch: b moves.\n",
        );
        let range = VersionRange::new(v("0.1.0"), None).unwrap();
        let assembled = assemble(&range, &[a, b]);
        assert_eq!(
            assembled.body,
            "\n## 0.2.0\n\n### Migration\n\n#### a\n\n- minor: a moves.\n\n#### b\n\n- patch: b moves.\n\
             \n### New features\n\n#### a\n\n- minor: a adds.\n\n### Workflow\n\n#### b\n\n- patch: b works.\n"
        );
        assert_eq!(assembled.unheld, Vec::<String>::new());
    }

    /// The parser ends lines at line feeds, so entries of the first file would vanish without a
    /// word. The third file has a single stray carriage return. CRLF line endings are ordinary and
    /// read.
    #[test]
    fn a_lone_carriage_return_is_reported_and_the_file_not_read() {
        let lone = Read {
            package: "a".to_string(),
            file: PathBuf::from("/r/a/CHANGELOG.md"),
            text: Ok("# Changelog of a\r\rCategories, in order: Migration.\r\r\
                      ## 0.2.0\r\r- Migration, major: a two.\r"
                .to_string()),
        };
        let crlf = Read {
            package: "b".to_string(),
            file: PathBuf::from("/r/b/CHANGELOG.md"),
            text: Ok(
                "# Changelog of b\r\n\r\nCategories, in order: Migration.\r\n\r\n\
                      ## 0.2.0\r\n\r\n- Migration, major: b two.\r\n"
                    .to_string(),
            ),
        };
        let inside = Read {
            package: "c".to_string(),
            file: PathBuf::from("/r/c/CHANGELOG.md"),
            text: Ok("# Changelog of c\n\nCategories, in order: Migration.\n\n\
                      ## 0.2.0\n\n- Migration, major: c two.\rmore\n"
                .to_string()),
        };
        let range = VersionRange::new(v("0.1.0"), None).unwrap();
        let assembled = assemble(&range, &[lone, crlf, inside]);
        assert_eq!(
            assembled.body,
            "\n## 0.2.0\n\n### Migration\n\n#### b\n\n- major: b two.\n"
        );
        assert_eq!(
            assembled.unheld,
            [
                "/r/a/CHANGELOG.md: not read: it holds a carriage return that no line feed \
                 follows, and a line ends at a line feed alone",
                "/r/c/CHANGELOG.md: not read: it holds a carriage return that no line feed \
                 follows, and a line ends at a line feed alone"
            ]
        );
    }
}
