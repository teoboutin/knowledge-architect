//! Show an entry with the text it shares and inbound references, optionally abbreviating an issue supplement,
//! or the headings carrying a tag.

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

/// What to deliver for a reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShowView {
    /// The entry whole, or the inventory of a register.
    Whole,
    /// An issue up to its supplement, and any other entry whole.
    WithoutSupplement,
    /// The headings carrying a tag within a register of subjects or an area.
    Tagged {
        /// The tag to look for.
        tag: DesignTag,
        /// Follow the outline with each matching subject whole.
        bodies: bool,
    },
}

/// One recorded entry, whole, after the introductions that apply to it, and every reference to it;
/// a register, as its introductions and the titles of its entries in reading order; with [`ShowView::WithoutSupplement`], an issue
/// entry up to its `## Supplement`, followed by one line in its place: the words it omits, every
/// reference they hold, and the command that prints the entry whole.
///
/// That view changes only a register entry that carries a supplement: an entry reached
/// by its path, or of another kind, prints whole.
///
/// [`ShowView::Tagged`] answers a different question, over `register@<component>@design`,
/// `register@*@design` or `design-area@<component>@<path>`: which headings carry the tag. A
/// register the project declares with the subject shape answers in the same three forms for
/// `tag:warning`. Finding none exits 1, as a listing with no row does. It lists no incoming references.
///
/// **The two failure codes are different questions**, per `design@cli@exit-code-ladder`: an argument
/// that is not reference-shaped could not be run and exits 2, and a reference the grammar accepts
/// that names nothing is a negative answer and exits 1. A reader who mistyped the grammar and a
/// reader who named a deleted entry need different things.
///
/// # Errors
///
/// An `Err`, which `klarch` reports with exit 2:
///
/// - the project cannot be read: its root cannot be resolved, or git cannot list it;
/// - `reference` is not reference-shaped: malformed, an anchor where the kind goes, or no
///   reference at all, the message saying why;
/// - the requested subject or register cannot be organised, or the project
///   cannot establish the requested principle or assumption unambiguously;
/// - a tag is asked of a register or area whose headings never carry it, or of anything else, or a
///   register it covers needs repair.
///
/// # Panics
///
/// Where the resolver accepts a `register` reference whose id names no register the manifest
/// declares. It accepts one only where it finds that register by that id, so a panic is a defect
/// of the resolver.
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
        // The owner stands where the anchor does: the table keys a harness kind's entity so.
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
        // A skill or an agent prints whole, a section from its heading to the next heading of
        // its level or above, out of the walked document or the installed copy that defines it.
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
        // A path's entity is the tree's, so it is shown from the walked document where there is
        // one and from the survey where there is not: a directory and an unwalked file both
        // exist and are both worth resolving, and neither has a body to print.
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
            // A planned path is valid while it is absent, so it resolves either way, and what is
            // worth printing is the working documents that cite it: the sites a conversion will edit, per
            // `design@model@planned-path-form`. A reference the check refuses resolves to nothing
            // here either. The listing holds no ignored file, so an absent target and an
            // ignored one read the same.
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
        // A register's home is the anchors' and the listing's, not the table's: the path the tree
        // holds, in whichever shape, with the register's shape, or a word that the tree holds
        // neither. `*` names every component's own home. A reference the check refuses resolves
        // to nothing here either, with the check's own finding.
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
        // The listing names files, so a file home is held where the listing names its path, and a
        // directory home where a listed file sits under it: a file at the directory's path, or a
        // directory at the file's, holds neither shape, as `anchors` and `check` read a home.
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
                // The introductions could make the list pass for the register.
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
                // A leaf area delivers its subjects whole, so their premises
                // travel with it as they do with each subject alone.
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

/// A path written for every component. Name each copy by its own citation, which a
/// reader can open, and list the passages that speak of them all.
/// See `design@query@show-a-path-of-every-component`.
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
        // The listing holds no ignored file, so there is no ignored copy to pass over.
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

/// Whether an author can put this tag on a heading of this register.
fn can_carry(register: &Register, tag: DesignTag) -> bool {
    register.shape == Shape::Subject
        && match register.name.as_str() {
            "design" => true,
            "grounding" => false,
            _ => tag == DesignTag::Warning,
        }
}

/// The headings carrying `tag` in the register or area the reference names.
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

/// Areas without subjects still have a place in the reading order. Under each
/// subject, show the headings that could lead a reader to open it.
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

/// Keep the source visible even when two rows have the same spelling.
/// The reference alone cannot identify both occurrences.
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

/// A register entry's reference and site, a blank line, then `body`: the one layout `show` prints
/// an entry in, whole or without its supplement, and the snapshot holds.
fn entry_text(reference: &str, site: &crate::model::table::Site, body: &str) -> String {
    format!("{reference}  {site}\n\n{body}")
}

/// Show an issue up to its supplement and the route to the complete text, or
/// any other entry whole.
///
/// The cut serves a reader who judges whether a piece of work bears on the entry, per
/// `design@query@show-prints-whole-unless-asked-without-supplement`: the line keeps every reference the
/// supplement holds in view, and names the command that prints the rest.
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

/// The one line that stands for an issue entry's supplement where it is omitted: the words it
/// holds below its heading, which the line names itself, every reference it holds, and the command
/// that prints the entry whole; `None` where the entry carries none.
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

/// Preserve the original Markdown within the section found by the parser.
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

    /// A title can say nothing of the condition an internal heading names.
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

    /// The claim: a section runs to the next heading of level two or one outside a fence, and a
    /// shorter run inside a longer fence does not close it. Mutation checked: a fence toggled on
    /// any run stops at the fenced heading; a level-one heading ignored runs past it.
    #[test]
    fn a_section_runs_to_the_next_heading_outside_a_fence() {
        let text = "# T\n\n## A `##a-section`\n\n````\n```sh\n## In the fence\n````\n\nend of A\n\n  # Next\n\nafter\n";
        let model = crate::Model::from_documents(vec![("test.md".into(), text.into())]);
        let section = super::section_text(&model.documents()[0], 3);
        assert!(section.contains("end of A"), "{section}");
        assert!(!section.contains("after"), "{section}");
    }
}
