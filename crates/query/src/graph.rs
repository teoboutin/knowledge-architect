//! The grouping of the record a search reads: which entries are read together, and which agent
//! reads them. The groups are built over the whole record, and a search's selection,
//! `path@query@src/selection.rs`, restricts them to the entries it holds.
//!
//! The record is every entry of every register but the plan registers. Every Component and every
//! location the manifest declares is a **search unit**, and an entry belongs to the search unit of
//! its anchor; an anchor the tool constructs, the entry anchor of a Directory register or `plans`,
//! belongs to the search unit that holds its home. Inside each search unit, its entries are grouped
//! into clusters, each rooted at a unit of a unit register, which is `design` or any register a
//! project declares: a unit holds the entries a piece of work reads together, a level-two subject
//! of a design home, or a group of a file register. A cluster adds to its unit the `rejected`
//! entries of its search unit that the unit's entries cite, and the issues and tripwires of its
//! search unit that cite them. What no cluster holds, its goals, principles and assumptions apart,
//! is the search unit's remainder, one group. The goals are grouped apart, one group per goals file of a
//! search unit, with file and section introductions and, where the goals home is a
//! directory, the home's `README.md`, given once per agent, and read by goal agents; the
//! principles and the assumptions likewise, one group per file, each kind under its own heading
//! and with its own home's introduction, both packed into one family of foundations agents.
//!
//! A cluster agent is given, beside the entries it grades, what it reads and does not grade: the
//! **context entries**, every head, entry of a declared register or `rejected` entry an entry it
//! grades cites, that it does not grade itself and that another agent grades or the selection
//! gives whole, per `design@query@context-entries-given-whole`; the **title lines** of the other
//! entries its graded entries cite, a principle, an assumption or an entry no agent grades; and the title lines
//! of the goals, which the project's root alone carries.
//!
//! The groups are then packed into agents under a bound in words, by search unit, as [`plan`]
//! says. Everything here is a pure function of the model and the entity table, so a test states its
//! project as text, as the tests of `path@model@src/records.rs` do.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use crate::model::declared::{
    Registers, Shape, ASSUMPTION_REGISTER, GOAL_REGISTER, ISSUE_REGISTER, PRINCIPLE_REGISTER,
    REJECTED_REGISTER, TRIPWIRE_REGISTER,
};
use crate::model::document::Observation;
use crate::model::table::{self, EntryKey, Record};
use crate::model::table::{Anchors, Applicability, Entities, Kind, ScopeProblem};
use crate::model::{slashed, Document, Model};

/// What an entry is in a search: a member of a unit, one of the three kinds a cluster gathers
/// around its unit, or a goal, a principle or an assumption, which a cluster never holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Role {
    Unit,
    Goal,
    Principle,
    Assumption,
    Rejected,
    Issue,
    Tripwire,
}

impl Role {
    /// The word `agents.txt` writes for the role.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Role::Unit => "unit",
            Role::Goal => "goal",
            Role::Principle => "principle",
            Role::Assumption => "assumption",
            Role::Rejected => "rejected",
            Role::Issue => "issue",
            Role::Tripwire => "tripwire",
        }
    }

    fn of(kind: &Kind) -> Role {
        match kind.name() {
            GOAL_REGISTER => Role::Goal,
            PRINCIPLE_REGISTER => Role::Principle,
            ASSUMPTION_REGISTER => Role::Assumption,
            REJECTED_REGISTER => Role::Rejected,
            ISSUE_REGISTER => Role::Issue,
            TRIPWIRE_REGISTER => Role::Tripwire,
            _ => Role::Unit,
        }
    }

    /// Whether an entry of this role is given whole as a context entry where an entry an agent
    /// grades cites it and another agent grades it: a head, an entry of a declared register, or a
    /// `rejected` entry. A principle or an assumption is given by its title line, as a goal is.
    fn is_context(self) -> bool {
        matches!(self, Role::Unit | Role::Rejected)
    }
}

/// One entry of the record.
#[derive(Clone, Debug)]
pub(crate) struct Entry {
    pub kind: Kind,
    pub role: Role,
    pub record: Record,
    /// The text a searcher is given of the entry: its body, an issue's up to its supplement with
    /// the line that stands for the rest, per `crate::show::body_without_supplement`.
    pub given: String,
    /// The whitespace-separated tokens of `given`, which is what the searcher reads.
    pub words: usize,
    /// The search unit the entry belongs to, by its anchor's name.
    pub unit: String,
    /// A principle's or an assumption's typed applicability, as the model reads it, with every
    /// problem that made it uncertain; `None` for every other entry.
    pub applicability: Option<Result<Applicability, Vec<ScopeProblem>>>,
}

impl Role {
    /// Whether the role is one of the two scoped foundational kinds, graded whole by a
    /// foundations agent where its applicability selects it, and never reached by a hop.
    pub(crate) fn is_scoped(self) -> bool {
        matches!(self, Role::Principle | Role::Assumption)
    }

    /// Whether a hop never reaches or leaves an entry of the role: a goal or a scoped kind.
    pub(crate) fn is_foundational(self) -> bool {
        self == Role::Goal || self.is_scoped()
    }
}

/// The same borrowed key for a definition and a reference. A record supplies its
/// own anchor and id so an index cannot carry a second, conflicting copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Key<'a> {
    pub kind: &'a Kind,
    pub anchor: &'a str,
    pub id: &'a str,
}

impl<'a> From<&'a EntryKey> for Key<'a> {
    fn from((kind, anchor, id): &'a EntryKey) -> Self {
        Self { kind, anchor, id }
    }
}

impl Key<'_> {
    pub(crate) fn reference(self) -> String {
        table::spelled(self.kind.name(), self.anchor, self.id)
    }
}

impl Entry {
    pub(crate) fn key(&self) -> Key<'_> {
        Key {
            kind: &self.kind,
            anchor: &self.record.anchor,
            id: &self.record.id,
        }
    }

    pub(crate) fn reference(&self) -> String {
        self.key().reference()
    }

    /// The words of the entry's title line, the heading's statement without its slug.
    pub(crate) fn title_words(&self) -> usize {
        self.record.title.split_whitespace().count()
    }
}

/// What a group is. Ordered so a set of homes can be keyed by the kind that names their source.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum GroupKind {
    /// A unit with what it gathers.
    Cluster,
    /// What no cluster of a search unit holds, its goals, principles and assumptions apart.
    Remainder,
    /// The goals of one goals file of a search unit.
    Goals,
    /// The principles of one principles file, the root's, graded whole by a foundations agent and
    /// packed as the goals are.
    Principles,
    /// The assumptions of one assumptions file, the root's, packed in the principles' family, so
    /// one reader may grade both scoped kinds under the bound.
    Assumptions,
}

impl GroupKind {
    /// The heading a reader is given for a group of the kind.
    pub(crate) fn heading(self) -> &'static str {
        match self {
            GroupKind::Cluster | GroupKind::Remainder => "Cluster",
            GroupKind::Goals => "Goals",
            GroupKind::Principles => "Principles",
            GroupKind::Assumptions => "Assumptions",
        }
    }

    /// Whether the group is a file of a root foundational register, graded whole.
    pub(crate) fn is_foundational(self) -> bool {
        matches!(
            self,
            GroupKind::Goals | GroupKind::Principles | GroupKind::Assumptions
        )
    }
}

/// A cluster, the remainder of a search unit, or a file of foundational entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Group {
    /// What a reader is told the group is: for a cluster, `<anchor> :: <heading>`, or
    /// `<anchor> :: <path>` for a unit with no heading, the anchor being its unit's; for a
    /// foundational file, `<search unit> :: <path>`; for a remainder, `<search unit> ::
    /// (remainder)`.
    pub name: String,
    /// The order of two groups of one load, each part compared as bytes: for a cluster, its unit's
    /// anchor, path and heading; for a foundational file, its search unit and its path;
    /// for a remainder, its search unit and `(remainder)`.
    pub key: (String, String, String),
    /// The search unit the group belongs to.
    pub unit: String,
    pub kind: GroupKind,
    /// The entries the group's agent grades, indices into [`Graph::entries`]: a cluster's unit
    /// entries in the order they are written, then its `rejected` entries, its issues and its
    /// tripwires, each by reference; a remainder's by role, then by reference; a foundational
    /// file's in the order they are written.
    pub entries: Vec<usize>,
    /// Introduction before the first section or entry of a foundational file.
    pub prose: String,
    /// Optional level-two introductions by source line, before restricting the selection.
    pub sections: BTreeMap<u32, String>,
    /// For a file of a goals, principles or assumptions home of the directory shape, the text of
    /// the home's `README.md`, which holds what the entries share and no entry; empty otherwise.
    /// The home is the root's one home of the group's register, so the group's kind names its
    /// source: an agent reads, and its load counts, each home once, even where two homes hold the
    /// same text.
    pub home_prose: String,
}

impl Group {
    /// Pair each selected entry with the introduction to deliver immediately before it.
    /// Selection can omit the first entry of a section, or even an entire section.
    pub(crate) fn reading_order<'a>(
        &'a self,
        entries: &'a [Entry],
    ) -> impl Iterator<Item = (usize, Option<&'a str>)> {
        let mut previous = None;
        self.entries.iter().map(move |&i| {
            let line = entries[i].record.site.line;
            let intro = self
                .sections
                .range(..line)
                .next_back()
                .and_then(|(&start, text)| {
                    (previous.replace(start) != Some(start)).then_some(text.as_str())
                });
            (i, intro)
        })
    }
}

/// Every entry of the record and every group it is read in: the whole record as [`graph`]
/// builds it, or a selection of it as `path@query@src/selection.rs` restricts it, whose groups
/// hold the selected entries alone and whose `entries`, `cites` and `cited_by` stay the whole
/// record's, so an index names one entry in both.
#[derive(Clone, Debug)]
pub(crate) struct Graph {
    pub entries: Arc<[Entry]>,
    pub groups: Vec<Group>,
    /// For each entry, by index, the entries of the record it cites.
    pub cites: Arc<BTreeMap<usize, BTreeSet<usize>>>,
    /// For each entry, by index, the entries of the record that cite it.
    pub cited_by: Arc<BTreeMap<usize, BTreeSet<usize>>>,
    /// The entries no group grades that an agent is given whole where an entry it grades cites
    /// them, as a context entry is: the heads cited by an issue or a tripwire a selection attached.
    /// Empty for the whole record, where every entry is graded.
    pub given_whole: BTreeSet<usize>,
    /// Every entry some group grades, as the groups hold them.
    pub held: BTreeSet<usize>,
    /// For each search unit, by name, the goals whose title lines an agent holding it is given:
    /// the root's, since the root alone carries the register `goal`, in the order they are
    /// written. Every unit holds the same list, kept per unit so `title_lines` reads it by unit.
    pub titles: Arc<BTreeMap<String, Vec<usize>>>,
}

impl Graph {
    /// The entries the groups grade, each once.
    fn graded(&self, groups: &[usize]) -> BTreeSet<usize> {
        groups
            .iter()
            .flat_map(|&g| self.groups[g].entries.iter().copied())
            .collect()
    }

    /// The context entries of an agent given `groups`: every head, entry of a declared register or
    /// `rejected` entry an entry they grade cites, that none of them grades, and that another
    /// group grades or the graph gives whole, by reference.
    pub(crate) fn context(&self, groups: &[usize]) -> Vec<usize> {
        let graded = self.graded(groups);
        let out: BTreeSet<usize> = self
            .cited_outside(&graded)
            .filter(|&c| {
                self.entries[c].role.is_context()
                    && (self.held.contains(&c) || self.given_whole.contains(&c))
            })
            .collect();
        sorted_by_reference(out, &self.entries)
    }

    /// The entries an agent given `groups` holds by their title line alone, per
    /// `design@query@context-entries-given-whole`: every entry but a goal that an
    /// entry they grade cites, that none of them grades, and that is no context entry: a
    /// principle or assumption, whatever grades it, and an entry no group grades and the graph does not give
    /// whole. An issue or a tripwire another group grades is given nothing, as a context entry
    /// never is one. Empty over the whole record but for the principles and assumptions, since every entry is
    /// graded there.
    pub(crate) fn cited_titles(&self, groups: &[usize]) -> Vec<usize> {
        let graded = self.graded(groups);
        let out: BTreeSet<usize> = self
            .cited_outside(&graded)
            .filter(|&c| match self.entries[c].role {
                Role::Goal => false,
                Role::Principle | Role::Assumption => true,
                _ => !self.held.contains(&c) && !self.given_whole.contains(&c),
            })
            .collect();
        sorted_by_reference(out, &self.entries)
    }

    /// Every entry an entry of `graded` cites that `graded` does not hold.
    fn cited_outside<'a>(
        &'a self,
        graded: &'a BTreeSet<usize>,
    ) -> impl Iterator<Item = usize> + 'a {
        graded
            .iter()
            .flat_map(|i| self.cites.get(i).into_iter().flatten().copied())
            .filter(|c| !graded.contains(c))
    }

    /// The goals whose title lines an agent given `groups` holds: those of the search unit of
    /// each cluster and remainder among them, each once, in the order of the groups. A goal
    /// agent holds none, since it reads its goals whole, and neither does a foundations agent,
    /// packed as a goal agent is.
    pub(crate) fn title_lines(&self, groups: &[usize]) -> Vec<usize> {
        let mut seen: BTreeSet<usize> = BTreeSet::new();
        let mut out = Vec::new();
        for &g in groups {
            let group = &self.groups[g];
            if group.kind.is_foundational() {
                continue;
            }
            for &goal in self.titles.get(&group.unit).into_iter().flatten() {
                if seen.insert(goal) {
                    out.push(goal);
                }
            }
        }
        out
    }

    /// The load of one agent given `groups`, as if they were one group: the words of the entries
    /// it grades, of its context entries, of its goals' title lines and of the title lines of the
    /// entries it cites, each once, the prose of each foundational file among them, and the
    /// goals home's `README.md` once where a goals group among them holds it.
    pub(crate) fn load(&self, groups: &[usize]) -> usize {
        let graded: usize = self
            .graded(groups)
            .iter()
            .map(|&i| self.entries[i].words)
            .sum();
        let context: usize = self
            .context(groups)
            .iter()
            .map(|&i| self.entries[i].words)
            .sum();
        let titles: usize = self
            .title_lines(groups)
            .iter()
            .chain(self.cited_titles(groups).iter())
            .map(|&i| self.entries[i].title_words())
            .sum();
        let distinct: BTreeSet<usize> = groups.iter().copied().collect();
        let prose: usize = distinct
            .iter()
            .map(|&g| {
                let group = &self.groups[g];
                let sections: usize = group
                    .reading_order(&self.entries)
                    .filter_map(|(_, text)| text)
                    .map(|text| text.split_whitespace().count())
                    .sum();
                group.prose.split_whitespace().count() + sections
            })
            .sum();
        // By source, the home of the group's register, never by text: two homes holding the same
        // text are both delivered, so both are charged.
        let homes: BTreeSet<(GroupKind, &str)> = distinct
            .iter()
            .map(|&g| (self.groups[g].kind, self.groups[g].home_prose.as_str()))
            .collect();
        let home_prose: usize = homes
            .iter()
            .map(|(_, t)| t.split_whitespace().count())
            .sum();
        graded + context + titles + prose + home_prose
    }

    /// The words of the entries one group grades, which the notice of a group above the bound
    /// weighs: a split of its subject reduces them, and not its context.
    pub(crate) fn own_words(&self, group: usize) -> usize {
        self.groups[group]
            .entries
            .iter()
            .map(|&i| self.entries[i].words)
            .sum()
    }
}

/// The kinds of the record: every register but the plan register and the item register.
pub(crate) fn record_kinds(registers: &Registers) -> Vec<Kind> {
    registers
        .all()
        .iter()
        .filter(|r| !matches!(r.shape, Shape::Plan | Shape::Section))
        .map(|r| Kind::new(&r.name))
        .collect()
}

/// The record's entries, grouped into clusters, remainders and goals files, each inside its
/// search unit; `command` is the project's declared command, which the line standing for an
/// issue's supplement names.
pub(crate) fn graph(model: &Model, anchors: &Anchors, entities: &Entities, command: &str) -> Graph {
    let kinds = record_kinds(anchors.registers());
    let mut entries: Vec<Entry> = Vec::new();
    for kind in &kinds {
        for record in table::records(model, anchors, entities, kind) {
            let given = crate::show::body_without_supplement(
                &table::spelled(kind.name(), &record.anchor, &record.id),
                &record,
                command,
            );
            let words = given.split_whitespace().count();
            let unit = search_unit(anchors, &record.anchor);
            let role = Role::of(kind);
            // The model's typed reading, so the selection reads the Components the check of the
            // declaration judges, and keeps its problems to include the entry conservatively.
            let applicability = role
                .is_scoped()
                .then(|| Applicability::read(model, anchors, &record.site));
            entries.push(Entry {
                kind: kind.clone(),
                role,
                record,
                given,
                words,
                unit,
                applicability,
            });
        }
    }
    let index: BTreeMap<Key<'_>, usize> = entries
        .iter()
        .enumerate()
        .map(|(i, e)| (e.key(), i))
        .collect();
    let edges: Vec<(usize, usize)> = table::edges(model, anchors, entities, &kinds)
        .into_iter()
        .filter_map(|(from, to)| {
            Some((*index.get(&Key::from(&from))?, *index.get(&Key::from(&to))?))
        })
        .collect();
    let mut cites: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    let mut cited_by: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    for &(from, to) in &edges {
        cites.entry(from).or_default().insert(to);
        cited_by.entry(to).or_default().insert(from);
    }

    let by_path: BTreeMap<&Path, &Document> = model
        .documents()
        .iter()
        .map(|d| (d.rel.as_path(), d))
        .collect();
    let mut units: BTreeMap<(String, String, String), (String, Vec<usize>)> = BTreeMap::new();
    for (i, entry) in entries.iter().enumerate() {
        if entry.role != Role::Unit {
            continue;
        }
        let (key, name) = unit_key(entry, anchors, &by_path);
        units
            .entry(key)
            .or_insert_with(|| (name, Vec::new()))
            .1
            .push(i);
    }

    let mut groups = Vec::new();
    let mut held: BTreeSet<usize> = BTreeSet::new();
    for (key, (unit_name, mut members)) in units {
        members.sort_by(|&a, &b| {
            let (sa, sb) = (&entries[a].record.site, &entries[b].record.site);
            (&sa.file, sa.line).cmp(&(&sb.file, sb.line))
        });
        // Every member of a unit has the unit's anchor, so one search unit.
        let search = entries[members[0]].unit.clone();
        let unit: BTreeSet<usize> = members.iter().copied().collect();
        let gathered = |role: Role| -> Vec<usize> {
            let mut out: BTreeSet<usize> = BTreeSet::new();
            for &m in &unit {
                let near = match role {
                    // A standing entry joins by citing the unit; a rejected entry by being cited
                    // from it.
                    Role::Issue | Role::Tripwire => cited_by.get(&m),
                    _ => cites.get(&m),
                };
                // Only the search unit's own: an entry of another search unit is graded there,
                // and reaches this cluster's agent as a context entry where the cluster cites it.
                out.extend(
                    near.into_iter()
                        .flatten()
                        .filter(|&&n| entries[n].role == role && entries[n].unit == search),
                );
            }
            sorted_by_reference(out, &entries)
        };
        let mut list = members.clone();
        list.extend(gathered(Role::Rejected));
        list.extend(gathered(Role::Issue));
        list.extend(gathered(Role::Tripwire));
        held.extend(list.iter().copied());
        groups.push(Group {
            name: format!("{} :: {unit_name}", key.0),
            key,
            unit: search,
            kind: GroupKind::Cluster,
            entries: list,
            prose: String::new(),
            sections: BTreeMap::new(),
            home_prose: String::new(),
        });
    }

    let mut remainder: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut files: BTreeMap<(Role, String, String), Vec<usize>> = BTreeMap::new();
    for (i, entry) in entries.iter().enumerate() {
        if entry.role.is_foundational() {
            files
                .entry((
                    entry.role,
                    entry.unit.clone(),
                    slashed(&entry.record.site.file),
                ))
                .or_default()
                .push(i);
        } else if !held.contains(&i) {
            remainder.entry(entry.unit.clone()).or_default().push(i);
        }
    }
    for (unit, members) in remainder {
        groups.push(remainder_group(unit, members, &entries));
    }
    // Each root foundational home's `README.md` where the home is a directory: what its entries
    // share, such as the definitions of their terms, which no file's text above its first entry
    // holds, per `design@query@goal-context-once`.
    let home_readme = |role: Role| -> String {
        anchors
            .instances()
            .into_iter()
            .find(|(anchor, register, _)| {
                anchor.name == anchors.root_name() && register.name == role.word()
            })
            .and_then(|(_, _, home)| {
                by_path
                    .get(home.readme.as_path())
                    .map(|d| d.text.trim().to_string())
            })
            .unwrap_or_default()
    };
    let mut titles: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for ((role, unit, file), mut members) in files {
        members.sort_by_key(|&i| entries[i].record.site.line);
        let first = entries[members[0]].record.site.line;
        let (prose, sections) = by_path
            .get(entries[members[0]].record.site.file.as_path())
            .map(|doc| foundation_context(doc, first))
            .unwrap_or_default();
        groups.push(Group {
            name: format!("{unit} :: {file}"),
            key: (unit.clone(), file, String::new()),
            unit,
            kind: match role {
                Role::Goal => GroupKind::Goals,
                Role::Assumption => GroupKind::Assumptions,
                _ => GroupKind::Principles,
            },
            entries: members,
            prose,
            sections,
            home_prose: home_readme(role),
        });
    }
    // The goals are the root's alone, per `design@query@goal-context-once`, so every search unit
    // is given the same title lines.
    let root = anchors.root_name();
    let mut root_goals: Vec<usize> = (0..entries.len())
        .filter(|&i| entries[i].role == Role::Goal && entries[i].unit == root)
        .collect();
    root_goals.sort_by(|&a, &b| {
        let (sa, sb) = (&entries[a].record.site, &entries[b].record.site);
        (&sa.file, sa.line).cmp(&(&sb.file, sb.line))
    });
    for anchor in anchors.all().iter().filter(|a| a.constructed.is_none()) {
        titles.insert(anchor.name.clone(), root_goals.clone());
    }
    let held = groups
        .iter()
        .flat_map(|g| g.entries.iter().copied())
        .collect();
    Graph {
        entries: entries.into(),
        groups,
        cites: Arc::new(cites),
        cited_by: Arc::new(cited_by),
        given_whole: BTreeSet::new(),
        held,
        titles: Arc::new(titles),
    }
}

/// The remainder of the search unit `unit`, holding `members`, ordered by role, then by reference.
pub(crate) fn remainder_group(unit: String, mut members: Vec<usize>, entries: &[Entry]) -> Group {
    members.sort_by(|&a, &b| {
        (entries[a].role, entries[a].reference()).cmp(&(entries[b].role, entries[b].reference()))
    });
    Group {
        name: format!("{unit} :: (remainder)"),
        key: (unit.clone(), String::new(), "(remainder)".to_string()),
        unit,
        kind: GroupKind::Remainder,
        entries: members,
        prose: String::new(),
        sections: BTreeMap::new(),
        home_prose: String::new(),
    }
}

/// The search unit of the anchor `name`: the anchor itself where the manifest declares it; for an
/// entry anchor of a Directory register, the search unit of the anchor that carries the register;
/// for another anchor the tool constructs, `plans` or a spec, the deepest declared anchor whose path
/// holds it, a Component on a tie, as `Anchors::owning` decides a document's anchor, per
/// `design@query@constructed-anchor-in-its-home-s-unit`.
fn search_unit(anchors: &Anchors, name: &str) -> String {
    let mut current = anchors.by_name(name);
    while let Some(anchor) = current {
        if anchor.constructed.is_none() {
            return anchor.name.clone();
        }
        current = match &anchor.entry_of {
            Some(of) => anchors.by_name(&of.parent),
            None => anchors
                .all()
                .iter()
                .filter(|d| d.constructed.is_none() && anchor.path.starts_with(&d.path))
                .max_by_key(|d| (d.path.components().count(), d.is_component)),
        };
    }
    // An anchor no declaration reaches, which the entity table never places an entry in.
    name.to_string()
}

/// Keep the file introduction separate from qualifications scoped to a section.
/// Use the model's headings so Markdown examples cannot create sections.
fn foundation_context(doc: &Document, first: u32) -> (String, BTreeMap<u32, String>) {
    let lines: Vec<_> = doc.text.lines().collect();
    let mut end = lines.len();
    let mut sections = BTreeMap::new();
    for obs in doc.observations.iter().rev() {
        if let Observation::Heading {
            level: level @ 1..=3,
            ..
        } = obs.what
        {
            let start = obs.line as usize - 1;
            if level == 2 {
                sections.insert(obs.line, lines[start..end].join("\n"));
            }
            end = start;
        }
    }
    let before = sections.keys().next().copied().unwrap_or(first).min(first);
    (lines[..before as usize - 1].join("\n"), sections)
}

/// The unit an entry of a unit register belongs to, as its key and its name.
///
/// A heading register whose entries sit at level 3 or deeper is cut at the nearest heading above
/// an entry that is shallower than the entries, in each file of its home, so a design home is cut
/// at its level-two subjects, in a single file or in each subdocument. Each such heading is a unit
/// of its own, keyed by its line, so two subjects of one text stay two units. A unit is named by
/// its heading's text where the heading sits one level above the entries; the entries under a
/// file's first heading, its title, or under no heading are named by the file; under any other
/// shallower heading, by the file and that heading. A heading register at level 2 has no heading
/// above its entries but the title, so each file is one unit. A file register is cut at its group
/// subdirectories, and the entries at the top of its home are one unit. A Directory register's
/// entries are one unit per anchor that carries it.
fn unit_key(
    entry: &Entry,
    anchors: &Anchors,
    by_path: &BTreeMap<&Path, &Document>,
) -> ((String, String, String), String) {
    let Key { kind, anchor, .. } = entry.key();
    let register = anchors.registers().by_name(kind.name());
    let home = anchors.by_name(anchor).and_then(|a| anchors.home(a, kind));
    let site = &entry.record.site;
    let whole = |path: &Path| {
        let text = slashed(path);
        ((anchor.to_owned(), text.clone(), String::new()), text)
    };
    match register.map(|r| (r.shape, r.level)) {
        Some((Shape::File, _)) => {
            let dir = home.map(|h| h.dir).unwrap_or_default();
            match &entry.record.group {
                Some(group) => whole(&dir.join(group)),
                None => whole(&dir),
            }
        }
        Some((Shape::Directory, _)) => whole(&home.map(|h| h.dir).unwrap_or_default()),
        Some((_, Some(level))) if level >= 3 => {
            let file = slashed(&site.file);
            let above = by_path
                .get(site.file.as_path())
                .and_then(|doc| shallower_above(doc, site.line, level));
            match above {
                None => whole(&site.file),
                Some((at, n, text, first)) => {
                    let name = if n == level - 1 {
                        text
                    } else if first {
                        file.clone()
                    } else {
                        format!("{file} :: {text}")
                    };
                    ((anchor.to_owned(), file, format!("{at:010}")), name)
                }
            }
        }
        _ => whole(&site.file),
    }
}

/// The nearest heading above `line` shallower than `level`: its line, its level, its text, and
/// whether it is the document's first heading.
fn shallower_above(doc: &Document, line: u32, level: u8) -> Option<(u32, u8, String, bool)> {
    let headings: Vec<(u32, u8, &String)> = doc
        .observations
        .iter()
        .filter_map(|l| match &l.what {
            Observation::Heading { level: n, text } => Some((l.line, *n, text)),
            _ => None,
        })
        .collect();
    let first = headings.first().map(|h| h.0);
    headings
        .iter()
        .rev()
        .find(|(at, n, _)| *at < line && *n < level)
        .map(|&(at, n, text)| (at, n, text.clone(), Some(at) == first))
}

fn sorted_by_reference(set: BTreeSet<usize>, entries: &[Entry]) -> Vec<usize> {
    let mut out: Vec<usize> = set.into_iter().collect();
    out.sort_by_key(|&i| entries[i].reference());
    out
}

/// One agent of a plan: the groups it is given, and the items they were packed as, each with its
/// label and its load.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Agent {
    /// Indices into [`Graph::groups`], in the order the agent reads them.
    pub groups: Vec<usize>,
    /// `unit <name>` for a search unit packed whole, or a group's name for a group of a split
    /// search unit, each with the load `pack` weighed it by. Their sum is the agent's summed load.
    pub items: Vec<(String, usize)>,
}

/// Which agent reads which groups.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Plan {
    /// The cluster agents, then the goal agents, then the foundations agents, numbered from 1 in
    /// this order.
    pub agents: Vec<Agent>,
    /// The groups of a split search unit whose load is above the bound, each on an agent alone.
    pub above: Vec<usize>,
}

/// Packs the groups into agents under `bound`, the bound left once the work's words are counted,
/// clusters and remainders into cluster agents, goals files into goal agents and principles and
/// assumptions files together into foundations agents, by search unit.
///
/// A search unit's load is [`Graph::load`] of all its groups of one family. A search unit whose
/// load exceeds half the bound gets agents of its own: one where its load fits the bound, else its
/// groups spread by [`pack`] over as many agents as the bound needs, after [`assign`] has left each
/// of its entries in one cluster. The search units whose load is at most half the bound are packed
/// together whole by [`pack`], each as one item of its load. Half the bound is the one point where
/// the rule only keeps a small search unit out of a large one's agent: two search units above it
/// can never share an agent anyway. In each family, the agents of the shared packing come first,
/// then those of each search unit with agents of its own, in the order of the search units' names.
pub(crate) fn plan(graph: &mut Graph, bound: usize) -> Plan {
    let mut agents: Vec<Agent> = Vec::new();
    let mut above: Vec<usize> = Vec::new();
    // The three families of agents, each packed apart: the cluster agents, then the goal agents,
    // then the foundations agents, which read principles and assumptions together.
    let families: [fn(GroupKind) -> bool; 3] = [
        |k| matches!(k, GroupKind::Cluster | GroupKind::Remainder),
        |k| k == GroupKind::Goals,
        |k| matches!(k, GroupKind::Principles | GroupKind::Assumptions),
    ];
    for family in families {
        let mut by_unit: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (g, group) in graph.groups.iter().enumerate() {
            if family(group.kind) {
                by_unit.entry(group.unit.clone()).or_default().push(g);
            }
        }
        let mut small: Vec<(String, Vec<usize>, usize)> = Vec::new();
        let mut large: Vec<(String, Vec<usize>, usize)> = Vec::new();
        for (unit, groups) in by_unit {
            let load = graph.load(&groups);
            if load * 2 > bound {
                large.push((unit, groups, load));
            } else {
                small.push((unit, groups, load));
            }
        }
        let loads: Vec<(usize, (String, String, String))> = small
            .iter()
            .map(|(unit, _, load)| (*load, (unit.clone(), String::new(), String::new())))
            .collect();
        for members in pack(&loads, bound).agents {
            agents.push(Agent {
                groups: members
                    .iter()
                    .flat_map(|&u| small[u].1.iter().copied())
                    .collect(),
                items: members
                    .iter()
                    .map(|&u| (format!("unit {}", small[u].0), small[u].2))
                    .collect(),
            });
        }
        for (unit, groups, load) in large {
            if load <= bound {
                agents.push(Agent {
                    groups,
                    items: vec![(format!("unit {unit}"), load)],
                });
                continue;
            }
            assign(graph, &groups);
            let loads: Vec<(usize, (String, String, String))> = groups
                .iter()
                .map(|&g| (graph.load(&[g]), graph.groups[g].key.clone()))
                .collect();
            let packing = pack(&loads, bound);
            for members in packing.agents {
                agents.push(Agent {
                    groups: members.iter().map(|&i| groups[i]).collect(),
                    items: members
                        .iter()
                        .map(|&i| (graph.groups[groups[i]].name.clone(), loads[i].0))
                        .collect(),
                });
            }
            above.extend(packing.above.iter().map(|&i| groups[i]));
        }
    }
    Plan { agents, above }
}

/// Leaves each entry of a split search unit in one of its clusters, before they are packed apart,
/// so that every entry is graded in exactly one agent, per
/// `design@query@shared-entry-in-its-most-tied-cluster`.
///
/// A unit's own entries are in one cluster already; an issue or a tripwire that cites heads of
/// several clusters, and a `rejected` entry that heads of several clusters cite, are in each of
/// them. Each stays in the cluster it is most tied to, the first in the search unit's order on a
/// tie: a standing entry in the cluster holding most of the heads it cites; a `rejected` entry in
/// the cluster holding most of the heads that cite it, the same rule read from the other end of the
/// citation. A `rejected` entry left out of a cluster that cites it reaches that cluster's agent as
/// a context entry where the two clusters are packed into different agents; packed together, the
/// agent grades it in the cluster that kept it. A search unit packed
/// whole needs none of this: its clusters share one agent, which grades an entry they share once.
pub(crate) fn assign(graph: &mut Graph, groups: &[usize]) {
    let clusters: Vec<usize> = groups
        .iter()
        .copied()
        .filter(|&g| graph.groups[g].kind == GroupKind::Cluster)
        .collect();
    let heads: Vec<BTreeSet<usize>> = clusters
        .iter()
        .map(|&g| {
            graph.groups[g]
                .entries
                .iter()
                .copied()
                .filter(|&i| graph.entries[i].role == Role::Unit)
                .collect()
        })
        .collect();
    let mut holders: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (c, &g) in clusters.iter().enumerate() {
        for &i in &graph.groups[g].entries {
            if graph.entries[i].role != Role::Unit {
                holders.entry(i).or_default().push(c);
            }
        }
    }
    for (entry, held_by) in holders.into_iter().filter(|(_, h)| h.len() > 1) {
        let ties = |c: usize| -> usize {
            match graph.entries[entry].role {
                Role::Rejected => heads[c]
                    .iter()
                    .filter(|h| graph.cites.get(h).is_some_and(|s| s.contains(&entry)))
                    .count(),
                _ => graph
                    .cites
                    .get(&entry)
                    .map_or(0, |s| s.intersection(&heads[c]).count()),
            }
        };
        // `max_by_key` keeps the last of equal keys, so the order is reversed to keep the first.
        let keep = held_by
            .iter()
            .copied()
            .rev()
            .max_by_key(|&c| ties(c))
            .expect("an entry held twice has a holder");
        for &c in held_by.iter().filter(|&&c| c != keep) {
            graph.groups[clusters[c]].entries.retain(|&i| i != entry);
        }
    }
}

/// Which item each agent of one packing reads, by index into the loads given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Packing {
    /// One list of item indices per agent, in the order the agents are numbered: the agents of
    /// the items within the bound, then one agent per item above it.
    pub agents: Vec<Vec<usize>>,
    /// The items above the bound, each sent to an agent alone.
    pub above: Vec<usize>,
}

/// Packs items, groups or whole search units, into the fewest agents first-fit-decreasing allows,
/// then spreads them over that many agents, so that the loads sit near their mean rather than at
/// the bound.
///
/// `loads` holds each item's load and the key that orders two items of one load. An item above
/// `bound` goes to an agent alone. The others are placed largest first: first-fit-decreasing
/// fixes the number of agents, then each item goes to the least-loaded agent it fits in, the
/// lowest-numbered among equals. Where the spreading cannot place an item under the bound, the
/// first-fit-decreasing assignment is kept, so the number of agents never grows. One input gives
/// one packing.
pub(crate) fn pack(loads: &[(usize, (String, String, String))], bound: usize) -> Packing {
    let mut order: Vec<usize> = (0..loads.len()).collect();
    order.sort_by(|&a, &b| {
        loads[b]
            .0
            .cmp(&loads[a].0)
            .then_with(|| loads[a].1.cmp(&loads[b].1))
    });
    let (above, within): (Vec<usize>, Vec<usize>) =
        order.into_iter().partition(|&g| loads[g].0 > bound);

    let mut fit: Vec<(usize, Vec<usize>)> = Vec::new();
    for &g in &within {
        match fit.iter_mut().find(|(load, _)| load + loads[g].0 <= bound) {
            Some((load, members)) => {
                *load += loads[g].0;
                members.push(g);
            }
            None => fit.push((loads[g].0, vec![g])),
        }
    }
    let n = fit.len();
    let mut spread: Vec<(usize, Vec<usize>)> = vec![(0, Vec::new()); n];
    let mut spread_holds = true;
    for &g in &within {
        let target = (0..n)
            .filter(|&a| spread[a].0 + loads[g].0 <= bound)
            .min_by_key(|&a| (spread[a].0, a));
        match target {
            Some(a) => {
                spread[a].0 += loads[g].0;
                spread[a].1.push(g);
            }
            None => {
                spread_holds = false;
                break;
            }
        }
    }
    let chosen = if spread_holds { spread } else { fit };
    let mut agents: Vec<Vec<usize>> = chosen.into_iter().map(|(_, members)| members).collect();
    agents.extend(above.iter().map(|&g| vec![g]));
    Packing { agents, above }
}

#[cfg(test)]
mod tests;
