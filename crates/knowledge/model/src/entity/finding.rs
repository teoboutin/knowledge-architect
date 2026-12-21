//! The findings of the entity table, phase 3: one variant per kind, its bricks as fields, and the
//! texts each renders, per `design@knowledge-architect@a-finding-is-an-enum-of-kinds`.
//!
//! Internal, as the text a variant renders is: a consumer reads a finding through
//! [`ModelFinding`](crate::ModelFinding)'s methods, and an extension builds only its `Custom`.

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
    /// The spelling would make the collection impossible to cite consistently.
    InvalidDesignName {
        /// Observed identifier.
        id: String,
        /// Whether the name was derived from a path.
        area: bool,
    },
    /// A group has taken the name of an area in the same component.
    SharedDesignName {
        /// Name common to both.
        id: String,
        /// Location of the conflicting area.
        area: Site,
    },
    /// A title encountered after the area hierarchy has already begun.
    UnexpectedAreaTitle,
    /// A reserved marker on a heading where it would have no effect.
    MisplacedDesignMarker {
        /// Full spelling inside the code span.
        marker: String,
    },
    /// A design subsection declares a tag outside the controlled vocabulary.
    UnknownTag {
        /// Value after the prefix.
        tag: String,
    },
    /// A subsection carries the same tag more than once.
    RepeatedTag {
        /// Repeated value after the prefix.
        tag: String,
    },
    /// A slug in a document of an anchor that is no plan, written where it defines nothing.
    MisplacedSlug {
        /// The slug's id.
        id: String,
        /// Where it is written.
        at: Misplacement,
        /// The heading register homes the anchor carries.
        homes: Vec<HeadingHome>,
        /// The reference form of each entity its id names, which `name_pointer_forms` sets.
        forms: Vec<String>,
    },
    /// An item slug written outside a heading.
    MisplacedItem {
        /// The slug's id.
        id: String,
        /// Where it is written: a heading outside the item sections, or off a heading.
        at: SlugSite,
        /// The plan's name.
        plan: String,
        /// The reference form of each entity its id names.
        forms: Vec<String>,
    },
    /// A slug of a plan document whose plan is no anchor.
    UnanchoredPlanSlug {
        /// The slug's id.
        id: String,
        /// The anchor that owns the document.
        owner: String,
    },
    /// A skill or an agent whose name no reference can spell.
    UnspellableHarnessName {
        /// A skill or an agent.
        kind: HarnessKind,
        /// Its name.
        name: String,
    },
    /// A skill whose name the harness reserves.
    ReservedSkillName {
        /// Its name.
        name: String,
    },
    /// The frontmatter of a skill or an agent sets `name` twice.
    NameSetTwice {
        /// A skill or an agent.
        kind: HarnessKind,
        /// Its name, as its file or directory spells it.
        name: String,
    },
    /// The frontmatter names a skill or an agent otherwise than its file or directory does.
    NameMismatch {
        /// A skill or an agent.
        kind: HarnessKind,
        /// The frontmatter's `name`.
        set: String,
        /// The name its file or directory gives.
        name: String,
    },
    /// A level-2 heading of a section home that carries no slug.
    UnsluggedSection {
        /// The heading's text.
        text: String,
        /// The section home.
        file: SectionFile,
    },
    /// A slug of a section home written away from a level-2 heading.
    MisplacedSection {
        /// The slug's id.
        id: String,
        /// The section home.
        file: SectionFile,
        /// The reference form of each entity its id names.
        forms: Vec<String>,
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
    /// A plan document whose directory's name no reference can spell.
    UnspellablePlanDir {
        /// The directory's name.
        name: String,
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

/// Why an entry directory's name makes it no anchor, per
/// `design@model@a-placed-name-reads-as-nothing-else`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum EntryRefusal {
    /// It is no entry id of two segments or more.
    NotAnId,
    /// It is a word the tool reserves.
    Reserved,
    /// It is the name of a kind.
    KindName,
    /// It is the name of a Component.
    ComponentName,
    /// It is the name of a location.
    LocationName,
    /// A plan holds it.
    PlanName,
    /// An entry of this register holds it.
    EntryName(String),
}

impl EntryRefusal {
    /// The clause that follows "its name" in the finding that reports it.
    pub fn clause(&self) -> String {
        match self {
            EntryRefusal::NotAnId => {
                "is not two or more lower-case words joined by hyphens".to_string()
            }
            EntryRefusal::Reserved => "is a word the tool reserves".to_string(),
            EntryRefusal::KindName => "is the name of a kind".to_string(),
            EntryRefusal::ComponentName => "is the name of a component".to_string(),
            EntryRefusal::LocationName => "is the name of a location".to_string(),
            EntryRefusal::PlanName => "is also the name of a plan".to_string(),
            EntryRefusal::EntryName(register) => {
                format!("is also the name of an entry of `{register}`")
            }
        }
    }
}

/// A skill or an agent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HarnessKind {
    /// A skill, named by its directory.
    Skill,
    /// An agent, named by its file.
    Agent,
}

impl HarnessKind {
    fn name(self) -> &'static str {
        match self {
            HarnessKind::Skill => "skill",
            HarnessKind::Agent => "agent",
        }
    }

    /// What names it on disk.
    fn holder(self) -> &'static str {
        match self {
            HarnessKind::Skill => "the skill's directory",
            HarnessKind::Agent => "the agent's file",
        }
    }
}

/// A section home of the harness.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SectionFile {
    /// A skill's file.
    Skill,
    /// An agent's file.
    Agent,
    /// The primer.
    Primer,
    /// The root CLAUDE.md.
    Instructions,
}

impl SectionFile {
    fn named(self) -> &'static str {
        match self {
            SectionFile::Skill => "this skill's file",
            SectionFile::Agent => "this agent's file",
            SectionFile::Primer => "the primer",
            SectionFile::Instructions => "the root CLAUDE.md",
        }
    }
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
            EntityFinding::MisplacedItem {
                id,
                at,
                plan,
                forms,
            } => {
                let at = match at {
                    SlugSite::Heading(_) => "outside the item sections",
                    SlugSite::Cell => "in a table cell",
                    SlugSite::LineHead => "at the head of a plain line",
                    SlugSite::Inline => "in the middle of a line",
                };
                (
                    format!("`##{id}` is written {at} of the plan `{plan}` and defines nothing"),
                    with_forms(
                        format!(
                            "put `##{id}` at the end of a heading in this plan or remove the slug"
                        ),
                        forms,
                    ),
                )
            }
            EntityFinding::UnanchoredPlanSlug { id, owner } => (
                format!(
                    "`##{id}` is written in a plan that is no anchor of its own, and defines \
                     nothing"
                ),
                format!(
                    "repair the plan's name, which a finding of its own names; its items are \
                     read once it is an anchor under `{owner}`"
                ),
            ),
            EntityFinding::UnspellableHarnessName { kind, name } => {
                let a = match kind {
                    HarnessKind::Agent => "an",
                    HarnessKind::Skill => "a",
                };
                let (kind, what) = (kind.name(), kind.holder());
                (
                    format!("`{name}` cannot be the name of {a} {kind}"),
                    format!(
                        "rename {what} in two or more lower-case words and digits joined by \
                         hyphens; {a} {kind} no reference can spell is one every pointer misses"
                    ),
                )
            }
            EntityFinding::ReservedSkillName { name } => (
                format!("the harness loads no skill named `{name}`"),
                "rename the skill's directory; the harness loads no skill whose name begins \
                 `anthropic-skills`"
                    .to_string(),
            ),
            EntityFinding::NameSetTwice { kind, name } => (
                format!(
                    "the frontmatter of the {} `{name}` sets `name` twice",
                    kind.name()
                ),
                "keep one `name` line; two values for one name leave the harness to pick"
                    .to_string(),
            ),
            EntityFinding::NameMismatch { kind, set, name } => {
                // The harness invokes a skill by its directory's name as well as by its `name`,
                // and identifies an agent by its `name` alone, so the cause a mismatch leaves
                // differs by kind.
                let harness_reads = match kind {
                    HarnessKind::Skill => "the harness answers to both, and a reference cites one",
                    HarnessKind::Agent => {
                        "the harness names the agent by its `name`, and a reference cites the \
                         file's"
                    }
                };
                let what = kind.holder();
                (
                    format!(
                        "the frontmatter names this {} `{set}`, and {what} names it `{name}`",
                        kind.name()
                    ),
                    format!(
                        "make the two the same, renaming {what} or the frontmatter's `name`; \
                         {harness_reads}"
                    ),
                )
            }
            EntityFinding::UnsluggedSection { text, file } => (
                format!(
                    "the level-2 heading \"{text}\" of {} carries no slug",
                    file.named()
                ),
                "every level-2 heading of a skill, an agent, the primer and the root CLAUDE.md is \
                 a section a reference can cite: end it with its slug, two hashes and the id in \
                 backticks, the id naming the section's subject"
                    .to_string(),
            ),
            EntityFinding::MisplacedSection { id, file, forms } => (
                format!(
                    "`##{id}` is written in {} away from a level-2 heading, and defines nothing",
                    file.named()
                ),
                with_forms(
                    "a section is defined at the end of a level-2 heading; move the slug to one, \
                     or delete it"
                        .to_string(),
                    forms,
                ),
            ),
            EntityFinding::UnsluggedEntry {
                level,
                text,
                register,
            } => (
                format!(
                    "the level-{level} heading \"{text}\" in a {register} home carries no slug"
                ),
                format!(
                    "every level-{level} heading in a {register} home is an entry: end it with its \
                     slug, written as two hashes and the id in backticks, or move it to another \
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
            EntityFinding::UnspellablePlanDir { name, register } => (
                format!("`{name}` cannot be an entry id of the {register} register"),
                "name the directory in two or more lower-case words joined by hyphens; an id no \
                 reference can spell is a plan document nothing points at"
                    .to_string(),
            ),
            EntityFinding::InvalidDesignName { id, area } => (
                format!(
                    "invalid design {} name `{id}`",
                    if *area { "area" } else { "group" }
                ),
                if *area {
                    "use lowercase ASCII letters and digits in hyphen-separated words in each directory and file stem".into()
                } else {
                    "end the group heading with a marker such as `group:storage` using lowercase ASCII letters and digits in hyphen-separated words".into()
                },
            ),
            EntityFinding::SharedDesignName { id, area } => (
                format!("group `{id}` shares its name with the design area at {area}"),
                "give the group a distinct name within this component and update citations to it"
                    .into(),
            ),
            EntityFinding::UnexpectedAreaTitle => (
                "a level-one heading interrupts the design area".into(),
                "keep one opening title. Start another area in its own file or use the appropriate group, subject or internal heading level".into(),
            ),
            EntityFinding::MisplacedDesignMarker { marker } => (
                format!("misplaced design heading marker `{marker}`"),
                if marker.starts_with("group:") {
                    "place one group marker at the end of a level-two heading in a design area"
                        .into()
                } else if marker.starts_with("tag:") {
                    "place tags at the end of a level-four to level-six heading inside a design subject, before any declaration marker".into()
                } else {
                    "place one principle or assumption marker last on a level-four heading inside a design subject".into()
                },
            ),
            EntityFinding::SubjectStructure { reason } => (
                "invalid subject register".into(),
                reason.clone(),
            ),
            EntityFinding::UnknownTag { tag } => (
                format!("unknown design heading tag `tag:{tag}`"),
                "use `tag:warning` or `tag:alternative`, or keep the information in the title"
                    .into(),
            ),
            EntityFinding::RepeatedTag { tag } => (
                format!("repeated design heading tag `tag:{tag}`"),
                "keep one occurrence on this heading".into(),
            ),
            EntityFinding::Duplicate { named, others } => {
                let others: Vec<String> = others.iter().map(Site::to_string).collect();
                (
                    format!("`{named}` is also defined at {}", others.join(", ")),
                    // Two copies of one entry and two entries that share an id leave the same
                    // finding, and only the second needs its references sorted out.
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

    /// The reference forms of a misplaced slug, which `name_pointer_forms` sets once the table is
    /// whole; `None` for a kind that offers none.
    pub(crate) fn forms_mut(&mut self) -> Option<&mut Vec<String>> {
        match self {
            EntityFinding::MisplacedSlug { forms, .. }
            | EntityFinding::MisplacedItem { forms, .. }
            | EntityFinding::MisplacedSection { forms, .. } => Some(forms),
            _ => None,
        }
    }
}

/// The repair of a misplaced slug, with the reference form of every entity its id names, since its
/// writer may have meant a pointer, per `design@check@finding-names-the-repair`.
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

/// The heading register homes one anchor carries, each with its entry level.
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
