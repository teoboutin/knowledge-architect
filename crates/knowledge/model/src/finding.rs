//! The one shape every check reports.

use std::fmt;
use std::path::{Path, PathBuf};

use crate::entity::EntityFinding;
use crate::manifest::ManifestFinding;
use crate::tree::TreeFinding;

/// A finding of phases 1 to 3, or of a reader of `model` that judges no tree, such as the resolver.
///
/// One variant per family of `model`, each wrapping that family's enum, and `Custom`, which an
/// extension raises in phase 1, as a complaint of its tables. The variants but `Custom`, and their bricks, are internal to
/// knowledge-architect, as the text they render is; a consumer reads a finding through [`ModelFinding::source`],
/// [`ModelFinding::texts`] and [`ModelFinding::custom`], and an extension builds the variant
/// `Custom` alone. The text a variant renders changes in any release, so a project never pins it.
/// The decisions are `design@knowledge-architect@a-finding-is-an-enum-of-kinds`,
/// `design@knowledge-architect@an-extension-builds-only-custom` and
/// `design@knowledge-architect@printed-output-internal-unless-named`.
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

/// A finding of one family: its kind, with its bricks, where it is, and its repair as data.
///
/// Internal, as the family enums it wraps are.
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
    /// A finding at a one-based line of a file, spelled as [`Custom::at`] spells it.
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

    /// A finding about a file as a whole, spelled as [`Custom::in_file`] spells it.
    pub fn in_file(kind: K, file: impl AsRef<Path>) -> Self {
        Found {
            kind,
            source: Some(Source::file(spelled(file.as_ref()), None)),
            fix: None,
        }
    }

    /// A finding about a file whose name is the subject, printed as git listed it, as
    /// [`Custom::of_a_listed_name`] prints it.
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
    /// A caller outside this project passes `&Default::default()`, the texts of a run of `klarch`
    /// over the working tree: the context's type is internal.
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

    /// The source, where it is mutable: `commits` sets the commit of each finding of a commit.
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
    /// The finding's two lines as the run that judged `context`'s tree prints them: its location
    /// and its statement, then its repair. Internal, as the texts are; a caller outside this project
    /// passes `&Default::default()`, as for the texts.
    pub fn rendered(&self, context: &RenderContext) -> String {
        let (what, action) = self.texts(context);
        finding_lines(self.source(), &what, &action)
    }
}

/// The finding's two lines, rendered for the working tree under the command `klarch`, as
/// [`ModelFinding::rendered`] gives them. Internal, as the texts are.
impl fmt::Display for ModelFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.rendered(&RenderContext::default()))
    }
}

/// A finding whose text its producer wrote, the one an extension raises.
///
/// `what` states the defect and `action` states what to do about it. Both are required: a report
/// that says only what is wrong makes every reader derive the same fix, and deriving it is where
/// they disagree. `check` and `name` say which check raised it, and which kind of finding of that
/// check it is, so a test tells two kinds apart by their names rather than by their text, which is
/// internal.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Custom {
    /// The check that raised it: an extension's check, as its `checks` names it. No family of
    /// knowledge-architect raises a `Custom`: each has variants of its own.
    pub check: &'static str,
    /// The kind of finding, within its check.
    pub name: &'static str,
    /// Where the finding is, or `None` for a finding with no place, such as git failing.
    pub source: Option<Source>,
    /// What is wrong: the defect, stated so a reader needs no other context.
    pub what: String,
    /// What to do about it: the repair.
    pub action: String,
    /// The repair as data, where `check --fix` may apply it: one of the kinds
    /// `design@check@fix-scope` lists, which the applier alone admits, as [`Fix`] says.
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

    /// A finding at a one-based line of a file, spelled as [`slashed`] spells it. On Windows a `\` in a
    /// name that git lists from a commit or an index is lost by it: a caller whose subject is such a
    /// name uses [`Custom::of_a_listed_name`].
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

    /// A finding about a file as a whole, with no line to point at, its file spelled as
    /// [`Custom::at`] spells it.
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

    /// A finding about a file whose name is the subject, printed as git listed it.
    ///
    /// On Windows a name can hold `\` as a character of its own where git lists it from a commit or
    /// an index written on another system. Spelled as [`slashed`] does, it would be another file's.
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

    /// Its two texts, which its producer wrote: no context changes them.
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

/// A finding's two lines: its location and its statement, then its repair. `check` renders the
/// variants of its own families with it. Internal, as the texts are.
///
/// The statement is escaped like the location: a path a check formatted into it — an anchor's path
/// out of the manifest, a declared row — may hold a line break the walk never saw, and the first
/// line is the one a reader takes by line.
pub fn finding_lines(source: Option<&Source>, what: &str, action: &str) -> String {
    let location = source.map(Source::location).unwrap_or_default();
    format!("{location}  {}\n    → {action}", escaped(what))
}

/// A repair as data: the bytes a file of the project is to hold, or its removal.
///
/// A path is project-relative. A fix is applied by the checker's applier alone, which admits only
/// the kinds `design@check@fix-scope` lists, on a listed file, whoever produced the fix. For an
/// extension, that is a [`Fix::Write`] of a file its own generated list names, with the exact text
/// its generator computed. The applier refuses a fix whose path is absolute or holds a `.` or a
/// `..` component, that names no listed file of its kind, that writes other bytes than the listed
/// ones, that writes one file differently from another fix, or whose path passes through a
/// symbolic link. **One refused fix refuses the whole set**: `check --fix` then writes nothing and
/// exits 2, so a wrong fix of an extension blocks every `check --fix` of the project.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Fix {
    /// Write `text` at `path`, creating the file where it is absent.
    Write {
        /// The project-relative path written.
        path: PathBuf,
        /// The whole text the file holds afterwards.
        text: String,
    },
    /// Request removal. The checker refuses every removal, including extension requests.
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

/// Where a finding is: a file of a tree, or a commit message, with the commit where the tree or the
/// message is one commit's.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Source {
    /// A file, which may not exist, as a missing home does, and a region of it, or none for the
    /// file as a whole.
    File {
        /// The commit whose tree holds the file, where the run judged one commit's.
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

    /// Set the commit, as `commits` does for each finding of a commit's tree or message.
    pub fn set_commit(&mut self, id: CommitId) {
        match self {
            Source::File { commit, .. } | Source::Message { commit, .. } => *commit = Some(id),
        }
    }

    /// `file:line`, or the file alone where there is no line; a commit's source is prefixed with
    /// `commit <short>: `, and a message's is `commit <short>`, with `:line` where it has one.
    ///
    /// This is the half a terminal turns into a link, so it is built once here rather than
    /// formatted at each call site where one check would eventually differ from the rest.
    ///
    /// **A finding's first line is one line, whatever the path holds.** A line break in the
    /// file's name is written as `\n` or `\r`, so a reader taking the output by line meets a
    /// finding per line rather than a truncated path and a stray tail. The walk refuses such
    /// a name, so the one finding that reports the refusal is the ordinary way a path
    /// reaches here; the statement is escaped the same way.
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

/// Put one family's findings in the order a run prints them: a finding with no source first; then a commit's message before its files; files by path, then
/// by the region's start, a file as a whole before its lines.
///
/// The sort is stable, so findings with the same key keep the order they were found in. A family
/// is sorted where the run collects it, before `commits` sets a commit on any of them, so the
/// commit is no part of the key: `commits` keeps the order in which it judges its commits by the
/// order it appends their findings.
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

/// What a finding's texts are rendered against: the project's declared command, and the tree the
/// run judged, which decide a repair that names a command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderContext {
    /// The project's declared command, as `Manifest::command` gives it.
    pub command: String,
    /// The tree the run judged.
    pub judged: Judged,
}

impl Default for RenderContext {
    /// The command `klarch`, over the working tree: what a finding prints where no run renders it,
    /// as its `Display` does.
    fn default() -> Self {
        RenderContext {
            command: crate::manifest::DEFAULT_COMMAND.to_string(),
            judged: Judged::WorkingTree,
        }
    }
}

/// The tree a run judges.
///
/// Within one run it fixes the repair of a generated file, so a finding names that one repair,
/// per `design@check@finding-names-the-repair`: the working tree's file is written by `index`,
/// the index's by `index --staged`, and a commit's by a history edit that runs `index`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Judged {
    /// `check`, `check --fix` and every command that reads the working tree.
    WorkingTree,
    /// `check --staged`: the tree git's index would commit.
    Index,
    /// One commit's tree, under `commits`.
    Commit,
}

/// A project-relative path as the tools print it and write it in a repair: with `/` between its
/// segments on every system, as git, a reference and a markdown link spell it, so a repair written
/// on one system resolves on every other.
///
/// Give it a project-relative path alone. On Windows it rewrites every `\` of the text it is given, so a
/// caller prints an absolute path, or one the user gave, as the system writes it, per
/// `design@knowledge-architect@printed-paths-with-slashes`; and so a name that holds `\` as a character,
/// which git can list there from a commit or an index written on another system, is spelled as another
/// file's. A name that is not UTF-8 is decoded with replacement characters.
// It is here, not a public function of `git`, because printing a path is no operation on a
// repository, per `design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`.
pub fn slashed(path: &Path) -> String {
    respelled(&path.to_string_lossy(), cfg!(windows))
}

/// The path as [`slashed`] spells it. Elsewhere than on Windows it is the path itself, so a name that
/// is not UTF-8 stays the bytes it has.
fn spelled(path: &Path) -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(slashed(path))
    } else {
        path.to_path_buf()
    }
}

/// The text of a path, with `/` for the separator `\` where `windows`. Elsewhere `\` is a character
/// of a name, and the text stays as it is.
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

    /// The claim: a source of one commit is named by the commit's short name, its file after it, and a
    /// message's by the commit alone, each with the line where it has one, as `commits` printed its
    /// labels. Mutation checked: `commit {}: {file}` made `{file}`; caught.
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

    /// The claim: inside one family, a finding with no source comes first, then a message, then the
    /// files by path, a file as a whole before its lines and its lines in order; findings with the
    /// same key keep the order they were found in.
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

        // A slice this long, its keys scattered, is past what an unstable sort keeps in place.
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

    /// The claim: a path is spelled with `/` under Windows' rule, and as it is under Unix's, where `\`
    /// is a character of a name. Mutation: the rule swapped.
    #[test]
    fn a_path_is_respelled_with_slashes_under_windows_rule_alone() {
        let mixed = "docs\\design/a\\b.md";
        assert_eq!(respelled(mixed, true), "docs/design/a/b.md");
        assert_eq!(respelled(mixed, false), mixed);
        assert_eq!(respelled("docs/a b.md", true), "docs/a b.md");
    }

    /// The claim: a printed path follows the rule of the system it runs on, and so does a finding's
    /// file, but that of a finding about a listed name, which is printed as git listed it. Each test
    /// machine shows its own half. Mutations: `cfg!(windows)` of `slashed` made `true`, caught where
    /// `\` is a character of a name.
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
