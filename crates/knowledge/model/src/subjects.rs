//! Registers organised into areas of subjects. What a reader can trust about such a hierarchy is
//! explained in `design@model@files-found-first-maps-give-the-order`.
//!
//! What was observed is kept even when the hierarchy cannot be used. A map entry must never be the
//! only way to find a document.

use crate::entity::Site;
use crate::records::EntryKey;
use std::collections::BTreeMap;

/// A structurally checked hierarchy in authored reading order.
#[derive(Debug)]
pub struct SubjectRegister<S> {
    opening: Option<Opening>,
    areas: Vec<Area<S>>,
}

/// A title and the author's introduction, excluding navigation.
#[derive(Debug)]
pub struct Opening {
    /// Position of the title.
    pub site: Site,
    /// Original heading text.
    pub title: String,
    /// Markdown between title and navigation or subjects.
    pub introduction: String,
}

/// A named subdivision. Its path survives replacing a leaf by a directory.
#[derive(Debug)]
pub struct Area<S> {
    path: String,
    opening: Opening,
    contents: AreaContents<S>,
}

/// An intermediate area has a map. Only a leaf carries subjects.
#[derive(Debug)]
pub enum AreaContents<S> {
    /// Immediate children in map order.
    Subareas(Vec<Area<S>>),
    /// Explanations in source order.
    Subjects(Vec<S>),
}

impl<S> SubjectRegister<S> {
    /// `None` only for an optional register that has no directory yet.
    pub fn opening(&self) -> Option<&Opening> {
        self.opening.as_ref()
    }

    /// Immediate children of the register.
    pub fn areas(&self) -> &[Area<S>] {
        &self.areas
    }

    /// Every explanation in reading order with the full path of its leaf area.
    pub fn subjects(&self) -> Vec<(&str, &S)> {
        fn visit<'a, S>(areas: &'a [Area<S>], out: &mut Vec<(&'a str, &'a S)>) {
            for area in areas {
                match area.contents() {
                    AreaContents::Subareas(children) => visit(children, out),
                    AreaContents::Subjects(items) => {
                        out.extend(items.iter().map(|item| (area.path(), item)));
                    }
                }
            }
        }
        let mut out = Vec::new();
        visit(&self.areas, &mut out);
        out
    }
}

impl<S> Area<S> {
    /// Full path relative to the register, without an extension.
    pub fn path(&self) -> &str {
        &self.path
    }
    /// Title and context for every explanation below this area.
    pub fn opening(&self) -> &Opening {
        &self.opening
    }
    /// Either children or explanations.
    pub fn contents(&self) -> &AreaContents<S> {
        &self.contents
    }
}

/// Result of reading one register under the selected project's rules.
#[derive(Debug)]
pub struct SubjectInspection {
    /// A valid hierarchy or all the problems that prevent using it.
    pub register: Result<Explanations, Vec<StructureProblem>>,
    /// Where each area, subject, principle and assumption is defined, competing definitions
    /// included. Filled even when the hierarchy cannot be used. Uniqueness across the registers of
    /// a project is for the caller to check.
    pub definitions: BTreeMap<EntryKey, Vec<Site>>,
    /// The declared premises, before anyone checks that they exist. Incomplete where the register
    /// has problems.
    pub dependencies: crate::reliance::DirectReliances,
    /// Subjects with no internal heading. This is no structural problem, so the hierarchy stays
    /// usable and `check` reports them. Filled even when the hierarchy cannot be used.
    pub missing_headings: Vec<Site>,
}

/// A structural problem with an authored document or expected map.
#[derive(Debug, PartialEq, Eq)]
pub struct StructureProblem {
    /// Location to repair. Missing files use their expected first line.
    pub site: Site,
    /// Explanation for the contributor.
    pub reason: String,
}

/// One explanation with specialised internal headings.
#[derive(Debug)]
pub struct Subject<H> {
    /// Identifier unique within the register.
    pub id: String,
    /// Heading location.
    pub site: Site,
    /// Inclusive section boundary in the original document.
    pub last: u32,
    /// Display title without the subject marker.
    pub title: String,
    /// Complete authored section, including the heading.
    pub body: String,
    /// Internal headings in source order.
    pub headings: Vec<H>,
}

/// A landmark within an explanation, with annotations specific to its register.
#[derive(Debug)]
pub struct Landmark<A> {
    /// First line of the section.
    pub site: Site,
    /// Last line of the section, inclusive.
    pub last: u32,
    /// Markdown heading level.
    pub level: u8,
    /// Title without annotations.
    pub title: String,
    /// Meaning assigned by this kind of register.
    pub annotation: A,
}

/// A grounding heading can draw attention to conditions on the finding.
#[derive(Debug, PartialEq, Eq)]
pub enum GroundingAnnotation {
    /// Ordinary heading.
    Ordinary,
    /// Circumstances in which this evidence applies.
    Applicability,
}

/// A heading in a project's own register can draw attention to a risk.
#[derive(Debug, PartialEq, Eq)]
pub enum CustomAnnotation {
    /// Ordinary heading.
    Ordinary,
    /// A sign that the explanation may no longer hold.
    Warning,
}

/// An explanation in a register the project declares.
pub type CustomSubject = Subject<Landmark<CustomAnnotation>>;
/// An account of established findings and their limits.
pub type GroundingSubject = Subject<Landmark<GroundingAnnotation>>;

/// A complete register with only the annotations appropriate to its kind.
#[derive(Debug)]
pub enum Explanations {
    /// Engineering problems and their resolution.
    Design(SubjectRegister<Subject<crate::design::DesignHeading>>),
    /// Evidence and the circumstances under which it applies.
    Grounding(SubjectRegister<GroundingSubject>),
    /// Project-defined explanations.
    Custom(SubjectRegister<CustomSubject>),
}

impl Explanations {
    /// The map opening shared by every subject, if this home exists.
    pub fn opening(&self) -> Option<&Opening> {
        match self {
            Self::Design(register) => register.opening(),
            Self::Grounding(register) => register.opening(),
            Self::Custom(register) => register.opening(),
        }
    }
}

mod read;

#[cfg(test)]
mod tests;
