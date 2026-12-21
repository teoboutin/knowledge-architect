//! Register contents for a reader choosing entries, including ones still being written.
//! A lookup by identity can lose both missing slugs and second definitions.
//! See `design@model@index-rows-from-walked-entries`.

use crate::entity::{entry_id, Anchor, Anchors, Home, Site};
use crate::manifest::{Register, Shape};
use crate::model::{Document, Model};
use crate::records::{heading_text, strip_slug, value_of};
use crate::scan::Observation;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// One declared home, even when it holds no entries.
#[derive(Debug, PartialEq, Eq)]
pub struct RegisterInventory {
    /// Where this register lives.
    pub home: Home,
    /// Declared metadata names in display order.
    pub columns: Vec<String>,
    /// One row per observed entry, without collapsing duplicate identifiers.
    pub entries: Vec<InventoryEntry>,
    /// Heading sources whose entries could not be enumerated.
    pub unreadable: Vec<PathBuf>,
}

/// A listing describes observations. Only the checker judges their validity.
#[derive(Debug, PartialEq, Eq)]
pub struct InventoryEntry {
    /// A heading may still lack its slug.
    pub id: Option<String>,
    /// Heading line, or first line of the entry file or expected README.
    pub site: Site,
    /// Group directory for a file entry.
    pub group: Option<String>,
    /// Missing when the title has not been supplied or cannot be read.
    pub title: Option<String>,
    /// Declared keys for which the frontmatter supplied a value.
    pub metadata: BTreeMap<String, String>,
}

impl InventoryEntry {
    fn first_value(&self, key: Option<&String>) -> &str {
        key.and_then(|k| self.metadata.get(k))
            .map_or("", String::as_str)
    }
}

impl RegisterInventory {
    /// List an instance from the selected tree. Plan items are sections of
    /// individual plans and have no separate register home.
    pub fn read(model: &Model, anchors: &Anchors, anchor: &Anchor, register: &Register) -> Self {
        let home = anchor.home_of(register);
        // Filter by home first so a summary over every component need only
        // resolve ownership of paths inside the selected register.
        let documents = model.documents().iter().filter(|doc| {
            (doc.rel == home.file || doc.rel.starts_with(&home.dir))
                && anchors.owns_entry(anchor, &doc.rel)
        });
        match register.shape {
            Shape::File => Self::files(documents, register, home.clone()),
            Shape::Subject | Shape::Heading => Self::headings(documents, register, home.clone()),
            Shape::Directory | Shape::Plan => {
                let mut inventory = Self::empty(home);
                for entry in anchors.all() {
                    let belongs = if register.shape == Shape::Plan {
                        entry.is_plan() && entry.path.parent() == Some(inventory.home.dir.as_path())
                    } else {
                        entry.is_entry_in(&register.name, &inventory.home.dir)
                    };
                    if !belongs {
                        continue;
                    }
                    let file = entry.path.join("README.md");
                    let title = model
                        .documents()
                        .iter()
                        .find(|d| d.rel == file)
                        .and_then(|d| heading_text(d, 1));
                    inventory.entries.push(InventoryEntry {
                        id: Some(entry.name.clone()),
                        site: Site { file, line: 1 },
                        title,
                        group: None,
                        metadata: BTreeMap::new(),
                    });
                }
                inventory.entries.sort_by(|a, b| a.id.cmp(&b.id));
                inventory
            }
            Shape::Section => Self::empty(home),
        }
    }

    fn empty(home: Home) -> Self {
        Self {
            home,
            columns: Vec::new(),
            entries: Vec::new(),
            unreadable: Vec::new(),
        }
    }

    pub(crate) fn files<'a>(
        documents: impl Iterator<Item = &'a Document>,
        register: &Register,
        home: Home,
    ) -> Self {
        let mut inventory = Self::empty(home);
        inventory.columns = register
            .metadata
            .iter()
            .map(|(key, _)| key.clone())
            .collect();
        for doc in documents {
            let Some(id) = entry_id(&doc.rel, &inventory.home.dir) else {
                continue;
            };
            let parent = doc
                .rel
                .strip_prefix(&inventory.home.dir)
                .ok()
                .and_then(|p| p.parent());
            let group = parent
                .and_then(|p| p.components().next())
                .map(|c| c.as_os_str().to_string_lossy().into_owned());
            inventory.entries.push(InventoryEntry {
                id: Some(id),
                site: Site {
                    file: doc.rel.clone(),
                    line: 1,
                },
                group,
                title: heading_text(doc, 1),
                metadata: inventory
                    .columns
                    .iter()
                    .filter_map(|key| value_of(doc, key).map(|v| (key.clone(), v)))
                    .collect(),
            });
        }
        // Keep the existing order, including empty cells for absent sort keys.
        let first = inventory.columns.first();
        inventory.entries.sort_by(|a, b| {
            (&a.group, a.first_value(first), &a.id).cmp(&(&b.group, b.first_value(first), &b.id))
        });
        inventory
    }

    fn headings<'a>(
        documents: impl Iterator<Item = &'a Document>,
        register: &Register,
        home: Home,
    ) -> Self {
        let mut inventory = Self::empty(home);
        for doc in documents {
            if register.shape == Shape::Subject
                && (doc.rel.file_name().is_some_and(|s| s == "README.md")
                    || !doc.rel.starts_with(&inventory.home.dir))
            {
                continue;
            }
            if doc.is_markdown() && doc.rel != inventory.home.readme {
                inventory.add_headings(doc, register);
            }
        }
        inventory
            .entries
            .sort_by(|a, b| (&a.site.file, a.site.line).cmp(&(&b.site.file, b.site.line)));
        inventory
    }

    fn add_headings(&mut self, doc: &Document, register: &Register) {
        if doc.parsed.trouble.is_some() {
            self.unreadable.push(doc.rel.clone());
            return;
        }
        let slugs: BTreeMap<_, _> = doc
            .observations
            .iter()
            .filter_map(|obs| match &obs.what {
                Observation::SlugDef { id, .. } => Some((obs.line, id)),
                _ => None,
            })
            .collect();
        for obs in &doc.observations {
            let Observation::Heading { level, text } = &obs.what else {
                continue;
            };
            let (title, id) = if register.shape == Shape::Subject && *level == 2 {
                crate::design::marker(text, "subject:").map_or_else(
                    || (text.clone(), None),
                    |(title, id)| (title.to_owned(), Some(id.to_owned())),
                )
            } else if Some(*level) == register.level {
                (strip_slug(text), slugs.get(&obs.line).copied().cloned())
            } else {
                continue;
            };
            self.entries.push(InventoryEntry {
                id,
                site: Site {
                    file: doc.rel.clone(),
                    line: obs.line,
                },
                title: (!title.is_empty()).then_some(title),
                group: None,
                metadata: BTreeMap::new(),
            });
        }
    }
}
