//! The findings of phase 2, the tree read against the manifest: one variant per kind, its bricks
//! as fields, and the texts each renders, per `design@knowledge-architect@a-finding-is-an-enum-of-kinds`.
//!
//! Internal, as the text a variant renders is: a consumer reads a finding through
//! [`ModelFinding`](crate::ModelFinding)'s methods, and an extension builds only its `Custom`.

use std::path::{Path, PathBuf};

use crate::citation_free::Level;
use crate::entity::EntryRefusal;
use crate::finding::RenderContext;
use crate::manifest::{
    keyed_table, ITEM_REGISTER, MANIFEST_NAME, PLANS_DIR, PLAN_REGISTER, PRINCIPLE_REGISTER,
};
use crate::slashed;
use crate::source::Trouble;
use crate::walk::NameRefusal;

/// A finding of phase 2: a file the walk could not read or refused, an anchor or a register home
/// that is not there or not in its shape, a home a walk row keeps out, a declared path nothing
/// answers to.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TreeFinding {
    /// The root CLAUDE.md is kept out of the walk, by a walk row, an extension's generated list,
    /// or both.
    RootInstructionsOutsideWalk {
        /// A row of `[walk]` keeps it out.
        by_row: bool,
        /// An extension generates it.
        by_extension: bool,
    },
    /// A document whose parse cannot be trusted, with the cause the parse names.
    Unparsed {
        /// The cause, with its repair.
        trouble: Trouble,
    },
    /// A heading markdown reads that the checker does not read.
    UnreadHeading,
    /// The plans directory is not there.
    NoPlansDirectory {
        /// The plans directory.
        path: PathBuf,
    },
    /// A declared anchor is not there.
    AnchorMissing {
        /// The anchor's path.
        path: PathBuf,
    },
    /// A Component lacks one of the documents every Component carries.
    ComponentDocumentMissing {
        /// The Component's name.
        component: String,
        /// The document's name.
        document: String,
        /// The Component is the project's root, which no manifest row lists.
        root: bool,
    },
    /// A directory stands where a Component's document belongs.
    DocumentIsDirectory {
        /// The document's path.
        path: PathBuf,
    },
    /// The plans directory has no README.md.
    NoPlansReadme,
    /// A directory stands where the plans directory's README.md belongs.
    PlansReadmeIsDirectory {
        /// The README's path.
        readme: PathBuf,
    },
    /// A Directory register's home is not there.
    NoEntryDirectoryHome {
        /// The anchor that carries it.
        anchor: String,
        /// The register.
        register: String,
    },
    /// A file register's directory is not there.
    NoFileHome {
        /// The anchor that carries it.
        anchor: String,
        /// The register.
        register: String,
    },
    /// A file in a plan's directory that is no markdown document and sits outside its material/.
    StrayInPlan {
        /// The file.
        path: PathBuf,
        /// The plan's directory.
        plan: PathBuf,
    },
    /// A directory of an entry home, or of the plans directory, holding no README.md.
    NoEntryReadme {
        /// The directory.
        path: PathBuf,
        /// The register.
        register: String,
        /// The home directory's name.
        listing: String,
    },
    /// An entry directory whose name makes it no anchor.
    EntryNotAnchor {
        /// The register.
        register: String,
        /// The directory's name.
        name: String,
        /// Why the name is refused, as the entry table gives it.
        why: EntryRefusal,
        /// The anchor that carries the register's home.
        parent: String,
    },
    /// A subdirectory of an entry of a declared Directory register.
    EntrySubdirectory {
        /// The subdirectory.
        path: PathBuf,
        /// The register.
        register: String,
    },
    /// A register.toml in an entry of a declared Directory register.
    EntryConfig {
        /// The register.
        register: String,
    },
    /// A path in an entry home, or in the plans directory, that is none of what it holds.
    StrayInEntries {
        /// The path.
        path: PathBuf,
        /// The register.
        register: String,
        /// The home directory's name.
        listing: String,
    },
    /// A heading register's home is there in neither shape.
    NoHeadingHome {
        /// The anchor.
        anchor: String,
        /// The register.
        register: String,
        /// The file shape's path.
        file: PathBuf,
        /// The directory shape's path.
        dir: PathBuf,
    },
    /// A heading register's home is there in both shapes.
    TwoHeadingHomes {
        /// The anchor.
        anchor: String,
        /// The file shape's path.
        file: PathBuf,
        /// The directory shape's path.
        dir: PathBuf,
    },
    /// A heading register's directory home has no README.md.
    NoHeadingReadme {
        /// The register.
        register: String,
        /// The directory home.
        dir: PathBuf,
    },
    /// A directory stands where a heading register's directory home keeps its README.md.
    HeadingReadmeIsDirectory {
        /// The register.
        register: String,
        /// The directory home.
        dir: PathBuf,
        /// The README's path.
        readme: PathBuf,
    },
    /// A file register kept in the retired single file.
    RetiredFileHome {
        /// The single file.
        file: PathBuf,
        /// The register.
        register: String,
        /// The directory it belongs in.
        dir: PathBuf,
    },
    /// A walk row takes a register home out of the walk.
    HomeOutsideWalk {
        /// The walk list holding the row.
        list: WalkList,
        /// The row.
        path: PathBuf,
        /// The register.
        register: String,
        /// The anchor that carries it.
        anchor: String,
    },
    /// A glob of `[walk.citation-free] entries` that matches only installed files that are not
    /// markdown.
    GlobMatchesUnreadInstalled {
        /// The glob.
        glob: String,
    },
    /// A glob of `[walk.citation-free]` that matches no file it is matched against.
    GlobMatchesNothing {
        /// The glob.
        glob: String,
        /// Its level.
        level: Level,
    },
    /// A walked file a glob of each level of `[walk.citation-free]` matches.
    MatchedAtBothLevels {
        /// The glob of `all`.
        all: String,
        /// The glob of `entries`.
        entries: String,
    },
    /// A location declared at a path that is a file.
    LocationIsFile {
        /// The location's name.
        name: String,
        /// Its path.
        path: PathBuf,
    },
    /// A declared path that does not exist.
    DeclaredPathMissing {
        /// The declaration's list, as a finding names it: a walk list or an extension's.
        list: String,
        /// The path.
        path: PathBuf,
    },
    /// A file git both tracks and ignores.
    TrackedAndIgnored,
    /// `[changelog] assembled` names a path another generated file takes.
    AssembledPathTaken {
        /// The assembled changelog's path.
        path: PathBuf,
    },
    /// A symlink at a path a generated file belongs at.
    GeneratedSymlink {
        /// The link, as git lists it.
        path: PathBuf,
    },
    /// A symlink.
    Symlink {
        /// The link, as git lists it.
        path: PathBuf,
    },
    /// A gitlink.
    Gitlink {
        /// The submodule, as git lists it.
        path: PathBuf,
    },
    /// A file outside the walk that git lists and the working tree does not hold.
    OutsideMissing,
    /// A path outside the walk that git lists and the working tree holds as a directory.
    OutsideDirectory,
    /// A file outside the walk whose bytes could not be had.
    OutsideUnreadable {
        /// The reason, git's or the reading error's.
        reason: String,
    },
    /// A file whose name the walk refuses.
    RefusedName {
        /// Why, where the walk names a reason.
        why: Option<NameRefusal>,
    },
    /// A home, in a Component other than the root, of a register the root alone carries.
    ForeignRootHome {
        /// The home.
        home: PathBuf,
        /// The register.
        register: String,
        /// The Component.
        component: String,
        /// The home holds a slugged heading, at any level.
        holds_entries: bool,
    },
}

/// A list of `[walk]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WalkList {
    /// `skip-dirs`.
    SkipDirs,
    /// `exclude`.
    Exclude,
    /// `skip-files`.
    SkipFiles,
}

impl WalkList {
    /// The list as a finding names it.
    pub fn label(self) -> &'static str {
        match self {
            WalkList::SkipDirs => "[walk] skip-dirs",
            WalkList::Exclude => "[walk] exclude",
            WalkList::SkipFiles => "[walk] skip-files",
        }
    }
}

impl TreeFinding {
    /// What is wrong, and what to do about it. No context changes them.
    pub fn texts(&self, context: &RenderContext) -> (String, String) {
        let s = |p: &Path| slashed(p);
        match self {
            TreeFinding::RootInstructionsOutsideWalk {
                by_row,
                by_extension,
            } => {
                let mut repairs = Vec::new();
                if *by_row {
                    repairs.push("remove the row of [walk] that keeps it out");
                }
                if *by_extension {
                    repairs.push(
                        "change the table of the extension that generates it, so that it \
                         generates another file",
                    );
                }
                (
                    "the root CLAUDE.md is outside the walk, so the model lacks what it defines \
                     and its import of the installed primer cannot be read"
                        .to_string(),
                    format!(
                        "{}; or, where the project runs no agent under the `claude` harness, \
                         declare `harness = []` in [agents]",
                        repairs.join(", and ")
                    ),
                )
            }
            TreeFinding::Unparsed { trouble } => trouble.texts(),
            TreeFinding::UnreadHeading => (
                "markdown reads a heading here that the checker does not read".to_string(),
                "write it as a line that opens with `#` marks and holds text, with no list or \
                 block-quote marker before them; where a line of `-` or `=` under it is meant \
                 as no heading, put a blank line above that line"
                    .to_string(),
            ),
            TreeFinding::NoPlansDirectory { path } => (
                format!("the plans directory `{}` does not exist", s(path)),
                "create it with a README.md and an index.md; the tool constructs the anchor \
                 `plans` there in every project, and each plan is a directory of it holding its \
                 README.md"
                    .to_string(),
            ),
            TreeFinding::AnchorMissing { path } => (
                format!("`{}` is declared an anchor and does not exist", s(path)),
                format!("create it, or stop declaring it in {MANIFEST_NAME}"),
            ),
            TreeFinding::ComponentDocumentMissing {
                component,
                document,
                root,
            } => (
                format!("the component `{component}` carries no {document}"),
                // The root is no member of `[project] components`, so the repair that stops
                // listing a Component cannot be carried out there.
                if *root {
                    "create it; every component carries the same documents, the project's root \
                     included"
                        .to_string()
                } else {
                    format!(
                        "create it, or stop listing the component in {MANIFEST_NAME} [project]; \
                         every component carries the same documents"
                    )
                },
            ),
            TreeFinding::DocumentIsDirectory { path } => (
                format!("`{}` is a directory wearing the document's name", s(path)),
                "the component documents are files; move the directory aside and create the file"
                    .to_string(),
            ),
            TreeFinding::NoPlansReadme => (
                "the plans directory has no README.md".to_string(),
                "create it; it says what the plans directory holds, and keeps it in git while no \
                 plan is open"
                    .to_string(),
            ),
            TreeFinding::PlansReadmeIsDirectory { readme } => (
                format!(
                    "the plans directory has no README.md: `{}` is a directory",
                    s(readme)
                ),
                "move the directory aside and create the file; it says what the plans directory \
                 holds"
                    .to_string(),
            ),
            TreeFinding::NoEntryDirectoryHome { anchor, register } => (
                format!("the anchor `{anchor}` carries no {register} directory"),
                "create it with a README.md and an index.md; each of its entries is a directory \
                 holding a README.md"
                    .to_string(),
            ),
            TreeFinding::NoFileHome { anchor, register } => (
                format!("the anchor `{anchor}` carries no {register} directory"),
                "create it with a README.md and an index.md; a file register keeps one file per \
                 entry, and the README is what keeps the directory in git"
                    .to_string(),
            ),
            TreeFinding::StrayInPlan { path, plan } => (
                format!(
                    "`{}` sits in the plan `{}`, which holds markdown documents and, under its \
                     material/, files of any kind",
                    s(path),
                    s(plan)
                ),
                format!(
                    "write it as a markdown document, or move it into `{}/material/`, where a \
                     file defines nothing and stays outside the content checks while a link \
                     into it still resolves",
                    s(plan)
                ),
            ),
            TreeFinding::NoEntryReadme {
                path,
                register,
                listing,
            } => (
                format!(
                    "`{}` holds no README.md, so it is no {}",
                    s(path),
                    noun(register)
                ),
                if register == PLAN_REGISTER {
                    format!(
                        "create its README.md, the plan's document, or move the directory out of \
                         {PLANS_DIR}/"
                    )
                } else {
                    format!(
                        "create its README.md, the entry's document, or move the directory out of \
                         {listing}/"
                    )
                },
            ),
            TreeFinding::EntryNotAnchor {
                register,
                name,
                why,
                parent,
            } => (
                format!(
                    "the {} `{name}` is no anchor: its name {}",
                    noun(register),
                    why.clause()
                ),
                if register == PLAN_REGISTER {
                    format!(
                        "rename the directory; a plan is cited `{PLAN_REGISTER}@{parent}@<id>` and \
                         its items `{ITEM_REGISTER}@<id>@<slug>`, so its name must not read as \
                         anything else"
                    )
                } else {
                    format!(
                        "rename the directory; the entry is cited `{register}@{parent}@<id>` and \
                         what it carries `<kind>@<id>@<entry>`, so its name must not read as \
                         anything else"
                    )
                },
            ),
            TreeFinding::EntrySubdirectory { path, register } => (
                format!("`{}` is a subdirectory of a {}", s(path), noun(register)),
                "move its files up beside the entry's README; an entry holds its README and the \
                 files of what it carries, ungrouped"
                    .to_string(),
            ),
            TreeFinding::EntryConfig { register } => (
                format!("a {} directory holds no register.toml", noun(register)),
                "delete it; what an entry carries sits beside its README, ungrouped".to_string(),
            ),
            TreeFinding::StrayInEntries {
                path,
                register,
                listing,
            } => (
                format!(
                    "`{}` sits in {listing}/, which holds its README.md, its index.md and one \
                     directory per {}",
                    s(path),
                    noun(register)
                ),
                if register == PLAN_REGISTER {
                    "a plan is a directory holding its README.md; move a plan written as a file to \
                     `<id>/README.md` here, and anything else out"
                } else {
                    "an entry is a directory holding its README.md; move anything else out"
                }
                .to_string(),
            ),
            TreeFinding::NoHeadingHome {
                anchor,
                register,
                file,
                dir,
            } => (
                format!("the anchor `{anchor}` carries no {register} home"),
                format!(
                    "create `{}`, or `{}/` with a README.md; a heading register keeps its entries \
                     in exactly one of the two",
                    s(file),
                    s(dir)
                ),
            ),
            TreeFinding::TwoHeadingHomes { anchor, file, dir } => (
                format!(
                    "the anchor `{anchor}` carries both `{}` and `{}`",
                    s(file),
                    s(dir)
                ),
                "keep exactly one home; with two, an entry lands in either and the reader who \
                 finds the other acts on half the register"
                    .to_string(),
            ),
            TreeFinding::NoHeadingReadme { register, dir } => (
                format!("the {register} directory `{}` has no README.md", s(dir)),
                "create it; the README is the directory home's head — an introduction, and a \
                 bullet list of markdown links naming every subdocument"
                    .to_string(),
            ),
            TreeFinding::HeadingReadmeIsDirectory {
                register,
                dir,
                readme,
            } => (
                format!(
                    "the {register} directory `{}` has no README.md: `{}` is a directory",
                    s(dir),
                    s(readme)
                ),
                "move the directory aside and create the file; the README is the directory home's \
                 head — an introduction, and a bullet list of markdown links naming every \
                 subdocument"
                    .to_string(),
            ),
            TreeFinding::RetiredFileHome {
                file,
                register,
                dir,
            } => (
                format!(
                    "`{}` is the retired file shape of the {register} register",
                    s(file)
                ),
                format!(
                    "split it into `{}/`, one file per entry, with a README.md and an index.md",
                    s(dir)
                ),
            ),
            TreeFinding::HomeOutsideWalk {
                list,
                path,
                register,
                anchor,
            } => (
                format!(
                    "`{}` in {} takes the {register} register of `{anchor}` out of the walk",
                    s(path),
                    list.label()
                ),
                "delete the row, or move the register home out from under it; a home no document \
                 of is walked is a register every assertion passes over in silence"
                    .to_string(),
            ),
            TreeFinding::GlobMatchesUnreadInstalled { glob } => (
                format!(
                    "`{glob}` in [walk.citation-free] entries matches only installed files that \
                     are not markdown, which no level reads"
                ),
                "delete the glob, or correct it so it matches a file the walk reads or an \
                 installed markdown copy: the level reads the installed primer, skills and \
                 agents, and no saved workflow"
                    .to_string(),
            ),
            TreeFinding::GlobMatchesNothing { glob, level } => {
                let (what, files) = match level {
                    Level::All => ("matches no file the walk reads", "a file the walk reads"),
                    Level::Entries => (
                        "matches no file the walk reads and no installed copy",
                        "a file the walk reads or an installed markdown copy",
                    ),
                };
                (
                    format!("`{glob}` in [walk.citation-free] {} {what}", level.key()),
                    format!(
                        "delete the glob, or correct it so it matches {files}; a glob that \
                         matches nothing declares nothing, and silently covers whatever is \
                         created at a matching path next. An installed copy is matched by \
                         `entries` alone"
                    ),
                )
            }
            TreeFinding::MatchedAtBothLevels { all, entries } => (
                format!(
                    "the file is matched by `{all}` in [walk.citation-free] all and by \
                     `{entries}` in [walk.citation-free] entries"
                ),
                "narrow one of the two globs so that the file is declared at one level: `all` \
                 refuses every reference, and `entries` admits what every project \
                 holds"
                    .to_string(),
            ),
            TreeFinding::LocationIsFile { name, path } => (
                format!(
                    "{} names `{}`, which is a file",
                    keyed_table("locations", name),
                    s(path)
                ),
                "a location is a directory carrying register homes; point it at one".to_string(),
            ),
            TreeFinding::DeclaredPathMissing { list, path } => (
                format!("`{}` is declared in {list} and does not exist", s(path)),
                "delete the row, or restore what it names; a declaration nothing checks silently \
                 covers whatever is created at that path next. What git ignores is outside the \
                 listing the walk reads and is never declared here"
                    .to_string(),
            ),
            TreeFinding::TrackedAndIgnored => (
                "git tracks this file and the ignore rules also cover it".to_string(),
                "untrack the file, or narrow the ignore rule that covers it; while both hold, the \
                 walk reads the file and a path reference to it is asserted, which is the reverse \
                 of what the ignore rule says"
                    .to_string(),
            ),
            TreeFinding::AssembledPathTaken { path } => (
                format!(
                    "[changelog] assembled names `{}`, which another generated file takes",
                    s(path)
                ),
                "name a path no register index and no extension's generated file takes".to_string(),
            ),
            // Printed as git lists it: a link's name can be one the walk refuses.
            TreeFinding::GeneratedSymlink { path } => (
                format!(
                    "`{}` is a symlink where a generated file belongs",
                    path.to_string_lossy()
                ),
                format!(
                    "remove the link, from the index too where it is staged, then write the \
                     generated file in its place: `{command} index` writes it into the working \
                     tree, and `{command} index --staged` into the index",
                    command = context.command
                ),
            ),
            TreeFinding::Symlink { path } => (
                format!(
                    "`{}` is a symlink, and the walk reads no document through one",
                    path.to_string_lossy()
                ),
                "replace it with the file it points at, or with a reference to that file; a \
                 checkout without symlinks holds the target's path as text here, so two readers \
                 of this tree would judge two documents. Name it in [walk] skip-files to keep it"
                    .to_string(),
            ),
            TreeFinding::Gitlink { path } => (
                format!(
                    "`{}` is a submodule, and the walk reads nothing under it",
                    path.to_string_lossy()
                ),
                "name it in [walk] exclude to declare the silence; the tool models no submodule, \
                 and the checker's open issues hold the question"
                    .to_string(),
            ),
            TreeFinding::OutsideMissing => (
                "git lists this file and the working tree does not hold it".to_string(),
                "stage the deletion, or restore the file".to_string(),
            ),
            TreeFinding::OutsideDirectory => (
                "git lists this path and the working tree holds a directory there: a repository \
                 nested in this one, whose files no check reads, or a tracked file replaced by a \
                 directory"
                    .to_string(),
                "for a nested repository, name it in an ignore rule or in [walk] skip-dirs to \
                 declare the silence; for a replaced file, stage the change or restore the file"
                    .to_string(),
            ),
            TreeFinding::OutsideUnreadable { reason } => (
                format!(
                    "this file is outside the walk and could not be read, so no check judged what \
                     it says: {reason}"
                ),
                // Two causes, two repairs, per `design@check@finding-names-the-repair`: the
                // working tree refuses the file, as a permission does, or, in a snapshot, git's
                // object store lacks its blob, which only git can restore. The reason says which.
                format!(
                    "where the working tree refuses the file, make it readable to the user running \
                     the check, or name it in [walk] skip-files to keep it unchecked; where git's \
                     object store holds no blob for it, {}",
                    crate::source::NO_BLOB_REPAIR
                ),
            ),
            TreeFinding::RefusedName { why } => (
                format!(
                    "this file's name {}, and no check read it",
                    why.as_ref()
                        .map_or_else(|| "is refused".to_string(), NameRefusal::text)
                ),
                "rename the file; a name with a line break in it fits on no output line and in no \
                 reference, and Windows creates no file under a name it forbids. Name it in [walk] \
                 skip-files or in an ignore rule to keep it as it is"
                    .to_string(),
            ),
            TreeFinding::ForeignRootHome {
                home,
                register,
                component,
                holds_entries,
            } => (
                format!(
                    "`{}` is a home of the {register} register in the component `{component}`, \
                     which the project's root alone carries",
                    s(home)
                ),
                if *holds_entries {
                    // The activity that moves an entry is the one its register's entries are written
                    // under: a goal is the owner's, a principle a decision like a head.
                    let through = if register == crate::manifest::ASSUMPTION_REGISTER {
                        "an assumption through the project's decision-recording"
                    } else if register == PRINCIPLE_REGISTER {
                        "a principle through the project's decision-recording"
                    } else {
                        "a goal through the project's goal-setting"
                    };
                    format!(
                        "move each entry to the root's home of the register, {through}, or turn it \
                         into a design head of `{component}`; then delete the home"
                    )
                } else {
                    "inspect and preserve any useful content before removing the misplaced home"
                        .to_string()
                },
            ),
        }
    }
}

/// What one entry of a register's entry home is called: a plan keeps the wording of the plans
/// layout, whose words its findings and planning guidance share.
fn noun(register: &str) -> String {
    if register == PLAN_REGISTER {
        "plan".to_string()
    } else {
        format!("{register} entry")
    }
}
