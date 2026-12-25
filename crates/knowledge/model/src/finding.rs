//! The one shape every check reports. See `design@model@finding-source-is-data`.

use std::fmt;
use std::path::{Path, PathBuf};

use crate::entity::EntityFinding;
use crate::manifest::ManifestFinding;
use crate::tree::TreeFinding;

/// A finding of phases 1 to 3, or of a reader of `model` that judges no tree, such as the resolver.
///
/// An extension builds and matches only `Custom`. The other variants and what they hold are
/// internal and change in any release, and so does every text. Read a finding through
/// [`ModelFinding::source`], [`ModelFinding::texts`] and [`ModelFinding::custom`], and do not
/// compare its text in a test. See `design@knowledge-architect@a-finding-is-an-enum-of-kinds`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ModelFinding {
    /// A finding of the manifest's resolution, phase 1. Internal.
    Manifest(Found<ManifestFinding>),
    /// A finding of the tree read against the manifest, phase 2. Internal.
    Tree(Found<TreeFinding>),
    /// A finding of the entity table, phase 3. Internal.
    Entities(Found<EntityFinding>),
    /// A finding whose text its producer wrote: an extension's.
    Custom(Custom),
}

/// A finding of one family: what it is about, where it is, and its repair as data. Internal, like
/// the enums it wraps.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Found<K> {
    /// The kind of finding, and its bricks.
    pub kind: K,
    /// Where the finding is, or `None` for a finding with no place.
    pub source: Option<Source>,
    /// The repair as data, where `check --fix` may apply it.
    pub fix: Option<Fix>,
}

impl<K> Found<K> {
    /// A finding at a one-based line of a file. The path is spelled as [`Custom::at`] says.
    pub fn at(kind: K, file: impl AsRef<Path>, line: u32) -> Self {
        Found::over(kind, file, Region::line(line))
    }

    /// A finding over `region` of `file`, which may span several lines.
    pub fn over(kind: K, file: impl AsRef<Path>, region: Region) -> Self {
        Found {
            kind,
            source: Some(Source::file(spelled(file.as_ref()), Some(region))),
            fix: None,
        }
    }

    /// A finding about a file as a whole. The path is spelled as [`Custom::at`] says.
    pub fn in_file(kind: K, file: impl AsRef<Path>) -> Self {
        Found {
            kind,
            source: Some(Source::file(spelled(file.as_ref()), None)),
            fix: None,
        }
    }

    /// A finding about a file whose name is the subject. The path stays as git listed it, as
    /// [`Custom::of_a_listed_name`] says.
    pub fn of_a_listed_name(kind: K, file: &Path) -> Self {
        Found {
            kind,
            source: Some(Source::file(file.to_path_buf(), None)),
            fix: None,
        }
    }
}

impl ModelFinding {
    /// Where the finding is, or `None` for a finding with no place.
    pub fn source(&self) -> Option<&Source> {
        match self {
            ModelFinding::Manifest(found) => found.source.as_ref(),
            ModelFinding::Tree(found) => found.source.as_ref(),
            ModelFinding::Entities(found) => found.source.as_ref(),
            ModelFinding::Custom(custom) => custom.source.as_ref(),
        }
    }

    /// What is wrong, and what to do about it, as the run that judged `context`'s tree prints them.
    ///
    /// Outside this project pass `&Default::default()`, which gives the texts of `klarch` over the
    /// working tree. The type of the context is internal.
    pub fn texts(&self, context: &RenderContext) -> (String, String) {
        match self {
            ModelFinding::Manifest(found) => found.kind.texts(context),
            ModelFinding::Tree(found) => found.kind.texts(context),
            ModelFinding::Entities(found) => found.kind.texts(context),
            ModelFinding::Custom(custom) => custom.texts(context),
        }
    }

    /// The finding as its producer wrote it, where it is a [`Custom`].
    pub fn custom(&self) -> Option<&Custom> {
        match self {
            ModelFinding::Custom(custom) => Some(custom),
            ModelFinding::Manifest(_) | ModelFinding::Tree(_) | ModelFinding::Entities(_) => None,
        }
    }

    /// The source, for `commits`, which sets the commit on each finding of a commit.
    pub fn source_mut(&mut self) -> Option<&mut Source> {
        match self {
            ModelFinding::Manifest(found) => found.source.as_mut(),
            ModelFinding::Tree(found) => found.source.as_mut(),
            ModelFinding::Entities(found) => found.source.as_mut(),
            ModelFinding::Custom(custom) => custom.source.as_mut(),
        }
    }

    /// The file it is in, where its source is a file.
    pub fn path(&self) -> Option<&Path> {
        self.source().and_then(Source::path)
    }

    /// Its location as a run prints it, empty for a finding with no place.
    pub fn location(&self) -> String {
        self.source().map(Source::location).unwrap_or_default()
    }

    /// The line the finding starts at, where it has one.
    pub fn line(&self) -> Option<u32> {
        self.source().and_then(Source::line)
    }

    /// The repair as data, where `check --fix` may apply it.
    pub fn fix(&self) -> Option<&Fix> {
        match self {
            ModelFinding::Manifest(found) => found.fix.as_ref(),
            ModelFinding::Tree(found) => found.fix.as_ref(),
            ModelFinding::Entities(found) => found.fix.as_ref(),
            ModelFinding::Custom(custom) => custom.fix.as_ref(),
        }
    }
}

impl From<Custom> for ModelFinding {
    fn from(custom: Custom) -> Self {
        ModelFinding::Custom(custom)
    }
}

impl From<Found<ManifestFinding>> for ModelFinding {
    fn from(found: Found<ManifestFinding>) -> Self {
        ModelFinding::Manifest(found)
    }
}

impl From<Found<TreeFinding>> for ModelFinding {
    fn from(found: Found<TreeFinding>) -> Self {
        ModelFinding::Tree(found)
    }
}

impl From<Found<EntityFinding>> for ModelFinding {
    fn from(found: Found<EntityFinding>) -> Self {
        ModelFinding::Entities(found)
    }
}

impl ModelFinding {
    /// The two lines a run prints: location and statement, then the repair. Internal. Outside this
    /// project pass `&Default::default()`, as for [`ModelFinding::texts`].
    pub fn rendered(&self, context: &RenderContext) -> String {
        let (what, action) = self.texts(context);
        finding_lines(self.source(), &what, &action)
    }
}

/// As [`ModelFinding::rendered`] gives it for `klarch` over the working tree. Internal, like the
/// texts.
impl fmt::Display for ModelFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.rendered(&RenderContext::default()))
    }
}

/// A finding whose text its producer wrote. This is the one an extension raises.
///
/// A finding needs `action` as well as `what`. A report that says only what is wrong leaves every
/// reader to work out the repair, and they come to different ones. Tell two kinds apart by `check`
/// and `name`, never by their text.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Custom {
    /// The check that raised it, as the extension's `checks` names it.
    pub check: &'static str,
    /// The kind of finding, within its check.
    pub name: &'static str,
    /// Where the finding is, or `None` for a finding with no place, such as git failing.
    pub source: Option<Source>,
    /// What is wrong: the defect, stated so a reader needs no other context.
    pub what: String,
    /// What to do about it: the repair.
    pub action: String,
    /// The repair as data, where `check --fix` may apply it. See [`Fix`] for what is admitted.
    pub fix: Option<Fix>,
}

impl Custom {
    /// A finding with its source, if any.
    pub fn new(
        check: &'static str,
        name: &'static str,
        source: Option<Source>,
        what: impl Into<String>,
        action: impl Into<String>,
    ) -> Self {
        Custom {
            check,
            name,
            source,
            what: what.into(),
            action: action.into(),
            fix: None,
        }
    }

    /// The same finding, carrying `fix`.
    #[must_use]
    pub fn with_fix(mut self, fix: Fix) -> Self {
        self.fix = Some(fix);
        self
    }

    /// A finding at a one-based line of a file.
    ///
    /// The path is spelled as [`slashed`] spells it. On Windows that turns a `\` inside a name into
    /// a separator, so use [`Custom::of_a_listed_name`] where such a name is the subject.
    pub fn at(
        check: &'static str,
        name: &'static str,
        file: impl AsRef<Path>,
        line: u32,
        what: impl Into<String>,
        action: impl Into<String>,
    ) -> Self {
        Custom::new(
            check,
            name,
            Some(Source::file(
                spelled(file.as_ref()),
                Some(Region::line(line)),
            )),
            what,
            action,
        )
    }

    /// A finding about a file as a whole, with no line to point at. The path is spelled as
    /// [`Custom::at`] says.
    pub fn in_file(
        check: &'static str,
        name: &'static str,
        file: impl AsRef<Path>,
        what: impl Into<String>,
        action: impl Into<String>,
    ) -> Self {
        Custom::new(
            check,
            name,
            Some(Source::file(spelled(file.as_ref()), None)),
            what,
            action,
        )
    }

    /// A finding about a file whose name is the subject. The path stays as git listed it.
    ///
    /// A commit or an index written on another system can list a name that holds `\`. On Windows,
    /// [`slashed`] would turn it into the path of another file.
    pub fn of_a_listed_name(
        check: &'static str,
        name: &'static str,
        file: &Path,
        what: impl Into<String>,
        action: impl Into<String>,
    ) -> Self {
        Custom::new(
            check,
            name,
            Some(Source::file(file.to_path_buf(), None)),
            what,
            action,
        )
    }

    /// Its two texts as written. No context changes them.
    pub fn texts(&self, _: &RenderContext) -> (String, String) {
        (self.what.clone(), self.action.clone())
    }
}

impl fmt::Display for Custom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&finding_lines(
            self.source.as_ref(),
            &self.what,
            &self.action,
        ))
    }
}

/// A finding's two lines: its location and statement, then its repair. Internal, like the texts.
///
/// A line break in `what` is escaped, since a path out of the manifest can hold one, and readers
/// take the output line by line. `action` is printed as given.
pub fn finding_lines(source: Option<&Source>, what: &str, action: &str) -> String {
    let location = source.map(Source::location).unwrap_or_default();
    format!("{location}  {}\n    → {action}", escaped(what))
}

/// A repair as data: the whole text a file is to hold, or its removal.
///
/// `check --fix` admits only the kinds that `design@check@fix-scope` lists. An extension may give a
/// [`Fix::Write`] of a file that its own generated list names, with exactly the text its generator
/// computed. The path is project-relative, with no `.` or `..` component, and passes through no
/// symbolic link.
///
/// One refused fix refuses all of them. `check --fix` then writes nothing and exits 2, so a wrong
/// fix of an extension blocks every `check --fix` of the project.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Fix {
    /// Write `text` at `path`, creating the file where it is absent.
    Write {
        /// The project-relative path written.
        path: PathBuf,
        /// The whole text the file holds afterwards.
        text: String,
    },
    /// Request removal. Only a destination listed for retirement can be removed.
    Remove {
        /// The project-relative path removed.
        path: PathBuf,
    },
}

impl Fix {
    /// The file the fix writes or removes.
    pub fn path(&self) -> &Path {
        match self {
            Fix::Write { path, .. } | Fix::Remove { path } => path,
        }
    }
}

/// Where a finding is: in a file or in a commit message, and in which commit where a run judges
/// one.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Source {
    /// A file, and a region of it or none for the whole file. The file need not exist, since a
    /// missing one is often the problem.
    File {
        /// The commit whose tree holds the file, which `commits` sets.
        commit: Option<CommitId>,
        /// Project-relative, spelled as its producer spells it.
        path: PathBuf,
        /// The lines, or none for the whole file.
        region: Option<Region>,
    },
    /// A commit message, and a region of it, or none for the whole message.
    Message {
        /// The commit whose message it is, which `commits` sets.
        commit: Option<CommitId>,
        /// The lines, counted from the subject's, or none.
        region: Option<Region>,
    },
}

impl Source {
    /// A file of the tree a run judges, and its region.
    pub fn file(path: PathBuf, region: Option<Region>) -> Self {
        Source::File {
            commit: None,
            path,
            region,
        }
    }

    /// The file, where the source is one.
    pub fn path(&self) -> Option<&Path> {
        match self {
            Source::File { path, .. } => Some(path),
            Source::Message { .. } => None,
        }
    }

    /// The one-based line its region starts at, where it has one.
    pub fn line(&self) -> Option<u32> {
        match self {
            Source::File { region, .. } | Source::Message { region, .. } => {
                region.map(|r| r.start.line)
            }
        }
    }

    /// The commit, where the source is one commit's.
    pub fn commit(&self) -> Option<&CommitId> {
        match self {
            Source::File { commit, .. } | Source::Message { commit, .. } => commit.as_ref(),
        }
    }

    /// Set the commit. `commits` does so for each finding of a commit's tree or message, so a check
    /// never needs to.
    pub fn set_commit(&mut self, id: CommitId) {
        match self {
            Source::File { commit, .. } | Source::Message { commit, .. } => *commit = Some(id),
        }
    }

    /// `file:line`, or the file alone where there is no line. With a commit, a file is prefixed
    /// with `commit <short>: ` and a message is `commit <short>`, with `:line` where it has one.
    ///
    /// Terminals turn this into a link, so every check uses it rather than a format of its own. It
    /// is always one line. A line break in the file's name is written as `\n` or `\r`, since
    /// readers take the output line by line. The finding that refuses such a name is the usual way
    /// for one to arrive here.
    pub fn location(&self) -> String {
        let place = match self {
            Source::File { commit, path, .. } => {
                let file = escaped(&path.to_string_lossy());
                match commit {
                    Some(c) => format!("commit {}: {file}", c.short()),
                    None => file,
                }
            }
            Source::Message { commit, .. } => match commit {
                Some(c) => format!("commit {}", c.short()),
                None => "the commit message".to_string(),
            },
        };
        match self.line() {
            Some(n) => format!("{place}:{n}"),
            None => place,
        }
    }
}

/// Put the findings of one family in the order a run prints them: those with no source, then those
/// of a commit message, then files by path, a file as a whole before its lines.
///
/// Findings with the same key keep their order. Sort a family before `commits` sets a commit on its
/// findings. The commit is no part of the key, and `commits` keeps its commits in order by
/// appending.
pub fn sort_by_source<T>(findings: &mut [T], source: impl Fn(&T) -> Option<&Source>) {
    findings.sort_by(|a, b| order_key(source(a)).cmp(&order_key(source(b))));
}

/// The key of [`sort_by_source`].
fn order_key(source: Option<&Source>) -> Option<(Option<&Path>, Option<Position>)> {
    source.map(|s| match s {
        Source::Message { region, .. } => (None, region.map(|r| r.start)),
        Source::File { path, region, .. } => (Some(path.as_path()), region.map(|r| r.start)),
    })
}

/// A commit, by its full object name as git prints it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CommitId(pub String);

impl CommitId {
    /// The first seven characters, as `commits` prints a commit.
    pub fn short(&self) -> &str {
        &self.0[..7.min(self.0.len())]
    }
}

/// The lines a finding covers, from its start to its end, both included.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Region {
    /// The first position.
    pub start: Position,
    /// The last position.
    pub end: Position,
}

impl Region {
    /// One line, with no column.
    pub fn line(line: u32) -> Self {
        let at = Position { line, column: None };
        Region { start: at, end: at }
    }

    /// The lines from `start` to `end`, both included, with no column.
    pub fn lines(start: u32, end: u32) -> Self {
        Region {
            start: Position {
                line: start,
                column: None,
            },
            end: Position {
                line: end,
                column: None,
            },
        }
    }
}

/// A place in a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Position {
    /// One-based, as an editor counts.
    pub line: u32,
    /// A byte offset in the line, where the producer knows it.
    pub column: Option<u32>,
}

/// What a finding's texts depend on: the project's command, and the tree the run judged. Both
/// appear in a repair that names a command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderContext {
    /// The project's declared command, as `Manifest::command` gives it.
    pub command: String,
    /// The tree the run judged.
    pub judged: Judged,
}

impl Default for RenderContext {
    /// `klarch` over the working tree, for a finding that is printed outside a run.
    fn default() -> Self {
        RenderContext {
            command: crate::manifest::DEFAULT_COMMAND.to_string(),
            judged: Judged::WorkingTree,
        }
    }
}

/// The tree a run judges. It decides which command repairs a generated file: `generate` for the
/// working tree and for a commit, where it runs inside an edit of history, and `generate --staged`
/// for the index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Judged {
    /// `check`, `check --fix` and every command that reads the working tree.
    WorkingTree,
    /// `check --staged`: the tree git's index would commit.
    Index,
    /// One commit's tree, under `commits`.
    Commit,
}

/// A project-relative path with `/` between its segments on every system, as git, a reference and a
/// Markdown link spell it. Use it wherever such a path is printed or written into a repair, so that
/// a repair copied on Windows also works on Linux.
///
/// Never give it an absolute path or one that the user typed. Those are printed as the system
/// writes them, per `design@knowledge-architect@printed-paths-with-slashes`. On Windows it replaces
/// every `\`, even one that is part of a name git listed. Bytes that are not UTF-8 become
/// replacement characters.
// Not in `git`, because printing a path is no operation on a repository.
pub fn slashed(path: &Path) -> String {
    respelled(&path.to_string_lossy(), cfg!(windows))
}

/// The path as [`slashed`] spells it on Windows. Elsewhere it is untouched, so that a name that is
/// not UTF-8 keeps its bytes.
fn spelled(path: &Path) -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(slashed(path))
    } else {
        path.to_path_buf()
    }
}

/// `/` in place of `\` where `windows`. Elsewhere `\` is a character of a name.
fn respelled(text: &str, windows: bool) -> String {
    if windows {
        text.replace('\\', "/")
    } else {
        text.to_owned()
    }
}

/// The text with each line break written as `\n` or `\r`.
pub fn escaped(text: &str) -> String {
    text.replace('\n', "\\n").replace('\r', "\\r")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn location(custom: &Custom) -> String {
        custom
            .source
            .as_ref()
            .map(Source::location)
            .unwrap_or_default()
    }

    /// Without the commit, a reader of `commits` could not tell which revision to repair.
    #[test]
    fn a_commit_s_source_is_named_by_the_commit() {
        let id = CommitId("0123456789abcdef".to_string());
        let mut file = Source::file(PathBuf::from("docs/a.md"), Some(Region::line(3)));
        file.set_commit(id.clone());
        assert_eq!(file.location(), "commit 0123456: docs/a.md:3");
        let message = Source::Message {
            commit: Some(id),
            region: None,
        };
        assert_eq!(message.location(), "commit 0123456");
    }

    /// A run would otherwise scatter the findings of one file, or swap two that stand on one line.
    #[test]
    fn a_family_is_ordered_by_source_and_keeps_ties_in_place() {
        let file = |path: &str, line: Option<u32>| {
            Some(Source::file(PathBuf::from(path), line.map(Region::line)))
        };
        let message = Some(Source::Message {
            commit: None,
            region: Some(Region::line(2)),
        });
        let mut found = vec![
            ("b:1", file("b.md", Some(1))),
            ("a:7", file("a.md", Some(7))),
            ("a:2", file("a.md", Some(2))),
            ("message", message),
            ("a:2 again", file("a.md", Some(2))),
            ("a", file("a.md", None)),
            ("none", None),
        ];
        sort_by_source(&mut found, |(_, s)| s.as_ref());
        let order: Vec<&str> = found.iter().map(|(name, _)| *name).collect();
        assert_eq!(
            order,
            ["none", "message", "a", "a:2", "a:2 again", "a:7", "b:1"]
        );

        // A short slice can keep its order even under an unstable sort. This one does not.
        let mut ties: Vec<(u32, Option<Source>)> = (0..500)
            .map(|n| (n, file("a.md", Some((n * 7919) % 13))))
            .collect();
        sort_by_source(&mut ties, |(_, s)| s.as_ref());
        let line = |t: &(u32, Option<Source>)| t.1.as_ref().and_then(Source::line);
        let kept = ties
            .windows(2)
            .all(|w| line(&w[0]) < line(&w[1]) || w[0].0 < w[1].0);
        assert!(kept, "a tie left the order it was found in");
    }

    #[test]
    fn a_located_finding_renders_file_line_then_the_action() {
        let f = Custom::at(
            "test",
            "test",
            "crates/an-engine/docs/design.md",
            604,
            "`an-engine#staging-not-mutation` is defined twice",
            "delete one definition; a reference resolves to exactly one anchor",
        );
        assert_eq!(location(&f), "crates/an-engine/docs/design.md:604");
        assert_eq!(
            f.to_string(),
            "crates/an-engine/docs/design.md:604  `an-engine#staging-not-mutation` is defined twice\n    \
             → delete one definition; a reference resolves to exactly one anchor"
        );
    }

    #[test]
    fn a_line_break_in_the_path_is_escaped_so_the_finding_stays_one_line() {
        let f = Custom::in_file(
            "test",
            "test",
            "docs/a\nb\rc.md",
            "two anchors sit at `pa\npers`",
            "action",
        );
        assert_eq!(location(&f), "docs/a\\nb\\rc.md");
        assert!(
            f.to_string()
                .starts_with("docs/a\\nb\\rc.md  two anchors sit at `pa\\npers`\n"),
            "{f}"
        );
        let shown = f.to_string();
        assert_eq!(
            shown.lines().count(),
            2,
            "the location and the action, and nothing the path adds: {shown:?}"
        );
    }

    /// On Unix `\` is a character of a name, so replacing it there would name another file.
    #[test]
    fn a_path_is_respelled_with_slashes_under_windows_rule_alone() {
        let mixed = "docs\\design/a\\b.md";
        assert_eq!(respelled(mixed, true), "docs/design/a/b.md");
        assert_eq!(respelled(mixed, false), mixed);
        assert_eq!(respelled("docs/a b.md", true), "docs/a b.md");
    }

    /// Each system shows its own half of this. A finding about a listed name keeps its `\`
    /// everywhere.
    #[test]
    fn a_finding_s_file_is_spelled_by_the_system_s_rule_unless_its_name_is_the_subject() {
        let path = Path::new(r"docs\a.md");
        let printed = if cfg!(windows) {
            "docs/a.md"
        } else {
            r"docs\a.md"
        };
        assert_eq!(slashed(path), printed);
        assert_eq!(
            location(&Custom::at("test", "test", path, 1, "", "")),
            format!("{printed}:1")
        );
        assert_eq!(
            location(&Custom::in_file("test", "test", path, "", "")),
            printed
        );
        assert_eq!(
            location(&Custom::of_a_listed_name("test", "test", path, "", "")),
            r"docs\a.md"
        );
    }

    #[test]
    fn a_whole_file_finding_omits_the_colon_rather_than_inventing_a_line() {
        let f = Custom::in_file(
            "test",
            "test",
            "crates/a-library/docs/open-issues.md",
            "the component carries no tripwires.md",
            "create it, or stop declaring the directory a component",
        );
        assert_eq!(location(&f), "crates/a-library/docs/open-issues.md");
        assert!(!f.to_string().contains(":0"));
    }
}
