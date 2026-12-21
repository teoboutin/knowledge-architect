//! What the project holds, gathered once by the caller so that no check has to look.
//!
//! A check is a pure function from the model to findings. Two of them still need facts about
//! the tree — whether a path a document names exists, and which files no checker reads — and
//! those facts are derived here from git's live listing and handed in.
//!
//! **The listing is git's, not a tree walk.** What exists, for every question a check asks, is
//! what git tracks plus what it neither tracks nor ignores. Build output and on-demand
//! directories are therefore absent whether or not the checking machine has built anything, so
//! the same commit surveys the same on a fresh clone and on a working tree — which is what
//! `design@model@ignored-targets-are-not-asserted` rests on.

use std::collections::HashSet;
use std::path::PathBuf;

use crate::git::Entry;
use crate::manifest::Manifest;
use crate::model::Model;

/// Every project-relative path git reports with its kind, and the files the walk does not
/// cover.
pub struct Survey {
    /// Every project-relative path that exists, files and directories together.
    pub present: HashSet<PathBuf>,
    /// The subset of `present` that is directories.
    ///
    /// Directories are recorded in their own set beside the presence listing, so the kind a
    /// reference claims, per `design@model@trailing-slash-claims-directory`, is asserted as a fact
    /// in both directions rather than inferred from what happens to exist.
    ///
    /// Derived from the listing's own ancestors: git names files, and a directory exists
    /// exactly where a listed file sits under it. A directory holding no file at all cannot be
    /// committed, so nothing that git can report is missed.
    pub directories: HashSet<PathBuf>,
    /// The files the walk does not cover, each with what reading it gave.
    ///
    /// Every such file is listed, so the assertion that an unwalked file names nothing has no
    /// file it silently skips; the states are [`Outside`]'s, and the argument is
    /// `design@model@a-failed-parse-is-loud`.
    pub outside: Vec<(PathBuf, Outside)>,
    /// The files the walk refuses by name, per `walk::refused`. Read by nothing, in `outside`
    /// no more than in the model, and reported once each by the caller's checks.
    pub refused: Vec<PathBuf>,
    /// The listing's symlink and gitlink entries a manifest row does not keep, each read by
    /// nothing and reported once.
    pub links: Vec<Entry>,
    /// The files of the installer's namespace, each with what reading it gave. They are outside
    /// the walk, and their bytes are judged by the checks of the last phase alone, per
    /// `design@knowledge-architect@phases-gate-the-report`.
    pub installed: Vec<(PathBuf, Outside)>,
}

/// What reading a file outside the walk gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outside {
    /// Its text, decoded lossily where its bytes are not UTF-8: the question asked of it is
    /// whether an ASCII token appears, and a lossy decoding keeps every ASCII byte.
    Text(String),
    /// A NUL byte in its first 8000 bytes, `BINARY_PROBE`, git's own test for a binary file. It is
    /// handed to no check: its bytes are no prose anybody wrote a claim in, and a number in it,
    /// such as a PDF's page size, is data.
    Binary,
    /// Git lists it and the working tree does not hold it: a tracked file deleted and not
    /// staged.
    Missing,
    /// A directory where git lists one entry: a repository nested in this one, listed untracked,
    /// or a tracked file the working tree replaced by a directory.
    Directory,
    /// Its bytes could not be had, with the reason.
    Unreadable(String),
}

/// How many leading bytes the binary test reads, as git's own does.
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

/// The survey of the working tree: [`from_listing`] over the model's own listing and links, each
/// file outside the walk read from disk under the manifest's root.
///
/// # Errors
///
/// None as written: it always returns `Ok`. A file that cannot be read is recorded in the
/// survey as [`Outside::Unreadable`], with the reason, and a path the working tree no longer
/// holds as [`Outside::Missing`].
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
                        if (rel
                            == std::path::Path::new(".knowledge-architect/methodology.toml")
                            || crate::handbook::classify(manifest, rel)
                                == Some(crate::handbook::Kind::Input))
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

/// The same, over a stated listing and a stated way of reading a file.
///
/// **A commit's tree is surveyed the same way a checkout is.** `commits` builds a model per
/// commit out of git objects, per `design@check@a-commit-message-is-a-document`, so what exists
/// and what sits outside the walk are answered from that tree's listing and its blobs rather
/// than from the filesystem. `survey` is the case where the listing is the model's own and the
/// bytes are on disk.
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
    // Retired listings and current outputs are excluded from both the walk
    // and the inverse assertion. Neither supplies authored claims.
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
        // A name the walk refuses is no document's. On Windows a listed `a\b.md` is the same path as
        // the document `a/b.md`, so the set alone would take the one for the other.
        let refused_name = crate::walk::refused(rel);
        if !refused_name && covered.contains(rel.as_path()) {
            continue;
        }
        // An installed file is read for its bytes, which the installed-file check compares;
        // its prose is the shipped text's, judged where that text is written.
        if manifest.owned(rel) {
            installed.push((rel.clone(), read(rel)));
            continue;
        }
        // `outside` asks the opposite question to `present`: files of THIS project that no
        // checker reads, and which may therefore not name a rule. A skipped directory, a
        // skipped filename and an excluded path are all left out — the first two because they
        // are deliberately unchecked and covered elsewhere, the third because it is another
        // project entirely, whose fixtures are not this project's unverified claims.
        let skipped = crate::walk::skipped(rel, walk)
            || walk.skip_files.contains(rel)
            || generated.contains(rel);
        if skipped {
            continue;
        }
        // A symlink or a gitlink is no file to read: each is reported, or kept by a row, as a
        // link below, and reading or refusing one would report it a second time.
        if links.iter().any(|e| e.rel.as_os_str() == rel.as_os_str()) {
            continue;
        }
        // A name the walk refuses is a file no check reads, and one finding names it. It
        // stays in `present`: the refusal is about the file's contents, not its existence.
        // After the skips, so that a `skip-files` row is the declared way to keep one.
        if refused_name {
            refused.push(rel.clone());
            continue;
        }
        outside.push((rel.clone(), read(rel)));
    }
    outside.sort_by(|a, b| a.0.cmp(&b.0));
    installed.sort_by(|a, b| a.0.cmp(&b.0));
    refused.sort();
    // A symlink or a gitlink a walk row covers is kept as declared, like any other file the
    // rows keep out; the rest are reported.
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
        // Outside the walk it would be read by `check::uncovered`, whose finding would print
        // the name raw; in the model it would be a document. It is a third thing, listed for
        // one finding, and it still exists for every question about what is there.
        let manifest = Manifest::parse(
            Path::new("/nowhere"),
            "[project]\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n\n[walk]\nskip-dirs = []\n\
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
        // In path order, whatever order git listed them in, as every listing here is.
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

    // The claim: a listed name the walk refuses is reported though a document stands at the same path,
    // which on Windows `a\b.md` and `a/b.md` are, and a path elsewhere only in this test. Mutation: the
    // set of documents asked first.
    #[test]
    fn a_refused_name_is_refused_where_a_document_stands_at_the_same_path() {
        let manifest = Manifest::parse(
            Path::new("/nowhere"),
            "[project]\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n\n[walk]\nskip-dirs = []\n\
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
        // The declared way to keep such a file: the row takes it out of the walk like any
        // other, so it is neither refused nor outside. An ignore rule does the same by
        // keeping it out of the listing altogether.
        let manifest = Manifest::parse(
            Path::new("/nowhere"),
            "[project]\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n\n[walk]\nskip-dirs = [\"old\"]\n\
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
