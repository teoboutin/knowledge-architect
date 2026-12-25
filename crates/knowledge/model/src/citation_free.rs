//! The manifest's `[walk.citation-free]` table: globs for the files a project keeps free of
//! citations, at one of two levels. `design@model@citation-free-globs` explains the globs.
//!
//! `Manifest::parse` reads no file, so only a glob spelled unlike any path Git lists is refused
//! here. Phase 2 reports a glob that matches nothing and a file matched at both levels.

use std::path::Path;

use serde::Deserialize;

use crate::finding::ModelFinding;
use crate::manifest::{GlobRefusal, ManifestFinding};

/// The table as written: two lists of globs, each empty by default.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Declared {
    #[serde(default)]
    all: Vec<String>,
    #[serde(default)]
    entries: Vec<String>,
}

/// What a citation-free file may hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    /// No reference at all. A span that parses as one is a finding whether or not it resolves. This
    /// level applies to the files the walk reads.
    All,
    /// No reference to an entry or to an anchor of the project. A span's kind and its anchor decide
    /// whether it is allowed. One that is allowed is resolved as in any other file the walk reads,
    /// and not at all in an installed copy. This level applies to the files the walk reads and to
    /// the installed Markdown copies, which the walk leaves out.
    Entries,
}

impl Level {
    /// The level's key in the table, as a finding names it.
    pub fn key(self) -> &'static str {
        match self {
            Level::All => "all",
            Level::Entries => "entries",
        }
    }
}

/// One glob of the table, whose spelling was accepted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Glob {
    /// As written, for a finding to name.
    text: String,
    segments: Vec<Segment>,
    /// Whether the glob ends with `/`, so it names every file under the directories it matches.
    directory: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Segment {
    /// `**`: any number of whole segments, none included.
    Any,
    /// A segment's pattern, each `*` in it matching any run of characters, an empty one included.
    Pattern(String),
}

impl Glob {
    /// Parse one glob, or say why its spelling is refused. Git lists a path with no leading `/`, no
    /// `.` or `..` and no empty segment, so another glob could match nothing. A plain `[walk]` path
    /// is corrected instead. A glob is not, because the correction could change what it means.
    fn parse(text: &str) -> Result<Self, GlobRefusal> {
        if text.is_empty() {
            return Err(GlobRefusal::Empty);
        }
        if text.starts_with('/') {
            return Err(GlobRefusal::NotProjectRelative);
        }
        let directory = text.ends_with('/');
        let body = text.strip_suffix('/').unwrap_or(text);
        let mut segments = Vec::new();
        for segment in body.split('/') {
            segments.push(match segment {
                "" => return Err(GlobRefusal::EmptySegment),
                "." | ".." => return Err(GlobRefusal::DotSegment),
                "**" => Segment::Any,
                pattern => Segment::Pattern(pattern.to_string()),
            });
        }
        Ok(Self {
            text: text.to_string(),
            segments,
            directory,
        })
    }

    /// The glob as the manifest writes it.
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Whether the glob matches the project-relative file `rel`. A path that is not UTF-8 matches
    /// no glob. The time is polynomial in the two lengths, however many stars the glob has.
    pub fn matches(&self, rel: &Path) -> bool {
        let Some(path) = rel.to_str() else {
            return false;
        };
        let names: Vec<&str> = path.split('/').collect();
        if self.directory {
            // The directory is any proper prefix of the path: the file itself is under it.
            (0..names.len()).any(|k| whole(&self.segments, &names[..k]))
        } else {
            whole(&self.segments, &names)
        }
    }
}

/// Whether `segments` match `names` whole, each `**` taking any number of names.
fn whole(segments: &[Segment], names: &[&str]) -> bool {
    wildcard(
        segments,
        names,
        |s| matches!(s, Segment::Any),
        |s, name| matches!(s, Segment::Pattern(p) if within(p, name)),
    )
}

/// Whether one segment's pattern matches one name, each `*` taking any run of characters.
///
/// Comparing bytes is safe. No character of the pattern starts with a continuation byte, so what
/// follows a star never matches from inside a character of the name.
fn within(pattern: &str, name: &str) -> bool {
    wildcard(
        pattern.as_bytes(),
        name.as_bytes(),
        |&b| b == b'*',
        |&p, &n| p == n,
    )
}

/// Whether `pattern` matches all of `names`. A star takes any run of names, an empty one included,
/// and `one` says whether any other token matches a name.
///
/// On a mismatch we return to the last star only, so the cost is at most the product of the two
/// lengths. A recursion that tries every run of every star took over a minute for ten stars and
/// forty characters. We lose no match. Each token after a star takes exactly one name, so the first
/// place where they match leaves the most names for the rest.
fn wildcard<P, N>(
    pattern: &[P],
    names: &[N],
    star: impl Fn(&P) -> bool,
    one: impl Fn(&P, &N) -> bool,
) -> bool {
    let (mut p, mut n) = (0, 0);
    // The token after the last star met, and the first name its run does not take.
    let mut back: Option<(usize, usize)> = None;
    while n < names.len() {
        match pattern.get(p) {
            Some(token) if star(token) => {
                back = Some((p + 1, n));
                p += 1;
            }
            Some(token) if one(token, &names[n]) => {
                p += 1;
                n += 1;
            }
            _ => {
                let Some((after, end)) = back else {
                    return false;
                };
                // The last star takes one more name, and what follows it is tried again.
                back = Some((after, end + 1));
                p = after;
                n = end + 1;
            }
        }
    }
    pattern[p..].iter().all(star)
}

/// The table, resolved: the globs of each level whose spelling was accepted.
#[derive(Clone, Debug, Default)]
pub struct CitationFree {
    all: Vec<Glob>,
    entries: Vec<Glob>,
}

impl CitationFree {
    /// The level of the file `rel`, or `None` where no glob matches it. A file matched at both
    /// levels gets `all`, the stricter one. Do not ask this about an installed copy, since only the
    /// globs of `entries` apply to it.
    pub fn level(&self, rel: &Path) -> Option<Level> {
        if self.all.iter().any(|g| g.matches(rel)) {
            Some(Level::All)
        } else if self.entries.iter().any(|g| g.matches(rel)) {
            Some(Level::Entries)
        } else {
            None
        }
    }

    /// Each glob with its level, those of `all` first, in the order the manifest writes them.
    pub fn globs(&self) -> impl Iterator<Item = (Level, &Glob)> {
        self.all
            .iter()
            .map(|g| (Level::All, g))
            .chain(self.entries.iter().map(|g| (Level::Entries, g)))
    }
}

/// Parse the globs of the table. A refused one is left out and pushed onto `complaints`.
pub(crate) fn resolve(declared: &Declared, complaints: &mut Vec<ModelFinding>) -> CitationFree {
    let mut parsed = |level: Level, globs: &[String]| -> Vec<Glob> {
        globs
            .iter()
            .filter_map(|text| match Glob::parse(text) {
                Ok(glob) => Some(glob),
                Err(why) => {
                    complaints.push(
                        ManifestFinding::RefusedGlob {
                            text: text.clone(),
                            level,
                            why,
                        }
                        .on_manifest(),
                    );
                    None
                }
            })
            .collect()
    };
    let all = parsed(Level::All, &declared.all);
    let entries = parsed(Level::Entries, &declared.entries);
    CitationFree { all, entries }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glob(text: &str) -> Glob {
        Glob::parse(text).expect("an accepted glob")
    }

    fn matches(text: &str, rel: &str) -> bool {
        glob(text).matches(Path::new(rel))
    }

    /// A star stays within one segment. `a/*x*y*.md` needs the return to the last star met:
    /// returning to the first would miss `a/1x2y3.md`.
    #[test]
    fn a_star_matches_within_one_segment_and_never_a_slash() {
        assert!(matches("crates/*/CRATES-IO.md", "crates/cli/CRATES-IO.md"));
        assert!(matches("a/x*y.md", "a/xy.md"));
        assert!(matches("a/x*y.md", "a/x-and-y.md"));
        assert!(matches("a/*", "a/b"));
        assert!(matches("a/*x*y*.md", "a/1x2y3.md"));
        assert!(matches("a/*x*y*.md", "a/xy.md"));
        assert!(matches("a/*ab.md", "a/aab.md"));
        assert!(!matches("a/*x*y*.md", "a/yx.md"));
        assert!(!matches("a/*x*y*.md", "a/1x2y3.txt"));
        assert!(!matches("crates/*/CRATES-IO.md", "crates/a/b/CRATES-IO.md"));
        assert!(!matches("a/*", "a/b/c"));
        assert!(!matches("a/x*y.md", "a/xy.txt"));
        assert!(!matches("a/*.md", "b/c.md"));
    }

    /// `**` can also stand for no segment at all, so `**/x.md` names a file at the root.
    #[test]
    fn a_double_star_matches_any_number_of_whole_segments_none_included() {
        assert!(matches("docs/**/x.md", "docs/x.md"));
        assert!(matches("docs/**/x.md", "docs/a/x.md"));
        assert!(matches("docs/**/x.md", "docs/a/b/x.md"));
        assert!(matches("**/x.md", "x.md"));
        assert!(matches("**", "a/b/c.md"));
        assert!(!matches("docs/**/x.md", "other/x.md"));
        assert!(!matches("docs/**/x.md", "docs/a/y.md"));
    }

    /// A final `/` names the files below the directory, and not a file of its name. `**/` names
    /// every file, one at the root included.
    #[test]
    fn a_trailing_slash_names_every_file_under_the_directory() {
        let skills = ".claude/skills/knowledge-architect-*/";
        assert!(matches(
            skills,
            ".claude/skills/knowledge-architect-design/SKILL.md"
        ));
        assert!(matches(
            skills,
            ".claude/skills/knowledge-architect-design/sub/more.md"
        ));
        assert!(!matches(skills, ".claude/skills/klarch-release/SKILL.md"));
        assert!(!matches("docs/", "docs"));
        assert!(matches("docs/", "docs/a.md"));
        assert!(!matches("docs/", "docsx/a.md"));
        assert!(matches("**/", "README.md"));
        assert!(matches("**/", "a/b/c.md"));
    }

    /// A star can take a character of several bytes.
    #[test]
    fn a_star_takes_a_character_of_several_bytes() {
        assert!(matches("docs/*t*.md", "docs/été.md"));
        assert!(matches("docs/é*.md", "docs/été.md"));
        assert!(!matches("docs/e*.md", "docs/été.md"));
    }

    /// The manifest accepts any number of stars, and none may stall the check. A recursion over
    /// every run would not finish this input. The deadline turns that into a failure instead of a
    /// run that hangs.
    #[test]
    fn a_glob_of_many_stars_matches_in_polynomial_time() {
        let name = format!("docs/{}.md", "a".repeat(200));
        let glob = glob(&format!("docs/{}b.md", "*a".repeat(16)));
        let (sent, got) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = sent.send(glob.matches(Path::new(&name)));
        });
        let matched = got
            .recv_timeout(std::time::Duration::from_secs(10))
            .expect("the match ends within ten seconds");
        assert!(!matched);
    }

    /// `?` and `[` are ordinary characters here, although other glob dialects give them a meaning.
    #[test]
    fn every_other_character_is_itself() {
        assert!(matches(
            ".claude/knowledge-architect/PRIMER.md",
            ".claude/knowledge-architect/PRIMER.md"
        ));
        assert!(!matches(
            ".claude/knowledge-architect/PRIMER.md",
            ".claude/knowledge-architect/OTHER.md"
        ));
        assert!(!matches("a?.md", "ab.md"));
        assert!(matches("a?.md", "a?.md"));
        assert!(!matches("[ab].md", "a.md"));
    }

    /// Each refused glob is reported with the reason that fits it. `/abs` could also be taken for a
    /// glob with an empty segment.
    #[test]
    fn a_glob_spelled_unlike_git_s_listing_is_a_complaint_and_declares_nothing() {
        let declared = Declared {
            all: vec![
                "/abs".into(),
                "../x".into(),
                "a//b".into(),
                String::new(),
                "./a".into(),
                "kept/*.md".into(),
            ],
            entries: Vec::new(),
        };
        let mut complaints = Vec::new();
        let resolved = resolve(&declared, &mut complaints);
        let refused = |text: &str, why| ManifestFinding::RefusedGlob {
            text: text.to_string(),
            level: Level::All,
            why,
        };
        assert_eq!(
            complaints
                .iter()
                .map(crate::manifest::tests::kind)
                .collect::<Vec<_>>(),
            [
                refused("/abs", GlobRefusal::NotProjectRelative),
                refused("../x", GlobRefusal::DotSegment),
                refused("a//b", GlobRefusal::EmptySegment),
                refused("", GlobRefusal::Empty),
                refused("./a", GlobRefusal::DotSegment),
            ]
        );
        let kept: Vec<&str> = resolved.globs().map(|(_, g)| g.as_str()).collect();
        assert_eq!(kept, vec!["kept/*.md"]);
    }

    /// A file matched at both levels gets the stricter one.
    #[test]
    fn a_file_is_at_the_level_its_glob_names() {
        let declared = Declared {
            all: vec!["crates/*/CRATES-IO.md".into(), "both.md".into()],
            entries: vec![
                ".claude/skills/knowledge-architect-*/".into(),
                "both.md".into(),
            ],
        };
        let free = resolve(&declared, &mut Vec::new());
        let level = |rel: &str| free.level(Path::new(rel));
        assert_eq!(level("crates/cli/CRATES-IO.md"), Some(Level::All));
        assert_eq!(
            level(".claude/skills/knowledge-architect-design/SKILL.md"),
            Some(Level::Entries)
        );
        assert_eq!(level("both.md"), Some(Level::All));
        assert_eq!(level("README.md"), None);
    }

    /// A manifest declaring `[walk.citation-free]` with `table`, parsed.
    fn parsed(table: &str) -> Result<crate::manifest::Manifest, String> {
        crate::manifest::Manifest::parse(
            Path::new("/nowhere"),
            &format!(
                "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"a-project\"\n\
                 components = []\n\n[walk]\nskip-dirs = []\nskip-files = []\n\n\
                 [walk.citation-free]\n{table}\n"
            ),
        )
    }

    /// The complaints of the table reach the manifest's own.
    #[test]
    fn the_manifest_holds_a_refused_glob_as_a_complaint() {
        let manifest = parsed("all = [\"../x\", \"kept/*.md\"]").expect("a manifest");
        assert_eq!(
            manifest
                .complaints()
                .iter()
                .map(crate::manifest::tests::kind)
                .collect::<Vec<_>>(),
            [ManifestFinding::RefusedGlob {
                text: "../x".to_string(),
                level: Level::All,
                why: GlobRefusal::DotSegment,
            }]
        );
        let kept: Vec<&str> = manifest
            .citation_free()
            .globs()
            .map(|(_, g)| g.as_str())
            .collect();
        assert_eq!(kept, vec!["kept/*.md"]);
    }

    /// A misspelt key would otherwise hold a list of files that nobody checks.
    #[test]
    fn an_unknown_key_of_the_table_is_refused() {
        let refused = parsed("entires = [\"README.md\"]").expect_err("a refused manifest");
        assert!(refused.contains("entires"), "{refused}");
    }
}
