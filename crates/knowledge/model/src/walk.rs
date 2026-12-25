//! Which files are read. Git gives the listing and this module applies the manifest's exclusions,
//! per `design@model@git-supplies-the-walk`. What a line of a file means is decided in `source`.

use std::collections::HashSet;
use std::fmt;
use std::path::{Path, PathBuf};

use crate::manifest::Walk;
use crate::tree::WalkList;

/// Every file whose contents are checked, joined to `root` and sorted by path component.
///
/// `listing` is what Git tracks and what it neither tracks nor ignores, relative to the project. A
/// new document is therefore covered as soon as it exists, and no ignore line removes a tracked
/// one. The manifest's `[walk]` rows, the suffixes the tool cannot parse, the refused names and
/// `generated` are taken out.
///
/// The caller puts into `generated` every path that leaves the walk without a row: generated
/// files, retired listings, material and archived excerpts. Derive it from the
/// declarations, so that a new register cannot bring its material or its listing into the walk.
pub fn live_files(
    root: &Path,
    walk: &Walk,
    listing: &[PathBuf],
    generated: &HashSet<PathBuf>,
) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = listing
        .iter()
        .filter(|rel| {
            !skipped(rel, walk) && is_live(rel, walk) && !generated.contains(*rel) && !refused(rel)
        })
        .map(|rel| root.join(rel))
        .collect();
    // `Path` orders by component, where a/b comes before a-c/d. Sorting the paths as strings would
    // swap them, and the model dump is read in this order.
    out.sort();
    out
}

/// Whether the walk refuses this path for its name alone. [`refusal`] says why.
pub(crate) fn refused(rel: &Path) -> bool {
    refusal(rel).is_some()
}

/// Why the walk refuses this path for its name alone, or `None` when it does not. The grounds are
/// in `design@model@unportable-names-refused`.
///
/// Refused are a line break anywhere, and in any component a character of `<>:"|?*\`, a control
/// character below the space, a trailing space or period, or a Windows device name. Those are
/// `CON`, `PRN`, `AUX`, `NUL`, `COM0` to `COM9` and `LPT0` to `LPT9`, in any case and with anything
/// after a period.
/// Windows also takes the superscript digits `¹²³` there.
///
/// A line break is named first. A name that is not UTF-8 is judged with its invalid bytes
/// replaced.
pub(crate) fn refusal(rel: &Path) -> Option<NameRefusal> {
    let bytes = rel.as_os_str().as_encoded_bytes();
    if bytes.iter().any(|b| *b == b'\n' || *b == b'\r') {
        return Some(NameRefusal::LineBreak);
    }
    let text = String::from_utf8_lossy(bytes);
    for component in text.split('/') {
        if let Some(c) = component.chars().find(|c| (*c as u32) < 0x20) {
            return Some(NameRefusal::ControlCharacter(c));
        }
        if let Some(c) = component.chars().find(|c| "<>:\"|?*\\".contains(*c)) {
            return Some(NameRefusal::Forbidden(c));
        }
        if component.ends_with(' ') || component.ends_with('.') {
            return Some(NameRefusal::TrailingSpaceOrPeriod(component.to_string()));
        }
        if is_device_name(component) {
            return Some(NameRefusal::DeviceName(component.to_string()));
        }
    }
    None
}

/// Why the walk refuses a name.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum NameRefusal {
    /// A line break anywhere in the path.
    LineBreak,
    /// A control character below the space, in one component.
    ControlCharacter(char),
    /// A character of `<>:"|?*\`, in one component.
    Forbidden(char),
    /// A component ending in a space or a period.
    TrailingSpaceOrPeriod(String),
    /// A component Windows reads as a device.
    DeviceName(String),
}

impl NameRefusal {
    /// The reason, as it completes "this file's name".
    pub fn text(&self) -> String {
        match self {
            NameRefusal::LineBreak => "holds a line break".to_string(),
            NameRefusal::ControlCharacter(c) => format!(
                "holds the control character U+{:04X}, which Windows forbids in a name",
                *c as u32
            ),
            NameRefusal::Forbidden(c) => format!("holds `{c}`, which Windows forbids in a name"),
            NameRefusal::TrailingSpaceOrPeriod(component) => format!(
                "has the component `{component}`, and Windows forbids a name ending in a space \
                 or a period"
            ),
            NameRefusal::DeviceName(component) => {
                format!("has the component `{component}`, which Windows reserves as a device name")
            }
        }
    }
}

/// Whether Windows reads this name as a device. Only the part before the first period counts, in
/// any case.
fn is_device_name(component: &str) -> bool {
    let stem = component.split('.').next().unwrap_or_default();
    let upper = stem.to_uppercase();
    if ["CON", "PRN", "AUX", "NUL"].contains(&upper.as_str()) {
        return true;
    }
    let mut chars = upper.chars();
    let head: String = chars.by_ref().take(3).collect();
    let rest: Vec<char> = chars.collect();
    (head == "COM" || head == "LPT")
        && rest.len() == 1
        && (rest[0].is_ascii_digit() || "¹²³".contains(rest[0]))
}

/// Whether a `skip-dirs` or an `exclude` row covers this path. It does not ask `skip-files`.
/// [`keeping_row`] does.
pub fn skipped(rel: &Path, walk: &Walk) -> bool {
    walk.skip_dirs.iter().any(|d| rel.starts_with(d))
        || walk.exclude.iter().any(|e| rel.starts_with(e))
}

/// Whether any row of `[walk]` keeps this path out.
pub(crate) fn kept_out(rel: &Path, walk: &Walk) -> bool {
    keeping_row(rel, walk).is_some()
}

/// The row of `[walk]` that keeps this path out, or `None` where none does.
pub fn keeping_row(rel: &Path, walk: &Walk) -> Option<WalkRow> {
    let row = |list, path: &PathBuf| WalkRow {
        list,
        path: path.clone(),
    };
    if let Some(f) = walk.skip_files.iter().find(|f| *f == rel) {
        return Some(row(WalkList::SkipFiles, f));
    }
    if let Some(d) = walk.skip_dirs.iter().find(|d| rel.starts_with(d)) {
        return Some(row(WalkList::SkipDirs, d));
    }
    walk.exclude
        .iter()
        .find(|e| rel.starts_with(e))
        .map(|e| row(WalkList::Exclude, e))
}

/// A row of `[walk]`. It displays as the list's label and the path in backticks, spelled as
/// [`slashed`](crate::slashed) spells it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct WalkRow {
    /// The list that holds the row.
    pub list: WalkList,
    /// The path the row names, as the manifest declares it.
    pub path: PathBuf,
}

impl fmt::Display for WalkRow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} `{}`",
            self.list.label(),
            crate::finding::slashed(&self.path)
        )
    }
}

/// The suffixes this tool can parse. A new one needs an arm in `source::parse`, or its files are
/// read as empty.
///
/// They are not declared by the project, which could then declare none and pass every check. See
/// `design@model@git-supplies-the-walk`. A file with another suffix goes to the survey, and an
/// extension can judge its text through `Inputs::outside`.
pub(crate) const LIVE_SUFFIXES: [&str; 5] = ["md", "rs", "toml", "yml", "yaml"];

fn is_live(rel: &Path, walk: &Walk) -> bool {
    !walk.skip_files.iter().any(|f| f == rel)
        && rel
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| LIVE_SUFFIXES.contains(&e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::Walk;

    /// The two directory rows cover paths beneath them and not only the directory itself.
    #[test]
    fn the_row_that_keeps_a_path_out_is_named() {
        let walk = Walk {
            skip_files: vec![PathBuf::from("a/Cargo.toml")],
            skip_dirs: vec![PathBuf::from("b")],
            exclude: vec![PathBuf::from("c/d")],
            ..Walk::sample()
        };
        let row = |rel: &str| keeping_row(Path::new(rel), &walk).map(|r| r.to_string());
        assert_eq!(
            row("a/Cargo.toml").as_deref(),
            Some("[walk] skip-files `a/Cargo.toml`")
        );
        assert_eq!(
            row("b/e/Cargo.toml").as_deref(),
            Some("[walk] skip-dirs `b`")
        );
        assert_eq!(
            row("c/d/Cargo.toml").as_deref(),
            Some("[walk] exclude `c/d`")
        );
        assert_eq!(row("c/Cargo.toml"), None);
        assert!(kept_out(Path::new("b/e/Cargo.toml"), &walk));
        assert!(!kept_out(Path::new("a/CHANGELOG.md"), &walk));
    }

    #[test]
    fn a_skipped_file_is_named_by_its_path_and_not_by_its_basename() {
        // Matched by its bare name, a row for one generated index.md would exempt every file of
        // that name.
        let walk = Walk {
            skip_files: vec![PathBuf::from("docs/rules/index.md")],
            ..Walk::sample()
        };
        let declared = PathBuf::from("docs/rules/index.md");
        assert!(!is_live(&declared, &walk));
        let elsewhere = PathBuf::from("docs/work/index.md");
        assert!(is_live(&elsewhere, &walk), "same name, other path");
    }

    #[test]
    fn a_name_holding_a_line_break_is_refused_and_leaves_the_walk() {
        // Either byte ends a line for some reader of the output.
        assert!(refused(Path::new("docs/a\nb.md")));
        assert!(refused(Path::new("docs/a\rb.md")));
        assert!(refused(Path::new("do\ncs/b.md")), "in a directory name too");
        assert!(!refused(Path::new("docs/a b.md")));
        let listing: Vec<PathBuf> = ["docs/a\nb.md", "docs/b.md"]
            .iter()
            .map(PathBuf::from)
            .collect();
        let walked = live_files(
            Path::new("/root"),
            &Walk::sample(),
            &listing,
            &HashSet::new(),
        );
        assert_eq!(walked, vec![PathBuf::from("/root/docs/b.md")]);
    }

    #[test]
    fn a_name_windows_cannot_create_is_refused_and_says_why() {
        for (path, why) in [
            ("docs/a\tb.md", "U+0009"),
            ("docs/a\u{1}b.md", "U+0001"),
            ("docs/a\u{1f}b.md", "U+001F"),
            ("docs/a:b.md", "`:`"),
            ("docs/a<b.md", "`<`"),
            ("docs/a>b.md", "`>`"),
            ("docs/a\"b.md", "`\"`"),
            ("docs/a|b.md", "`|`"),
            ("docs/a?b.md", "`?`"),
            ("docs/a*b.md", "`*`"),
            ("docs/a\\b.md", "`\\`"),
            ("docs/a.md ", "ending in a space or a period"),
            ("docs./a.md", "ending in a space or a period"),
            ("docs/nul", "device name"),
            ("docs/CON.md", "device name"),
            ("docs/Aux.tar.gz", "device name"),
            ("prn/a.md", "device name"),
            ("docs/com1.md", "device name"),
            ("docs/LPT9", "device name"),
            ("docs/com0.md", "device name"),
            ("docs/lpt0", "device name"),
            ("docs/com\u{b9}.md", "device name"),
        ] {
            let found = refusal(Path::new(path)).map(|r| r.text());
            assert!(
                found.as_deref().is_some_and(|f| f.contains(why)),
                "{path:?}: {found:?}"
            );
        }
        // A name with both faults is refused for its line break.
        assert_eq!(
            refusal(Path::new("docs/a\nb:c.md")),
            Some(NameRefusal::LineBreak)
        );
        // Names that only look close.
        for path in [
            "docs/a b.md",
            "docs/.hidden",
            "docs/console.md",
            "docs/null.md",
            "docs/com10.md",
            "docs/com.md",
            "docs/lpt.md",
            "docs/a.nul",
            "docs/caf\u{e9}.md",
        ] {
            assert_eq!(refusal(Path::new(path)), None, "{path:?}");
        }
    }

    #[test]
    fn the_walk_covers_the_kinds_we_have_a_grammar_for_and_no_other() {
        let walk = Walk::sample();
        for suffix in ["md", "rs", "toml", "yml", "yaml"] {
            let p = PathBuf::from(format!("a/b.{suffix}"));
            assert!(is_live(&p, &walk), "{suffix} must be walked");
        }
        for suffix in ["py", "sh", "json", "txt", "lock"] {
            let p = PathBuf::from(format!("a/b.{suffix}"));
            assert!(!is_live(&p, &walk), "{suffix} must not be walked");
        }
    }

    #[test]
    fn the_order_is_by_path_component_and_not_by_the_path_as_one_string() {
        // Compared as one string, a-c/d.md would come first, since `-` sorts before `/`. The model
        // dump depends on the order.
        let listing: Vec<PathBuf> = ["a-c/d.md", "a/b.md", "a.md"]
            .iter()
            .map(PathBuf::from)
            .collect();
        let walked = live_files(
            Path::new("/root"),
            &Walk::sample(),
            &listing,
            &HashSet::new(),
        );
        assert_eq!(
            walked,
            vec![
                PathBuf::from("/root/a/b.md"),
                PathBuf::from("/root/a-c/d.md"),
                PathBuf::from("/root/a.md"),
            ]
        );
    }

    #[test]
    fn the_listing_is_filtered_by_the_manifest_and_by_the_generated_set() {
        // Git lists files and no directories. A directory row compared for equality would leave
        // every file beneath it in the walk.
        let walk = Walk {
            skip_dirs: vec![PathBuf::from("docs/past")],
            skip_files: vec![PathBuf::from("docs/rules/index.md")],
            exclude: vec![PathBuf::from("tests/projects")],
            ..Walk::sample()
        };
        let listing: Vec<PathBuf> = [
            "README.md",
            "docs/past/old.md",
            "docs/rules/index.md",
            "docs/open-issues/index.md",
            "tests/projects/minimal/README.md",
            "src/lib.rs",
            "Cargo.toml",
        ]
        .iter()
        .map(PathBuf::from)
        .collect();
        let generated: HashSet<PathBuf> = [PathBuf::from("docs/open-issues/index.md")]
            .into_iter()
            .collect();
        let walked = live_files(Path::new("/root"), &walk, &listing, &generated);
        assert_eq!(
            walked,
            vec![
                PathBuf::from("/root/Cargo.toml"),
                PathBuf::from("/root/README.md"),
                PathBuf::from("/root/src/lib.rs"),
            ],
            "the listing minus every exclusion, as absolute paths"
        );
    }
}
