//! The areas and subjects of a register in the order of its maps. `show`, `partition` and the
//! selection by tag all read them here.

use crate::model::table::{
    Area, AreaContents, CustomAnnotation, DesignHeading, DesignTag, Entities, Explanations,
    GroundingAnnotation, HeadingMeaning, Landmark, Opening, Passage, Site, Subject,
    SubjectRegister,
};
use std::rc::Rc;

/// An area or a subject.
pub(crate) struct Row<'a> {
    /// The path of an area, or the identifier of a subject.
    pub id: &'a str,
    pub title: &'a str,
    pub site: &'a Site,
    /// Introductions from the widest to the narrowest. An area's own is not among them, since the
    /// outline takes their number for its depth. Rows share the `Rc` of a common one, as
    /// `partition::collection` requires.
    pub context: Vec<Rc<str>>,
    /// The text of a subject. `None` for an area, so that nobody is assigned an introduction.
    pub body: Option<&'a str>,
    /// The last line of a subject.
    pub last: Option<u32>,
    /// The path of the area, or of the one that holds the subject.
    pub area: &'a str,
    /// The headings inside a subject, which can tell a reader whether to open it.
    pub landmarks: Vec<Heading<'a>>,
}

/// A heading inside a subject, from any kind of register.
#[derive(Clone)]
pub(crate) struct Heading<'a> {
    pub title: &'a str,
    pub site: &'a Site,
    last: u32,
    level: u8,
    /// The tag that `show --tag` can select.
    pub tag: Option<DesignTag>,
    /// The marker to print. `tag:applicability` stands here and never in `tag`.
    marker: Option<String>,
}

impl Heading<'_> {
    /// Whether `line` is in the section, its subsections included.
    pub(crate) fn contains(&self, line: u32) -> bool {
        (self.site.line..=self.last).contains(&line)
    }
}

impl<'a> From<&'a DesignHeading> for Heading<'a> {
    fn from(h: &'a DesignHeading) -> Self {
        let (tag, marker) = match &h.meaning {
            HeadingMeaning::Ordinary => (None, None),
            HeadingMeaning::Tagged(tag) => (Some(*tag), Some(h.meaning.to_string())),
            HeadingMeaning::Declaration(_) => (None, Some(h.meaning.to_string())),
        };
        Self {
            title: &h.title,
            site: &h.site,
            last: h.last,
            level: h.level,
            tag,
            marker,
        }
    }
}

impl<'a> From<&'a Landmark<GroundingAnnotation>> for Heading<'a> {
    fn from(h: &'a Landmark<GroundingAnnotation>) -> Self {
        let marker = match h.annotation {
            GroundingAnnotation::Ordinary => None,
            GroundingAnnotation::Applicability => Some("tag:applicability".into()),
        };
        Self::landmark(h, None, marker)
    }
}

impl<'a> From<&'a Landmark<CustomAnnotation>> for Heading<'a> {
    fn from(h: &'a Landmark<CustomAnnotation>) -> Self {
        let tag = match h.annotation {
            CustomAnnotation::Ordinary => None,
            CustomAnnotation::Warning => Some(DesignTag::Warning),
        };
        Self::landmark(h, tag, tag.map(|t| format!("tag:{}", t.name())))
    }
}

impl<'a> Heading<'a> {
    fn landmark<A>(h: &'a Landmark<A>, tag: Option<DesignTag>, marker: Option<String>) -> Self {
        Self {
            title: &h.title,
            site: &h.site,
            last: h.last,
            level: h.level,
            tag,
            marker,
        }
    }
}

/// One line of an outline, for a heading in the subject printed at `depth`.
pub(crate) fn heading_line(heading: &Heading<'_>, depth: usize) -> String {
    // Headings inside a subject start at level three and go one step further in than it.
    let indent = "  ".repeat(depth + usize::from(heading.level.saturating_sub(2)));
    let mark = heading
        .marker
        .as_ref()
        .map_or(String::new(), |marker| format!(" `{marker}`"));
    format!("{indent}- {}{mark} — {}", heading.title, heading.site)
}

/// Nothing if the anchor has no subject register of this name.
///
/// # Errors
///
/// Names the repairs that the register needs before it can be read.
pub(crate) fn rows<'a>(
    entities: &'a Entities,
    anchor: &str,
    name: &str,
) -> Result<Vec<Row<'a>>, String> {
    let Some(inspection) = entities.subjects(anchor, name) else {
        return Ok(Vec::new());
    };
    let register = inspection.register.as_ref().map_err(|problems| {
        let repairs = problems
            .iter()
            .map(|p| format!("{} {}", p.site, p.reason))
            .collect::<Vec<_>>()
            .join("\n");
        format!("Repair {name} under {anchor} before reading subjects.\n{repairs}")
    })?;
    Ok(match register {
        Explanations::Design(reg) => collect(reg),
        Explanations::Grounding(reg) => collect(reg),
        Explanations::Custom(reg) => collect(reg),
    })
}

fn context(opening: &Opening) -> Rc<str> {
    format!(
        "# {}  ({})\n\n{}",
        opening.title, opening.site, opening.introduction
    )
    .trim_end()
    .into()
}

/// An introduction of a heading register, in the form that `context` gives to one of an area.
pub(crate) fn passage(passage: &Passage) -> Rc<str> {
    match &passage.heading {
        Some((level, title)) => format!(
            "{} {title}  ({})\n\n{}",
            "#".repeat(usize::from(*level)),
            passage.site,
            passage.text
        ),
        None => format!("({})\n\n{}", passage.site, passage.text),
    }
    .trim_end()
    .into()
}

fn collect<'a, H>(register: &'a SubjectRegister<Subject<H>>) -> Vec<Row<'a>>
where
    Heading<'a>: From<&'a H>,
{
    let mut rows = vec![];
    let mut inherited = register.opening().map(context).into_iter().collect();
    visit(register.areas(), &mut inherited, &mut rows);
    rows
}

fn visit<'a, H>(
    areas: &'a [Area<Subject<H>>],
    inherited: &mut Vec<Rc<str>>,
    rows: &mut Vec<Row<'a>>,
) where
    Heading<'a>: From<&'a H>,
{
    for area in areas {
        rows.push(Row {
            id: area.path(),
            title: &area.opening().title,
            site: &area.opening().site,
            context: inherited.clone(),
            body: None,
            last: None,
            area: area.path(),
            landmarks: vec![],
        });
        inherited.push(context(area.opening()));
        match area.contents() {
            AreaContents::Subareas(children) => visit(children, inherited, rows),
            AreaContents::Subjects(items) => rows.extend(items.iter().map(|subject| Row {
                id: &subject.id,
                title: &subject.title,
                site: &subject.site,
                context: inherited.clone(),
                body: Some(&subject.body),
                last: Some(subject.last),
                area: area.path(),
                landmarks: subject.headings.iter().map(Heading::from).collect(),
            })),
        }
        inherited.pop();
    }
}
