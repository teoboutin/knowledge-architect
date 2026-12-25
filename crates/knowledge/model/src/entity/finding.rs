//! The findings of the entity table, phase 3, and the text of each. See
//! `design@knowledge-architect@a-finding-is-an-enum-of-kinds`.
//!
//! Internal. A consumer reads a finding through [`ModelFinding`](crate::ModelFinding)'s methods,
//! and an extension builds only `Custom`.

use std::path::PathBuf;

use super::Site;
use crate::finding::RenderContext;
use crate::manifest::CARRIER_DIR;
use crate::scan::SlugSite;
use crate::slashed;

/// A finding of the entity table: a definition misplaced, malformed or made twice.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum EntityFinding {
    /// The subject register cannot supply a coherent hierarchy.
    SubjectStructure {
        /// What to repair at the reported site.
        reason: String,
    },
    /// A slug outside the working documents, written where it defines nothing.
    MisplacedSlug {
        /// The slug's id.
        id: String,
        /// Where it is written.
        at: Misplacement,
        /// The heading register homes the anchor carries.
        homes: Vec<HeadingHome>,
        /// The reference form of each entity its id names. Left empty by the producer, and filled
        /// in by `name_pointer_forms`.
        forms: Vec<String>,
    },
    /// A slug in a working document, written outside a heading.
    MisplacedWorkHeading {
        /// The slug's id.
        id: String,
        /// Where it is written.
        at: SlugSite,
        /// The working document's id.
        document: String,
        /// The reference form of each entity its id names, filled in like those of `MisplacedSlug`.
        forms: Vec<String>,
    },
    /// A slug below docs/work/ in a directory whose name is refused.
    UnanchoredDocumentSlug {
        /// The slug's id.
        id: String,
    },
    /// A heading at a heading register's level, in its home, that carries no slug.
    UnsluggedEntry {
        /// The register's level.
        level: u8,
        /// The heading's text.
        text: String,
        /// The register.
        register: String,
    },
    /// A file of a file register whose basename no reference can spell.
    UnspellableEntryFile {
        /// The basename.
        id: String,
        /// The register.
        register: String,
    },
    /// An entity defined at more than one site: one finding at each.
    Duplicate {
        /// The entity, as a reference spells it.
        named: String,
        /// The other sites.
        others: Vec<Site>,
    },
    /// A slug of one segment at a site that defines it.
    OneSegment {
        /// The slug's id.
        id: String,
    },
}

/// Where a slug of a heading register's anchor is written, when it defines nothing.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Misplacement {
    /// A declaration in a former heading register.
    FormerDeclaration(&'static str),
    /// An old slug in a design area or map.
    Design,
    /// In a table cell.
    Cell,
    /// At the head of a plain line.
    LineHead,
    /// In the middle of a line.
    Inline,
    /// At a heading of another level than its register's.
    Level(u8),
    /// In the README of a directory home.
    DirectoryReadme(PathBuf),
    /// In a document that is no heading register home of its anchor.
    NoHome {
        /// The document.
        file: PathBuf,
        /// The anchor.
        owner: String,
    },
}

/// A heading register home an anchor carries, as a misplaced slug's repair names it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct HeadingHome {
    /// The register's name.
    pub register: String,
    /// Its entry level, where it declares one.
    pub level: Option<u8>,
    /// Its directory, as the manifest declares it.
    pub dir: String,
}

impl EntityFinding {
    /// What is wrong, and what to do about it. No context changes them.
    pub fn texts(&self, _: &RenderContext) -> (String, String) {
        match self {
            EntityFinding::MisplacedSlug {
                id,
                at,
                homes,
                forms,
            } => {
                let why = match at {
                    Misplacement::FormerDeclaration(kind) => {
                        return (
                            format!("`##{id}` is in a retired {kind} home and defines nothing"),
                            format!("preserve the {kind} and its reasons in a design subject. End its level-three section heading with `{kind}:{id}` and explain where it applies"),
                        )
                    }
                    Misplacement::Design => {
                        return (
                            format!("`##{id}` is an old design slug and defines nothing"),
                            format!(
                                "use `subject:{id}` on a level-two subject heading in an area file"
                            ),
                        )
                    }
                    Misplacement::Cell => "in a table cell".to_string(),
                    Misplacement::LineHead => "at the head of a plain line".to_string(),
                    Misplacement::Inline => "in the middle of a line".to_string(),
                    Misplacement::Level(level) => format!("at a level-{level} heading"),
                    Misplacement::DirectoryReadme(dir) => {
                        format!("in the README of the `{}` directory home", slashed(dir))
                    }
                    Misplacement::NoHome { file, owner } => format!(
                        "in `{}`, which is no heading register home of `{owner}`",
                        slashed(file)
                    ),
                };
                (
                    format!("`##{id}` is written {why} and defines nothing"),
                    with_forms(
                        format!(
                            "a slug is defined at the end of a heading at its register's level, \
                             inside that register's home; this anchor's heading registers are \
                             {}; move it there, or delete it",
                            listed_homes(homes)
                        ),
                        forms,
                    ),
                )
            }
            EntityFinding::MisplacedWorkHeading {
                id,
                at,
                document,
                forms,
            } => {
                let at = match at {
                    SlugSite::Heading(_) => "at a heading",
                    SlugSite::Cell => "in a table cell",
                    SlugSite::LineHead => "at the head of a plain line",
                    SlugSite::Inline => "in the middle of a line",
                };
                (
                    format!(
                        "`##{id}` is written {at} of the working document `{document}` and \
                         defines nothing"
                    ),
                    with_forms(
                        format!(
                            "put `##{id}` at the end of a heading of this document or remove the \
                             slug"
                        ),
                        forms,
                    ),
                )
            }
            EntityFinding::UnanchoredDocumentSlug { id } => (
                format!(
                    "`##{id}` is written in a directory of docs/work/ whose name no citation can \
                     spell, and defines nothing"
                ),
                "rename the directory, as a finding of its own says; its headings can be cited \
                 after that"
                    .to_string(),
            ),
            EntityFinding::UnsluggedEntry {
                level,
                text,
                register,
            } => (
                format!(
                    "the level-{level} heading \"{text}\" in a home of the {register} register carries no slug"
                ),
                format!(
                    "every level-{level} heading there is an entry: end it with its slug, written as two hashes and the id in backticks, or move it to another \
                     level if it is no entry"
                ),
            ),
            EntityFinding::UnspellableEntryFile { id, register } => (
                format!("`{id}` cannot be an entry id of the {register} register"),
                "name the file in two or more lower-case words joined by hyphens, and not \
                 `README` or `index`, which name a directory's head and its listing; an id no \
                 reference can spell is an entry nothing points at"
                    .to_string(),
            ),
            EntityFinding::SubjectStructure { reason } => {
                ("invalid subject register".into(), reason.clone())
            }
            EntityFinding::Duplicate { named, others } => {
                let others: Vec<String> = others.iter().map(Site::to_string).collect();
                (
                    format!("`{named}` is also defined at {}", others.join(", ")),
                    // Two copies of one entry and two entries that share an id give the same
                    // finding. Only in the second case do references need sorting out.
                    "where both define one entry, keep one definition; where they are two \
                     entries, give one a new id, and the references meant for it too; a \
                     reference resolves to exactly one entity"
                        .to_string(),
                )
            }
            EntityFinding::OneSegment { id } => (
                format!("`##{id}` is an id of one segment, and an id has two or more"),
                format!(
                    "rename it with a second segment, as `{id}-<word>`, and every reference to it"
                ),
            ),
        }
    }

    /// The forms that `name_pointer_forms` fills in once the table is whole, or `None` for a kind
    /// that offers none. Add a new kind of misplaced slug here and record it in
    /// `Entities::misplaced`, or its finding silently offers no form.
    pub(crate) fn forms_mut(&mut self) -> Option<&mut Vec<String>> {
        match self {
            EntityFinding::MisplacedSlug { forms, .. }
            | EntityFinding::MisplacedWorkHeading { forms, .. } => Some(forms),
            _ => None,
        }
    }
}

/// Add to the repair the form of every entity that the slug's id names, since its writer may have
/// meant a pointer.
fn with_forms(mut action: String, forms: &[String]) -> String {
    let quoted: Vec<String> = forms.iter().map(|f| format!("`{f}`")).collect();
    match quoted.as_slice() {
        [] => {}
        [one] => action.push_str(&format!(", or, to point at it, write {one}")),
        several => action.push_str(&format!(
            ", or, to point at the entity it names, write one of {}",
            several.join(", ")
        )),
    }
    action
}

/// The homes one anchor has for headings with a slug, each with its entry level.
fn listed_homes(homes: &[HeadingHome]) -> String {
    if homes.is_empty() {
        return "none".to_string();
    }
    homes
        .iter()
        .map(|h| match h.level {
            Some(level) if h.dir == CARRIER_DIR => {
                format!("{} at level {level}, in its own directory", h.register)
            }
            Some(level) => format!("{} at level {level}, in `{}`", h.register, h.dir),
            None => format!("{}, in `{}`", h.register, h.dir),
        })
        .collect::<Vec<_>>()
        .join("; ")
}
