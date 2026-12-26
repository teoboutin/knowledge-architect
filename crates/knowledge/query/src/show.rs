//! `show`: an entry with the text that governs it and what cites it, the outline of a register, or
//! the headings that carry a tag.

use std::path::Path;

use crate::model::declared::{Register, Shape};
use crate::model::foundation::TreeInputs;
use crate::model::resolve::Target;
use crate::model::slashed;
use crate::model::table::{
    spelled, Anchors, Candidate, DeclarationKind, DesignTag, Entities, EntryKey, Explanations,
    Kind, RegisterInventory, Site, EVERY_ANCHOR,
};
use crate::output::line;
use crate::partition::{collection, Item};
use crate::tagged::{self, Scope};
use crate::{Answer, Manifest};

/// What to print for a reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShowView {
    /// An entry whole, or the outline of a register.
    Whole,
    /// An issue up to its supplement, and anything else whole.
    WithoutSupplement,
    /// Where the entry or the file is, without its text, and what cites it.
    References,
    /// The headings that carry a tag in a register of subjects or an area.
    Tagged {
        /// The tag to look for.
        tag: DesignTag,
        /// Also print each subject with a match, whole.
        bodies: bool,
    },
}

/// The answer to one reference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    /// The reference, without the backticks around it.
    pub reference: String,
    /// Whether it names something. With a tag, whether a heading carries it. For a path at
    /// `elsewhere`, whether a passage cites it.
    pub found: bool,
    /// The text to print, up to its last line break. It says so if nothing was found.
    pub text: String,
}

/// Collect what each reference names, then every passage that cites it, in the order given. The
/// project is read once. See `design@query@show-several-references`.
///
/// An entry comes after the introductions that apply to it, and a subject brings the known limits
/// of its premises. What cites the principles and assumptions that a design subject defines follows its
/// own references. A register gives the titles of its entries in reading order. With `*` for the
/// anchor, a register gives the number of entries of each component, and a path the components that
/// have it. In place of a reference, `principles` or `assumptions` gives all of them without the
/// citations.
///
/// A citation in the record that names nothing does not stop this. [`Answer::broken`] gives those, since
/// each could be a reference to what was asked.
///
/// [`ShowView::WithoutSupplement`] stops an issue at its `## Supplement`. One line then gives the
/// number of words left out, the references they hold and the command that prints everything. An
/// issue opened by its path is printed whole.
///
/// [`ShowView::References`] leaves out the text of what was asked. A path at `*` or at `elsewhere` has
/// none and is answered as usual. `principles` and `assumptions` are refused, since their answer has
/// no citations.
///
/// [`ShowView::Tagged`] lists headings and no citations. It takes `register@<component>@design`,
/// `register@*@design` or `design-area@<component>@<path>`. A subject register that the project
/// declares can be named in the same ways, for `tag:warning` alone.
///
/// `klarch` exits 1 unless each reference is [`Shown::found`]. One that is not does not stop the
/// others. A malformed reference is an error, so that a caller can tell a typing mistake from an entry
/// that is gone. See `design@cli@exit-code-ladder`.
///
/// # Errors
///
/// `klarch` prints the message and exits 2.
///
/// - The project cannot be read, or one of the first three phases of the check found something,
///   wherever it is.
/// - One of `references` is malformed or is no reference.
/// - The headings of what was named cannot carry the tag.
/// - The citations of `principles` or `assumptions` were asked for.
///
/// # Panics
///
/// If the resolver accepts a reference to a register that the manifest does not declare. That would
/// be a defect of the resolver.
pub fn show(
    manifest: &Manifest,
    references: &[String],
    view: ShowView,
    checker: &[&Path],
) -> Result<Answer<Vec<Shown>>, String> {
    let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    let (gathered, checked) = crate::model::foundation::complete_working_tree(manifest, &model)?;
    let project = Project {
        model: &model,
        tree: gathered.inputs(),
        anchors: checked.anchors(),
        entities: checked.entities(),
        index: crate::reverse::ReverseIndex::build(
            &model,
            checked.anchors(),
            checked.entities(),
            gathered.inputs().outside,
        )?,
        command: manifest.command(),
    };
    let asked = references
        .iter()
        .map(|reference| {
            let reference = reference.trim_matches('`');
            Ok((reference, asked(project.anchors, reference, view)?))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let found = asked
        .into_iter()
        .map(|(reference, asked)| {
            let mut text = String::new();
            let found = match asked {
                Asked::Collection(collection) => {
                    let reading = project.index.foundations().render(collection, None);
                    let reading = reading.expect("a collection always has a reading");
                    line!(text, "{}", reading.trim_end());
                    true
                }
                Asked::Headings { scope, tag, bodies } => {
                    show_tagged(&mut text, &project, &scope, reference, tag, bodies)
                }
                Asked::Entry { kind, anchor, id } => {
                    show_entry(&mut text, &project, (kind, anchor, id), reference, view)
                }
            };
            Shown {
                reference: reference.to_string(),
                found,
                text,
            }
        })
        .collect();
    Ok(Answer::new(found, manifest, &checked, &gathered.inputs()))
}

/// What every answer of one call reads.
struct Project<'a> {
    model: &'a crate::Model,
    tree: TreeInputs<'a>,
    anchors: &'a Anchors,
    entities: &'a Entities,
    index: crate::reverse::ReverseIndex<'a>,
    command: &'a str,
}

/// One reference, read and not yet looked up.
enum Asked<'a> {
    /// `principles` or `assumptions`.
    Collection(DeclarationKind),
    /// The headings of a register or an area that carry a tag.
    Headings {
        scope: TagScope<'a>,
        tag: DesignTag,
        bodies: bool,
    },
    /// Anything else, a register included.
    Entry {
        kind: Kind,
        anchor: &'a str,
        id: &'a str,
    },
}

/// Where to look for a tag.
struct TagScope<'a> {
    register: &'a Register,
    anchor: &'a str,
    /// The area, or `None` for the whole register.
    area: Option<&'a str>,
}

/// Read a reference, or say why it cannot be looked up. Put a new refusal of a reference here, since
/// the functions that answer cannot refuse.
fn asked<'a>(
    anchors: &'a Anchors,
    reference: &'a str,
    view: ShowView,
) -> Result<Asked<'a>, String> {
    if let Some(collection) = DeclarationKind::ALL
        .into_iter()
        .find(|k| k.selector() == reference)
    {
        if let ShowView::Tagged { tag, .. } = view {
            return Err(unsupported_selection(reference, tag));
        }
        if view == ShowView::References {
            return Err(format!(
                "{reference} prints every {0} and no citations: name one, as {0}@<id>",
                collection.name()
            ));
        }
        return Ok(Asked::Collection(collection));
    }
    let (kind, anchor, id) = match crate::model::table::candidate(reference, anchors) {
        Candidate::Reference { kind, anchor, id } => (kind, anchor, id),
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
        Candidate::UnknownKind { .. } | Candidate::NotOne => {
            return Err(format!(
                "{reference} is not a reference: write <kind>@<anchor>@<id>, the kind one of {}",
                anchors.kinds_listed()
            ));
        }
    };
    let ShowView::Tagged { tag, bodies } = view else {
        return Ok(Asked::Entry { kind, anchor, id });
    };
    let registers = anchors.registers();
    let (register, area) = if kind.is_register() {
        (registers.by_name(id), None)
    } else {
        (registers.area_register(kind.name()), Some(id))
    };
    let register = register
        .filter(|r| can_carry(r, tag))
        .ok_or_else(|| unsupported_selection(reference, tag))?;
    Ok(Asked::Headings {
        scope: TagScope {
            register,
            anchor,
            area,
        },
        tag,
        bodies,
    })
}

/// Write one entry, path or register and what cites it. False if the reference names nothing, which
/// is then written instead.
fn show_entry(
    text: &mut String,
    project: &Project<'_>,
    (kind, anchor, id): (Kind, &str, &str),
    reference: &str,
    view: ShowView,
) -> bool {
    let Project {
        model,
        tree,
        anchors,
        entities,
        index,
        command,
    } = project;
    let key = (kind.clone(), anchor.to_owned(), id.to_owned());
    let mut found = false;
    let start = text.len();
    if let Some(declaration) = DeclarationKind::named(kind.name()) {
        if let Some(mut reading) = index.foundations().passage(declaration, id) {
            if let Some(site) = entities.sites(&kind, anchor, id).first() {
                let owner = anchors.owning(&site.file);
                let uses = crate::premises::of_declaration(entities, &owner.name, kind.name(), id);
                crate::premises::append(&mut reading, uses.iter());
            }
            line!(text, "{}", reading.trim_end());
            found = true;
        }
    } else if kind.takes_a_path() {
        // A directory and a file outside the walk exist too. They resolve, with no text to print.
        let Some(a) = anchors.by_name(anchor) else {
            return show_path_at_no_anchor(
                text,
                tree,
                anchors,
                &key,
                reference,
                &index.lookup(&key),
            );
        };
        let rel = a.path.join(id.trim_end_matches('/'));
        let present = tree.present.contains(&rel);
        // Refuse what `check` refuses, with the same explanation. No passage cites the file this way,
        // so its references would be missing without a word. See
        // `design@query@show-refuses-what-check-refuses`.
        if present && !kind.is_planned() {
            if let Err(cause) =
                crate::model::resolve::path(Path::new(""), anchor, id, anchors, tree)
            {
                let (what, action) = cause.texts(reference);
                line!(text, "{what}");
                line!(text, "  → {action}");
                return false;
            }
        }
        if kind.is_planned() {
            // A planned path resolves while it is absent. The passages that cite it are worth
            // listing, since they have to change once the file exists. The listing holds no ignored
            // file, so an ignored target also counts as absent. See
            // `design@model@planned-path-form`.
            if let Err(cause) = crate::model::resolve::planned_target(anchor, id, anchors) {
                let (what, action) = cause.texts(reference);
                line!(text, "{reference} resolves to nothing: {what}");
                line!(text, "  → {action}");
                return false;
            }
            line!(text, "{reference}  {}", slashed(&rel));
            line!(text);
            if present {
                line!(
                    text,
                    "(the target now exists; each citation converts to the path form)"
                );
            } else {
                line!(
                    text,
                    "(planned; the tree's listing does not hold the target)"
                );
            }
            found = true;
        } else if let Some(doc) = model.documents().iter().find(|d| d.rel == rel) {
            line!(text, "{reference}  {}", slashed(&doc.rel));
            line!(text);
            line!(text, "{}", doc.text.trim_end());
            found = true;
        } else if present {
            line!(text, "{reference}  {}", slashed(&rel));
            line!(text);
            line!(text, "(outside the walk; nothing to print)");
            found = true;
        }
    } else if kind.is_register() {
        // Refuse what `check` refuses, with the same explanation.
        if let Err(cause) = crate::model::resolve::register(anchor, id, anchors) {
            let (what, action) = cause.texts(reference);
            line!(text, "{reference} resolves to nothing: {what}");
            line!(text, "  → {action}");
            return false;
        }
        let register = anchors
            .registers()
            .by_name(id)
            .expect("the check resolved the register");
        let homes: Vec<&crate::model::table::Anchor> = anchors
            .all()
            .iter()
            .filter(|a| {
                if anchor == EVERY_ANCHOR {
                    a.is_component
                } else {
                    a.name == anchor
                }
            })
            .collect();
        line!(text, "{reference}  the {id} register");
        line!(text);
        for a in homes {
            let held = crate::components::home(model, a, register);
            let summary = |text: &mut String, count: usize| {
                let noun = if count == 1 { "entry" } else { "entries" };
                line!(text, "{}: {held}  ({count} {noun})", a.name);
            };
            if register.shape == Shape::Subject {
                let rows = crate::subjects::rows(entities, &a.name, id);
                summary(text, rows.iter().filter(|r| r.body.is_some()).count());
                if anchor != EVERY_ANCHOR {
                    if let Some(opening) = entities
                        .subjects(&a.name, id)
                        .and_then(|i| i.register.as_ref().ok())
                        .and_then(crate::model::table::Explanations::opening)
                    {
                        line!(text, "{} — {}", opening.title, opening.site);
                        if !opening.introduction.is_empty() {
                            line!(text, "{}", opening.introduction);
                        }
                    }
                    for line in outline(&rows, id, &a.name) {
                        line!(text, "{line}");
                    }
                }
                continue;
            }
            let inventory = RegisterInventory::read(model, anchors, a, register);
            summary(text, inventory.entries.len());
            if anchor != EVERY_ANCHOR {
                // With the introductions between them, the titles could pass for the register
                // itself.
                if !inventory.entries.is_empty() && register.shape == Shape::Heading {
                    line!(
                        text,
                        "Entries are listed by title. Read {held} for their text."
                    );
                }
                write_entries(text, &inventory, id, &a.name);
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
        let rows = crate::subjects::rows(entities, anchor, register);
        if let Some(record) = crate::model::table::records(model, anchors, entities, &kind)
            .into_iter()
            .find(|r| r.anchor == anchor && r.id == id)
        {
            let body = if view == ShowView::WithoutSupplement {
                body_without_supplement(reference, &record, command)
            } else {
                record.body.trim_end().to_string()
            };
            let body = if let Some(row) = rows.iter().find(|r| r.site == &record.site) {
                let mut parts: Vec<_> = row.context.iter().map(|s| s.as_ref()).collect();
                parts.push(&body);
                let mut body = parts.join("\n\n");
                // A leaf area is printed with its subjects whole, so their premises come with it.
                let uses: Vec<_> = rows
                    .iter()
                    .filter(|r| r.site == row.site || (row.body.is_none() && r.area == row.id))
                    .flat_map(|r| crate::premises::of_subject(entities, anchor, register, r))
                    .collect();
                crate::premises::append(&mut body, uses.iter());
                body
            } else if let Some(home) = anchors
                .registers()
                .by_name(register)
                .filter(|r| r.shape == Shape::Heading)
                .zip(anchors.by_name(anchor))
                .map(|(r, a)| RegisterInventory::read(model, anchors, a, r))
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
            line!(text, "{}", entry_text(reference, &record.site, &body));
            found = true;
        }
    }
    if !found {
        line!(text, "{}", nothing_there(project, &key, reference));
        return false;
    }
    if view == ShowView::References {
        let place = place(&text[start..], entities, &key, reference);
        text.truncate(start);
        line!(text, "{place}");
    }

    let incoming = index.lookup(&key);
    line!(text, "\n{}", crate::reverse::render(&incoming));
    // A change of the subject can change a principle inside it, and the uses of that cite the
    // principle and not the subject. See `design@query@reverse-lookup`.
    for reference in declared_inside(entities, &key) {
        let Candidate::Reference { kind, anchor, id } =
            crate::model::table::candidate(&reference, anchors)
        else {
            unreachable!("phase 3 accepted the identifier of {reference}");
        };
        let incoming = index.lookup(&(kind, anchor.to_owned(), id.to_owned()));
        line!(text, "\nIt defines {reference}. What cites that:");
        line!(text, "\n{}", crate::reverse::render(&incoming));
    }
    true
}

/// The citations of the principles and assumptions that a design subject defines, in reading order.
/// Empty for anything else.
fn declared_inside(entities: &Entities, (kind, anchor, id): &EntryKey) -> Vec<String> {
    let register = entities
        .subjects(anchor, kind.name())
        .and_then(|inspection| inspection.register.as_ref().ok());
    let Some(Explanations::Design(register)) = register else {
        return Vec::new();
    };
    let mut subjects = register.subjects().into_iter();
    let Some((_, subject)) = subjects.find(|(_, subject)| subject.id == *id) else {
        return Vec::new();
    };
    let headings = subject.headings.iter();
    headings
        .filter_map(|h| h.declaration())
        .map(|d| format!("{}@{}", d.kind.name(), d.id))
        .collect()
}

/// The line that says what a reference names and where it is. Most answers open with it. The reading
/// of a principle or an assumption opens with its introduction.
fn place(answer: &str, entities: &Entities, key: &EntryKey, reference: &str) -> String {
    let first = answer.lines().next().unwrap_or_default();
    if first.starts_with(reference) {
        return first.to_string();
    }
    let (kind, anchor, id) = key;
    match entities.sites(kind, anchor, id).first() {
        Some(site) => format!("{reference}  {site}"),
        None => reference.to_string(),
    }
}

/// The answer for a reference that names nothing. An old citation often has the right identifier under
/// a component that was since renamed or split, so this says which entries have it. It opens none of
/// them, because two components can give one identifier to different subjects. See
/// `design@query@say-where-a-missing-identifier-exists`.
fn nothing_there(project: &Project<'_>, (kind, anchor, id): &EntryKey, reference: &str) -> String {
    let mut answer = format!("{reference} resolves to nothing");
    if project.anchors.by_name(anchor).is_none() {
        answer.push_str(&format!(
            ": no component, location or working document is named {anchor}"
        ));
    }
    // The last part of a path is no identifier, though an area can be spelled like one.
    if !kind.takes_a_path() {
        let same = crate::id::citations(&project.entities.by_id(), id);
        if !same.is_empty() {
            answer.push_str(&format!(". This identifier exists as {}", same.join(", ")));
        }
    }
    answer
}

/// The answer for a path at `*`, at `elsewhere` or at a name that nothing declares. A path at `*`
/// gives the citation that opens each component's copy. One at `elsewhere` has only the passages that
/// cite it, so it is false if there are none. See `design@query@show-a-path-of-every-component`.
fn show_path_at_no_anchor(
    text: &mut String,
    tree: &TreeInputs<'_>,
    anchors: &Anchors,
    (kind, anchor, id): &EntryKey,
    reference: &str,
    incoming: &crate::reverse::ReverseLookup<'_>,
) -> bool {
    let resolved = if kind.is_planned() {
        crate::model::resolve::planned_target(anchor, id, anchors).map(Target::Planned)
    } else {
        crate::model::resolve::path(Path::new(""), anchor, id, anchors, tree)
    };
    match resolved {
        Ok(Target::Elsewhere) => {
            line!(text, "{reference}  (not in this project; nothing to print)");
            line!(text, "\n{}", crate::reverse::render(incoming));
            return !(incoming.references.is_empty() && incoming.unread.is_empty());
        }
        Ok(_) => {}
        // Do not open with "resolves to nothing". A path at `elsewhere` is refused because it does
        // resolve in this project.
        Err(cause) => {
            let (what, action) = cause.texts(reference);
            line!(text, "{what}");
            line!(text, "  → {action}");
            return false;
        }
    }
    let copies: Vec<_> = anchors
        .all()
        .iter()
        .filter(|a| a.is_component && crate::reverse::is_own_copy(anchors, a, id))
        .map(|a| (a, a.path.join(id.trim_end_matches('/'))))
        .filter(|(_, rel)| {
            tree.present.contains(rel) && tree.directories.contains(rel) == id.ends_with('/')
        })
        .collect();
    let noun = if copies.len() == 1 {
        "component has"
    } else {
        "components have"
    };
    line!(text, "{reference}  {} {noun} it", copies.len());
    line!(text);
    for (component, rel) in &copies {
        line!(
            text,
            "- {} — {}",
            spelled(kind.name(), &component.name, id),
            slashed(rel)
        );
    }
    line!(text, "\n{}", crate::reverse::render(incoming));
    true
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

/// The answer to [`ShowView::Tagged`]. False if no heading carries the tag.
fn show_tagged(
    text: &mut String,
    project: &Project<'_>,
    asked: &TagScope<'_>,
    reference: &str,
    tag: DesignTag,
    bodies: bool,
) -> bool {
    let (anchors, entities) = (project.anchors, project.entities);
    let &TagScope {
        register,
        anchor,
        area,
    } = asked;
    if area.is_none() {
        if let Err(cause) = crate::model::resolve::register(anchor, &register.name, anchors) {
            let (what, action) = cause.texts(reference);
            line!(text, "{reference} resolves to nothing: {what}");
            line!(text, "  → {action}");
            return false;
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
    let Some(selection) = tagged::select(entities, &scope, tag) else {
        line!(text, "{reference} resolves to nothing");
        return false;
    };
    line!(
        text,
        "{}",
        tagged::render(&selection, scope.register, reference, tag).trim_end()
    );
    if selection.subjects.is_empty() {
        return false;
    }
    if bodies {
        let items: Vec<_> = selection
            .subjects
            .into_iter()
            .filter_map(|s| Item::subject(entities, s.anchor, scope.register, s.row))
            .collect();
        line!(text, "\n{}", collection(&items).trim_end());
    }
    true
}

/// Where an entry of a list stands. It gives the path only where the file changes, since the
/// repeated paths took more than a third of a long outline. Start each list with `None` in `last`.
fn location<'a>(site: &'a Site, last: &mut Option<&'a Path>) -> String {
    if last.replace(&site.file) == Some(&site.file) {
        format!(":{}", site.line)
    } else {
        format!("— {site}")
    }
}

/// The areas and subjects of a register, areas without a subject included. The headings under a
/// subject can reveal what its title does not say.
fn outline(rows: &[crate::subjects::Row<'_>], register: &str, anchor: &str) -> Vec<String> {
    let area_kind = format!("{register}-area");
    let mut lines = Vec::new();
    let mut file = None;
    for row in rows {
        let kind = if row.body.is_some() {
            register
        } else {
            &area_kind
        };
        let depth = row.context.len();
        lines.push(format!(
            "{}- {} — `{}` {}",
            "  ".repeat(depth),
            row.title,
            spelled(kind, anchor, row.id),
            location(row.site, &mut file)
        ));
        for heading in &row.landmarks {
            lines.push(crate::subjects::heading_line(heading, depth));
        }
    }
    lines
}

/// The titles of a register, with its introductions between them.
fn write_entries(text: &mut String, inventory: &RegisterInventory, kind: &str, anchor: &str) {
    let mut passages = inventory.passages.iter().peekable();
    let mut file = None;
    let introduce = |text: &mut String, passage| {
        line!(text, "\n{}", crate::subjects::passage(passage));
    };
    for (position, entry) in inventory.entries.iter().enumerate() {
        let mut introduced = false;
        while let Some(passage) = passages.next_if(|p| p.position <= position) {
            introduce(text, passage);
            introduced = true;
        }
        if introduced {
            line!(text);
        }
        let reference = entry.id.as_deref().map_or_else(
            || "[missing slug]".to_string(),
            |id| spelled(kind, anchor, id),
        );
        let title = entry.title.as_deref().unwrap_or("[missing title]");
        line!(
            text,
            "- {title} — {reference} {}",
            location(&entry.site, &mut file)
        );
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
            line!(text, "  {}", fields.join("  "));
        }
    }
    for passage in passages {
        introduce(text, passage);
    }
}

fn entry_text(reference: &str, site: &Site, body: &str) -> String {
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
        let rows = crate::subjects::rows(&entities, "sample", "design");
        assert_eq!(
            outline(&rows, "design", "sample"),
            [
                "  - Overview — `design-area@sample@z` — docs/design/z.md:1",
                "  - A — `design-area@sample@a` — docs/design/a/README.md:1",
                "    - Leaf — `design-area@sample@a/leaf` — docs/design/a/leaf.md:1",
                "      - Choice — `design@sample@some-choice` :2",
                "        - Lost readings `tag:warning` :3",
                "          - Another format `tag:implementation-gap` :4",
                "        - Ask first `principle:ask-first` :5",
                "        - Plain :6",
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
            let rows = crate::subjects::rows(&entities, "sample", kind);
            assert_eq!(
                outline(&rows, kind, "sample")[2..],
                [
                    "      - Plain :3".to_string(),
                    format!("        - Only live `tag:{tag}` :4"),
                ]
            );
        }
    }
}
