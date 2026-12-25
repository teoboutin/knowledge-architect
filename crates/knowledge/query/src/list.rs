//! `list` with a register: its titles, to find what exists.

use std::collections::BTreeSet;
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

use crate::model::declared::{Register, Shape};
use crate::model::table::{spelled, Anchor, Anchors, Entities, RegisterInventory};
use crate::output::outln;
use crate::Manifest;

#[derive(Clone, Debug, Default)]
/// Which entries of a register to list.
pub struct ListFilter {
    /// Only the entries of this component or location.
    pub component: Option<String>,
    /// Only the entries whose metadata key `kind` has this value.
    pub kind: Option<String>,
    /// Only the entries in this group, a subdirectory of a register of files.
    pub group: Option<String>,
    /// Words that all have to occur in the title or the identifier, in any order and any case. A
    /// heading inside a subject can supply those that its title lacks.
    pub words: Vec<String>,
}

/// Print the entries of the register `register`, one row each. A row begins with the citation that
/// [`show`](crate::show()) takes. Entries with a `kind` stand under it. With a component, the first
/// line says where it keeps the register.
///
/// The list of a project or of one component can be empty and exits 0. With a kind, a group or words
/// this is a search, and exits 1 if it finds nothing. See `design@cli@exit-code-ladder`. If a word is
/// the name of a component that carries the register, a note on stderr gives the option for it.
///
/// # Errors
///
/// `klarch` prints the message and exits 2.
///
/// - The project cannot be read, or one of the first three phases of the check found something.
/// - The project has no such register, component, kind or group, or the component does not carry the
///   register. The message gives the names that exist.
pub fn list(
    manifest: &Manifest,
    register: &str,
    filter: &ListFilter,
    checker: &[&Path],
) -> Result<ExitCode, String> {
    let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    let (_, checked) = crate::model::foundation::complete_working_tree(manifest, &model)?;
    let anchors = checked.anchors();
    let register = crate::partition::scope(anchors, register, filter.component.as_deref())?;
    let kinds = register.metadata.iter().find(|(key, _)| key == KIND);
    if let Some(kind) = &filter.kind {
        let kinds = kinds.map_or(&[][..], |(_, values)| values);
        if !kinds.contains(kind) {
            let known = match kinds {
                [] => format!("{} entries have no kind", register.name),
                kinds => format!("the kinds are {}", kinds.join(", ")),
            };
            return Err(format!(
                "no kind of {} is named {kind}; {known}",
                register.name
            ));
        }
    }

    let holders = anchors
        .all()
        .iter()
        .filter(|a| a.registers.contains(&register.name));
    let mut rows: Vec<Row<'_>> = holders
        .flat_map(|anchor| rows(&model, anchors, checked.entities(), anchor, register))
        .collect();
    if let Some(group) = &filter.group {
        let groups: BTreeSet<&str> = rows.iter().filter_map(|r| r.group.as_deref()).collect();
        if !groups.contains(group.as_str()) {
            let known = if groups.is_empty() {
                format!("no {} is in a group", register.name)
            } else {
                let groups: Vec<&str> = groups.into_iter().collect();
                format!("the groups are {}", groups.join(", "))
            };
            return Err(format!(
                "no {} is in a group named {group}; {known}",
                register.name
            ));
        }
    }
    let same = |wanted: &Option<String>, value: Option<&str>| {
        wanted.as_deref().is_none_or(|w| value == Some(w))
    };
    let words: Vec<String> = filter.words.iter().map(|w| w.to_lowercase()).collect();
    rows.retain_mut(|r| {
        same(&filter.component, Some(r.anchor))
            && same(&filter.kind, r.kind.as_deref())
            && same(&filter.group, r.group.as_deref())
            && r.keep_match(&words)
    });
    // A stable sort, so that one kind stays in the order of the components.
    rows.sort_by(|a, b| a.kind.cmp(&b.kind));

    // An empty register can lack its directory, and somebody about to write its first entry has to know
    // where that goes.
    if let Some(component) = filter
        .component
        .as_deref()
        .and_then(|name| anchors.by_name(name))
    {
        outln!(
            "in {}",
            crate::components::home(&model, component, register)
        );
    }
    let mut kind = None;
    for row in &rows {
        if kinds.is_some() && kind != Some(&row.kind) {
            outln!("{}", row.kind.as_deref().unwrap_or("[missing kind]"));
            kind = Some(&row.kind);
        }
        let indent = if kinds.is_some() { "  " } else { "" };
        outln!("{indent}{}  {}", row.citation, row.title);
        for heading in &row.headings {
            outln!("{indent}    under it: {heading}");
        }
    }
    // The last line shows a reader that the list was not cut short.
    if rows.is_empty() {
        outln!("(no entry)");
    } else {
        outln!("{} in all", rows.len());
    }
    if filter.component.is_none() {
        let keeps = |a: &Anchor, name: &str| a.name == name && a.registers.contains(&register.name);
        let mut words = filter.words.iter();
        if let Some(name) = words.find(|w| anchors.all().iter().any(|a| keeps(a, w))) {
            // `eprintln!` would panic if nobody reads stderr.
            let _ = writeln!(
                std::io::stderr(),
                "note: {name} was looked for in the titles; `--in {name}` lists the entries it keeps"
            );
        }
    }
    let searched = filter.kind.is_some() || filter.group.is_some() || !words.is_empty();
    Ok(if rows.is_empty() && searched {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

/// The metadata key that sorts a listing.
const KIND: &str = "kind";

/// Every entry of one register of one component or location, in reading order.
pub(crate) fn rows<'a>(
    model: &crate::Model,
    anchors: &Anchors,
    entities: &Entities,
    anchor: &'a Anchor,
    register: &Register,
) -> Vec<Row<'a>> {
    if register.shape == Shape::Subject {
        crate::subjects::rows(entities, &anchor.name, &register.name)
            .into_iter()
            .filter(|r| r.body.is_some())
            .map(|r| Row {
                headings: r.landmarks.iter().map(|h| h.title.to_string()).collect(),
                ..Row::new(anchor, register, Some(r.id), Some(r.title))
            })
            .collect()
    } else {
        RegisterInventory::read(model, anchors, anchor, register)
            .entries
            .into_iter()
            .map(|e| Row {
                kind: e.metadata.get(KIND).cloned(),
                group: e.group,
                ..Row::new(anchor, register, e.id.as_deref(), e.title.as_deref())
            })
            .collect()
    }
}

pub(crate) struct Row<'a> {
    anchor: &'a str,
    citation: String,
    id: String,
    title: String,
    /// The headings inside a subject. After [`Row::keep_match`], those that a search needed.
    headings: Vec<String>,
    kind: Option<String>,
    group: Option<String>,
}

impl<'a> Row<'a> {
    fn new(anchor: &'a Anchor, register: &Register, id: Option<&str>, title: Option<&str>) -> Self {
        Self {
            anchor: &anchor.name,
            citation: id.map_or_else(
                || "[missing slug]".to_string(),
                |id| spelled(&register.name, &anchor.name, id),
            ),
            id: id.unwrap_or_default().to_string(),
            title: title.unwrap_or("[missing title]").to_string(),
            headings: Vec::new(),
            kind: None,
            group: None,
        }
    }

    /// Whether the row answers a search for `words`, which are in lower case. Keeps only the
    /// headings that show why, so none if the title and the identifier have every word.
    ///
    /// One heading has to have all the words that these two lack. In a long subject, words spread over
    /// several headings say little.
    fn keep_match(&mut self, words: &[String]) -> bool {
        let own = format!("{}\n{}", self.title, self.id).to_lowercase();
        let lacking: Vec<&String> = words.iter().filter(|w| !own.contains(*w)).collect();
        if lacking.is_empty() {
            self.headings.clear();
            return true;
        }
        self.headings.retain(|heading| {
            let heading = heading.to_lowercase();
            lacking.iter().all(|w| heading.contains(*w))
        });
        !self.headings.is_empty()
    }
}
