//! Resolves a reference to what it names, or to the cause of its failure.
//!
//! [`table`] looks an entry up, [`path`] and [`planned`] look at the listing of the tree,
//! [`register`] asks which anchor carries a register and [`harness`] finds a skill, an agent or a
//! section. Each returns an [`Outcome`] and writes no finding, per `design@model@resolver-outcome`.
//! Which part of a broken reference its cause names, and what happens to a line number or a
//! fragment after the id, is explained in `design@model@an-unresolved-reference-is-reported`.
//!
//! [`path`] and [`planned`] read Git's answers about ignored paths from the tree they are given, so
//! [`ignore_queries`] has to ask about every path that they look up there.

use std::path::{Path, PathBuf};

use crate::entity::{self, Anchors, Candidate, Entities, Kind, Resolution, ESCAPE_ANCHOR};
use crate::finding::slashed;
use crate::manifest::{Scope, Shape, MANIFEST_NAME, WORK_DIR, WORK_HEADING, WORK_REGISTER};
use crate::model::Model;
use crate::scan::Observation;

use crate::phases::TreeInputs;

/// What a reference names, once it resolves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// An entry the entity table holds, of a table kind or a harness kind.
    Entity,
    /// A register's home under the anchor named, or every Component's under `*`. It may be
    /// missing. Whether it has to exist is for the check of the tree.
    Home,
    /// A path under a named anchor. Where the ignore rules cover it, the tree may not hold it.
    Path(PathBuf),
    /// The copies of a path under `*`, one per Component that carries it under the claimed kind.
    Carried(Vec<PathBuf>),
    /// A required document under `*`, which is accepted whether or not a Component carries it.
    Required,
    /// A path at the escape anchor, which this tree does not hold.
    Elsewhere,
    /// The path the work will create.
    Planned(PathBuf),
}

/// The repair for a skill or an agent that no file defines. A reference in an old revision resolves
/// against the definitions of that revision, so for one of ours the definition is the first thing
/// to restore.
fn missing_owner_repair(kind: impl std::fmt::Display, name: &str) -> String {
    if name.starts_with(crate::manifest::OWNED_PREFIX) {
        format!(
            "restore the definition from the matching historical version if the installed {kind} is missing; otherwise name an \
             existing {kind}, or repair the reference"
        )
    } else {
        format!("name an existing {kind}, or repair the reference")
    }
}

/// Why a reference resolves to nothing.
///
/// Each variant holds what its two texts need beyond the span. A `String` such as `listed` or
/// `carriers` is text ready to print.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Cause {
    // A goals home prints its own repair for most causes. For a new one, see whether
    // `names_an_admitted_form` of `path@check@src/check/references/goals.rs` should let its repair
    // stand, since the compiler will not ask.
    /// A table reference names an anchor nothing declares.
    TableUnknownAnchor {
        /// The anchor as written.
        anchor: String,
        /// The name of every anchor but the working documents, comma-separated.
        listed: String,
    },
    /// A table reference names an anchor that carries no register of its kind.
    AnchorLacksKind {
        /// The anchor as written.
        anchor: String,
        /// The reference's kind.
        kind: String,
        /// The names of the anchors that carry a register of that kind.
        carriers: Vec<String>,
    },
    /// A heading of a working document cited from a file that belongs to none.
    OutsideWork {
        /// The document's id.
        document: String,
        /// The reference to the whole document, which may be cited instead.
        form: String,
        /// The heading's slug, as written.
        slug: String,
    },
    /// A citation of a working document, or of a heading in one, names no document.
    NoWorkingDocument {
        /// The id as written.
        document: String,
    },
    /// No authored file of the working document ends a heading with that slug.
    UndefinedHeading {
        /// The document's id.
        document: String,
        /// The slug as written.
        slug: String,
    },
    /// The anchor carries the register and defines no entry of that id.
    Undefined {
        /// The anchor as written.
        anchor: String,
        /// The reference's kind.
        kind: String,
        /// The id as written.
        id: String,
        /// The register's home, in words, as the repair names it.
        home: String,
    },
    /// A harness reference to a section of a skill or an agent that no file defines.
    NoOwner {
        /// The harness kind, `skill` or `agent`.
        kind: String,
        /// The skill's or the agent's name, as written.
        owner: String,
    },
    /// A harness reference to a section the skill or the agent it names does not define.
    NoOwnerSection {
        /// The harness kind, `skill` or `agent`.
        kind: String,
        /// The skill's or the agent's name.
        owner: String,
        /// The section's slug, as written.
        id: String,
    },
    /// A harness reference to a whole skill or agent that no file defines.
    NoNamed {
        /// The harness kind, `skill` or `agent`.
        kind: String,
        /// The name, as written.
        id: String,
    },
    /// A reference to a section of the primer or of the root instructions that it does not define.
    NoSection {
        /// The document in words: "the primer" or "the root CLAUDE.md".
        document: &'static str,
        /// The section's slug, as written.
        id: String,
    },
    /// A `register` reference names no register of the project.
    NoRegister {
        /// The register's name, as written.
        id: String,
        /// The names of the registers a `register` reference may name, comma-separated.
        homed: String,
    },
    /// A `register` reference at the escape anchor, which serves the path kind alone.
    RegisterAtEscape {
        /// The names of the anchors that carry the register, comma-separated.
        carriers: String,
        /// The repair's offer of `*`, where every Component carries the register; empty otherwise.
        every: &'static str,
    },
    /// A `register` reference at `*` to a register attached to some Components only.
    RegisterEveryAttached {
        /// The register's name.
        id: String,
        /// The names of the Components it is attached to, comma-separated.
        components: String,
        /// The names of the anchors that carry the register, comma-separated.
        carriers: String,
    },
    /// A `register` reference at `*` to a register not every Component carries.
    RegisterEveryNotAll {
        /// The register's name.
        id: String,
        /// The names of the anchors that carry the register, comma-separated.
        carriers: String,
    },
    /// A `register` reference names an anchor nothing declares.
    RegisterUnknownAnchor {
        /// The anchor as written.
        name: String,
        /// The names of the anchors that carry the register, comma-separated.
        carriers: String,
        /// The repair's offer of `*`, where every Component carries the register; empty otherwise.
        every: &'static str,
    },
    /// A `register` reference at a working document, which is cited whole.
    RegisterAtDocument {
        /// The document's id.
        name: String,
        /// The reference to the document.
        form: String,
    },
    /// A `register` reference names an anchor that does not carry the register.
    RegisterNotCarried {
        /// The anchor's name.
        name: String,
        /// The register's name.
        id: String,
        /// The names of the anchors that carry the register, comma-separated.
        carriers: String,
        /// The names of the registers the anchor carries, comma-separated.
        registers: String,
    },
    /// A path names a register's home.
    HomeByPath {
        /// The name of the anchor that keeps the home, or `*` for every Component's.
        anchor: String,
        /// The register's name.
        register: String,
    },
    /// A path at the escape anchor that this tree holds.
    ResolvesHere {
        /// The reference that names the target in this tree.
        form: String,
    },
    /// A path at `*` whose shape is refused.
    EveryRefused {
        /// Why the shape is refused, as [`refused`] says.
        why: &'static str,
    },
    /// A path at `*` names the homes of a register attached to some Components only.
    AttachedHomesByPath {
        /// The register's name.
        register: String,
        /// The names of the Components it is attached to, comma-separated.
        components: String,
    },
    /// A path at `*` names a required document with a trailing slash.
    RequiredKind,
    /// A path at `*` that no Component holds as its own, outside the ignore rules.
    InNoComponent,
    /// A path with no trailing slash names a directory.
    ClaimsFile,
    /// A path with a trailing slash names a file.
    ClaimsDirectory,
    /// A `path` reference names an anchor nothing declares.
    PathUnknownAnchor {
        /// The anchor as written.
        name: String,
        /// The name of every anchor but the working documents, comma-separated.
        names: String,
    },
    /// A `planned` reference names an anchor nothing declares.
    PlannedUnknownAnchor {
        /// The anchor as written.
        name: String,
        /// The name of every anchor but the working documents, comma-separated.
        names: String,
    },
    /// A `path` or `planned` reference at a working document, which carries no path kind.
    AtDocument {
        /// The document's id.
        name: String,
        /// For a `path` reference, the file it names, which other files of the document reach by a
        /// relative link.
        link: Option<DocumentLink>,
    },
    /// A `path` or `planned` reference at a named anchor whose shape is refused.
    Refused {
        /// Why the shape is refused.
        why: &'static str,
    },
    /// A path names a working document's directory or a file inside it, its `material/` included.
    DocumentByPath {
        /// The reference to the document.
        form: String,
    },
    /// A path reaches inside a deeper anchor than the one it is written at.
    InsideDeeperAnchor {
        /// The name of the deepest anchor that holds the target.
        owner: String,
    },
    /// A `planned` reference at `*` or at the escape anchor.
    PlannedAtReserved {
        /// The reserved anchor, as written.
        anchor: String,
    },
    /// A `planned` reference written outside docs/work/.
    PlannedOutsideWork {
        /// The form that cites an existing target, `register` for a register's home and `path`
        /// otherwise, or `None` where nothing exists there.
        form: Option<String>,
    },
    /// A `planned` reference with a line suffix or a fragment, whose file exists without it.
    PointsIntoExisting {
        /// The path as written, without its suffix.
        file: String,
        /// The form the existing file is cited by.
        form: String,
    },
    /// A `planned` reference whose target exists.
    NowExists {
        /// The target, project-relative.
        target: PathBuf,
        /// The form the target is cited by now: `register` for a register's home, `path` otherwise.
        form: String,
    },
    /// A `path` reference whose target the tree does not hold and the ignore rules do not cover.
    Missing {
        /// The target, project-relative.
        target: PathBuf,
    },
    /// The reference resolves without the line suffix or the fragment after its id, as `form`.
    Located {
        /// The reference without its suffix, which resolves.
        form: String,
    },
    /// The reference has a line suffix or a fragment after its id and fails without it too, for the
    /// cause held.
    Suffixed(Box<Cause>),
}

/// Ends the repair of a reference that also carries a line suffix or a fragment.
const DROP_THE_SUFFIX: &str = "A reference names its target whole: drop the line number or the \
                               fragment, and name the point inside it in prose";

/// The file that a `path` reference at a working document names. Other files of the document reach
/// it by a relative link, per `design@model@plan-document-path-citation-refused`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DocumentLink {
    /// The working document's directory, project-relative.
    dir: PathBuf,
    /// The path as written, without its line suffix or fragment. A trailing slash stays.
    written: String,
}

impl DocumentLink {
    /// The link to write in `site`, the document the reference stands in, or `None` where there is
    /// none to offer. A link stays within the working document, as [`document_link`] reads it. A
    /// file of its `material/` is outside the ordinary checks, so it is offered none.
    fn from(&self, site: &Path) -> Option<String> {
        let place = crate::work::place(site)?;
        if place.material || !site.starts_with(&self.dir) {
            return None;
        }
        let here = site.parent()?;
        let target = self.dir.join(self.written.trim_end_matches('/'));
        if target == site || !target.starts_with(&self.dir) {
            return None;
        }
        let rel = relative(here, &target)?;
        let slash = if self.written.ends_with('/') || rel.ends_with("..") {
            "/"
        } else {
            ""
        };
        Some(format!("{rel}{slash}"))
    }
}

/// The relative path from the directory `here` to `target`, or `None` where they are the same
/// directory, which a link has no plain spelling for.
fn relative(here: &Path, target: &Path) -> Option<String> {
    let common = here
        .components()
        .zip(target.components())
        .take_while(|(a, b)| a == b)
        .count();
    let ups = here.components().count() - common;
    let down: PathBuf = target.components().skip(common).collect();
    let mut parts: Vec<String> = vec!["..".to_string(); ups];
    if !down.as_os_str().is_empty() {
        parts.push(slashed(&down));
    }
    (!parts.is_empty()).then(|| parts.join("/"))
}

/// Added to a repair where a relative link from `site` reaches the target. Empty elsewhere.
fn link_clause(link: &Option<DocumentLink>, site: Option<&Path>) -> String {
    match link.as_ref().zip(site).and_then(|(l, s)| l.from(s)) {
        // The scanner reads a bare target only while its parentheses balance within three levels,
        // per `MD_LINK` of `path@model@src/scan.rs`. In angle brackets it reads any number of them.
        Some(rel) if rel.contains(['(', ')']) => {
            format!("; from this document, reach the file by a relative link, `[{rel}](<{rel}>)`")
        }
        Some(rel) => {
            format!("; from this document, reach the file by a relative link, `[{rel}]({rel})`")
        }
        None => String::new(),
    }
}

/// The file that a relative Markdown link written in `rel` reaches inside the same working
/// document, per `design@model@plan-document-path-citation-refused`. The file may not exist.
///
/// `file_part` is the link's target without its fragment. A `..` may climb as far as the document's
/// directory. The result is `None` where `rel` belongs to no working document or lies in its
/// `material/`, where the link leaves the directory, even to come back, and where it opens with a
/// slash or holds a `.` segment. The caller then asks [`refused`].
pub fn document_link(rel: &Path, file_part: &str, anchors: &Anchors) -> Option<PathBuf> {
    let place = crate::work::place(rel)?;
    if place.material || file_part.starts_with('/') {
        return None;
    }
    let document = anchors.working_document(place.name)?;
    let mut at = rel.parent()?.to_path_buf();
    for segment in file_part.split('/').filter(|s| !s.is_empty()) {
        match segment {
            "." => return None,
            ".." => {
                if at == document.path || !at.pop() {
                    return None;
                }
            }
            name => at.push(name),
        }
    }
    at.starts_with(&document.path).then_some(at)
}

impl Cause {
    /// What is wrong with the reference written `span`, and what repairs it: the two texts of a
    /// finding.
    pub fn texts(&self, span: &str) -> (String, String) {
        self.texts_at(span, None)
    }

    /// The two texts of [`Cause::texts`], for a reference written in `site`, a path relative to the
    /// project's root.
    ///
    /// The repair can then offer a form that is legal in that document alone, such as a relative
    /// link inside a working document. For a `site` spelled another way it offers none.
    pub fn texts_at(&self, span: &str, site: Option<&Path>) -> (String, String) {
        use Cause::*;
        match self {
            TableUnknownAnchor { anchor, listed } => (
                format!("`{span}` names `{anchor}`, which is no anchor of this project"),
                format!(
                    "anchor at one of {listed}; `{ESCAPE_ANCHOR}` serves the path kind alone, and \
                     `*` the path and register kinds"
                ),
            ),
            AnchorLacksKind {
                anchor,
                kind,
                carriers,
            } => (
                format!("`{span}` names `{anchor}`, which carries no {kind} register"),
                format!("the anchors that carry one: {}", carriers.join(", ")),
            ),
            OutsideWork {
                document,
                form,
                slug,
            } => (
                format!(
                    "`{span}` cites a heading of the working document `{document}`, which only a \
                     working document may cite"
                ),
                format!(
                    "cite the document whole as `{form}`. Describe the significance of #{slug} in \
                     prose if needed"
                ),
            ),
            NoWorkingDocument { document } => (
                format!("`{span}` names `{document}`, which is no working document"),
                format!(
                    "create `{WORK_DIR}/{document}/README.md`, or repair the reference. \
                     `{WORK_REGISTER}@<id>` names a directory of {WORK_DIR}/ and \
                     `{WORK_REGISTER}@<id>@<slug>` a heading in its files"
                ),
            ),
            UndefinedHeading { document, slug } => (
                format!(
                    "`{span}` is referenced and no heading of the working document `{document}` \
                     has the slug `{slug}`"
                ),
                format!(
                    "end a heading of one of its own files, outside its material/, with the slug \
                     `##{slug}`, or repair the reference"
                ),
            ),
            Undefined {
                anchor,
                kind,
                id,
                home,
            } => {
                let define = if crate::design::DeclarationKind::named(kind).is_some() {
                    format!("end a level-three heading in a design subject with `{kind}:{id}`")
                } else {
                    format!("define it in the {home} of `{anchor}`")
                };
                (
                    format!("`{span}` is referenced and `{anchor}` defines no {kind} `{id}`"),
                    format!(
                        "{define}, or repair the reference; if the entry was removed, check what \
                         it was cited for, then cite what replaced it or say it in words"
                    ),
                )
            }
            NoOwner { kind, owner } => (
                format!("`{span}` is referenced and no {kind} is named `{owner}`"),
                missing_owner_repair(kind, owner),
            ),
            NoOwnerSection { kind, owner, id } => (
                format!(
                    "`{span}` is referenced and the {kind} `{owner}` defines no section `{id}`"
                ),
                if owner.starts_with(crate::manifest::OWNED_PREFIX) {
                    format!(
                        "restore the definition from the matching historical version if the installed {kind} is stale; otherwise \
                         repair the reference"
                    )
                } else {
                    format!(
                        "end a level-2 heading of the {kind} `{owner}` with that slug, or repair \
                         the reference"
                    )
                },
            ),
            NoNamed { kind, id } => (
                format!("`{span}` is referenced and no {kind} is named `{id}`"),
                missing_owner_repair(kind, id),
            ),
            NoSection { document, id } => (
                format!("`{span}` is referenced and {document} defines no section `{id}`"),
                if *document == "the primer" {
                    "restore the definition from the matching historical version if the installed primer is stale; otherwise repair \
                     the reference"
                        .to_string()
                } else {
                    format!(
                        "end a level-2 heading of {document} with that slug, or repair the \
                         reference"
                    )
                },
            ),
            NoRegister { id, .. } if crate::manifest::Registers::is_retired(id) => (
                format!("`{span}` names the `{id}` register, which has retired"),
                "reconsider what this citation explained. Cite the design subject that carries the \
                 reasoning now, or remove a pointer that no longer helps"
                    .to_string(),
            ),
            NoRegister { id, homed } => (
                format!("`{span}` names `{id}`, which is no register of this project"),
                format!("name one of {homed}"),
            ),
            RegisterAtEscape { carriers, every } => (
                format!("`{span}` names `{ESCAPE_ANCHOR}`, which serves the path kind alone"),
                format!("anchor at one of {carriers}{every}"),
            ),
            RegisterEveryAttached {
                id,
                components,
                carriers,
            } => (
                format!(
                    "`{span}` names `*`, which names a component register's homes, and the {id} \
                     register is attached to {components}"
                ),
                format!("anchor at one of {carriers}"),
            ),
            RegisterEveryNotAll { id, carriers } => (
                format!("`{span}` names `*`, and not every component carries a {id} register"),
                format!("anchor at one of {carriers}"),
            ),
            RegisterUnknownAnchor {
                name,
                carriers,
                every,
            } => (
                format!("`{span}` names `{name}`, which is no anchor of this project"),
                format!("anchor at one of {carriers}{every}"),
            ),
            RegisterAtDocument { name, form } => (
                format!("`{span}` names the working document `{name}`, which carries no register"),
                format!("cite it whole as `{form}`"),
            ),
            RegisterNotCarried {
                name,
                id,
                carriers,
                registers,
            } => (
                format!("`{span}` names `{name}`, which carries no {id} register"),
                format!(
                    "the anchors that carry one: {carriers}; the registers `{name}` carries: \
                     {registers}"
                ),
            ),
            HomeByPath { anchor, register } => {
                let whose = if anchor == entity::EVERY_ANCHOR {
                    "every component's".to_string()
                } else {
                    format!("`{anchor}`'s")
                };
                (
                    format!("`{span}` names {whose} home of the {register} register by its path"),
                    format!(
                        "write `{}`, which names the home in either of its shapes, so a home \
                         that changes shape breaks no reference",
                        crate::entity::spelled(crate::entity::REGISTER_KIND, anchor, register),
                    ),
                )
            }
            ResolvesHere { form } => (
                format!("`{span}` resolves in this tree, as `{form}`"),
                format!(
                    "the escape anchor is for a path this tree does not hold: write `{form}`, or, \
                     for a file of another project, begin the path with that project's name, as \
                     `path@elsewhere@<project>/<path>`"
                ),
            ),
            EveryRefused { why } => (
                format!("`{span}` is refused: {why}"),
                "the generic form takes a plain component-relative path".to_string(),
            ),
            AttachedHomesByPath {
                register,
                components,
            } => (
                format!("`{span}` names the homes of the {register} register by their path"),
                format!(
                    "write `register@<component>@{register}` for one of {components}, which names \
                     the home in either of its shapes"
                ),
            ),
            RequiredKind => (
                format!("`{span}` claims the wrong kind for a required document"),
                "a required document is a file and takes no trailing slash; the slash is the kind \
                 claim"
                    .to_string(),
            ),
            InNoComponent => (
                format!("`{span}` resolves in no component"),
                "the generic form names a required document, or a path at least one component \
                 carries; repair the path, or anchor at one component"
                    .to_string(),
            ),
            ClaimsFile => (
                format!("`{span}` claims a file and names a directory"),
                "add the trailing slash, or repair the path; the slash is the kind claim"
                    .to_string(),
            ),
            ClaimsDirectory => (
                format!("`{span}` claims a directory and names a file"),
                "drop the trailing slash, or repair the path; the slash is the kind claim"
                    .to_string(),
            ),
            PathUnknownAnchor { name, names } => (
                format!("`{span}` names `{name}`, which is no anchor of this project"),
                format!(
                    "anchor at one of {names}, at `{ESCAPE_ANCHOR}` for a path this tree does not \
                     hold, with the project's name as its first segment for a file of another \
                     project, as `path@{ESCAPE_ANCHOR}@<project>/<path>`, or at `*` for every \
                     component's own copy"
                ),
            ),
            PlannedUnknownAnchor { name, names } => (
                format!("`{span}` names `{name}`, which is no anchor of this project"),
                format!("anchor at the one of {names} that will hold the target"),
            ),
            AtDocument { name, link } => (
                format!("`{span}` names a file of the working document `{name}` by its path"),
                format!(
                    "cite the document as `{WORK_REGISTER}@{name}`, and from a working document a \
                     heading that carries a slug as `{WORK_REGISTER}@{name}@<slug>`{}",
                    link_clause(link, site)
                ),
            ),
            Refused { why } => (
                format!("`{span}` is refused: {why}"),
                "anchor at the anchor that holds the target, with a plain relative path"
                    .to_string(),
            ),
            DocumentByPath { form } => (
                format!("`{span}` cites a working document by its path"),
                format!(
                    "cite it as `{form}`; the document has one name, so `show` finds every \
                     citation of it"
                ),
            ),
            InsideDeeperAnchor { owner } => (
                format!("`{span}` reaches inside the anchor `{owner}`"),
                format!(
                    "anchor at the deepest anchor holding the target, so a move edits \
                     {MANIFEST_NAME} and no document"
                ),
            ),
            PlannedAtReserved { anchor } => (
                format!("`{span}` gives a planned path the anchor `{anchor}`"),
                format!(
                    "anchor at the anchor that will hold the target; a planned path sits at one \
                     anchor, never `*` or `{ESCAPE_ANCHOR}`"
                ),
            ),
            PlannedOutsideWork { form } => (
                format!("`{span}` is a planned path outside {WORK_DIR}/"),
                match form {
                    Some(form) => format!(
                        "write `{form}`, since the target exists; a planned path is cited from a \
                         working document only"
                    ),
                    None => "a planned path is cited from a working document only; cite the one \
                             whose work creates it"
                        .to_string(),
                },
            ),
            PointsIntoExisting { file, form } => (
                format!("`{span}` points into `{file}`, which exists"),
                format!("write `{form}`, and name the function or the heading in prose"),
            ),
            NowExists { target, form } => (
                format!("`{span}` now exists, at `{}`", slashed(target)),
                format!("write `{form}`; the planned form names a path that does not exist yet"),
            ),
            Missing { target } => (
                format!("`{span}` does not exist, at `{}`", slashed(target)),
                "repair the pointer, or delete it".to_string(),
            ),
            Located { form } => (
                format!("`{span}` points inside `{form}`"),
                format!(
                    "drop the line number or the fragment, as `{form}`, and name the point inside \
                     it in prose"
                ),
            ),
            Suffixed(cause) => {
                let (what, action) = cause.texts_at(span, site);
                (what, format!("{action}. {DROP_THE_SUFFIX}"))
            }
        }
    }
}

/// What the resolver returns for a reference: its target, or the cause of its failure.
pub type Outcome = Result<Target, Cause>;

/// Resolves a reference of any kind but the harness kinds, which [`harness`] takes. One given here
/// is read as a table kind.
///
/// # Errors
///
/// Returns the [`Cause`] that [`planned`], [`path`], [`register`] or [`table`] gives for the
/// reference's kind.
pub fn reference(
    kind: &Kind,
    anchor: &str,
    id: &str,
    rel: &Path,
    anchors: &Anchors,
    entities: &Entities,
    tree: &TreeInputs,
) -> Outcome {
    if kind.is_planned() {
        return planned(rel, anchor, id, anchors, tree);
    }
    if kind.is_path() {
        path(rel, anchor, id, anchors, tree)
    } else if kind.is_register() {
        // `table` would refuse both: a register's home is no entry, and `*` is no anchor there.
        register(anchor, id, anchors)
    } else {
        table(kind, anchor, id, rel, anchors, entities)
    }
}

/// Judges a reference that fails as `written` again, without the line suffix or the fragment after
/// its id.
///
/// Nobody can define an entry whose id holds a line number, so the cause of the written form would
/// ask for the impossible. Where the reference resolves without the suffix, the repair is to drop
/// it. Where it still fails, the cause is the one met without the suffix, and its repair asks to
/// drop it too.
///
/// A written form that resolves is kept with its suffix, since a file's name may hold one and the
/// ignore rules may cover the path as written. A suffix with nothing before it names no target, so
/// the written outcome stands.
fn located(
    written: Outcome,
    kind: &str,
    anchor: &str,
    id: &str,
    again: impl FnOnce(&str) -> Outcome,
) -> Outcome {
    let (bare, suffix) = without_suffix(id);
    if written.is_ok() || !suffix || bare.trim_end_matches('/').is_empty() {
        return written;
    }
    match again(bare) {
        Ok(_) => Err(Cause::Located {
            form: entity::spelled(kind, anchor, bare),
        }),
        Err(inner) => Err(Cause::Suffixed(Box::new(inner))),
    }
}

/// Resolves a reference to an entry of a register, such as a `design` or a `goal`.
///
/// `rel` is the document that writes the reference. A heading of a working document resolves only
/// from a file of some working document.
///
/// # Errors
///
/// Returns the [`Cause`] for the first part that fails: an anchor nothing declares, an anchor
/// without that register, a heading of a working document cited from elsewhere, or an undefined id.
/// Where the id carries a line suffix or a fragment, the cause is [`Cause::Located`] or
/// [`Cause::Suffixed`].
pub fn table(
    kind: &Kind,
    anchor: &str,
    id: &str,
    rel: &Path,
    anchors: &Anchors,
    entities: &Entities,
) -> Outcome {
    let resolve = |id: &str| table_written(kind, anchor, id, rel, anchors, entities);
    located(resolve(id), kind.name(), anchor, id, resolve)
}

/// A reference to a table kind, its suffix read as part of the id.
fn table_written(
    kind: &Kind,
    anchor: &str,
    id: &str,
    rel: &Path,
    anchors: &Anchors,
    entities: &Entities,
) -> Outcome {
    match entities.resolve_from(anchors, kind, anchor, id, Some(rel)) {
        Resolution::Resolved => Ok(Target::Entity),
        Resolution::UnknownAnchor if kind.name() == WORK_HEADING => Err(Cause::NoWorkingDocument {
            document: anchor.to_string(),
        }),
        Resolution::UnknownAnchor => Err(Cause::TableUnknownAnchor {
            anchor: anchor.to_string(),
            listed: anchors.listed(),
        }),
        Resolution::AnchorLacksRegister { carriers } => Err(Cause::AnchorLacksKind {
            anchor: anchor.to_string(),
            kind: kind.to_string(),
            carriers: carriers.iter().map(|c| c.to_string()).collect(),
        }),
        Resolution::OutsideWork { form } => Err(Cause::OutsideWork {
            document: anchor.to_string(),
            form,
            slug: id.to_string(),
        }),
        Resolution::Undefined if kind.name() == WORK_REGISTER => Err(Cause::NoWorkingDocument {
            document: id.to_string(),
        }),
        Resolution::Undefined if kind.name() == WORK_HEADING => Err(Cause::UndefinedHeading {
            document: anchor.to_string(),
            slug: id.to_string(),
        }),
        Resolution::Undefined => {
            let register = anchors.registers().by_name(kind.name());
            Err(Cause::Undefined {
                anchor: anchor.to_string(),
                kind: kind.to_string(),
                id: id.to_string(),
                home: register
                    .map(|r| {
                        if r.dir == crate::manifest::CARRIER_DIR {
                            "home at its own directory".to_string()
                        } else {
                            format!("{} home", r.dir)
                        }
                    })
                    .unwrap_or_else(|| "register home".to_string()),
            })
        }
    }
}

/// Resolves a reference to a skill, an agent, a section of either, or a section of the primer or of
/// the root instructions.
///
/// Where a skill or an agent is missing, the cause names it and not the section, since its name is
/// what needs repair.
///
/// # Errors
///
/// Returns [`Cause::NoOwner`], [`Cause::NoOwnerSection`], [`Cause::NoNamed`] or
/// [`Cause::NoSection`] where nothing is defined under the reference. Where the id carries a line
/// suffix or a fragment, the cause is [`Cause::Located`] or [`Cause::Suffixed`].
pub fn harness(kind: &Kind, owner: &str, id: &str, entities: &Entities) -> Outcome {
    let resolve = |id: &str| harness_written(kind, owner, id, entities);
    located(resolve(id), kind.name(), owner, id, resolve)
}

/// A reference of a harness kind, its suffix read as part of the id.
fn harness_written(kind: &Kind, owner: &str, id: &str, entities: &Entities) -> Outcome {
    if entities.defines(kind, owner, id) {
        return Ok(Target::Entity);
    }
    Err(if !owner.is_empty() && !entities.defines(kind, "", owner) {
        Cause::NoOwner {
            kind: kind.to_string(),
            owner: owner.to_string(),
        }
    } else if !owner.is_empty() {
        Cause::NoOwnerSection {
            kind: kind.to_string(),
            owner: owner.to_string(),
            id: id.to_string(),
        }
    } else if kind.is_named() {
        Cause::NoNamed {
            kind: kind.to_string(),
            id: id.to_string(),
        }
    } else {
        Cause::NoSection {
            document: if kind.name() == entity::PRIMER_KIND {
                "the primer"
            } else {
                "the root CLAUDE.md"
            },
            id: id.to_string(),
        }
    })
}

/// Resolves a `register` reference to the home where an anchor keeps a register, whatever shape it
/// has, per `design@model@register-home-reference`.
///
/// `Ok` means that the manifest gives the register to that anchor. The home may be missing, and
/// whether it has to exist is for the check of the tree. A repair lists the anchors that carry the
/// register and not all of them, so that following it leads to no second refusal.
///
/// # Errors
///
/// Returns the [`Cause`] when there is no such register, or when the anchor is the escape, `*` for
/// a register that not every Component carries, unknown, a working document or one that does not
/// carry the register. Where the name carries a line suffix or a fragment, the cause is
/// [`Cause::Located`] or [`Cause::Suffixed`].
pub fn register(anchor: &str, id: &str, anchors: &Anchors) -> Outcome {
    let resolve = |id: &str| register_written(anchor, id, anchors);
    located(resolve(id), entity::REGISTER_KIND, anchor, id, resolve)
}

/// A `register` reference, its suffix read as part of the register's name.
fn register_written(anchor: &str, id: &str, anchors: &Anchors) -> Outcome {
    let registers = anchors.registers();
    // The headings of a working document have no home of their own to name.
    let named = registers.by_name(id).filter(|r| r.shape != Shape::Section);
    let Some(r) = named else {
        return Err(Cause::NoRegister {
            id: id.to_string(),
            homed: registers
                .all()
                .iter()
                .filter(|r| r.shape != Shape::Section)
                .map(|r| r.name.as_str())
                .collect::<Vec<_>>()
                .join(", "),
        });
    };
    // `*` resolves only for a register every component carries, so a repair offers it only then.
    let every = if r.scope == Scope::Component {
        ", or at `*` for every component's own home"
    } else {
        ""
    };
    let carriers = || {
        anchors
            .all()
            .iter()
            .filter(|a| !a.is_working_document && a.registers.iter().any(|n| n == id))
            .map(|a| a.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    };
    match anchor {
        ESCAPE_ANCHOR => Err(Cause::RegisterAtEscape {
            carriers: carriers(),
            every,
        }),
        entity::EVERY_ANCHOR if !r.components.is_empty() => Err(Cause::RegisterEveryAttached {
            id: id.to_string(),
            components: r.components.join(", "),
            carriers: carriers(),
        }),
        entity::EVERY_ANCHOR => {
            if r.scope != Scope::Component {
                Err(Cause::RegisterEveryNotAll {
                    id: id.to_string(),
                    carriers: carriers(),
                })
            } else {
                Ok(Target::Home)
            }
        }
        name => match anchors.by_name(name) {
            None => Err(Cause::RegisterUnknownAnchor {
                name: name.to_string(),
                carriers: carriers(),
                every,
            }),
            Some(a) if a.is_working_document => Err(Cause::RegisterAtDocument {
                name: name.to_string(),
                form: entity::spelled(WORK_REGISTER, "", name),
            }),
            Some(a) if !a.registers.iter().any(|n| n == id) => Err(Cause::RegisterNotCarried {
                name: name.to_string(),
                id: id.to_string(),
                carriers: carriers(),
                registers: a.registers.join(", "),
            }),
            Some(_) => Ok(Target::Home),
        },
    }
}

/// Splits `path` from the line number, `:12` or `:3-9`, or the fragment, `#a-heading`, after it,
/// and says whether there was one.
///
/// The lint on unanchored paths also asks for a file extension before the suffix and a letter after
/// the `#`, to tell a pointer from another tool's notation. A reference with an anchor is a pointer
/// whatever follows its id, so neither is asked here.
pub(crate) fn without_suffix(path: &str) -> (&str, bool) {
    // A fragment is tried first and again last, so that a path carrying both loses both, in either
    // order. An empty suffix or an open range is none.
    fn fragment(p: &str) -> Option<usize> {
        let (head, frag) = p.rsplit_once('#')?;
        let ok = !frag.is_empty()
            && frag
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        ok.then_some(head.len())
    }
    fn line(p: &str) -> Option<usize> {
        let (head, num) = p.rsplit_once(':')?;
        let digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
        let ok = match num.split_once('-') {
            Some((a, b)) => digits(a) && digits(b),
            None => digits(num),
        };
        ok.then_some(head.len())
    }
    let mut bare = path;
    for strip in [fragment, line, fragment] {
        if let Some(end) = strip(bare) {
            bare = &bare[..end];
        }
    }
    (bare, bare.len() != path.len())
}

/// Why the shape of a path is refused before anything is looked up, or `None` for a plain relative
/// path.
///
/// What a `..` or a `.` segment names depends on where the reference is written, so it breaks when
/// that file moves.
pub fn refused(path: &str) -> Option<&'static str> {
    if path.starts_with('/') {
        return Some("a leading slash is outside the project's namespace");
    }
    if path.split('/').any(|s| s == "..") {
        return Some("an upward segment is anchored at the wrong place by definition");
    }
    if path.split('/').any(|s| s == ".") {
        return Some("an explicit-current segment adds nothing and survives no move");
    }
    None
}

/// Where the path of an escaped reference resolves in this tree after all, as a project-relative
/// path.
///
/// Its line suffix or fragment is ignored. It is read from the root, from each anchor's directory
/// and from the directory of `rel`, the document that writes it. A path opening with `.` or `..` is
/// read from that document first, and any other with a leading slash from the root alone. The first
/// that the listing holds is the answer.
fn resolved_here(path: &str, rel: &Path, anchors: &Anchors, tree: &TreeInputs) -> Option<PathBuf> {
    let (bare, _) = without_suffix(path);
    let segments: Vec<&str> = bare.split('/').filter(|s| !s.is_empty()).collect();
    // A path left with no name, such as `:12`, `/`, `.` or `d/..`, would stop on a base directory,
    // and the repair would name a pointer nobody meant. A `..` takes back the name before it. A
    // path that climbs and then names something is judged as any other, per
    // `design@model@escape-anchor-elsewhere`.
    let mut named = 0usize;
    for segment in &segments {
        match *segment {
            "." => {}
            ".." => named = named.saturating_sub(1),
            _ => named += 1,
        }
    }
    if named == 0 {
        return None;
    }
    // Like a relative Markdown path, so that the repair names the file its writer meant and not one
    // of another anchor.
    let document = rel.parent().unwrap_or(Path::new(""));
    let dotted = matches!(segments.first(), Some(&".") | Some(&".."));
    let mut bases: Vec<&Path> = if dotted { vec![document] } else { Vec::new() };
    bases.push(Path::new(""));
    if !bare.starts_with('/') {
        bases.extend(anchors.all().iter().map(|a| a.path.as_path()));
        if !dotted {
            bases.push(document);
        }
    }
    bases.into_iter().find_map(|base| {
        let mut at = base.to_path_buf();
        for segment in &segments {
            match *segment {
                "." => {}
                ".." => {
                    if !at.pop() {
                        return None;
                    }
                }
                name => at.push(name),
            }
        }
        (!at.as_os_str().is_empty() && tree.present.contains(&at)).then_some(at)
    })
}

/// Resolves a `path` reference against the listing of the tree.
///
/// `rel` is the document that writes the reference. It matters at the escape anchor, where a path
/// can be relative to it. A target that the ignore rules cover resolves without being looked for,
/// so `tree.ignored` has to hold Git's answers to [`ignore_queries`].
///
/// # Errors
///
/// Returns the [`Cause`] where the reference is refused:
///
/// - At the escape anchor, when this tree holds the target.
/// - At `*`, when the shape is refused, the path is a register's home or no Component holds it with
///   the claimed kind.
/// - At a named anchor, when the anchor is unknown or a working document, the shape is refused, the
///   target belongs to a working document, is a register's home or lies inside a deeper anchor, or
///   no ignore rule covers it and it is missing or of the other kind.
///
/// Where the path carries a line suffix or a fragment, the cause is [`Cause::Located`] or
/// [`Cause::Suffixed`].
pub fn path(rel: &Path, anchor: &str, path: &str, anchors: &Anchors, tree: &TreeInputs) -> Outcome {
    let resolve = |path: &str| path_written(rel, anchor, path, anchors, tree);
    located(resolve(path), entity::PATH_KIND, anchor, path, resolve)
}

/// A `path` reference, its suffix read as part of the path.
fn path_written(
    rel: &Path,
    anchor: &str,
    path: &str,
    anchors: &Anchors,
    tree: &TreeInputs,
) -> Outcome {
    // The trailing slash is the writer's claim about the target's kind; the lookup drops it.
    let claims_dir = path.ends_with('/');
    let trimmed = path.trim_end_matches('/');
    match anchor {
        ESCAPE_ANCHOR => {
            // Nothing is asserted of a foreign path, not even its shape. A path that resolves here
            // is a reference to this project, though, and the escape would silence its finding. It
            // has to be read from every place that `names_this_tree` of
            // `path@check@src/check/references/paths.rs` reads a bare path from, the document's
            // own directory included. Otherwise a file could pass here and be reported when bare.
            let Some(target) = resolved_here(trimmed, rel, anchors, tree) else {
                return Ok(Target::Elsewhere);
            };
            // The next run would report a `path` to a home, so the repair names the `register`
            // form.
            if let Some((keeper, r)) = anchors.home_target(&target) {
                return Err(Cause::HomeByPath {
                    anchor: keeper.name.to_string(),
                    register: r.name.to_string(),
                });
            }
            // A working document is cited whole, never by a path.
            let form = match document_form(&target) {
                Some(form) => form,
                None => {
                    // The deepest anchor above the target that can hold a path, per
                    // `design@check@deepest-anchor-wins`. A working document cannot, and an
                    // anchor's own directory is named from the anchor above it.
                    let mut owner = anchors.owning(&target);
                    while owner.is_working_document
                        || (owner.path == target && !target.as_os_str().is_empty())
                    {
                        owner = anchors.owning(owner.path.parent().unwrap_or(Path::new("")));
                    }
                    let under = target.strip_prefix(&owner.path).unwrap_or(&target);
                    let slash = if tree.directories.contains(&target) {
                        "/"
                    } else {
                        ""
                    };
                    format!("path@{}@{}{slash}", owner.name, slashed(under))
                }
            };
            Err(Cause::ResolvesHere { form })
        }
        entity::EVERY_ANCHOR => {
            if let Some(why) = refused(path) {
                return Err(Cause::EveryRefused { why });
            }
            // Asked before the kind and the presence of the target. Either shape of a home names
            // the same register, and the manifest says which paths are homes.
            if let Some(r) = anchors.generic_home_target(trimmed) {
                // A register attached to some Components has no form under `*`, so each home is
                // named at its own Component. For a register of the root alone, the repair's form
                // comes without an anchor.
                return Err(if r.scope == Scope::OptIn {
                    Cause::AttachedHomesByPath {
                        register: r.name.to_string(),
                        components: r.components.join(", "),
                    }
                } else {
                    Cause::HomeByPath {
                        anchor: entity::EVERY_ANCHOR.to_string(),
                        register: r.name.to_string(),
                    }
                });
            }
            // Accepted whether or not any Component carries the file yet. All these names are
            // files, since a register's home was answered above, so a trailing slash is refused.
            if let Some(required_dir) = anchors.required_kind(trimmed) {
                return if claims_dir != required_dir {
                    Err(Cause::RequiredKind)
                } else {
                    Ok(Target::Required)
                };
            }
            // Anything else has to be some Component's own copy. A path that reaches into a nested
            // anchor would evade the rule of the deepest anchor. An ignored copy would make the
            // verdict depend on what this machine has built. Locations and working documents are no
            // Components, per `design@model@generic-anchor-names-every-component-copy`. Presence
            // and kind are asked apart, so that a copy of the other kind gets the repair of the
            // slash.
            let carried: Vec<PathBuf> = anchors
                .all()
                .iter()
                .filter(|a| a.is_component)
                .map(|a| (a, a.path.join(trimmed)))
                .filter(|(a, t)| {
                    anchors.owning(t).path == a.path
                        && !tree
                            .ignored
                            .contains(&crate::git::ignore_query(t, claims_dir))
                        && tree.present.contains(t)
                })
                .map(|(_, t)| t)
                .collect();
            if carried.is_empty() {
                Err(Cause::InNoComponent)
            } else {
                let of_the_kind: Vec<PathBuf> = carried
                    .iter()
                    .filter(|t| claims_dir == tree.directories.contains(*t))
                    .cloned()
                    .collect();
                if of_the_kind.is_empty() {
                    Err(if tree.directories.contains(&carried[0]) {
                        Cause::ClaimsFile
                    } else {
                        Cause::ClaimsDirectory
                    })
                } else {
                    Ok(Target::Carried(of_the_kind))
                }
            }
        }
        name => {
            let target = anchored_target(name, path, anchors, false)?;
            assert_target(&target, claims_dir, tree)?;
            Ok(Target::Path(target))
        }
    }
}

/// The target of a `path` or `planned` reference at a named anchor.
///
/// Both kinds follow these rules, except that a planned path to a register's home passes.
/// [`converted`] names its `register` form once the home exists.
fn anchored_target(
    name: &str,
    path: &str,
    anchors: &Anchors,
    planned: bool,
) -> Result<PathBuf, Cause> {
    let trimmed = path.trim_end_matches('/');
    let Some(a) = anchors.by_name(name) else {
        // A planned path sits at a declared anchor, so its cause offers no reserved word.
        let names = anchors.listed();
        let name = name.to_string();
        return Err(if planned {
            Cause::PlannedUnknownAnchor { name, names }
        } else {
            Cause::PathUnknownAnchor { name, names }
        });
    };
    // A link to a planned file would dangle, and a refused shape names no file. Whether the target
    // of a `path` exists is left to the check of the link.
    let link = || {
        let (bare, _) = without_suffix(path);
        (!planned && refused(bare).is_none() && !bare.trim_end_matches('/').is_empty()).then(|| {
            DocumentLink {
                dir: a.path.clone(),
                written: bare.to_string(),
            }
        })
    };
    if a.is_working_document {
        return Err(Cause::AtDocument {
            name: name.to_string(),
            link: link(),
        });
    }
    // Judged as written, since a lone `/` trims to nothing and would resolve to the anchor's own
    // directory.
    if let Some(why) = refused(path) {
        return Err(Cause::Refused { why });
    }
    // A suffix alone would be read as a file of that name, and a planned one would then resolve.
    let (bare, suffix) = without_suffix(path);
    if suffix && bare.trim_end_matches('/').is_empty() {
        return Err(Cause::Refused {
            why: "a line number or a fragment alone names no path",
        });
    }
    let target = a.path.join(trimmed);
    // Before the rule of the deepest anchor, whose repair would lead to this refusal.
    if let Some(form) = document_form(&target) {
        return Err(Cause::DocumentByPath { form });
    }
    // Before that rule too, since this cause already names the anchor that keeps the home.
    if !planned {
        if let Some((keeper, r)) = anchors.home_target(&target) {
            return Err(Cause::HomeByPath {
                anchor: keeper.name.to_string(),
                register: r.name.to_string(),
            });
        }
    }
    // A reference reaching inside another anchor breaks when that anchor moves. The anchor's own
    // directory is no target inside it: no path under its own name spells it, so an anchor above
    // has to.
    let owner = anchors.owning(&target);
    if owner.path != a.path && target != owner.path {
        return Err(Cause::InsideDeeperAnchor {
            owner: owner.name.to_string(),
        });
    }
    Ok(target)
}

/// Resolves a `planned` reference, a path that the work will create, per
/// `design@model@planned-path-form`.
///
/// It is legal in docs/work/ alone, follows the rules of a `path` reference at a named anchor and
/// fails once its target exists.
///
/// # Errors
///
/// Outside docs/work/, always [`Cause::PlannedOutsideWork`], whatever else is wrong. It carries the
/// form of a target that exists, so that the writer is not sent to a working document whose work is
/// done, and is wrapped in [`Cause::Suffixed`] where the target exists without its suffix.
///
/// Inside, the refusals of [`planned_target`], [`Cause::NowExists`] for a target that exists and
/// that no ignore rule covers, [`Cause::PointsIntoExisting`] for a suffix after a file that exists,
/// and [`Cause::Located`] or [`Cause::Suffixed`] for another suffix.
pub fn planned(
    rel: &Path,
    anchor: &str,
    path: &str,
    anchors: &Anchors,
    tree: &TreeInputs,
) -> Outcome {
    let inside = planned_in_work(anchor, path, anchors, tree);
    if in_work_directory(rel) {
        return inside;
    }
    Err(match inside {
        Err(Cause::NowExists { form, .. }) => Cause::PlannedOutsideWork { form: Some(form) },
        Err(Cause::PointsIntoExisting { form, .. }) => {
            Cause::Suffixed(Box::new(Cause::PlannedOutsideWork { form: Some(form) }))
        }
        _ => Cause::PlannedOutsideWork { form: None },
    })
}

/// A `planned` reference judged as a working document writes it.
///
/// The path is tried without its suffix first, since `a.rs:3` would pass as a file still to create
/// although `a.rs` exists. Where nothing exists without the suffix, a written form that resolves is
/// kept, and so is one whose file exists under the whole name. Any other refusal gives way to what
/// the path without its suffix meets.
fn planned_in_work(anchor: &str, path: &str, anchors: &Anchors, tree: &TreeInputs) -> Outcome {
    let (bare, suffix) = without_suffix(path);
    if suffix && !bare.trim_end_matches('/').is_empty() {
        let again = planned_written(anchor, bare, anchors, tree);
        if let Err(Cause::NowExists { form, .. }) = again {
            return Err(Cause::PointsIntoExisting {
                file: bare.to_string(),
                form,
            });
        }
        return match planned_written(anchor, path, anchors, tree) {
            written @ (Ok(_) | Err(Cause::NowExists { .. })) => written,
            Err(_) => Err(match again {
                Ok(_) => Cause::Located {
                    form: entity::spelled(entity::PLANNED_KIND, anchor, bare),
                },
                Err(inner) => Cause::Suffixed(Box::new(inner)),
            }),
        };
    }
    planned_written(anchor, path, anchors, tree)
}

/// A `planned` reference in a working document, its suffix read as part of the path.
fn planned_written(anchor: &str, path: &str, anchors: &Anchors, tree: &TreeInputs) -> Outcome {
    let claims_dir = path.ends_with('/');
    let target = planned_target(anchor, path, anchors)?;
    if tree
        .ignored
        .contains(&crate::git::ignore_query(&target, claims_dir))
    {
        return Ok(Target::Planned(target));
    }
    if tree.present.contains(&target) {
        // The slash of the target's own kind, so that applying the repair raises no finding about
        // it.
        let slash = if tree.directories.contains(&target) {
            "/"
        } else {
            ""
        };
        let trimmed = path.trim_end_matches('/');
        let form = converted(anchors, anchor, &target, &format!("{trimmed}{slash}"));
        return Err(Cause::NowExists { target, form });
    }
    Ok(Target::Planned(target))
}

/// The form a planned path takes once its target exists. A register's home cannot be cited by a
/// path, per `design@model@path-to-a-home-is-reported`.
fn converted(anchors: &Anchors, anchor: &str, target: &Path, path: &str) -> String {
    match anchors.home_target(Path::new(
        target.to_str().unwrap_or("").trim_end_matches('/'),
    )) {
        Some((keeper, r)) => {
            crate::entity::spelled(crate::entity::REGISTER_KIND, &keeper.name, &r.name)
        }
        None => format!("path@{anchor}@{path}"),
    }
}

/// The target of a planned reference, or the cause that refuses it, before asking whether it
/// exists. `show` calls this too, so that both refuse the same references.
///
/// # Errors
///
/// Returns the [`Cause`] when the anchor is `*`, the escape, unknown or a working document, when
/// the shape of the path is refused or it is a suffix alone, and when the target belongs to a
/// working document or lies inside a deeper anchor.
pub fn planned_target(anchor: &str, path: &str, anchors: &Anchors) -> Result<PathBuf, Cause> {
    if anchor == ESCAPE_ANCHOR || anchor == entity::EVERY_ANCHOR {
        return Err(Cause::PlannedAtReserved {
            anchor: anchor.to_string(),
        });
    }
    anchored_target(anchor, path, anchors, true)
}

/// Whether a file lies in docs/work/, where a planned path is legal.
pub fn in_work_directory(rel: &Path) -> bool {
    rel.starts_with(WORK_DIR)
}

/// The citation, `work@<id>`, of the working document whose directory is or holds `target`, or
/// `None` where none is there.
///
/// Only the position counts, so a path to a deleted document gets the same repair. Files of
/// `material/` belong to their document. The `README.md` and the retired `index.md` of docs/work/
/// belong to none and are cited by path.
pub fn document_form(target: &Path) -> Option<String> {
    crate::work::place(target).map(|place| entity::spelled(WORK_REGISTER, "", place.name))
}

/// Checks that one resolved target exists and has the claimed kind, unless the ignore rules cover
/// it, per `design@model@ignored-targets-are-not-asserted`.
///
/// `tree.ignored` holds Git's answers to [`ignore_queries`]. A target which that function did not
/// gather reads as not ignored.
///
/// # Errors
///
/// Where no ignore rule covers the target: [`Cause::Missing`] when the tree does not hold it,
/// [`Cause::ClaimsDirectory`] when it is a file claimed as a directory, and [`Cause::ClaimsFile`]
/// when it is a directory claimed as a file.
pub fn assert_target(target: &Path, claims_dir: bool, tree: &TreeInputs) -> Result<(), Cause> {
    if tree
        .ignored
        .contains(&crate::git::ignore_query(target, claims_dir))
    {
        return Ok(());
    }
    if !tree.present.contains(target) {
        return Err(Cause::Missing {
            target: target.to_path_buf(),
        });
    }
    let is_dir = tree.directories.contains(target);
    if claims_dir && !is_dir {
        Err(Cause::ClaimsDirectory)
    } else if !claims_dir && is_dir {
        Err(Cause::ClaimsFile)
    } else {
        Ok(())
    }
}

/// Whether relative Markdown links are legal in this file: a `README.md`, an `index.md`, or a file
/// of a working document outside its `material/`.
///
/// Elsewhere a link is reported, and prose uses a backticked reference.
pub fn is_navigation(rel: &Path) -> bool {
    rel.file_name()
        .is_some_and(|n| n == "README.md" || n == "index.md")
        || crate::work::place(rel).is_some_and(|p| !p.material)
}

/// Whether a link target has a colon before any slash, which is read as the end of a URI scheme.
///
/// A file whose name holds a colon is taken for one too, so nothing checks its link.
pub fn has_scheme(target: &str) -> bool {
    target
        .split('/')
        .next()
        .is_some_and(|head| head.contains(':'))
}

/// Every spelling that a path reference or a link of this model asks the ignore rules about.
///
/// This crate spawns nothing here, per `design@check@model-then-checks`. The caller passes the
/// spellings to one `git check-ignore` and hands the answers back in `TreeInputs::ignored`.
///
/// Code that looks a new path up in those answers has to have it gathered here. A spelling that is
/// missing reads as not ignored. A generated file is then reported as missing, or, under `*`, a
/// built copy counts as a Component's own and hides a finding.
/// `an_ignored_target_is_exempt_in_every_arm_the_collector_gathers` compares this list with the
/// check for a `path` at an anchor, a `path` under `*` and a link, but not for a `planned` path.
pub fn ignore_queries(model: &Model, anchors: &Anchors) -> Vec<String> {
    let mut out = Vec::new();
    for doc in model.documents() {
        let nav = is_navigation(&doc.rel);
        for l in &doc.observations {
            match &l.what {
                Observation::Span(span) => {
                    let Candidate::Reference { kind, anchor, id } =
                        entity::candidate(span, anchors)
                    else {
                        continue;
                    };
                    if !kind.takes_a_path() {
                        continue;
                    }
                    // A refused shape is reported without asking. It must not reach Git, which
                    // fails the whole batch over one path outside the repository.
                    if refused(id).is_some() {
                        continue;
                    }
                    // `located` and `planned` judge a suffixed path again without its suffix, so
                    // both spellings ask. The second is tested too, since `..#a` is no upward
                    // segment and `..` is.
                    let (bare, suffix) = without_suffix(id);
                    let spellings: &[&str] = if suffix
                        && !bare.trim_end_matches('/').is_empty()
                        && refused(bare).is_none()
                    {
                        &[id, bare]
                    } else {
                        &[id]
                    };
                    for id in spellings {
                        let claims_dir = id.ends_with('/');
                        let trimmed = id.trim_end_matches('/');
                        match anchor {
                            ESCAPE_ANCHOR => {}
                            entity::EVERY_ANCHOR => {
                                for a in anchors.all() {
                                    out.push(crate::git::ignore_query(
                                        &a.path.join(trimmed),
                                        claims_dir,
                                    ));
                                }
                            }
                            name => {
                                if let Some(a) = anchors.by_name(name) {
                                    out.push(crate::git::ignore_query(
                                        &a.path.join(trimmed),
                                        claims_dir,
                                    ));
                                }
                            }
                        }
                    }
                }
                // Keep these conditions in step with `link` of
                // `path@check@src/check/references/paths.rs` and its caller, which look at the
                // ignore rules for the same links.
                Observation::Link(target)
                    if doc.is_markdown() && nav && !anchors.handbook_source(&doc.rel) =>
                {
                    if target.starts_with('#') {
                        continue;
                    }
                    let file_part = target.split('#').next().unwrap_or(target);
                    if has_scheme(file_part) {
                        continue;
                    }
                    // `refused` would stop a link that climbs within its working document.
                    if let Some(resolved) = document_link(&doc.rel, file_part, anchors) {
                        out.push(crate::git::ignore_query(
                            &resolved,
                            file_part.ends_with('/'),
                        ));
                        continue;
                    }
                    if refused(file_part).is_some() {
                        continue;
                    }
                    let dir = doc.rel.parent().unwrap_or(Path::new(""));
                    let resolved = dir.join(file_part.trim_end_matches('/'));
                    out.push(crate::git::ignore_query(
                        &resolved,
                        file_part.ends_with('/'),
                    ));
                }
                _ => {}
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::Manifest;
    use std::collections::HashSet;

    fn manifest() -> Manifest {
        let text = "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\n\
                    components = [\"crates/one\"]\n\n[walk]\nskip-dirs = []\nskip-files = []\n\
                    exclude = []\n";
        Manifest::parse(Path::new("/nowhere"), text).expect("a declaration")
    }

    /// A root design holding the one subject `a-decision`.
    fn decided() -> Model {
        Model::from_documents(vec![
            (
                PathBuf::from("docs/design/README.md"),
                "# Design\n\n- `design-area@a-project@general`\n".to_string(),
            ),
            (
                PathBuf::from("docs/design/general.md"),
                "# General\n\n## A decision `subject:a-decision`\n### Details\n".to_string(),
            ),
        ])
    }

    /// Resolves a `path` reference over a listing and the ignore answers given.
    fn path_over(
        anchor: &str,
        id: &str,
        files: &[&str],
        directories: &[&str],
        ignored: &[String],
    ) -> Outcome {
        let m = manifest();
        let anchors = Anchors::of(&m, &[] as &[PathBuf]);
        let present: HashSet<PathBuf> =
            files.iter().chain(directories).map(PathBuf::from).collect();
        let directories: HashSet<PathBuf> = directories.iter().map(PathBuf::from).collect();
        let ignored: HashSet<String> = ignored.iter().cloned().collect();
        let tree = TreeInputs {
            present: &present,
            directories: &directories,
            outside: &[],
            ignored: &ignored,
            tracked_and_ignored: &[],
            refused: &[],
            links: &[],
        };
        path(Path::new("README.md"), anchor, id, &anchors, &tree)
    }

    #[test]
    fn a_path_under_a_named_anchor_resolves_to_its_target_or_says_why_not() {
        let target = PathBuf::from("crates/one/src/a.rs");
        assert_eq!(
            path_over("one", "src/a.rs", &["crates/one/src/a.rs"], &[], &[]),
            Ok(Target::Path(target.clone()))
        );
        assert_eq!(
            path_over("one", "src/a.rs", &[], &[], &[]),
            Err(Cause::Missing {
                target: target.clone()
            })
        );
        // The verdict must not differ between a fresh clone and a built tree.
        let query = crate::git::ignore_query(&target, false);
        assert_eq!(
            path_over("one", "src/a.rs", &[], &[], &[query]),
            Ok(Target::Path(target))
        );
    }

    #[test]
    fn the_escape_resolves_to_nothing_here_and_the_generic_form_to_each_copy() {
        assert_eq!(
            path_over("elsewhere", "other/a.rs", &[], &[], &[]),
            Ok(Target::Elsewhere)
        );
        assert_eq!(
            path_over("*", "Cargo.toml", &["crates/one/Cargo.toml"], &[], &[]),
            Ok(Target::Carried(vec![PathBuf::from(
                "crates/one/Cargo.toml"
            )]))
        );
        assert_eq!(
            path_over("*", "README.md", &[], &[], &[]),
            Ok(Target::Required)
        );
    }

    /// The walk of each of these ends on a directory the listing holds, so without the count of
    /// names a repair would name a directory nobody wrote. A path naming a directory through a
    /// climb is still refused.
    #[test]
    fn an_escape_path_naming_nothing_resolves_to_nothing_here() {
        let files = ["README.md", "crates/one/src/a.rs"];
        let directories = ["crates", "crates/one", "crates/one/src", "d"];
        for spelling in [":12", "#x", "/", "//", ".", "d/.."] {
            assert_eq!(
                path_over("elsewhere", spelling, &files, &directories, &[]),
                Ok(Target::Elsewhere),
                "{spelling}"
            );
        }
        assert!(path_over(
            "elsewhere",
            "crates/one/src/a.rs",
            &files,
            &directories,
            &[]
        )
        .is_err());
        assert!(path_over("elsewhere", "crates/one/src/..", &files, &directories, &[]).is_err());
    }

    /// An anchor may carry some registers only. A repair naming every anchor would lead to a second
    /// refusal.
    #[test]
    fn an_anchor_carrying_no_such_register_is_reported_with_the_anchors_that_do() {
        let m = manifest();
        let base = Anchors::of(&m, &[] as &[PathBuf]);
        let root = base.by_name("a-project").expect("the root").clone();
        let bare = crate::entity::Anchor::location(
            "bare",
            Path::new("bare"),
            vec!["tripwire".to_string()],
        );
        let anchors = Anchors::from_list(vec![root, bare], base.registers().clone());
        let model = Model::from_documents(vec![(
            PathBuf::from("docs/design.md"),
            "# Design\n\n### A decision `##a-decision`\n".to_string(),
        )]);
        let entities = Entities::build(&model, &anchors);
        let cause = table(
            &Kind::new("design"),
            "bare",
            "a-decision",
            Path::new("notes/a.md"),
            &anchors,
            &entities,
        )
        .expect_err("the anchor carries no design register");
        let (what, action) = cause.texts("design@bare@a-decision");
        assert!(
            what.contains("names `bare`, which carries no design register"),
            "{what}"
        );
        assert!(
            action.contains("the anchors that carry one: a-project"),
            "{action}"
        );
    }

    /// A path to a file of a working document is answered with the document's citation, wherever
    /// the file lies and even once it is deleted. The `README.md` and `index.md` of docs/work/
    /// belong to no document.
    #[test]
    fn a_path_into_a_working_document_is_told_its_form() {
        for (target, form) in [
            ("docs/work/p-one", Some("work@p-one")),
            ("docs/work/p-one/README.md", Some("work@p-one")),
            ("docs/work/p-one/a-slice/README.md", Some("work@p-one")),
            ("docs/work/p-one/notes/deep/x.md", Some("work@p-one")),
            ("docs/work/p-one/material/survey.md", Some("work@p-one")),
            (
                "docs/work/p-one/material/previous/raw.txt",
                Some("work@p-one"),
            ),
            ("docs/work/gone-plan/README.md", Some("work@gone-plan")),
            ("docs/work/README.md", None),
            ("docs/work/index.md", None),
            ("docs/other.md", None),
        ] {
            assert_eq!(
                document_form(Path::new(target)).as_deref(),
                form,
                "{target}"
            );
        }
    }

    /// `material/` holds evidence, so a heading there defines nothing, and the repair asks for one
    /// in the document's own files.
    #[test]
    fn a_working_document_and_its_headings_resolve_and_material_defines_nothing() {
        let m = manifest();
        let readme = PathBuf::from("docs/work/worker-execution/README.md");
        let anchors = Anchors::of(&m, std::slice::from_ref(&readme));
        let model = Model::from_documents(vec![
            (
                readme.clone(),
                "# Worker execution\n\n## Delivery order `##delivery-order`\n".to_string(),
            ),
            (
                PathBuf::from("docs/work/worker-execution/slices/first.md"),
                "# First\n\n### A nested step `##nested-step`\n".to_string(),
            ),
            (
                PathBuf::from("docs/work/worker-execution/material/survey.md"),
                "# Survey\n\n## Old heading `##old-heading`\n".to_string(),
            ),
        ]);
        let entities = Entities::build(&model, &anchors);
        let notes = Path::new("docs/work/worker-execution/README.md");
        let heading = Kind::new(WORK_HEADING);
        let resolve = |kind: &Kind, anchor: &str, id: &str| {
            table(kind, anchor, id, notes, &anchors, &entities)
        };
        assert_eq!(
            resolve(&Kind::new(WORK_REGISTER), "a-project", "worker-execution"),
            Ok(Target::Entity)
        );
        assert_eq!(
            resolve(&heading, "worker-execution", "delivery-order"),
            Ok(Target::Entity)
        );
        assert_eq!(
            resolve(&heading, "worker-execution", "nested-step"),
            Ok(Target::Entity)
        );
        let undefined = resolve(&heading, "worker-execution", "old-heading");
        assert_eq!(
            undefined,
            Err(Cause::UndefinedHeading {
                document: "worker-execution".to_string(),
                slug: "old-heading".to_string(),
            })
        );
        let (_, action) = undefined
            .expect_err("undefined")
            .texts("work@worker-execution@old-heading");
        assert!(action.contains("`##old-heading`"), "{action}");
        assert_eq!(
            resolve(&heading, "a-project", "delivery-order"),
            Err(Cause::NoWorkingDocument {
                document: "a-project".to_string(),
            })
        );
    }

    /// A consumer without findings tells these apart by the target alone.
    #[test]
    fn a_kind_outside_the_path_kinds_resolves_to_what_it_names() {
        let m = manifest();
        let anchors = Anchors::of(&m, &[] as &[PathBuf]);
        let model = decided();
        let entities = Entities::build(&model, &anchors);
        assert_eq!(
            table(
                &Kind::new("design"),
                "a-project",
                "a-decision",
                Path::new("r.md"),
                &anchors,
                &entities,
            ),
            Ok(Target::Entity)
        );
        assert_eq!(register("a-project", "issue", &anchors), Ok(Target::Home));
        assert_eq!(register("*", "issue", &anchors), Ok(Target::Home));
    }

    #[test]
    fn a_planned_path_resolves_to_the_path_it_will_create() {
        let m = manifest();
        let anchors = Anchors::of(&m, &[] as &[PathBuf]);
        let target = PathBuf::from("crates/one/src/new.rs");
        let (present, directories) = (HashSet::new(), HashSet::new());
        for ignored in [
            HashSet::new(),
            HashSet::from([crate::git::ignore_query(&target, false)]),
        ] {
            let tree = TreeInputs {
                present: &present,
                directories: &directories,
                outside: &[],
                ignored: &ignored,
                tracked_and_ignored: &[],
                refused: &[],
                links: &[],
            };
            assert_eq!(
                planned(
                    Path::new("docs/work/README.md"),
                    "one",
                    "src/new.rs",
                    &anchors,
                    &tree
                ),
                Ok(Target::Planned(target.clone()))
            );
        }
    }

    /// One Component may hold a directory where another holds a file.
    #[test]
    fn the_generic_form_holds_only_the_copies_of_the_claimed_kind() {
        let two =
            "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"a-project\"\n\
                   components = [\"crates/one\", \"crates/two\"]\n\n[walk]\nskip-dirs = []\n\
                   skip-files = []\nexclude = []\n";
        let m = Manifest::parse(Path::new("/nowhere"), two).expect("a declaration");
        let anchors = Anchors::of(&m, &[] as &[PathBuf]);
        let (one, other) = (
            PathBuf::from("crates/one/src"),
            PathBuf::from("crates/two/src"),
        );
        let present: HashSet<PathBuf> = [one.clone(), other.clone()].into_iter().collect();
        let directories: HashSet<PathBuf> = [one.clone()].into_iter().collect();
        let ignored = HashSet::new();
        let tree = TreeInputs {
            present: &present,
            directories: &directories,
            outside: &[],
            ignored: &ignored,
            tracked_and_ignored: &[],
            refused: &[],
            links: &[],
        };
        let rel = Path::new("README.md");
        assert_eq!(
            path(rel, "*", "src/", &anchors, &tree),
            Ok(Target::Carried(vec![one]))
        );
        assert_eq!(
            path(rel, "*", "src", &anchors, &tree),
            Ok(Target::Carried(vec![other]))
        );
    }

    /// The inputs of a tree with these files, directories and ignored spellings.
    fn tree_of<'a>(
        present: &'a HashSet<PathBuf>,
        directories: &'a HashSet<PathBuf>,
        ignored: &'a HashSet<String>,
    ) -> TreeInputs<'a> {
        TreeInputs {
            present,
            directories,
            outside: &[],
            ignored,
            tracked_and_ignored: &[],
            refused: &[],
            links: &[],
        }
    }

    fn located(form: &str) -> Outcome {
        Err(Cause::Located {
            form: form.to_string(),
        })
    }

    fn suffixed(cause: Cause) -> Outcome {
        Err(Cause::Suffixed(Box::new(cause)))
    }

    /// Otherwise the repair would ask to define an entry whose id holds a line number. Where the
    /// rest does not resolve either, the cause names an id that can be defined.
    #[test]
    fn a_suffixed_table_reference_is_told_to_drop_its_suffix() {
        let m = manifest();
        let anchors = Anchors::of(&m, &[] as &[PathBuf]);
        let model = decided();
        let entities = Entities::build(&model, &anchors);
        let (present, directories, ignored) = (HashSet::new(), HashSet::new(), HashSet::new());
        let tree = tree_of(&present, &directories, &ignored);
        let resolve = |kind: &str, id: &str| {
            reference(
                &Kind::new(kind),
                "a-project",
                id,
                Path::new("r.md"),
                &anchors,
                &entities,
                &tree,
            )
        };
        for id in [
            "a-decision#top",
            "a-decision:12",
            "a-decision:3-9",
            "a-decision:3#a",
        ] {
            assert_eq!(
                resolve("design", id),
                located("design@a-project@a-decision"),
                "{id}"
            );
        }
        assert_eq!(
            resolve("design", "no-decision#top"),
            suffixed(Cause::Undefined {
                anchor: "a-project".to_string(),
                kind: "design".to_string(),
                id: "no-decision".to_string(),
                home: "design home".to_string(),
            })
        );
        assert_eq!(
            resolve("register", "issue#x"),
            located("register@a-project@issue")
        );
        assert!(matches!(
            resolve("design", "no-decision"),
            Err(Cause::Undefined { .. })
        ));
    }

    /// The same for the three repairs of `harness`: a section of a skill, a whole skill and a
    /// section of the root instructions.
    #[test]
    fn a_suffixed_harness_reference_is_told_to_drop_its_suffix() {
        let m = manifest();
        let anchors = Anchors::of(&m, &[] as &[PathBuf]);
        assert!(anchors.serves_harness());
        let model = Model::from_documents(vec![
            (
                PathBuf::from(".claude/skills/demo-x/SKILL.md"),
                "---\nname: demo-x\ndescription: A demo.\n---\n\n# Demo\n\n## A part `##a-part`\n"
                    .to_string(),
            ),
            (
                PathBuf::from("CLAUDE.md"),
                "# Rules\n\n## Some rules `##some-rules`\n".to_string(),
            ),
        ]);
        let entities = Entities::build(&model, &anchors);
        let skill = Kind::new("skill");
        let instructions = Kind::new("instructions");
        assert_eq!(
            harness(&skill, "demo-x", "a-part:3", &entities),
            located("skill@demo-x@a-part")
        );
        assert_eq!(
            harness(&skill, "", "demo-x#top", &entities),
            located("skill@demo-x")
        );
        assert_eq!(
            harness(&instructions, "", "some-rules:3-4", &entities),
            located("instructions@some-rules")
        );
        assert_eq!(
            harness(&skill, "demo-x", "no-part#x", &entities),
            suffixed(Cause::NoOwnerSection {
                kind: "skill".to_string(),
                owner: "demo-x".to_string(),
                id: "no-part".to_string(),
            })
        );
        assert_eq!(
            harness(&skill, "", "no-skill:3", &entities),
            suffixed(Cause::NoNamed {
                kind: "skill".to_string(),
                id: "no-skill".to_string(),
            })
        );
        assert_eq!(
            harness(&instructions, "", "no-rules#x", &entities),
            suffixed(Cause::NoSection {
                document: "the root CLAUDE.md",
                id: "no-rules".to_string(),
            })
        );
    }

    /// The form without the suffix keeps the slash of a directory. A suffix alone must be refused,
    /// or it would be read as a file of that name. A file whose name really ends like a suffix
    /// resolves as written.
    #[test]
    fn a_suffixed_path_is_told_to_drop_its_suffix() {
        let files = [
            "crates/one/src/a.rs",
            "crates/one/Cargo.toml",
            "crates/one/b.md#x",
        ];
        let directories = ["crates", "crates/one", "crates/one/src"];
        for (anchor, id, outcome) in [
            ("one", "src/a.rs:12", located("path@one@src/a.rs")),
            ("one", "src/a.rs#a-head", located("path@one@src/a.rs")),
            ("one", "src/:3", located("path@one@src/")),
            ("*", "Cargo.toml:3", located("path@*@Cargo.toml")),
            ("*", "README.md:3", located("path@*@README.md")),
            (
                "one",
                "src/z.rs:12",
                suffixed(Cause::Missing {
                    target: PathBuf::from("crates/one/src/z.rs"),
                }),
            ),
            ("*", "z.rs:3", suffixed(Cause::InNoComponent)),
            (
                "one",
                ":12",
                Err(Cause::Refused {
                    why: "a line number or a fragment alone names no path",
                }),
            ),
            (
                "one",
                "b.md#x",
                Ok(Target::Path(PathBuf::from("crates/one/b.md#x"))),
            ),
            ("elsewhere", "other/a.rs:12", Ok(Target::Elsewhere)),
        ] {
            assert_eq!(
                path_over(anchor, id, &files, &directories, &[]),
                outcome,
                "{anchor} {id}"
            );
        }
    }

    /// `ignore_queries` has to ask about the spelling without the suffix too, or the ignored file
    /// reads as missing. Where a rule also covers the written spelling, as below an ignored
    /// directory, that one resolves.
    #[test]
    fn a_suffixed_path_to_an_ignored_file_is_judged_without_its_suffix_where_it_fails() {
        let m = manifest();
        let anchors = Anchors::of(&m, &[] as &[PathBuf]);
        let model = Model::from_documents(vec![(
            PathBuf::from("notes.md"),
            "# Notes\n\nSee `path@one@target/gen.rs:3`.\n".to_string(),
        )]);
        let query = crate::git::ignore_query(Path::new("crates/one/target/gen.rs"), false);
        assert!(ignore_queries(&model, &anchors).contains(&query));
        assert_eq!(
            path_over(
                "one",
                "target/gen.rs:3",
                &[],
                &[],
                std::slice::from_ref(&query)
            ),
            located("path@one@target/gen.rs")
        );
        let written = crate::git::ignore_query(Path::new("crates/one/target/gen.rs:3"), false);
        assert_eq!(
            path_over("one", "target/gen.rs:3", &[], &[], &[query, written]),
            Ok(Target::Path(PathBuf::from("crates/one/target/gen.rs:3")))
        );
    }

    /// `entity::candidate` has to recognise the register before its suffix. Tested as written, the
    /// span would be a malformed reference of two segments.
    #[test]
    fn a_suffixed_root_register_home_is_told_to_drop_its_suffix() {
        let m = manifest();
        let anchors = Anchors::of(&m, &[] as &[PathBuf]);
        for (span, outcome) in [
            ("register@goal:3", located("register@goal")),
            ("register@goal#x", located("register@goal")),
            ("register@goal", Ok(Target::Home)),
        ] {
            let Candidate::Reference { kind, anchor, id } = entity::candidate(span, &anchors)
            else {
                panic!("{span} is no reference");
            };
            assert!(kind.is_register(), "{span}");
            assert_eq!(register(anchor, id, &anchors), outcome, "{span}");
        }
    }

    /// `..#a` is no upward segment and `..` is. Asking about the second would leave the repository,
    /// and Git would fail the whole batch.
    #[test]
    fn a_suffixed_upward_segment_asks_git_nothing_without_its_suffix() {
        let m = manifest();
        let anchors = Anchors::of(&m, &[] as &[PathBuf]);
        let model = Model::from_documents(vec![(
            PathBuf::from("docs/work/README.md"),
            "# Plans\n\n`path@a-project@..#a`, `path@*@..:3`, `planned@a-project@..#x`.\n"
                .to_string(),
        )]);
        let queries = ignore_queries(&model, &anchors);
        assert!(!queries.is_empty());
        for query in &queries {
            assert!(
                !query.split('/').any(|segment| segment == ".."),
                "{queries:?}"
            );
        }
    }

    /// A line of a file that exists is not planned, so the repair names the file, or the directory
    /// with its slash. A path where nothing exists is kept with its suffix, which may be part of
    /// its name.
    #[test]
    fn a_suffixed_planned_path_names_the_form_without_its_suffix() {
        let m = manifest();
        let anchors = Anchors::of(&m, &[] as &[PathBuf]);
        let present: HashSet<PathBuf> = [
            "crates/one/src/a.rs",
            "crates/one/src",
            "crates/one/src/b.rs:3",
        ]
        .iter()
        .map(PathBuf::from)
        .collect();
        let directories: HashSet<PathBuf> = [PathBuf::from("crates/one/src")].into();
        let ignored = HashSet::new();
        let tree = tree_of(&present, &directories, &ignored);
        let plans = Path::new("docs/work/README.md");
        for (anchor, id, outcome) in [
            (
                "one",
                "src/new.rs:3",
                Ok(Target::Planned(PathBuf::from("crates/one/src/new.rs:3"))),
            ),
            (
                "one",
                "src/b.rs:3",
                Err(Cause::NowExists {
                    target: PathBuf::from("crates/one/src/b.rs:3"),
                    form: "path@one@src/b.rs:3".to_string(),
                }),
            ),
            (
                "a-project",
                "crates/one/:3",
                located("planned@a-project@crates/one/"),
            ),
            (
                "one",
                "src/a.rs#a-head",
                Err(Cause::PointsIntoExisting {
                    file: "src/a.rs".to_string(),
                    form: "path@one@src/a.rs".to_string(),
                }),
            ),
            (
                "one",
                "src:3",
                Err(Cause::PointsIntoExisting {
                    file: "src".to_string(),
                    form: "path@one@src/".to_string(),
                }),
            ),
            (
                "one",
                ":12",
                Err(Cause::Refused {
                    why: "a line number or a fragment alone names no path",
                }),
            ),
            (
                "a-project",
                "docs/work/p-one/a-slice/README.md:3",
                suffixed(Cause::DocumentByPath {
                    form: "work@p-one".to_string(),
                }),
            ),
        ] {
            assert_eq!(
                planned(plans, anchor, id, &anchors, &tree),
                outcome,
                "{anchor} {id}"
            );
        }
    }

    /// The advice about the suffix must not hide that the file belongs to a working document.
    #[test]
    fn a_suffixed_path_into_a_plan_is_cited_as_the_plan() {
        assert_eq!(
            path_over(
                "a-project",
                "docs/work/p-one/a-slice/README.md:3",
                &[],
                &[],
                &[]
            ),
            suffixed(Cause::DocumentByPath {
                form: "work@p-one".to_string(),
            })
        );
    }

    /// Once the file exists, sending the writer to the document whose work creates it would be
    /// wrong.
    #[test]
    fn a_planned_path_outside_the_plans_names_the_path_form_of_what_exists() {
        let m = manifest();
        let anchors = Anchors::of(&m, &[] as &[PathBuf]);
        let present: HashSet<PathBuf> = [PathBuf::from("crates/one/src/a.rs")].into();
        let (directories, ignored) = (HashSet::new(), HashSet::new());
        let tree = tree_of(&present, &directories, &ignored);
        let notes = Path::new("notes.md");
        let form = Some("path@one@src/a.rs".to_string());
        assert_eq!(
            planned(notes, "one", "src/a.rs", &anchors, &tree),
            Err(Cause::PlannedOutsideWork { form: form.clone() })
        );
        assert_eq!(
            planned(notes, "one", "src/a.rs:3", &anchors, &tree),
            suffixed(Cause::PlannedOutsideWork { form })
        );
        assert_eq!(
            planned(notes, "one", "src/new.rs", &anchors, &tree),
            Err(Cause::PlannedOutsideWork { form: None })
        );
        let (_, action) = Cause::PlannedOutsideWork {
            form: Some("path@one@src/a.rs".to_string()),
        }
        .texts("planned@one@src/a.rs");
        assert!(action.starts_with("write `path@one@src/a.rs`"), "{action}");
    }

    /// The repair names no cause, per `design@check@finding-names-the-repair`. A test on a fragment
    /// would still pass if one were added, so the repair is compared whole, per
    /// `design@knowledge-architect@cause-text-by-fragment-unless-absence`. A suffixed cause keeps
    /// the statement of the cause it wraps.
    #[test]
    fn the_texts_of_a_missing_target_and_a_suffixed_cause() {
        let missing = Cause::Missing {
            target: PathBuf::from("crates/one/z.rs"),
        };
        let (what, action) = missing.texts("x");
        assert!(what.starts_with("`x` "), "{what}");
        assert!(what.contains("`crates/one/z.rs`"), "{what}");
        assert_eq!(action, "repair the pointer, or delete it");
        let (suffixed_what, suffixed_action) = Cause::Suffixed(Box::new(missing)).texts("x");
        assert_eq!(suffixed_what, what);
        assert_eq!(suffixed_action, format!("{action}. {DROP_THE_SUFFIX}"));
    }

    /// Each order needs one of the two strips of a fragment in `without_suffix`.
    #[test]
    fn a_suffix_and_a_fragment_in_either_order_are_both_stripped() {
        for (written, bare) in [
            ("docs/design.md#x:12", "docs/design.md"),
            ("docs/design.md:12#x", "docs/design.md"),
            ("docs/design.md#x", "docs/design.md"),
            ("docs/design.md", "docs/design.md"),
        ] {
            assert_eq!(
                without_suffix(written),
                (bare, written != bare),
                "{written}"
            );
        }
    }

    /// A fragment may open on a digit, as a heading's does, or hold the underscore of a Rust item.
    /// Anything else after a `#` stays part of the path.
    #[test]
    fn a_fragment_of_letters_digits_hyphens_and_underscores_is_stripped() {
        for (written, bare) in [
            ("src/lib.rs#a_b", "src/lib.rs"),
            ("docs/design.md#1-intro", "docs/design.md"),
            ("docs/design.md#a.b", "docs/design.md#a.b"),
            ("docs/design.md#", "docs/design.md#"),
        ] {
            assert_eq!(
                without_suffix(written),
                (bare, written != bare),
                "{written}"
            );
        }
    }

    /// Read from an anchor's directory too, `/src/a.rs` would be taken for a file of that
    /// Component. Read from nowhere, a path the root holds would pass as foreign.
    #[test]
    fn an_escaped_path_with_a_leading_slash_is_read_from_the_root_alone() {
        let files = ["crates/one/src/a.rs"];
        let directories = ["crates", "crates/one", "crates/one/src"];
        assert_eq!(
            path_over("elsewhere", "/src/a.rs", &files, &directories, &[]),
            Ok(Target::Elsewhere)
        );
        assert_eq!(
            path_over(
                "elsewhere",
                "/crates/one/src/a.rs",
                &files,
                &directories,
                &[]
            ),
            Err(Cause::ResolvesHere {
                form: "path@one@src/a.rs".to_string()
            })
        );
        assert_eq!(
            path_over("elsewhere", "src/a.rs", &files, &directories, &[]),
            Err(Cause::ResolvesHere {
                form: "path@one@src/a.rs".to_string()
            })
        );
    }

    /// The escape anchor is judged again without the suffix too, so the advice to drop it comes
    /// with the local form.
    #[test]
    fn a_suffixed_escaped_path_that_resolves_here_is_told_to_drop_its_suffix() {
        let files = ["crates/one/src/a.rs"];
        let directories = ["crates", "crates/one", "crates/one/src"];
        assert_eq!(
            path_over(
                "elsewhere",
                "crates/one/src/a.rs:12",
                &files,
                &directories,
                &[]
            ),
            suffixed(Cause::ResolvesHere {
                form: "path@one@src/a.rs".to_string()
            })
        );
    }

    /// Two working documents, `p-one` and `p-two`.
    fn two_documents(m: &Manifest) -> Anchors {
        Anchors::of(
            m,
            &[
                PathBuf::from("docs/work/p-one/README.md"),
                PathBuf::from("docs/work/p-two/README.md"),
            ],
        )
    }

    /// A relative link is legal between the authored files of one working document only. The second
    /// list holds the places and targets for which none may be offered. There the repair is
    /// compared whole, per `design@knowledge-architect@cause-text-by-fragment-unless-absence`,
    /// since its claim is that no link was added.
    #[test]
    fn a_plan_s_documents_are_told_the_relative_link_to_a_file_of_the_plan() {
        let m = manifest();
        let anchors = two_documents(&m);
        let repair = |name: &str, path: &str, planned: bool, site: Option<&str>| {
            let cause = anchored_target(name, path, &anchors, planned).expect_err("refused");
            cause.texts_at("span", site.map(Path::new)).1
        };
        let link = |rel: &str| {
            format!("; from this document, reach the file by a relative link, `[{rel}]({rel})`")
        };
        let readme = Some("docs/work/p-one/README.md");
        let nested = Some("docs/work/p-one/a-slice/design.md");
        for (path, site, rel) in [
            ("notes.md", readme, "notes.md"),
            ("material/", readme, "material/"),
            ("notes.md:3", readme, "notes.md"),
            ("a-slice/design.md", readme, "a-slice/design.md"),
            ("notes.md", nested, "../notes.md"),
            ("a-slice/x.md", nested, "x.md"),
            ("material/survey.md", nested, "../material/survey.md"),
            ("README.md", nested, "../README.md"),
        ] {
            assert!(
                repair("p-one", path, false, site).contains(&link(rel)),
                "{path} {site:?}"
            );
        }
        // `Cause::Suffixed` has to pass the site on to the cause it wraps.
        let suffixed = Cause::Suffixed(Box::new(
            anchored_target("p-one", "notes.md", &anchors, false).expect_err("refused"),
        ));
        assert!(suffixed
            .texts_at("span", readme.map(Path::new))
            .1
            .contains(&link("notes.md")));
        let bracketed = format!("link, `[{r}](<{r}>)`", r = "material/a(b).rs");
        assert!(repair("p-one", "material/a(b).rs", false, readme).contains(&bracketed));
        let whole = |name: &str| {
            format!(
                "cite the document as `work@{name}`, and from a working document a heading that \
                 carries a slug as `work@{name}@<slug>`"
            )
        };
        for (name, path, planned, site) in [
            (
                "p-one",
                "notes.md",
                false,
                Some("docs/work/p-one/material/survey.md"),
            ),
            (
                "p-one",
                "notes.md",
                false,
                Some("docs/work/p-two/README.md"),
            ),
            ("p-one", "notes.md", false, Some("docs/work/README.md")),
            ("p-one", "notes.md", false, Some("notes/README.md")),
            ("p-one", "notes.md", true, readme),
            ("p-one", "../x.md", false, readme),
            ("p-one", "README.md", false, readme),
            ("p-one", "a-slice/", false, nested),
            ("p-one", "notes.md", false, None),
        ] {
            let got = repair(name, path, planned, site);
            assert_eq!(got, whole(name), "{name} {path} {planned} {site:?}");
        }
    }

    /// A link that climbs out depends on where the document is kept, and `material/` is outside the
    /// ordinary checks.
    #[test]
    fn a_link_between_documents_of_one_plan_climbs_within_it() {
        let m = manifest();
        let anchors = two_documents(&m);
        let nested = Path::new("docs/work/p-one/a-slice/design.md");
        let readme = Path::new("docs/work/p-one/README.md");
        for (rel, link, target) in [
            (nested, "../notes.md", Some("docs/work/p-one/notes.md")),
            (nested, "x.md", Some("docs/work/p-one/a-slice/x.md")),
            (nested, "../", Some("docs/work/p-one")),
            (
                readme,
                "material/raw.txt",
                Some("docs/work/p-one/material/raw.txt"),
            ),
            (nested, "../../p-two/README.md", None),
            (readme, "../p-two/README.md", None),
            (readme, "/docs/work/p-one/x.md", None),
            (readme, "./x.md", None),
            (
                Path::new("docs/work/p-one/material/a.md"),
                "../README.md",
                None,
            ),
            (Path::new("docs/notes/README.md"), "x.md", None),
        ] {
            assert_eq!(
                document_link(rel, link, &anchors),
                target.map(PathBuf::from),
                "{} {link}",
                rel.display()
            );
        }
        assert!(is_navigation(nested));
        assert!(!is_navigation(Path::new("docs/work/p-one/material/a.md")));
        assert!(!is_navigation(Path::new("docs/notes/a.md")));
    }

    /// The target is asked about as resolved. A link that leaves the document is refused, and
    /// asking about it could leave the repository.
    #[test]
    fn a_link_climbing_within_a_plan_asks_the_ignore_rules_about_its_target() {
        let m = manifest();
        let anchors = two_documents(&m);
        let model = Model::from_documents(vec![(
            PathBuf::from("docs/work/p-one/a-slice/design.md"),
            "# Design\n\n[notes](../notes.md) [out](../../p-two/README.md)\n".to_string(),
        )]);
        let queries = ignore_queries(&model, &anchors);
        assert_eq!(
            queries,
            vec![crate::git::ignore_query(
                Path::new("docs/work/p-one/notes.md"),
                false
            )]
        );
    }

    /// Each Component may have built its own copy. Asking for the first anchor alone would count
    /// the others as real.
    #[test]
    fn the_generic_form_asks_the_ignore_rules_under_every_anchor() {
        let m = manifest();
        let anchors = Anchors::of(&m, &[] as &[PathBuf]);
        let model = Model::from_documents(vec![(
            PathBuf::from("notes.md"),
            "# Notes\n\nSee `path@*@gen/x.rs`.\n".to_string(),
        )]);
        let queries = ignore_queries(&model, &anchors);
        for a in anchors.all() {
            let query = crate::git::ignore_query(&a.path.join("gen/x.rs"), false);
            assert!(queries.contains(&query), "{}: {queries:?}", a.name);
        }
    }

    /// Git would fail the whole batch over a path outside the repository.
    #[test]
    fn a_refused_link_asks_the_ignore_rules_nothing() {
        let m = manifest();
        let anchors = Anchors::of(&m, &[] as &[PathBuf]);
        let model = Model::from_documents(vec![(
            PathBuf::from("README.md"),
            "# Readme\n\n[up](../out.md) [root](/abs.md) [here](./x.md)\n".to_string(),
        )]);
        assert_eq!(ignore_queries(&model, &anchors), Vec::<String>::new());
    }
}
