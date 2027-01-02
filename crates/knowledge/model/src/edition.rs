//! Which files belong to the handbook, and what the generator owns among them. The manifest and the
//! path decide, so a page stays ours when nothing generates it any more, and reading an edition
//! takes no assembler.
use crate::Manifest;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Directory of the sources a project edits.
pub const SOURCE: &str = ".knowledge-architect/handbook-src";
/// Directory owned by the generator in addition to the root entry point.
pub const OUTPUT: &str = ".knowledge-architect/handbook";

/// The root entry point, published beside [`OUTPUT`].
const ENTRY: &str = "AGENTS.md";

/// Directories of agent definitions, one for each harness we generate for. We own each whichever
/// harnesses a project selects, so that dropping one removes its definitions. A project's own
/// agents live beside them. See `design@check@harness-list-decides-which-agents-are-written`.
///
/// The generator spells these paths again in `path@methodology@src/handbook/definition.rs`. A test
/// of the checker compares the two.
pub const DEFINITIONS: [&str; 2] = [
    ".claude/agents/knowledge-architect",
    ".codex/agents/knowledge-architect",
];

fn definition(rel: &Path) -> bool {
    DEFINITIONS.iter().any(|dir| rel.starts_with(dir))
}

/// Whether the generator publishes at this location once a project has
/// adopted the handbook. Location alone decides, so a page nobody generates
/// any more is still recognised. Ask [`classify`] about a particular project.
pub fn published(rel: &Path) -> bool {
    rel == Path::new(ENTRY) || rel.starts_with(OUTPUT) || definition(rel)
}

/// Whether a path could reach a published location on a file system that ignores case, or lies
/// below the entry point, which is a file.
pub fn shadows_published(rel: &Path) -> bool {
    let folded = rel.as_os_str().to_ascii_lowercase();
    [ENTRY, OUTPUT]
        .iter()
        .chain(&DEFINITIONS)
        .any(|place| Path::new(&folded).starts_with(place.to_ascii_lowercase()))
}

/// Treatment of a file under the declared layout.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    /// Markdown checked where the project authors it.
    Authored,
    /// Catalog or other potential input, including a mistaken file.
    Input,
    /// Owned destination, even if obsolete or unrecognized.
    Generated,
}

/// How a project-relative path is treated, by its location alone. `None` for a file outside the
/// handbook, and for every file of a project that has not adopted it.
pub fn classify(manifest: &Manifest, rel: &Path) -> Option<Kind> {
    if !manifest.handbook() {
        return None;
    }
    if published(rel) {
        Some(Kind::Generated)
    } else if rel.starts_with(SOURCE) {
        Some(if rel.extension().is_some_and(|ext| ext == "md") {
            Kind::Authored
        } else {
            Kind::Input
        })
    } else {
        None
    }
}

/// The handbook's files in one tree. The other two fields are incomplete while
/// [`Files::unreadable`] holds a path.
#[derive(Default, Debug)]
pub struct Files {
    /// Text of each source, by its path relative to [`SOURCE`], with `/` between the segments.
    pub sources: BTreeMap<String, String>,
    /// Text of each file at a generated location, by its project-relative path.
    pub generated: BTreeMap<PathBuf, String>,
    /// Project-relative paths whose contents could not be read.
    pub unreadable: Vec<PathBuf>,
}

impl Files {
    /// Collect them from the listing of a working, staged, historical or in-memory tree. Give
    /// `None` for a file that could not be read. Pass files only, and no symlinks.
    pub fn collect<'a>(
        manifest: &Manifest,
        files: impl IntoIterator<Item = (&'a Path, Option<&'a str>)>,
    ) -> Self {
        let mut result = Self::default();
        for (rel, text) in files {
            let Some(kind) = classify(manifest, rel) else {
                continue;
            };
            match (kind, text) {
                (Kind::Generated, Some(text)) => {
                    result.generated.insert(rel.into(), text.into());
                }
                (_, Some(text)) if rel != Path::new(SOURCE) => {
                    let source = rel.strip_prefix(SOURCE).unwrap_or(rel);
                    if let Some(key) = source.to_str() {
                        result
                            .sources
                            .insert(key.replace(std::path::MAIN_SEPARATOR, "/"), text.into());
                    } else {
                        result.unreadable.push(rel.into())
                    }
                }
                _ => result.unreadable.push(rel.into()),
            }
        }
        result.unreadable.sort();
        result
    }
}

/// Build a small model from the given files, sorted by [`classify`]. Nothing is read from the disk.
pub fn from_documents(
    manifest: &Manifest,
    documents: Vec<(PathBuf, String)>,
) -> (crate::Model, Files) {
    let files = Files::collect(
        manifest,
        documents
            .iter()
            .map(|(p, s)| (p.as_path(), Some(s.as_str()))),
    );
    let model = crate::Model::from_documents(
        documents
            .into_iter()
            .filter(|(p, _)| !matches!(classify(manifest, p), Some(Kind::Input | Kind::Generated)))
            .collect(),
    );
    (model, files)
}

/// Check that each relative link of the generated `pages` arrives where the reader follows it. One
/// source can be included in two pages with different directories, so checking the sources would
/// not do. `present` says whether the project holds a file or a directory. An example in a fenced
/// block is no link.
///
/// An agent never learns which file its definition came from. Links there start at the root of the
/// project.
///
/// # Errors
/// The first link that leaves the project or misses its destination.
pub fn navigation(
    pages: &BTreeMap<PathBuf, String>,
    present: impl Fn(&Path) -> bool,
) -> Result<(), String> {
    use pulldown_cmark::{Event, Parser, Tag};
    for (page, text) in pages {
        for (event, span) in
            Parser::new_ext(text, pulldown_cmark::Options::all()).into_offset_iter()
        {
            let Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) = event
            else {
                continue;
            };
            let file = dest_url.split('#').next().unwrap_or_default();
            // The generator resolves this form in inline links alone. One left
            // over leads nowhere.
            let unresolved = file.starts_with("handbook:");
            if file.is_empty() || crate::resolve::has_scheme(file) && !unresolved {
                continue;
            }
            let mut path = match page.parent() {
                Some(parent) if !definition(page) => parent.to_owned(),
                _ => PathBuf::new(),
            };
            let valid = !unresolved
                && !file.starts_with('/')
                && !file.contains('\\')
                && file.split('/').all(|part| match part {
                    "" | "." => true,
                    ".." => path.pop(),
                    name => {
                        path.push(name);
                        true
                    }
                });
            // A page of an earlier edition may still be on disk, so under `OUTPUT` only this
            // edition counts.
            let in_edition = pages.contains_key(&path)
                || pages.keys().any(|p| p.starts_with(&path) && p != &path);
            if !valid || !(in_edition || !path.starts_with(OUTPUT) && present(&path)) {
                let line = text[..span.start].lines().count()
                    + usize::from(text[..span.start].ends_with('\n') || span.start == 0);
                let hint = if page == Path::new(ENTRY)
                    || page.starts_with(Path::new(OUTPUT).join("roles"))
                {
                    " For custom register rows, edit the discovery table in knowledge-architect.toml."
                } else if definition(page) {
                    " The generator rewrites links from the page of the role. Write this one on a single line, relative to that page, or as an inline `handbook:` link."
                } else {
                    ""
                };
                return Err(format!(
                    "{}:{line} has an unresolved link to {dest_url}. Check the source relative to the generated page.{hint}",
                    page.display()
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_outlives_the_first_line_and_missing_files() {
        let text="[project]\nname='sample'\nchecker-version='fixture'\ncomponents=[]\n[walk]\nskip-dirs=[]\nskip-files=[]\n";
        let previous = Manifest::parse(Path::new("."), text).unwrap();
        let declared = text.replace("[project]", "[project]\nhandbook='v1'");
        let current = Manifest::parse(Path::new("."), &declared).unwrap();
        assert!(!previous.handbook() && current.handbook());
        assert_eq!(classify(&previous, Path::new("AGENTS.md")), None);
        assert_eq!(
            classify(&current, Path::new("AGENTS.md")),
            Some(Kind::Generated)
        );
        assert_eq!(
            classify(
                &current,
                Path::new(".knowledge-architect/handbook-other/file.md")
            ),
            None
        );
        for (path, kind) in [
            (
                ".claude/agents/knowledge-architect/old.md",
                Some(Kind::Generated),
            ),
            (
                ".codex/agents/knowledge-architect/old.toml",
                Some(Kind::Generated),
            ),
            // A project's own agents, even under a similar name.
            (".claude/agents/knowledge-architect-mine.md", None),
            (".claude/agents/mine.md", None),
        ] {
            assert_eq!(classify(&current, Path::new(path)), kind, "{path}");
            assert_eq!(classify(&previous, Path::new(path)), None, "{path}");
        }
        assert!(shadows_published(Path::new(
            ".Claude/Agents/Knowledge-Architect/x.md"
        )));
        let retired = PathBuf::from(format!("{OUTPUT}/unmarked.md"));
        let source = PathBuf::from(format!("{SOURCE}/fragment.md"));
        let catalog = PathBuf::from(format!("{SOURCE}/methodology.toml"));
        let docs = vec![
            (retired.clone(), "retired".into()),
            (source.clone(), "authored".into()),
            (catalog.clone(), "version=2".into()),
        ];
        let (model, files) = from_documents(&current, docs);
        assert_eq!(model.documents().len(), 1);
        assert_eq!(model.documents()[0].rel, source);
        assert_eq!(files.sources["fragment.md"], "authored");
        assert_eq!(files.sources["methodology.toml"], "version=2");
        assert_eq!(files.generated[&retired], "retired");
        let generated = crate::index::generated_paths(
            &current,
            model.changelog_crates(),
            [&retired, &source, &catalog],
        );
        assert!(generated.contains(&retired) && !generated.contains(&source));
        let broken = Files::collect(&current, [(catalog.as_path(), None)]);
        assert_eq!(broken.unreadable, [catalog]);
    }

    #[test]
    fn a_definition_links_from_the_project_root() {
        let method = PathBuf::from(format!("{OUTPUT}/methods/plan.md"));
        for dir in DEFINITIONS {
            let definition = Path::new(dir).join("reader.md");
            let check = |link: &str| {
                let pages = BTreeMap::from([
                    (method.clone(), "# Plan".into()),
                    (definition.clone(), format!("Read [plan]({link}).")),
                ]);
                navigation(&pages, |_| false)
            };
            check(&format!("{OUTPUT}/methods/plan.md")).unwrap();
            // Correct from the file itself, which the agent cannot see.
            check(&format!("../../../{OUTPUT}/methods/plan.md")).unwrap_err();
            check("handbook:methods/plan.md").unwrap_err();
        }
    }
}
