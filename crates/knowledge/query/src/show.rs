//! `show`: an entry with the text that governs it and what cites it, the outline of a register, or
//! the headings that carry a tag.

use std::path::Path;
use std::process::ExitCode;

use crate::model::declared::{Register, Shape};
use crate::model::slashed;
use crate::model::table::{
    spelled, Anchors, Candidate, DeclarationKind, DesignTag, Entities, Foundations, Kind,
    RegisterInventory, EVERY_ANCHOR,
};
use crate::output::outln;
use crate::partition::{collection, Item};
use crate::tagged::{self, Scope};
use crate::Manifest;

/// What to print for a reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShowView {
    /// An entry whole, or the outline of a register.
    Whole,
    /// An issue up to its supplement, and anything else whole.
    WithoutSupplement,
    /// The headings that carry a tag in a register of subjects or an area.
    Tagged {
        /// The tag to look for.
        tag: DesignTag,
        /// Also print each subject with a match, whole.
        bodies: bool,
    },
}

/// Print what a reference names, then every passage that cites it.
///
/// An entry comes after the introductions that apply to it, and a subject brings the known limits
/// of its premises. A register gives the titles of its entries in reading order. With `*` for the
/// anchor, a register gives the number of entries of each component, and a path the components that
/// have it. In place of a reference, `principles` or `assumptions` gives all of them without the
/// citations.
///
/// Run `check` first. Over a broken record an answer can be incomplete and not say so. See
/// `design@query@reverse-lookup`.
///
/// [`ShowView::WithoutSupplement`] stops an issue at its `## Supplement`. One line then gives the
/// number of words left out, the references they hold and the command that prints everything. An
/// issue opened by its path is printed whole.
///
/// [`ShowView::Tagged`] lists headings and no citations. It takes `register@<component>@design`,
/// `register@*@design` or `design-area@<component>@<path>`. A subject register that the project
/// declares can be named in the same ways, for `tag:warning` alone.
///
/// Exits 1 if a well-formed reference names nothing, or if no heading carries the tag. A malformed
/// reference is an error, so that a caller can tell a typing mistake from an entry that is gone.
/// See `design@cli@exit-code-ladder`.
///
/// # Errors
///
/// `klarch` prints the message and exits 2.
///
/// - The project cannot be read.
/// - `reference` is malformed or is no reference.
/// - The entry's subject register, or one asked for by itself, needs repair. A selection by tag needs
///   every register it covers to be sound. A principle or an assumption needs this of every subject
///   register, and no two declarations with one name.
/// - The headings of what was named cannot carry the tag.
///
/// # Panics
///
/// If the resolver accepts a reference to a register that the manifest does not declare. That would
/// be a defect of the resolver.
pub fn show(
    manifest: &Manifest,
    reference: &str,
    view: ShowView,
    checker: &[&Path],
) -> Result<ExitCode, String> {
    let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    let anchors = Anchors::of(manifest, model.listing());
    let reference = reference.trim_matches('`');
    if let Some(collection) = DeclarationKind::ALL
        .into_iter()
        .find(|k| k.selector() == reference)
    {
        if let ShowView::Tagged { tag, .. } = view {
            return Err(unsupported_selection(reference, tag));
        }
        let entities = Entities::build(&model, &anchors);
        let readings = Foundations::read(&anchors, &entities)?;
        outln!(
            "{}",
            readings
                .render(collection, None)
                .expect("a collection always has a reading")
                .trim_end()
        );
        return Ok(ExitCode::SUCCESS);
    }
    let (kind, anchor, id) = match crate::model::table::candidate(reference, &anchors) {
        Candidate::Reference { kind, anchor, id } => (kind, anchor, id),
        // The owner stands where the anchor does, as in the keys of `Entities`.
        Candidate::Harness { kind, owner, id } => (kind, owner, id),
        Candidate::Malformed { why, .. } => {
            return Err(format!("{reference} is malformed: {why}"));
        }
        Candidate::AnchorInKindPosition { head } => {
            return Err(format!(
                "{reference} opens with {head}, an anchor, where the kind goes: write \
                 <kind>@<anchor>@<id>, one of {}",
                anchors.kinds_listed()
            ));
        }
        Candidate::NotOne => {
            return Err(format!(
                "{reference} is not a reference: write <kind>@<anchor>@<id>, the kind one of {}",
                anchors.kinds_listed()
            ));
        }
    };

    let entities = Entities::build(&model, &anchors);
    if let ShowView::Tagged { tag, bodies } = view {
        return show_tagged(
            &anchors,
            &entities,
            (&kind, anchor, id),
            reference,
            tag,
            bodies,
        );
    }
    let key = (kind.clone(), anchor.to_owned(), id.to_owned());
    let index = crate::reverse::ReverseIndex::build(&model, &anchors, &entities);
    let mut found = false;
    if let Some(declaration) = DeclarationKind::named(kind.name()) {
        let readings = index.foundations().map_err(|_| {
            let incoming = index.lookup(&key);
            format!(
                "Cannot read {reference}. {}",
                crate::reverse::render(&incoming)
            )
        })?;
        if let Some(mut reading) = readings.passage(declaration, id) {
            if let Some(site) = entities.sites(&kind, anchor, id).first() {
                let owner = anchors.owning(&site.file);
                let uses = crate::premises::of_declaration(&entities, &owner.name, kind.name(), id);
                crate::premises::append(&mut reading, uses.iter());
            }
            outln!("{}", reading.trim_end());
            found = true;
        }
    } else if kind.is_harness() {
        // Print a skill or an agent whole, and a section up to the next heading of its level or
        // above. The file can be an installed copy, which the walk leaves out.
        if let Some(site) = entities.sites(&kind, anchor, id).first() {
            let doc = model
                .documents()
                .iter()
                .chain(model.installed())
                .find(|d| d.rel == site.file);
            if let Some(doc) = doc {
                let body = if kind.is_named() && anchor.is_empty() {
                    doc.text.trim_end().to_string()
                } else {
                    section_text(doc, site.line)
                };
                outln!("{reference}  {site}");
                outln!();
                outln!("{body}");
                found = true;
            }
        }
    } else if kind.takes_a_path() {
        // A directory and a file outside the walk exist too. They resolve, with no text to print.
        if anchor == EVERY_ANCHOR {
            return show_every_copy(
                manifest,
                &model,
                &anchors,
                (&kind, id),
                reference,
                &index.lookup(&key),
            );
        }
        let Some(a) = anchors.by_name(anchor) else {
            outln!(
                "no anchor is named {anchor}; the anchors are {}",
                anchors.listed()
            );
            return Ok(ExitCode::FAILURE);
        };
        let rel = a.path.join(id.trim_end_matches('/'));
        let present = || -> Result<bool, String> {
            Ok(model.documents().iter().any(|d| d.rel == rel)
                || crate::model::listing::survey(manifest, &model)
                    .map_err(|e| e.to_string())?
                    .present
                    .contains(&rel))
        };
        if kind.is_planned() {
            // A planned path resolves while it is absent. The passages that cite it are worth
            // listing, since they have to change once the file exists. The listing holds no ignored
            // file, so an ignored target also counts as absent. See
            // `design@model@planned-path-form`.
            if let Err(cause) = crate::model::resolve::planned_target(anchor, id, &anchors) {
                let (what, action) = cause.texts(reference);
                outln!("{reference} resolves to nothing: {what}");
                outln!("  → {action}");
                return Ok(ExitCode::FAILURE);
            }
            outln!("{reference}  {}", slashed(&rel));
            outln!();
            if present()? {
                outln!("(the target now exists; each citation converts to the path form)");
            } else {
                outln!("(planned; the tree's listing does not hold the target)");
            }
            found = true;
        } else if let Some(doc) = model.documents().iter().find(|d| d.rel == rel) {
            outln!("{reference}  {}", slashed(&doc.rel));
            outln!();
            outln!("{}", doc.text.trim_end());
            found = true;
        } else {
            let survey =
                crate::model::listing::survey(manifest, &model).map_err(|e| e.to_string())?;
            if survey.present.contains(&rel) {
                outln!("{reference}  {}", slashed(&rel));
                outln!();
                outln!("(outside the walk; nothing to print)");
                found = true;
            }
        }
    } else if kind.is_register() {
        // Refuse what `check` refuses, with the same explanation.
        if let Err(cause) = crate::model::resolve::register(anchor, id, &anchors) {
            let (what, action) = cause.texts(reference);
            outln!("{reference} resolves to nothing: {what}");
            outln!("  → {action}");
            return Ok(ExitCode::FAILURE);
        }
        let register = anchors
            .registers()
            .by_name(id)
            .expect("the check resolved the register");
        // The listing holds files only, so a directory exists if a file is listed under it.
        let listed = |p: &Path| model.listing().iter().any(|l| l == p);
        let holds_dir = |p: &Path| model.listing().iter().any(|l| l.starts_with(p) && l != p);
        let homes: Vec<&crate::model::table::Anchor> = anchors
            .all()
            .iter()
            .filter(|a| {
                if anchor == crate::model::table::EVERY_ANCHOR {
                    a.is_component
                } else {
                    a.name == anchor
                }
            })
            .collect();
        outln!("{reference}  the {id} register, shape {:?}", register.shape);
        outln!();
        let subjects =
            (register.shape == crate::model::declared::Shape::Subject).then_some(&entities);
        for a in homes {
            let home = a.home_of(register);
            let file = home.file.clone();
            // The compiler does not ask here for a new `Shape`. `anchors` decides the same thing
            // and calls an absent design directory missing, where this prints its path. See
            // `issue@query@show-answers-otherwise-than-the-check-on-some-references`.
            let held = if register.shape == crate::model::declared::Shape::Heading && listed(&file)
            {
                slashed(&file)
            } else if holds_dir(&home.dir)
                || (matches!(
                    register.shape,
                    crate::model::declared::Shape::Subject
                        | crate::model::declared::Shape::File
                        | crate::model::declared::Shape::Document
                ) && !listed(&home.dir))
            {
                format!("{}/", slashed(&home.dir))
            } else {
                "(the tree holds neither shape)".to_string()
            };
            let summary = |count: usize, unreadable: &[std::path::PathBuf]| {
                let noun = if count == 1 { "entry" } else { "entries" };
                outln!("{}: {held}  ({count} {noun})", a.name);
                for file in unreadable {
                    outln!("  Incomplete listing. Cannot read {}", slashed(file));
                }
            };
            if let Some(entities) = subjects {
                let rows = match crate::subjects::rows(entities, &a.name, id) {
                    Ok(rows) => rows,
                    Err(problem) if anchor == EVERY_ANCHOR => {
                        outln!("{}: {held}  (incomplete listing)\n{problem}", a.name);
                        continue;
                    }
                    Err(problem) => return Err(problem),
                };
                summary(rows.iter().filter(|r| r.body.is_some()).count(), &[]);
                if anchor != EVERY_ANCHOR {
                    if let Some(opening) = entities
                        .subjects(&a.name, id)
                        .and_then(|i| i.register.as_ref().ok())
                        .and_then(crate::model::table::Explanations::opening)
                    {
                        outln!("{} — {}", opening.title, opening.site);
                        if !opening.introduction.is_empty() {
                            outln!("{}", opening.introduction);
                        }
                    }
                    for line in outline(&rows, id, &a.name) {
                        outln!("{line}");
                    }
                }
                continue;
            }
            let inventory = RegisterInventory::read(&model, &anchors, a, register);
            summary(inventory.entries.len(), &inventory.unreadable);
            if anchor != EVERY_ANCHOR {
                // With the introductions between them, the titles could pass for the register
                // itself.
                if !inventory.entries.is_empty()
                    && register.shape == crate::model::declared::Shape::Heading
                {
                    outln!("Entries are listed by title. Read {held} for their text.");
                }
                print_entries(&inventory, id, &a.name);
            }
        }
        found = true;
    } else {
        // Every other kind is taken for an entry or an area of a register. A new kind that is
        // neither resolves to nothing unless it gets a branch above.
        let register = anchors
            .registers()
            .area_register(kind.name())
            .map_or(kind.name(), |r| r.name.as_str());
        let rows = crate::subjects::rows(&entities, anchor, register)?;
        if let Some(record) = crate::model::table::records(&model, &anchors, &entities, &kind)
            .into_iter()
            .find(|r| r.anchor == anchor && r.id == id)
        {
            let body = if view == ShowView::WithoutSupplement {
                body_without_supplement(reference, &record, manifest.command())
            } else {
                record.body.trim_end().to_string()
            };
            let body = if let Some(row) = rows.iter().find(|r| r.site == &record.site) {
                let mut parts: Vec<_> = row.context.iter().map(|s| s.as_ref()).collect();
                parts.push(&body);
                let mut text = parts.join("\n\n");
                // A leaf area is printed with its subjects whole, so their premises come with it.
                let uses: Vec<_> = rows
                    .iter()
                    .filter(|r| r.site == row.site || (row.body.is_none() && r.area == row.id))
                    .flat_map(|r| crate::premises::of_subject(&entities, anchor, register, r))
                    .collect();
                crate::premises::append(&mut text, uses.iter());
                text
            } else if let Some(home) = anchors
                .registers()
                .by_name(register)
                .filter(|r| r.shape == crate::model::declared::Shape::Heading)
                .zip(anchors.by_name(anchor))
                .map(|(r, a)| RegisterInventory::read(&model, &anchors, a, r))
            {
                let mut parts: Vec<_> = home
                    .context_of(&record.site)
                    .into_iter()
                    .map(crate::subjects::passage)
                    .collect();
                parts.push(body.into());
                parts.join("\n\n")
            } else {
                body
            };
            outln!("{}", entry_text(reference, &record.site, &body));
            found = true;
        }
    }
    if !found {
        outln!("{reference} resolves to nothing");
        return Ok(ExitCode::FAILURE);
    }

    let incoming = index.lookup(&key);
    outln!("\n{}", crate::reverse::render(&incoming));
    Ok(ExitCode::SUCCESS)
}

/// List the components that have a path, each by the citation that opens its copy, and the passages
/// that cite the path through `*`. See `design@query@show-a-path-of-every-component`.
fn show_every_copy(
    manifest: &Manifest,
    model: &crate::Model,
    anchors: &Anchors,
    (kind, id): (&Kind, &str),
    reference: &str,
    incoming: &crate::reverse::ReverseLookup<'_>,
) -> Result<ExitCode, String> {
    let survey = crate::model::listing::survey(manifest, model).map_err(|e| e.to_string())?;
    let resolved = if kind.is_planned() {
        crate::model::resolve::planned_target(EVERY_ANCHOR, id, anchors).map(|_| ())
    } else {
        // The listing holds no ignored file, so none has to be passed over.
        let tree = crate::model::foundation::TreeInputs {
            present: &survey.present,
            directories: &survey.directories,
            outside: &survey.outside,
            ignored: &std::collections::HashSet::new(),
            tracked_and_ignored: &[],
            refused: &survey.refused,
            links: &survey.links,
        };
        crate::model::resolve::path(Path::new(""), EVERY_ANCHOR, id, anchors, &tree).map(|_| ())
    };
    if let Err(cause) = resolved {
        let (what, action) = cause.texts(reference);
        outln!("{reference} resolves to nothing: {what}");
        outln!("  → {action}");
        return Ok(ExitCode::FAILURE);
    }
    let copies: Vec<_> = anchors
        .all()
        .iter()
        .filter(|a| a.is_component && crate::reverse::is_own_copy(anchors, a, id))
        .map(|a| (a, a.path.join(id.trim_end_matches('/'))))
        .filter(|(_, rel)| {
            survey.present.contains(rel) && survey.directories.contains(rel) == id.ends_with('/')
        })
        .collect();
    let noun = if copies.len() == 1 {
        "component has"
    } else {
        "components have"
    };
    outln!("{reference}  {} {noun} it", copies.len());
    outln!();
    for (component, rel) in &copies {
        outln!(
            "- {} — {}",
            spelled(kind.name(), &component.name, id),
            slashed(rel)
        );
    }
    outln!("\n{}", crate::reverse::render(incoming));
    Ok(ExitCode::SUCCESS)
}

fn unsupported_selection(reference: &str, tag: DesignTag) -> String {
    let elsewhere = match tag {
        DesignTag::Warning => {
            ". A register your project declares with the subject shape can carry it too"
        }
        DesignTag::ImplementationGap => "",
    };
    format!(
        "{reference} names no register or area whose headings can carry tag:{}. Use \
         register@<component>@design, register@*@design or \
         design-area@<component>@<path>{elsewhere}",
        tag.name()
    )
}

/// Whether a heading of this register can carry the tag. Keep this in step with
/// `GroundingAnnotation` and `CustomAnnotation` in the model, since the compiler does not ask here
/// for a new tag. A register not named here counts as one that the project declares.
fn can_carry(register: &Register, tag: DesignTag) -> bool {
    register.shape == Shape::Subject
        && match register.name.as_str() {
            "design" => true,
            "grounding" => false,
            _ => tag == DesignTag::Warning,
        }
}

/// The answer to [`ShowView::Tagged`].
fn show_tagged(
    anchors: &Anchors,
    entities: &Entities,
    (kind, anchor, id): (&Kind, &str, &str),
    reference: &str,
    tag: DesignTag,
    bodies: bool,
) -> Result<ExitCode, String> {
    let registers = anchors.registers();
    let (register, area) = if kind.is_register() {
        (registers.by_name(id), None)
    } else {
        (registers.area_register(kind.name()), Some(id))
    };
    let Some(register) = register.filter(|r| can_carry(r, tag)) else {
        return Err(unsupported_selection(reference, tag));
    };
    if area.is_none() {
        if let Err(cause) = crate::model::resolve::register(anchor, id, anchors) {
            let (what, action) = cause.texts(reference);
            outln!("{reference} resolves to nothing: {what}");
            outln!("  → {action}");
            return Ok(ExitCode::FAILURE);
        }
    }
    let scope = Scope {
        register: &register.name,
        anchors: anchors
            .all()
            .iter()
            .filter(|a| (anchor == EVERY_ANCHOR && a.is_component) || a.name == anchor)
            .map(|a| a.name.as_str())
            .collect(),
        area,
    };
    let Some(selection) = tagged::select(entities, &scope, tag)? else {
        outln!("{reference} resolves to nothing");
        return Ok(ExitCode::FAILURE);
    };
    outln!(
        "{}",
        tagged::render(&selection, scope.register, reference, tag).trim_end()
    );
    if selection.subjects.is_empty() {
        return Ok(ExitCode::FAILURE);
    }
    if bodies {
        let items: Vec<_> = selection
            .subjects
            .into_iter()
            .filter_map(|s| Item::subject(entities, s.anchor, scope.register, s.row))
            .collect();
        outln!("\n{}", collection(&items).trim_end());
    }
    Ok(ExitCode::SUCCESS)
}

/// The areas and subjects of a register, areas without a subject included. The headings under a
/// subject can reveal what its title does not say.
fn outline(rows: &[crate::subjects::Row<'_>], register: &str, anchor: &str) -> Vec<String> {
    let area_kind = format!("{register}-area");
    let mut lines = Vec::new();
    for row in rows {
        let kind = if row.body.is_some() {
            register
        } else {
            &area_kind
        };
        let depth = row.context.len();
        lines.push(format!(
            "{}- {} — `{}` — {}",
            "  ".repeat(depth),
            row.title,
            spelled(kind, anchor, row.id),
            row.site
        ));
        for heading in &row.landmarks {
            lines.push(crate::subjects::heading_line(heading, depth));
        }
    }
    lines
}

/// The titles of a register, with its introductions between them. Each row gives its location,
/// since two entries can claim one identifier.
fn print_entries(inventory: &RegisterInventory, kind: &str, anchor: &str) {
    let mut passages = inventory.passages.iter().peekable();
    let introduce = |passage| outln!("\n{}", crate::subjects::passage(passage));
    for (position, entry) in inventory.entries.iter().enumerate() {
        let mut introduced = false;
        while let Some(passage) = passages.next_if(|p| p.position <= position) {
            introduce(passage);
            introduced = true;
        }
        if introduced {
            outln!();
        }
        let reference = entry.id.as_deref().map_or_else(
            || "[missing slug]".to_string(),
            |id| spelled(kind, anchor, id),
        );
        let title = entry.title.as_deref().unwrap_or("[missing title]");
        outln!("- {title} — {reference} — {}", entry.site);
        let mut fields = Vec::new();
        if let Some(group) = &entry.group {
            fields.push(format!("group {group:?}"));
        }
        for key in &inventory.columns {
            fields.push(match entry.metadata.get(key) {
                Some(value) => format!("{key}={value:?}"),
                None => format!("{key}=[missing]"),
            });
        }
        if !fields.is_empty() {
            outln!("  {}", fields.join("  "));
        }
    }
    passages.for_each(introduce);
}

fn entry_text(reference: &str, site: &crate::model::table::Site, body: &str) -> String {
    format!("{reference}  {site}\n\n{body}")
}

/// An issue up to its supplement with a line in its place, or any other entry whole. See
/// `design@query@show-prints-whole-unless-asked-without-supplement`.
pub(crate) fn body_without_supplement(
    reference: &str,
    record: &crate::model::table::Record,
    command: &str,
) -> String {
    match supplement_line(reference, record, command) {
        Some(line) => format!("{}\n\n{line}", record.before_supplement()),
        None => record.body.trim_end().to_string(),
    }
}

/// What stands for the supplement of an issue, or `None` if it has none. It lists every reference
/// in the omitted text, since one of them can be the reason to read it. The heading does not count
/// among the words.
pub(crate) fn supplement_line(
    reference: &str,
    record: &crate::model::table::Record,
    command: &str,
) -> Option<String> {
    let supplement = record.supplement.as_ref()?;
    let words = record
        .supplement_text()
        .split_once('\n')
        .map_or(0, |(_, below)| below.split_whitespace().count());
    let cites = if supplement.references.is_empty() {
        String::new()
    } else {
        let listed: Vec<String> = supplement
            .references
            .iter()
            .map(|r| format!("`{r}`"))
            .collect();
        format!(", citing {}", listed.join(", "))
    };
    Some(format!(
        "(`## {}` omitted: {words} words{cites}; `{command} show {reference}` prints the entry \
         whole)",
        crate::model::table::SUPPLEMENT_SECTION
    ))
}

/// The original Markdown of the section that starts at `line`.
fn section_text(doc: &crate::model::Document, line: u32) -> String {
    let Some(scope) = doc.parsed.scope_at(line) else {
        return String::new();
    };
    doc.text
        .lines()
        .skip(line.saturating_sub(1) as usize)
        .take((scope.last - line + 1) as usize)
        .collect::<Vec<_>>()
        .join("\n")
        .trim_end()
        .to_string()
}

#[cfg(test)]
mod tests {
    #[test]
    fn design_outline_follows_the_maps_and_exposes_marked_headings() {
        use super::*;
        let manifest = Manifest::parse(
            Path::new("/nowhere"),
            r#"
[project]
handbook = 'v1'
name = "sample"
checker-version = "fixture"
components = []
[walk]
skip-dirs = []
skip-files = []
"#,
        )
        .unwrap();
        let model = crate::Model::from_documents(vec![
            (
                "docs/design/README.md".into(),
                "# Order\n- `design-area@sample@z`\n- `design-area@sample@a`".into(),
            ),
            (
                "docs/design/a/README.md".into(),
                "# A\n- `design-area@sample@a/leaf`".into(),
            ),
            (
                "docs/design/a/leaf.md".into(),
                "# Leaf\n## Choice `subject:some-choice`\n### Lost readings `tag:warning`\n#### Another format `tag:implementation-gap`\n### Ask first `principle:ask-first`\n### Plain".into(),
            ),
            ("docs/design/z.md".into(), "# Overview\nIntro".into()),
        ]);
        let anchors = Anchors::of(&manifest, model.listing());
        let entities = Entities::build(&model, &anchors);
        let rows = crate::subjects::rows(&entities, "sample", "design").unwrap();
        assert_eq!(
            outline(&rows, "design", "sample"),
            [
                "  - Overview — `design-area@sample@z` — docs/design/z.md:1",
                "  - A — `design-area@sample@a` — docs/design/a/README.md:1",
                "    - Leaf — `design-area@sample@a/leaf` — docs/design/a/leaf.md:1",
                "      - Choice — `design@sample@some-choice` — docs/design/a/leaf.md:2",
                "        - Lost readings `tag:warning` — docs/design/a/leaf.md:3",
                "          - Another format `tag:implementation-gap` — docs/design/a/leaf.md:4",
                "        - Ask first `principle:ask-first` — docs/design/a/leaf.md:5",
                "        - Plain — docs/design/a/leaf.md:6",
            ]
        );
    }

    /// A title can say nothing of a condition that a heading below it names.
    #[test]
    fn every_register_of_subjects_shows_its_headings_and_marks() {
        use super::*;
        let manifest = Manifest::parse(
            Path::new("/nowhere"),
            r#"
[project]
handbook = 'v1'
name = "sample"
checker-version = "fixture"
components = []
[registers.methods]
scope = "component"
shape = "subject"
[walk]
skip-dirs = []
skip-files = []
"#,
        )
        .unwrap();
        for (kind, tag) in [("grounding", "applicability"), ("methods", "warning")] {
            let model = crate::Model::from_documents(vec![
                (
                    format!("docs/{kind}/README.md").into(),
                    format!("# Map\n- `{kind}-area@sample@a`"),
                ),
                (
                    format!("docs/{kind}/a.md").into(),
                    format!(
                        "# A\n## One `subject:some-one`\n### Plain\n#### Only live `tag:{tag}`"
                    ),
                ),
            ]);
            let anchors = Anchors::of(&manifest, model.listing());
            let entities = Entities::build(&model, &anchors);
            let rows = crate::subjects::rows(&entities, "sample", kind).unwrap();
            assert_eq!(
                outline(&rows, kind, "sample")[2..],
                [
                    format!("      - Plain — docs/{kind}/a.md:3"),
                    format!("        - Only live `tag:{tag}` — docs/{kind}/a.md:4"),
                ]
            );
        }
    }

    /// The shell fence inside the longer fence does not close it, so the heading there is text. The
    /// next real heading is indented and of a higher level, and still ends the section.
    #[test]
    fn a_section_runs_to_the_next_heading_outside_a_fence() {
        let text = "# T\n\n## A `##a-section`\n\n````\n```sh\n## In the fence\n````\n\nend of A\n\n  # Next\n\nafter\n";
        let model = crate::Model::from_documents(vec![("test.md".into(), text.into())]);
        let section = super::section_text(&model.documents()[0], 3);
        assert!(section.contains("end of A"), "{section}");
        assert!(!section.contains("after"), "{section}");
    }
}
