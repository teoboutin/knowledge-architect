//! Why a reference resolves to nothing: one variant of [`Cause`] for each reason, and the two texts
//! of each.
//!
//! `show` prints these texts after a failed lookup, where no check ran, so each has to be
//! understood without a report. See `design@model@cause-words-in-the-resolver`.

use std::path::{Path, PathBuf};

use crate::entity::{self, ESCAPE_ANCHOR};
use crate::finding::slashed;
use crate::manifest::{MANIFEST_NAME, WORK_DIR, WORK_REGISTER};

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
        /// Why the shape is refused, as [`refused`](super::refused) says.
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
pub(super) const DROP_THE_SUFFIX: &str =
    "A reference names its target whole: drop the line number or the \
                               fragment, and name the point inside it in prose";

/// The file that a `path` reference at a working document names. Other files of the document reach
/// it by a relative link, per `design@model@plan-document-path-citation-refused`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DocumentLink {
    /// The working document's directory, project-relative.
    pub(super) dir: PathBuf,
    /// The path as written, without its line suffix or fragment. A trailing slash stays.
    pub(super) written: String,
}

impl DocumentLink {
    /// The link to write in `site`, the document the reference stands in, or `None` where there is
    /// none to offer. A link stays within the working document, as
    /// [`document_link`](super::document_link) reads it. A file of its `material/` is outside the
    /// ordinary checks, so it is offered none.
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
        // A bare target may hold parentheses only if they balance, per
        // `grounding@model@bare-links`. In angle brackets any are read.
        Some(rel) if rel.contains(['(', ')']) => {
            format!("; from this document, reach the file by a relative link, `[{rel}](<{rel}>)`")
        }
        Some(rel) => {
            format!("; from this document, reach the file by a relative link, `[{rel}]({rel})`")
        }
        None => String::new(),
    }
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
