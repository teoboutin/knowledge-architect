//! What the project holds, gathered once by the caller so that no check has to look.
//!
//! What exists is what Git tracks and what it neither tracks nor ignores. Build output is absent
//! from it whether or not this machine has built anything, so a commit gives the same answers in a
//! fresh clone. `design@model@ignored-targets-are-not-asserted` rests on that.

use std::collections::HashSet;
use std::path::PathBuf;

use crate::git::Entry;
use crate::manifest::Manifest;
use crate::model::Model;

/// The paths of a tree with their kinds, and the files that the walk does not cover.
pub struct Survey {
    /// Every project-relative path that exists, files and directories together.
    pub present: HashSet<PathBuf>,
    /// The subset of `present` that is directories. A reference claims a file or a directory, per
    /// `design@model@trailing-slash-claims-directory`, and this tells which it is.
    ///
    /// These are the directories above a listed file. Git lists no empty directory, so an empty
    /// one is missing here.
    pub directories: HashSet<PathBuf>,
    /// The files that the walk does not cover and nothing else accounts for, each with what
    /// reading it gave. A file that could not be read is listed too, so that nobody takes it for
    /// one that says nothing.
    ///
    /// Left out are the files under a `[walk]` row, the generated ones, the paths of retired
    /// listings and what `refused`, `links` and `installed` hold. Material is listed.
    pub outside: Vec<(PathBuf, Outside)>,
    /// The files the walk refuses by name, per `walk::refused`. Nothing reads them, and the
    /// caller's checks report each once.
    pub refused: Vec<PathBuf>,
    /// The listed symlinks and gitlinks that no `[walk]` row keeps. Nothing reads them, and each
    /// is reported once.
    pub links: Vec<Entry>,
    /// The files that an older version installed for Claude, each with what reading it gave. They
    /// are outside the walk, per `design@check@installed-files-outside-the-walk`. No check in this
    /// repository reads this list. The model holds the Markdown ones apart.
    pub installed: Vec<(PathBuf, Outside)>,
}

/// What reading a file outside the walk gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outside {
    /// Its text, decoded lossily where its bytes are not UTF-8. The question asked of it is
    /// whether an ASCII token appears, and every ASCII byte survives.
    Text(String),
    /// A zero byte among its first 8000 bytes, which is Git's own test for a binary file. No check
    /// gets its text, since a number in it is data, such as the page size in a PDF.
    Binary,
    /// Git lists it and the working tree lacks it.
    Missing,
    /// A directory where Git lists one entry. It is an untracked repository nested in this one, or
    /// it replaced a tracked file.
    Directory,
    /// Its bytes could not be had, with the reason.
    Unreadable(String),
}

/// How many leading bytes the binary test reads, the same number as Git's.
pub(crate) const BINARY_PROBE: usize = 8000;

impl Outside {
    /// A file's state from its bytes: [`Outside::Binary`] or [`Outside::Text`].
    pub fn from_bytes(bytes: &[u8]) -> Self {
        if bytes[..bytes.len().min(BINARY_PROBE)].contains(&0) {
            Outside::Binary
        } else {
            Outside::Text(String::from_utf8_lossy(bytes).into_owned())
        }
    }

    /// The text an extension judges, where there is one.
    pub fn text(&self) -> Option<&str> {
        match self {
            Outside::Text(t) => Some(t),
            _ => None,
        }
    }
}

/// The survey of the working tree, with each file outside the walk read from disk under the
/// manifest's root.
///
/// # Errors
///
/// None. It always returns `Ok`. A file that cannot be read is recorded as [`Outside::Unreadable`]
/// with the reason, and one that the working tree lacks as [`Outside::Missing`].
pub fn survey(manifest: &Manifest, model: &Model) -> std::io::Result<Survey> {
    let root = manifest.root();
    Ok(from_listing(
        manifest,
        model,
        model.listing(),
        model.links(),
        |rel| {
            let path = root.join(rel);
            match std::fs::metadata(&path) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Outside::Missing,
                Ok(m) if m.is_dir() => Outside::Directory,
                _ => match std::fs::read(&path) {
                    Ok(bytes)
                        if crate::handbook::classify(manifest, rel)
                            == Some(crate::handbook::Kind::Input)
                            && std::str::from_utf8(&bytes).is_err() =>
                    {
                        Outside::Unreadable("project guidance requires UTF-8".into())
                    }
                    Ok(bytes) => Outside::from_bytes(&bytes),
                    Err(e) => Outside::Unreadable(e.to_string()),
                },
            }
        },
    ))
}

/// The same over a listing and a way of reading a file that the caller gives. `links` are the
/// symlinks and gitlinks among the paths of `listing`. A commit's tree is surveyed this way from
/// Git's objects, per `design@check@a-commit-message-is-a-document`.
pub fn from_listing(
    manifest: &Manifest,
    model: &Model,
    listing: &[PathBuf],
    links: &[Entry],
    read: impl Fn(&std::path::Path) -> Outside,
) -> Survey {
    let walk = manifest.walk();
    let covered: HashSet<&std::path::Path> =
        model.documents().iter().map(|d| d.rel.as_path()).collect();
    // The path of a retired listing stays reserved, though nothing writes there.
    let mut generated = crate::index::generated_paths(manifest, model.changelog_crates(), listing);
    generated.extend(crate::index::register_index_paths(manifest, listing));
    let mut present = HashSet::new();
    let mut directories = HashSet::new();
    let mut outside = Vec::new();
    let mut refused = Vec::new();
    let mut installed = Vec::new();
    for rel in listing {
        present.insert(rel.clone());
        for ancestor in rel.ancestors().skip(1) {
            if ancestor.as_os_str().is_empty() {
                continue;
            }
            present.insert(ancestor.to_path_buf());
            directories.insert(ancestor.to_path_buf());
        }
        // On Windows a listed `a\b.md` is the same path as the document `a/b.md`, so the name is
        // asked about before the set of documents.
        let refused_name = crate::walk::refused(rel);
        if !refused_name && covered.contains(rel.as_path()) {
            continue;
        }
        if manifest.owned(rel) {
            installed.push((rel.clone(), read(rel)));
            continue;
        }
        // A file under a `[walk]` row is unchecked on purpose, and a generated one makes no claim
        // of its own.
        let skipped = crate::walk::skipped(rel, walk)
            || walk.skip_files.contains(rel)
            || generated.contains(rel);
        if skipped {
            continue;
        }
        // A link is reported below as a link. Reading or refusing it here would report it twice.
        if links.iter().any(|e| e.rel.as_os_str() == rel.as_os_str()) {
            continue;
        }
        // Asked after the skips, so that a `skip-files` row can keep such a file. It stays in
        // `present`, since its name is refused and not its existence.
        if refused_name {
            refused.push(rel.clone());
            continue;
        }
        outside.push((rel.clone(), read(rel)));
    }
    outside.sort_by(|a, b| a.0.cmp(&b.0));
    installed.sort_by(|a, b| a.0.cmp(&b.0));
    refused.sort();
    let links: Vec<Entry> = links
        .iter()
        .filter(|e| !crate::walk::skipped(&e.rel, walk) && !walk.skip_files.contains(&e.rel))
        .cloned()
        .collect();
    Survey {
        present,
        directories,
        outside,
        refused,
        links,
        installed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::Manifest;
    use std::path::Path;

    #[test]
    fn a_nul_byte_in_the_probed_prefix_makes_a_file_binary_and_one_past_it_does_not() {
        let mut bytes = vec![b'a'; BINARY_PROBE + 10];
        bytes[BINARY_PROBE - 1] = 0;
        assert_eq!(Outside::from_bytes(&bytes), Outside::Binary);
        bytes[BINARY_PROBE - 1] = b'a';
        bytes[BINARY_PROBE] = 0;
        assert!(matches!(Outside::from_bytes(&bytes), Outside::Text(_)));
    }

    #[test]
    fn a_refused_name_is_present_and_neither_outside_nor_silent() {
        // Read as an uncovered file, its name would print raw in a finding. Read as a document, it
        // would enter the record. It is listed for one finding instead, and still exists for
        // whoever cites it.
        let manifest = Manifest::parse(
            Path::new("/nowhere"),
            "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n\n[walk]\nskip-dirs = []\n\
             skip-files = []\nexclude = []\n",
        )
        .expect("a declaration");
        let model = Model::from_documents(Vec::new());
        let listing: Vec<PathBuf> = ["notes/z\rq.md", "notes/a\nb.md", "notes/c.yml"]
            .iter()
            .map(PathBuf::from)
            .collect();
        let survey = from_listing(&manifest, &model, &listing, &[], |_| {
            Outside::Text("text".to_string())
        });
        // Git listed them in the other order.
        assert_eq!(
            survey.refused,
            vec![
                PathBuf::from("notes/a\nb.md"),
                PathBuf::from("notes/z\rq.md")
            ]
        );
        assert_eq!(
            survey
                .outside
                .iter()
                .map(|(p, _)| p.clone())
                .collect::<Vec<_>>(),
            vec![PathBuf::from("notes/c.yml")]
        );
        assert!(survey.present.contains(&PathBuf::from("notes/a\nb.md")));
        assert!(survey.directories.contains(&PathBuf::from("notes")));
    }

    // On Windows `a\b.md` and `a/b.md` are one path. Asking the set of documents first would pass
    // the refused name over.
    #[test]
    fn a_refused_name_is_refused_where_a_document_stands_at_the_same_path() {
        let manifest = Manifest::parse(
            Path::new("/nowhere"),
            "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n\n[walk]\nskip-dirs = []\n\
             skip-files = []\nexclude = []\n",
        )
        .expect("a declaration");
        let name = PathBuf::from(r"notes\b.md");
        let document = if cfg!(windows) {
            PathBuf::from("notes/b.md")
        } else {
            name.clone()
        };
        let model = Model::from_documents(vec![(document, "# B\n".to_string())]);
        let survey = from_listing(&manifest, &model, std::slice::from_ref(&name), &[], |_| {
            Outside::Text("text".to_string())
        });
        assert_eq!(survey.refused, vec![name]);
    }

    #[test]
    fn a_refused_name_a_skip_files_row_declares_is_kept_and_reported_by_nothing() {
        // The row is the declared way to keep such a file, so nothing reports it.
        let manifest = Manifest::parse(
            Path::new("/nowhere"),
            "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n\n[walk]\nskip-dirs = [\"old\"]\n\
             skip-files = [\"notes/a\\nb.md\"]\nexclude = []\n",
        )
        .expect("a declaration");
        let model = Model::from_documents(Vec::new());
        let listing: Vec<PathBuf> = ["notes/a\nb.md", "old/c\nd.md"]
            .iter()
            .map(PathBuf::from)
            .collect();
        let survey = from_listing(&manifest, &model, &listing, &[], |_| {
            Outside::Text("text".to_string())
        });
        assert!(survey.refused.is_empty(), "{:?}", survey.refused);
        assert!(survey.outside.is_empty());
        assert!(survey.present.contains(&PathBuf::from("notes/a\nb.md")));
    }
}
