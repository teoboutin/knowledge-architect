//! The selection a record search reads, computed from its seeds, per
//! #seeded-selection of `spec@plans@scoped-record-search`: which entries of the record an agent grades,
//! and the groups of `path@query@src/graph.rs` restricted to them.
//!
//! - **V1**: the seeds, every entry that cites a seed and every entry a seed cites, one hop in
//!   both directions over every citation, since reliance sometimes runs against the citation. A
//!   `**Relies on:**` list narrows nothing: every item it holds is cited in the body, so following
//!   the lists alone could only drop an edge. A goal seed and a principle seed are not expanded,
//!   and no goal or principle is selected through a hop: goals are graded whole by the goal agents
//!   whatever the selection, and principles by the principle agents where in scope.
//! - **The attached standing entries**: the `rejected` entries a unit entry of V1 cites, and the
//!   issues and tripwires that cite one, whatever their search unit.
//! - **The pull-ins**, each selected alone: no hop from it, and no entry attached through it.
//! - **A declared register's `search-whole-for` rule**: every entry of the register where the work
//!   touches a Component the rule names, each selected alone, as a pull-in is, since a hop from
//!   every entry of a register would grow the selection with the register's size.
//! - **Every goal**, and **every principle in scope**: one whose `**Constrains:**` list names `*`
//!   or a Component the work touches, a principle seed, and a principle pull-in, which is read
//!   whole as every pull-in is, and only a principle agent reads a principle whole.
//!
//! The restriction keeps the grouping: each cluster keeps its selected entries, and a selected
//! entry whose cluster keeps no unit entry goes to its search unit's remainder. A head that no
//! group grades and that an attached issue or tripwire cites is given whole to every agent whose
//! graded entries cite it, the agent of that issue or tripwire among them; every other entry a graded entry cites that no group grades is given by its title
//! line, as [`Graph::cited_titles`] says.
//!
//! A pure function of the graph, so a test states its project as text, as the tests of
//! `path@query@src/graph.rs` do.

use std::collections::{BTreeMap, BTreeSet};

use crate::graph::{remainder_group, Graph, Group, GroupKind, Role};

/// What a search asks of the selection: indices into the graph's entries, and Components and
/// registers by name.
pub(crate) struct Asked<'a> {
    /// The seeds, given by `--seed` and `--seeds-from`.
    pub seeds: &'a BTreeSet<usize>,
    /// The pull-ins.
    pub pull_ins: &'a BTreeSet<usize>,
    /// The Components the work touches.
    pub touched: &'a BTreeSet<String>,
    /// Each register's `search-whole-for` rule, by the register's name; a register with no rule is
    /// absent or maps to an empty list.
    pub whole_for: &'a BTreeMap<String, Vec<String>>,
}

/// The entries a search's agents grade, and those they are given whole beside them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Selection {
    /// Every entry an agent grades.
    pub graded: BTreeSet<usize>,
    /// The heads no agent grades that an attached issue or tripwire cites, given whole to every
    /// agent whose graded entries cite one, the agent of that issue or tripwire among them.
    pub given_whole: BTreeSet<usize>,
}

/// The selection of `graph` that `asked` gives, as the module's documentation states it.
pub(crate) fn select(graph: &Graph, asked: &Asked) -> Selection {
    let role = |i: usize| graph.entries[i].role;
    let near = |map: &BTreeMap<usize, BTreeSet<usize>>, i: usize| -> Vec<usize> {
        map.get(&i).into_iter().flatten().copied().collect()
    };
    let mut v1: BTreeSet<usize> = asked.seeds.clone();
    for &seed in asked.seeds {
        if matches!(role(seed), Role::Goal | Role::Principle) {
            continue;
        }
        for n in near(&graph.cites, seed)
            .into_iter()
            .chain(near(&graph.cited_by, seed))
        {
            if !matches!(role(n), Role::Goal | Role::Principle) {
                v1.insert(n);
            }
        }
    }
    let mut attached: BTreeSet<usize> = BTreeSet::new();
    for &i in v1.iter().filter(|&&i| role(i) == Role::Unit) {
        attached.extend(
            near(&graph.cites, i)
                .into_iter()
                .filter(|&c| role(c) == Role::Rejected),
        );
        attached.extend(
            near(&graph.cited_by, i)
                .into_iter()
                .filter(|&c| matches!(role(c), Role::Issue | Role::Tripwire)),
        );
    }
    let mut graded: BTreeSet<usize> = v1.union(&attached).copied().collect();
    graded.extend(asked.pull_ins);
    for (i, entry) in graph.entries.iter().enumerate() {
        let whole_register = asked
            .whole_for
            .get(entry.key.0.name())
            .is_some_and(|named| named.iter().any(|c| asked.touched.contains(c)));
        let in_scope = entry.role == Role::Principle
            && entry
                .constrains
                .iter()
                .any(|c| c == "*" || asked.touched.contains(c));
        if whole_register || in_scope || entry.role == Role::Goal {
            graded.insert(i);
        }
    }
    // Every head an attached issue or tripwire cites stays readable beside it, whole, where no
    // agent grades it: the attached entry is judged beside the heads it strains.
    let given_whole: BTreeSet<usize> = attached
        .iter()
        .filter(|&&a| matches!(role(a), Role::Issue | Role::Tripwire))
        .flat_map(|&a| near(&graph.cites, a))
        .filter(|&c| role(c) == Role::Unit && !graded.contains(&c))
        .collect();
    Selection {
        graded,
        given_whole,
    }
}

/// `graph` with its groups restricted to the entries `selection` grades.
///
/// A cluster keeps its selected entries where one of them is a unit entry; where none is, its
/// selected entries go to the remainder of its search unit, but those a kept cluster holds. A
/// remainder, a goals file and a principles file keep their selected entries. A group left with
/// no entry is dropped. The entries, the citations and the goals' title lines are the whole
/// record's, so an index names the same entry in both graphs.
pub(crate) fn restrict(graph: &Graph, selection: &Selection) -> Graph {
    let kept = |group: &Group| -> Vec<usize> {
        group
            .entries
            .iter()
            .copied()
            .filter(|i| selection.graded.contains(i))
            .collect()
    };
    let mut groups: Vec<Group> = Vec::new();
    let mut files: Vec<Group> = Vec::new();
    let mut moved: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    for group in &graph.groups {
        let entries = kept(group);
        match group.kind {
            GroupKind::Cluster if entries.iter().any(|&i| graph.entries[i].role == Role::Unit) => {
                groups.push(Group {
                    entries,
                    ..group.clone()
                })
            }
            GroupKind::Cluster | GroupKind::Remainder => {
                moved.entry(group.unit.clone()).or_default().extend(entries)
            }
            GroupKind::Goals | GroupKind::Principles if !entries.is_empty() => files.push(Group {
                entries,
                ..group.clone()
            }),
            GroupKind::Goals | GroupKind::Principles => {}
        }
    }
    let in_clusters: BTreeSet<usize> = groups
        .iter()
        .flat_map(|g| g.entries.iter().copied())
        .collect();
    for (unit, members) in moved {
        let members: Vec<usize> = members.difference(&in_clusters).copied().collect();
        if !members.is_empty() {
            groups.push(remainder_group(unit, members, &graph.entries));
        }
    }
    groups.extend(files);
    let held = groups
        .iter()
        .flat_map(|g| g.entries.iter().copied())
        .collect();
    Graph {
        entries: graph.entries.clone(),
        groups,
        cites: graph.cites.clone(),
        cited_by: graph.cited_by.clone(),
        given_whole: selection.given_whole.clone(),
        held,
        titles: graph.titles.clone(),
    }
}

#[cfg(test)]
pub(crate) mod tests;
