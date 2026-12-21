//! Share the same authored order and inherited context between lookup
//! and assignments. A new assignment must be readable on its own.

use crate::model::table::{
    Area, AreaContents, Entities, Explanations, Opening, Site, Subject, SubjectRegister,
};
use std::rc::Rc;

pub(crate) struct Row<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub site: &'a Site,
    pub context: Vec<Rc<str>>,
    /// Areas introduce their children. Only subjects supply an assignment body.
    pub body: Option<&'a str>,
    pub area: &'a str,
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

fn collect<H>(register: &SubjectRegister<Subject<H>>) -> Vec<Row<'_>> {
    let mut rows = vec![];
    let mut inherited = register.opening().map(context).into_iter().collect();
    visit(register.areas(), &mut inherited, &mut rows);
    rows
}

fn visit<'a, H>(
    areas: &'a [Area<Subject<H>>],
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
            area: area.path(),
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
                area: area.path(),
            })),
        }
        inherited.pop();
    }
}
