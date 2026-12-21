//! Share the same authored order and inherited context between lookup
//! and assignments. A new assignment must be readable on its own.

use crate::model::table::{
    spelled, Area, AreaContents, DesignHeading, DesignTag, Entities, Explanations,
    GroundingAnnotation, GroundingSubject, Opening, Site, Subject, SubjectRegister,
};
use std::rc::Rc;

pub(crate) struct Row<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub site: &'a Site,
    pub context: Vec<Rc<str>>,
    /// Areas introduce their children. Only subjects supply an assignment body.
    pub body: Option<&'a str>,
    last: Option<u32>,
    pub area: &'a str,
    /// Internal headings that help a reader choose a design subject.
    pub landmarks: Vec<OutlineHeading<'a>>,
}

/// A part of a subject worth recognising before opening the whole account.
pub(crate) struct OutlineHeading<'a> {
    pub title: &'a str,
    pub site: &'a Site,
    pub level: u8,
    /// Annotations as authored. A nested heading inherits none.
    pub marks: Vec<String>,
}

fn design_landmark(heading: &DesignHeading) -> Option<OutlineHeading<'_>> {
    let declaration = heading
        .declaration
        .iter()
        .map(|d| format!("{}:{}", d.kind.name(), d.id));
    let tags = heading.tags.iter().map(|tag| {
        let name = match tag {
            DesignTag::Warning => "warning",
            DesignTag::Alternative => "alternative",
            DesignTag::Unknown(name) => name,
        };
        format!("tag:{name}")
    });
    Some(OutlineHeading {
        title: &heading.title,
        site: &heading.site,
        level: heading.level,
        marks: declaration.chain(tags).collect(),
    })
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
        Explanations::Design(reg) => collect(reg, design_landmark),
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
    landmark: fn(&H) -> Option<OutlineHeading<'_>>,
) -> Vec<Row<'_>> {
    let mut rows = vec![];
    let mut inherited = register.opening().map(context).into_iter().collect();
    visit(register.areas(), landmark, &mut inherited, &mut rows);
    rows
}

fn visit<'a, H>(
    areas: &'a [Area<Subject<H>>],
    landmark: fn(&H) -> Option<OutlineHeading<'_>>,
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

/// Keep source identity even for a declaration nested inside another
/// subject. Only explicit, direct premises travel with the explanation.
/// See `design@knowledge@direct-reliance`.
#[derive(Clone, Debug)]
pub(crate) struct GroundingUse {
    source: String,
    target: String,
    title: Option<String>,
    conditions: Vec<String>,
}

fn find<'a>(areas: &'a [Area<GroundingSubject>], id: &str) -> Option<&'a GroundingSubject> {
    areas.iter().find_map(|area| match area.contents() {
        AreaContents::Subareas(children) => find(children, id),
        AreaContents::Subjects(subjects) => subjects.iter().find(|s| s.id == id),
    })
}

pub(crate) fn grounding(
    entities: &Entities,
    anchor: &str,
    register: &str,
    row: &Row<'_>,
) -> Vec<GroundingUse> {
    let Some(last) = row.last else { return vec![] };
    premises(entities, anchor, register, |claim| {
        claim.site.file == row.site.file && (row.site.line..=last).contains(&claim.site.line)
    })
}

/// A declaration selected by itself inherits only its own premises.
pub(crate) fn declaration_grounding(
    entities: &Entities,
    component: &str,
    kind: &str,
    id: &str,
) -> Vec<GroundingUse> {
    premises(entities, component, "design", |claim| {
        claim.source.0.name() == kind && claim.source.2 == id
    })
}

fn premises(
    entities: &Entities,
    anchor: &str,
    register: &str,
    selected: impl Fn(&crate::model::table::DirectReliance) -> bool,
) -> Vec<GroundingUse> {
    let Some(inspection) = entities.subjects(anchor, register) else {
        return vec![];
    };
    inspection
        .dependencies
        .items
        .iter()
        .filter(|claim| claim.target.0.name() == "grounding" && selected(claim))
        .map(|claim| {
            let (kind, owner, id) = &claim.source;
            let source = spelled(kind.name(), owner, id);
            let (_, component, finding) = &claim.target;
            let target = spelled("grounding", component, finding);
            let subject = entities
                .subjects(component, "grounding")
                .and_then(|i| i.register.as_ref().ok())
                .and_then(|r| match r {
                    Explanations::Grounding(g) => find(g.areas(), finding),
                    _ => None,
                });
            GroundingUse {
                source,
                target,
                title: subject.map(|s| s.title.clone()),
                conditions: subject
                    .into_iter()
                    .flat_map(|s| &s.headings)
                    .filter(|h| h.annotation == GroundingAnnotation::Applicability)
                    .map(|h| h.title.clone())
                    .collect(),
            }
        })
        .collect()
}

pub(crate) fn append_grounding<'a>(
    text: &mut String,
    uses: impl Iterator<Item = &'a GroundingUse>,
) {
    let mut groups = std::collections::BTreeMap::new();
    for usage in uses {
        let (_, sources) = groups
            .entry(&usage.target)
            .or_insert_with(|| (usage, Vec::new()));
        sources.push(format!("`{}`", usage.source));
    }
    if groups.is_empty() {
        return;
    }
    text.push_str("\n\nDirect grounding premises\n");
    for (target, (usage, sources)) in groups {
        let title = usage
            .title
            .as_deref()
            .unwrap_or("Unavailable. Check the citation and the target register.");
        text.push_str(&format!(
            "\n- {title} — `{target}`\n  Used by {}\n",
            sources.join(", ")
        ));
        for condition in &usage.conditions {
            text.push_str(&format!("  - Applicability — {condition}\n"));
        }
    }
}
