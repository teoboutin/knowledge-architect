//! Show an entry and inbound references, optionally abbreviating an issue supplement.

use std::path::Path;
use std::process::ExitCode;

use crate::model::slashed;
use crate::model::table::{
    spelled, Anchors, Candidate, DesignRegister, Entities, RegisterInventory, EVERY_ANCHOR,
};
use crate::output::outln;
use crate::Manifest;

/// One recorded entry, whole, and every reference to it; with `without_supplement`, an issue
/// entry up to its `## Supplement`, followed by one line in its place: the words it omits, every
/// reference they hold, and the command that prints the entry whole.
///
/// `without_supplement` changes only a register entry that carries a supplement: an entry reached
/// by its path, or of another kind, prints whole.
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
///   reference at all, the message saying why.
///
/// # Panics
///
/// Where the resolver accepts a `register` reference whose id names no register the manifest
/// declares. It accepts one only where it finds that register by that id, so a panic is a defect
/// of the resolver.
pub fn show(
    manifest: &Manifest,
    reference: &str,
    without_supplement: bool,
    checker: &[&Path],
) -> Result<ExitCode, String> {
    let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    let anchors = Anchors::of(manifest, model.listing());
    let reference = reference.trim_matches('`');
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
        Candidate::LegacyInstruction(_) => {
            return Err(format!(
                "{reference} is a historical instruction pointer with no live target"
            ));
        }
        Candidate::NotOne => {
            return Err(format!(
                "{reference} is not a reference: write <kind>@<anchor>@<id>, the kind one of {}",
                anchors.kinds_listed()
            ));
        }
    };

    // The body first, then what points at it. A reader asking for an entry wants the entry; the
    // inbound list is what tells them what closing it would break.
    let mut found = false;
    if kind.is_harness() {
        // A skill or an agent prints whole, a section from its heading to the next heading of
        // its level or above, out of the walked document or the installed copy that defines it.
        let entities = Entities::build(&model, &anchors);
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
            // worth printing is the plans that cite it: the sites a conversion will edit, per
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
        let subjects = (register.shape == crate::model::declared::Shape::Subject)
            .then(|| Entities::build(&model, &anchors));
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
                        | crate::model::declared::Shape::Directory
                        | crate::model::declared::Shape::Plan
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
            if let Some(entities) = &subjects {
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
                    let area_kind = format!("{id}-area");
                    for row in rows {
                        let kind = if row.body.is_some() { id } else { &area_kind };
                        outln!(
                            "{}- {} — `{}` — {}",
                            "  ".repeat(row.context.len()),
                            row.title,
                            spelled(kind, &a.name, row.id),
                            row.site
                        );
                    }
                }
                continue;
            }
            if anchor != EVERY_ANCHOR && id == "design" {
                if let Some(design) = DesignRegister::read(&model, &anchors, a) {
                    summary(design.subjects().count(), &design.unreadable);
                    outln!("{}", design_outline(&design));
                    continue;
                }
            }
            let inventory = RegisterInventory::read(&model, &anchors, a, register);
            summary(inventory.entries.len(), &inventory.unreadable);
            if anchor != EVERY_ANCHOR {
                print_entries(&inventory, id, &a.name);
            }
        }
        found = true;
    } else {
        let entities = Entities::build(&model, &anchors);
        let register = anchors
            .registers()
            .area_register(kind.name())
            .map_or(kind.name(), |r| r.name.as_str());
        let rows = crate::subjects::rows(&entities, anchor, register)?;
        if let Some(record) = crate::model::table::records(&model, &anchors, &entities, &kind)
            .into_iter()
            .find(|r| r.anchor == anchor && r.id == id)
        {
            let body = if without_supplement {
                body_without_supplement(reference, &record, manifest.command())
            } else {
                record.body.trim_end().to_string()
            };
            let body = if let Some(row) = rows.iter().find(|r| r.site == &record.site) {
                let mut parts: Vec<_> = row.context.iter().map(|s| s.as_ref()).collect();
                parts.push(&body);
                let mut text = parts.join("\n\n");
                let uses = crate::subjects::grounding(&entities, anchor, register, row);
                crate::subjects::append_grounding(&mut text, uses.iter());
                text
            } else if kind.name() == "design" || kind.is_design_collection() {
                let mut parts = anchors
                    .by_name(anchor)
                    .and_then(|a| DesignRegister::read(&model, &anchors, a))
                    .map(|design| crate::design::enclosing(&design, &record.site, kind.name()))
                    .unwrap_or_default();
                parts.push(body);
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

    let index = crate::model::table::Inbound::build(&model, &anchors);
    outln!();
    outln!(
        "{}",
        inbound_text(&cited_at(&index, &anchors, &kind, anchor, id))
    );
    Ok(ExitCode::SUCCESS)
}

/// A document with only an introduction still has a place in the reading order.
fn design_outline(register: &DesignRegister) -> String {
    let mut rows = Vec::new();
    if !register.introduction.is_empty() {
        rows.push(register.introduction.clone());
        rows.push(String::new());
    }
    rows.extend(crate::design::map_pointer(register));
    let row = |indent: &str,
               kind: &str,
               id: Option<&str>,
               title: &str,
               site: &crate::model::table::Site| {
        let reference = match id {
            Some(id) => spelled(kind, &register.component, id),
            None if kind == "design-area" => "[single file]".to_owned(),
            None => "[missing slug]".to_owned(),
        };
        let title = if title.is_empty() {
            "[missing title]"
        } else {
            title
        };
        format!("{indent}- {title} — {reference} — {site}")
    };
    for area in &register.areas {
        rows.push(row(
            "",
            "design-area",
            area.id.as_deref(),
            area.title.as_deref().unwrap_or_default(),
            &area.site,
        ));
        for subject in &area.ungrouped {
            rows.push(row(
                "  ",
                "design",
                subject.id.as_deref(),
                &subject.title,
                &subject.site,
            ));
        }
        for group in &area.groups {
            rows.push(row(
                "  ",
                "design-group",
                group.id.as_deref(),
                &group.title,
                &group.site,
            ));
            for subject in &group.subjects {
                rows.push(row(
                    "    ",
                    "design",
                    subject.id.as_deref(),
                    &subject.title,
                    &subject.site,
                ));
            }
        }
    }
    rows.join("\n")
}

/// Keep the source visible even when two rows have the same spelling.
/// The reference alone cannot identify both occurrences.
fn print_entries(inventory: &RegisterInventory, kind: &str, anchor: &str) {
    for entry in &inventory.entries {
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

/// What points at an entity, as `show` prints it: `referenced by nothing`, or `referenced at:`
/// with one indented site per line.
pub(crate) fn inbound_text(sites: &[crate::model::table::Site]) -> String {
    if sites.is_empty() {
        return "referenced by nothing".to_string();
    }
    let mut out = "referenced at:".to_string();
    for site in sites {
        out.push_str(&format!("\n  {site}"));
    }
    out
}

/// Every site that cites an entity, as `show` lists them.
///
/// A component's home of a register is cited through `*` too, and a change of that home's shape
/// concerns every such citation, so the list holds them with the named ones.
pub(crate) fn cited_at(
    index: &crate::model::table::Inbound,
    anchors: &Anchors,
    kind: &crate::model::table::Kind,
    anchor: &str,
    id: &str,
) -> Vec<crate::model::table::Site> {
    let mut sites = index.of(kind, anchor, id);
    if kind.is_register() && anchors.by_name(anchor).is_some_and(|a| a.is_component) {
        sites.extend(index.of(kind, crate::model::table::EVERY_ANCHOR, id));
        sites.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
    }
    sites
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
    fn outline_includes_introductory_areas_and_source_of_incomplete_subjects() {
        use super::*;
        let manifest = Manifest::parse(
            Path::new("/nowhere"),
            r#"
[project]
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
                "docs/design/a.md".into(),
                "# A\n## Details `group:detail`\n### Missing".into(),
            ),
            ("docs/design/z.md".into(), "# Overview\nIntro".into()),
        ]);
        let anchors = Anchors::of(&manifest, model.listing());
        let design =
            DesignRegister::read(&model, &anchors, anchors.by_name("sample").unwrap()).unwrap();
        let text = design_outline(&design);
        assert!(
            text.find("Overview — design-area@sample@z").unwrap()
                < text.find("A — design-area@sample@a").unwrap()
        );
        assert!(text.contains("Details — design-group@sample@detail"));
        assert!(text.contains("Missing — [missing slug] — docs/design/a.md:3"));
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
