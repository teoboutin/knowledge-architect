//! Share the same authored order and inherited context between lookup
//! and assignments. A new assignment must be readable on its own.

use crate::model::table::{
    Area, AreaContents, DesignHeading, Entities, Explanations, HeadingMeaning, Opening, Site,
    Subject, SubjectRegister,
};
use std::rc::Rc;

pub(crate) struct Row<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub site: &'a Site,
    pub context: Vec<Rc<str>>,
    /// Areas introduce their children. Only subjects supply an assignment body.
    pub body: Option<&'a str>,
    pub last: Option<u32>,
    pub area: &'a str,
    /// Internal headings that help a reader choose a design subject.
    pub landmarks: Vec<&'a DesignHeading>,
}

/// One line of an outline, indented under the subject at `depth`.
pub(crate) fn heading_line(heading: &DesignHeading, depth: usize) -> String {
    // Subjects are level two, so their immediate headings sit one step in.
    let indent = "  ".repeat(depth + usize::from(heading.level.saturating_sub(2)));
    let mark = match &heading.meaning {
        HeadingMeaning::Ordinary => String::new(),
        meaning => format!(" `{meaning}`"),
    };
    format!("{indent}- {}{mark} — {}", heading.title, heading.site)
}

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
        Explanations::Design(reg) => collect(reg, |heading| Some(heading)),
        Explanations::Grounding(reg) => collect(reg, |_| None),
        Explanations::Custom(reg) => collect(reg, |_| None),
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

fn collect<H>(
    register: &SubjectRegister<Subject<H>>,
    landmark: fn(&H) -> Option<&DesignHeading>,
) -> Vec<Row<'_>> {
    let mut rows = vec![];
    let mut inherited = register.opening().map(context).into_iter().collect();
    visit(register.areas(), landmark, &mut inherited, &mut rows);
    rows
}

fn visit<'a, H>(
    areas: &'a [Area<Subject<H>>],
    landmark: fn(&H) -> Option<&DesignHeading>,
    inherited: &mut Vec<Rc<str>>,
    rows: &mut Vec<Row<'a>>,
) {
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
            AreaContents::Subareas(children) => visit(children, landmark, inherited, rows),
            AreaContents::Subjects(items) => rows.extend(items.iter().map(|subject| Row {
                id: &subject.id,
                title: &subject.title,
                site: &subject.site,
                context: inherited.clone(),
                body: Some(&subject.body),
                last: Some(subject.last),
                area: area.path(),
                landmarks: subject.headings.iter().filter_map(landmark).collect(),
            })),
        }
        inherited.pop();
    }
}
