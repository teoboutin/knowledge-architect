//! `list` with a register: its titles, to find what exists.

use std::collections::BTreeSet;
use std::path::Path;

use crate::model::declared::{Register, Shape};
use crate::model::table::{spelled, Anchor, Anchors, Entities, RegisterInventory};
use crate::{Answer, Manifest};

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

/// The entries that [`list`] found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listing {
    /// Where the component keeps the register, if one was given. An empty register can lack its
    /// directory, and somebody about to write its first entry has to know where that goes.
    pub home: Option<String>,
    /// Whether the entries of this register have a `kind`. They are then printed under it.
    pub by_kind: bool,
    /// Sorted by kind, and each kind in the order of the components.
    pub entries: Vec<Listed>,
    /// Whether a kind, a group or words were asked for.
    pub searched: bool,
    /// A word that is the name of a component with this register, if no component was given.
    pub component_among_words: Option<String>,
}

/// One entry in a [`Listing`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    /// What [`show`](crate::show()) takes.
    pub citation: String,
    /// The title, or a mark that it is missing.
    pub title: String,
    /// The headings inside a subject that a search needed.
    pub headings: Vec<String>,
    /// The metadata key `kind`.
    pub kind: Option<String>,
}

impl Listing {
    /// Whether this was a search that found nothing. A list that is empty without one is no failure.
    /// See `design@cli@exit-code-ladder`.
    pub fn found_nothing(&self) -> bool {
        self.searched && self.entries.is_empty()
    }
}

/// The entries of the register `register` that `filter` keeps. `klarch` exits 1 for
/// [`Listing::found_nothing`].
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
) -> Result<Answer<Listing>, String> {
    let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    let (gathered, checked) = crate::model::foundation::complete_working_tree(manifest, &model)?;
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

    let home = filter
        .component
        .as_deref()
        .and_then(|name| anchors.by_name(name))
        .map(|component| crate::components::home(&model, component, register));
    let keeps = |a: &Anchor, name: &str| a.name == name && a.registers.contains(&register.name);
    let mut asked = filter.words.iter();
    let component_among_words = asked
        .find(|w| filter.component.is_none() && anchors.all().iter().any(|a| keeps(a, w)))
        .cloned();
    let found = Listing {
        home,
        by_kind: kinds.is_some(),
        entries: rows
            .into_iter()
            .map(|r| Listed {
                citation: r.citation,
                title: r.title,
                headings: r.headings,
                kind: r.kind,
            })
            .collect(),
        searched: filter.kind.is_some() || filter.group.is_some() || !words.is_empty(),
        component_among_words,
    };
    Ok(Answer::new(found, manifest, &checked, &gathered.inputs()))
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

/// The title of each entry that `list` prints, by its citation.
pub(crate) fn titles(
    model: &crate::Model,
    anchors: &Anchors,
    entities: &Entities,
) -> std::collections::HashMap<String, String> {
    anchors
        .instances()
        .into_iter()
        .flat_map(|(anchor, register, _)| rows(model, anchors, entities, anchor, register))
        .map(|row| (row.citation, row.title))
        .collect()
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
