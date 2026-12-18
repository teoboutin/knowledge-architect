//! The labelled lists an entry carries: the `**Applies to:**` list of a principle or an
//! assumption, and the `**Relies on:**` list of a design head, a principle or an assumption.
//!
//! **Every principle and every assumption carries one `**Applies to:**` bullet list**, naming the
//! Components to which it applies: one or more Component names in backticks, or `*`, in backticks,
//! alone, for every Component. An entry without the list, a second list, a list with no item, an
//! item that is not one Component's name or `*` in backticks, and `*` beside another item are each
//! a finding. The reading is the model's, `table::Applicability::read`, so every reader of the list
//! gets the same Components. A list on an entry of any other register is a finding too: no reader
//! acts on a scope declared elsewhere.
//!
//! **The retired label `**Constrains:**` is a finding wherever it stands**, a near spelling of it
//! included, with the migration as its repair: a working tree that still spells it would otherwise
//! seem to declare a scope no reader reads.
//!
//! **A design head, a principle or an assumption may carry one `**Relies on:**` bullet list, its
//! last block**, naming the design heads, principles and assumptions it stands on. The reading is
//! the model's, `table::reliance`: each item is one reference to an entry of those kinds, also
//! cited in the entry's body above the label, named once and not the entry itself, and the list is
//! nonempty and last. An unresolved item is the `references` family's finding on its span. A list on
//! an entry of any other register is a finding, reported once at the entry nearest above it.
//!
//! **A label no check of an entry reads is a finding, for both labels**, in every Markdown
//! document: a list outside every entry of every register, and a line a reader takes for a label
//! that the parse reads as none, such as `**Relies on**:` or a label in a block quote. Either
//! would otherwise hold a list a reader sees and no check judges.
//!
//! This module holds the checks of the lists alone, apart from `references` and `registers`, each
//! a subject of its own.

pub(crate) mod finding;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use crate::model::table::{
    self, Anchors, Entities, FoundationKind, Kind, RelianceReason, ScopeReason,
};
use crate::model::{Found, Manifest, Model};
use crate::Finding;

use super::Inputs;
use finding::{Label, ListsFinding};

/// The kinds whose entries declare applicability.
const SCOPED: [FoundationKind; 2] = [FoundationKind::Principle, FoundationKind::Assumption];

pub(crate) fn check(model: &Model, manifest: &Manifest, inputs: &Inputs) -> Vec<Finding> {
    let anchors = Anchors::of(manifest, inputs.present);
    check_under(model, &anchors)
}

/// The same, over a stated anchor list.
pub(crate) fn check_under(model: &Model, anchors: &Anchors) -> Vec<Finding> {
    let entities = Entities::build(model, anchors);
    let components: Vec<&str> = anchors
        .all()
        .iter()
        .filter(|a| a.is_component)
        .map(|a| a.name.as_str())
        .collect();
    let mut out = applies_to(model, anchors, &entities, &components);
    let scoped = SCOPED.map(|k| Kind::new(k.name()));
    out.extend(elsewhere(
        model,
        anchors,
        &entities,
        Label::AppliesTo,
        &scoped,
    ));
    out.extend(relies_on(model, anchors, &entities));
    out.extend(stray(model, anchors, &entities));
    out.extend(retired(model));
    out
}

/// A finding of the family at a line of `file`.
fn at(kind: ListsFinding, file: &std::path::Path, line: u32) -> Finding {
    Found::at(kind, file, line).into()
}

/// The findings on a label in no place a check reads it, in every Markdown document: a line a
/// reader takes for a label that the parse reads as none, and a list that stands outside every
/// entry of every register, which no check of an entry would read.
fn stray(model: &Model, anchors: &Anchors, entities: &Entities) -> Vec<Finding> {
    let mut out = Vec::new();
    for label in [Label::AppliesTo, Label::ReliesOn] {
        // Every label some entry's section holds, whatever the register: the others stand
        // outside every entry.
        let mut held: BTreeSet<(PathBuf, u32)> = BTreeSet::new();
        for register in anchors.registers().all() {
            for (_, _, sites) in entities.of_kind(&Kind::new(&register.name)) {
                let Some(site) = sites.first() else { continue };
                for list in table::labelled_lists(model, site, label.text()) {
                    held.insert((site.file.clone(), list.line));
                }
            }
        }
        for doc in model.documents().iter().filter(|d| d.is_markdown()) {
            for line in table::near_labels(model, &doc.rel, label.text()) {
                out.push(at(
                    ListsFinding::NearLabel {
                        label,
                        text: line_text(&doc.text, line),
                    },
                    &doc.rel,
                    line,
                ));
            }
            for list in table::labelled_lists_in(model, &doc.rel, label.text()) {
                if !held.contains(&(doc.rel.clone(), list.line)) {
                    out.push(at(ListsFinding::Outside { label }, &doc.rel, list.line));
                }
            }
        }
    }
    out
}

/// Line `line`, one-based, of `text`, trimmed.
fn line_text(text: &str, line: u32) -> String {
    text.lines()
        .nth(line as usize - 1)
        .unwrap_or_default()
        .trim()
        .to_string()
}

/// The findings on the retired label `**Constrains:**`, exact or nearly spelled, in every
/// Markdown document and whatever entry holds it, one at each line. The typed reading of an
/// entry's scope reports the same lines; this one finding stands for both, so a retired label
/// outside every principle and assumption is not left to a weaker finding.
fn retired(model: &Model) -> Vec<Finding> {
    let mut out = Vec::new();
    for doc in model.documents().iter().filter(|d| d.is_markdown()) {
        let mut lines: BTreeSet<u32> =
            table::near_labels(model, &doc.rel, table::RETIRED_CONSTRAINS_LABEL)
                .into_iter()
                .collect();
        lines.extend(
            table::labelled_lists_in(model, &doc.rel, table::RETIRED_CONSTRAINS_LABEL)
                .iter()
                .map(|list| list.line),
        );
        for line in lines {
            out.push(at(
                ListsFinding::RetiredLabel {
                    text: line_text(&doc.text, line),
                },
                &doc.rel,
                line,
            ));
        }
    }
    out
}

/// The findings on each principle's and assumption's `**Applies to:**` list, as the model reads
/// it. A near or retired label is reported by [`stray`] and [`retired`], over every document.
fn applies_to(
    model: &Model,
    anchors: &Anchors,
    entities: &Entities,
    components: &[&str],
) -> Vec<Finding> {
    let mut out = Vec::new();
    for kind in SCOPED {
        for entry in kind.entries(model, anchors, entities) {
            let Err(problems) = entry.applicability() else {
                continue;
            };
            let record = entry.record();
            let (file, id) = (&record.site.file, record.id.clone());
            let kind = kind.name();
            for problem in problems {
                let finding = match &problem.reason {
                    ScopeReason::Missing => ListsFinding::NoAppliesTo {
                        kind,
                        id: id.clone(),
                    },
                    ScopeReason::Repeated(first) => ListsFinding::SecondAppliesTo {
                        kind,
                        id: id.clone(),
                        first: *first,
                    },
                    ScopeReason::Empty => ListsFinding::EmptyAppliesTo {
                        kind,
                        id: id.clone(),
                    },
                    ScopeReason::WildcardWithOthers => ListsFinding::WildcardWithOthers {
                        kind,
                        id: id.clone(),
                    },
                    ScopeReason::InvalidComponent(item) => ListsFinding::NoComponent {
                        kind,
                        id: id.clone(),
                        item: item.clone(),
                        components: components.iter().map(|c| c.to_string()).collect(),
                    },
                    ScopeReason::NearLabel | ScopeReason::RetiredLabel => continue,
                };
                out.push(at(finding, file, problem.line));
            }
        }
    }
    out
}

/// The kinds whose entries may carry a `**Relies on:**` list, as the model's reading permits.
fn reliance_carriers() -> [Kind; 3] {
    [
        Kind::new("design"),
        Kind::new(FoundationKind::Principle.name()),
        Kind::new(FoundationKind::Assumption.name()),
    ]
}

/// The findings on every `**Relies on:**` list: on a carrier's, its items and its place, as the
/// model reads them; on any other entry's, the list itself.
fn relies_on(model: &Model, anchors: &Anchors, entities: &Entities) -> Vec<Finding> {
    let carriers = reliance_carriers();
    let mut out = Vec::new();
    for kind in &carriers {
        for (anchor, id, sites) in entities.of_kind(kind) {
            let Some(site) = sites.first() else { continue };
            let entry = table::spelled(kind.name(), anchor, id);
            let key = (kind.clone(), anchor.to_string(), id.to_string());
            let Err(problems) = table::reliance(model, anchors, entities, &key, site) else {
                continue;
            };
            for problem in problems {
                let entry = entry.clone();
                let spell = |(k, a, i): &table::EntryKey| table::spelled(k.name(), a, i);
                let finding = match problem.reason {
                    RelianceReason::Empty => ListsFinding::EmptyReliesOn { entry },
                    RelianceReason::NotLast(next) => ListsFinding::NotLast { entry, next },
                    RelianceReason::NotAReference(item) => {
                        ListsFinding::NotAReference { entry, item }
                    }
                    RelianceReason::WrongKind(named) => ListsFinding::WrongKind { entry, named },
                    RelianceReason::NamesItself => ListsFinding::NamesItself { entry },
                    RelianceReason::NamedTwice(target) => ListsFinding::NamedTwice {
                        entry,
                        named: spell(&target),
                    },
                    RelianceReason::Uncited(target) => ListsFinding::Uncited {
                        entry,
                        named: spell(&target),
                    },
                    // A near label is [`stray`]'s, over every document; an unresolved item is
                    // the `references` family's finding on its span; a list on another entry is
                    // [`elsewhere`]'s, which names the nearest entry once.
                    RelianceReason::NearLabel(_)
                    | RelianceReason::Unresolved(..)
                    | RelianceReason::Elsewhere => continue,
                };
                out.push(at(finding, &problem.site.file, problem.site.line));
            }
        }
    }
    out.extend(elsewhere(
        model,
        anchors,
        entities,
        Label::ReliesOn,
        &carriers,
    ));
    out
}

/// The findings on a list labelled `label` in an entry of any register but `carriers`, each
/// reported once at its label: an entry nested in another, a plan's item in its plan document, is
/// the one named, as the entry whose heading is nearest above the list.
fn elsewhere(
    model: &Model,
    anchors: &Anchors,
    entities: &Entities,
    label: Label,
    carriers: &[Kind],
) -> Vec<Finding> {
    let mut found: BTreeMap<(PathBuf, u32), (u32, String)> = BTreeMap::new();
    for register in anchors.registers().all() {
        let kind = Kind::new(&register.name);
        if carriers.contains(&kind) {
            continue;
        }
        for (anchor, id, sites) in entities.of_kind(&kind) {
            let Some(site) = sites.first() else { continue };
            for list in table::labelled_lists(model, site, label.text()) {
                let entry = table::spelled(kind.name(), anchor, id);
                let at = found
                    .entry((site.file.clone(), list.line))
                    .or_insert((site.line, entry.clone()));
                if site.line > at.0 {
                    *at = (site.line, entry);
                }
            }
        }
    }
    found
        .into_iter()
        .map(|((file, line), (_, entry))| at(ListsFinding::Elsewhere { entry, label }, &file, line))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    // Every fixture spells its text inline: the checker reads no string literal of its own
    // source, per `design@check@checker-source-literals-are-data`.

    /// The findings over the documents `docs`, each a path and its text, in a project whose root
    /// is `a-project`, with a Component `a-part` and a location `notes`, an anchor that is no
    /// Component.
    fn found_in(docs: &[(&str, &str)]) -> Vec<Finding> {
        let manifest = Manifest::parse(
            std::path::Path::new("/nowhere"),
            "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\n\
             components = [\"parts/a-part\"]\n\n\
             [locations.notes]\npath = \"notes\"\nregisters = [\"issue\"]\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n",
        )
        .expect("a declaration");
        let present: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
        let anchors = Anchors::of(&manifest, &present);
        let model = Model::from_documents(
            docs.iter()
                .map(|(p, t)| (PathBuf::from(p), t.to_string()))
                .collect(),
        );
        check_under(&model, &anchors)
    }

    /// The finding `kind` at `line` of `file`, as the family reports it.
    fn at(kind: ListsFinding, file: &str, line: u32) -> Finding {
        super::at(kind, Path::new(file), line)
    }

    /// The claim: a principle and an assumption each owe one `**Applies to:**` list of Components:
    /// no list, a second list, a list with no item, an item naming an anchor that is no Component
    /// or nothing at all, and `*` beside a name are each a finding at its line naming the entry's
    /// kind; the root's and a Component's names, and `*` alone, are not.
    #[test]
    fn a_principle_and_an_assumption_owe_one_applies_to_list_of_components() {
        for (kind, file, title) in [
            ("principle", "docs/principles.md", "# Principles"),
            ("assumption", "docs/assumptions.md", "# Assumptions"),
        ] {
            let text = format!(
                "{title}\n\n\
                 ### No list `##no-list`\n\nIts argument.\n\n\
                 ### Two lists `##two-lists`\n\n**Applies to:**\n\n- `a-part`\n\n\
                 More argument.\n\n**Applies to:**\n\n- `a-project`\n\n\
                 ### An empty list `##an-empty-list`\n\n**Applies to:**\n\nProse.\n\n\
                 ### Names no Component `##names-no-component`\n\n**Applies to:**\n\n\
                 - `notes`\n- `nowhere`\n- `a-project`\n- `a-part`\n\n\
                 ### Star and a name `##star-and-a-name`\n\n**Applies to:**\n\n\
                 - `a-part`\n- `*`\n\n\
                 ### Everywhere `##everywhere`\n\n**Applies to:**\n\n- `*`\n"
            );
            let found = found_in(&[(file, &text)]);
            let components = vec!["a-project".to_string(), "a-part".to_string()];
            let no_component = |item: &str| ListsFinding::NoComponent {
                kind,
                id: "names-no-component".into(),
                item: item.into(),
                components: components.clone(),
            };
            exactly(
                &found,
                &[
                    at(
                        ListsFinding::NoAppliesTo {
                            kind,
                            id: "no-list".into(),
                        },
                        file,
                        3,
                    ),
                    at(
                        ListsFinding::SecondAppliesTo {
                            kind,
                            id: "two-lists".into(),
                            first: 9,
                        },
                        file,
                        15,
                    ),
                    at(
                        ListsFinding::EmptyAppliesTo {
                            kind,
                            id: "an-empty-list".into(),
                        },
                        file,
                        21,
                    ),
                    at(no_component("`notes`"), file, 29),
                    at(no_component("`nowhere`"), file, 30),
                    at(
                        ListsFinding::WildcardWithOthers {
                            kind,
                            id: "star-and-a-name".into(),
                        },
                        file,
                        39,
                    ),
                ],
            );
        }
    }

    /// The claim: the retired label `**Constrains:**`, exactly or nearly spelled, is one finding
    /// at its line wherever it stands: beside a valid `**Applies to:**` list, which then stands
    /// alone as the entry's scope, as an entry's only list, which also leaves the entry without
    /// one, on a design head, and outside every entry. Ignoring the retired declaration cannot
    /// pass, since a valid declaration stands beside it.
    #[test]
    fn the_retired_label_is_a_finding_wherever_it_stands() {
        let assumptions = "# Assumptions\n\n\
             ### Beside a valid list `##beside-a-valid-list`\n\nIts argument.\n\n\
             **Applies to:**\n\n- `*`\n\n**Constrains:**\n\n- `a-part`\n\n\
             ### Only the old list `##only-the-old-list`\n\nIts argument.\n\n\
             **Constrains**:\n\n- `*`\n";
        let design = "# a-project — design\n\n\
             ### A decision `##a-decision`\n\nIts argument.\n\n**Constrains:**\n\n- `a-part`\n";
        let readme = "# a-project\n\n**Constrains:**\n\n- `*`\n";
        let found = found_in(&[
            ("docs/assumptions.md", assumptions),
            ("docs/design.md", design),
            ("README.md", readme),
        ]);
        let retired = |text: &str| ListsFinding::RetiredLabel { text: text.into() };
        exactly(
            &found,
            &[
                at(retired("**Constrains:**"), "docs/assumptions.md", 11),
                at(
                    ListsFinding::NoAppliesTo {
                        kind: "assumption",
                        id: "only-the-old-list".into(),
                    },
                    "docs/assumptions.md",
                    15,
                ),
                at(retired("**Constrains**:"), "docs/assumptions.md", 19),
                at(retired("**Constrains:**"), "docs/design.md", 7),
                at(retired("**Constrains:**"), "README.md", 3),
            ],
        );
    }

    /// The claim: a `**Relies on:**` list may name a design head, a principle or an assumption
    /// from each of the three, every ordered pair of distinct entries; a goal named from an
    /// assumption is a finding naming the permitted kinds, and an assumption's item uncited in
    /// its body is a finding.
    #[test]
    fn reliance_runs_among_heads_principles_and_assumptions() {
        let principles = "# Principles\n\n\
             ### A rule `##a-rule`\n\n\
             It stands on `assumption@a-premise` and `design@a-part@first-decision`.\n\n\
             **Applies to:**\n\n- `*`\n\n\
             **Relies on:**\n\n- `assumption@a-premise`\n- `design@a-part@first-decision`\n";
        let assumptions = "# Assumptions\n\n\
             ### A premise `##a-premise`\n\n\
             It stands on `principle@a-rule`, `design@a-part@first-decision` and\n\
             `assumption@another-premise`.\n\n\
             **Applies to:**\n\n- `a-part`\n\n\
             **Relies on:**\n\n- `principle@a-rule`\n- `design@a-part@first-decision`\n\
             - `assumption@another-premise`\n\n\
             ### Another premise `##another-premise`\n\n\
             It serves `goal@a-goal`.\n\n\
             **Applies to:**\n\n- `*`\n\n\
             **Relies on:**\n\n- `goal@a-goal`\n- `assumption@a-premise`\n";
        let design = "# a-project — design\n\n\
             ### A decision `##a-decision`\n\n\
             It stands on `assumption@a-premise` and `principle@a-rule`.\n\n\
             **Relies on:**\n\n- `assumption@a-premise`\n- `principle@a-rule`\n";
        let goals = "# Goals\n\n## A goal `##a-goal`\n\nIt holds.\n";
        let found = found_in(&[
            ("docs/principles.md", principles),
            ("docs/assumptions.md", assumptions),
            ("docs/design.md", design),
            ("docs/goals.md", goals),
            ("parts/a-part/docs/design.md", PART_DESIGN),
        ]);
        let entry = "assumption@another-premise";
        exactly(
            &found,
            &[
                at(
                    ListsFinding::WrongKind {
                        entry: entry.into(),
                        named: "goal@a-goal".into(),
                    },
                    "docs/assumptions.md",
                    28,
                ),
                at(
                    ListsFinding::Uncited {
                        entry: entry.into(),
                        named: "assumption@a-premise".into(),
                    },
                    "docs/assumptions.md",
                    29,
                ),
            ],
        );
    }

    /// Asserts that `found` holds exactly the findings of `expected`, each once.
    fn exactly(found: &[Finding], expected: &[Finding]) {
        assert_eq!(found.len(), expected.len(), "{found:#?}");
        for finding in expected {
            assert_eq!(
                found.iter().filter(|f| *f == finding).count(),
                1,
                "{finding:#?}\n{found:#?}"
            );
        }
    }

    /// A design home of `a-part` with three heads the lists below can name.
    const PART_DESIGN: &str = "# a-part — design\n\n\
         ### A first decision `##first-decision`\n\nIts argument.\n\n\
         ### A second decision `##second-decision`\n\nIts argument.\n\n\
         ### A third decision `##third-decision`\n\nIts argument.\n";

    /// The claim: each item of a `**Relies on:**` list is cited in the entry's body, the text above
    /// the label; an item cited only in the list, or only below it, is a finding at its line.
    /// The reading is the model's `table::reliance`; this guards its mapping to the finding.
    #[test]
    fn a_relies_on_item_owes_a_citation_in_the_body() {
        let design = "# a-project — design\n\n\
             ### A decision `##a-decision`\n\n\
             It stands on `design@a-part@first-decision`, and on\n\
             `design@a-part@second-decision`.\n\n\
             **Relies on:**\n\n\
             - `design@a-part@first-decision`\n\
             - `design@a-part@second-decision`\n\
             - `design@a-part@third-decision`\n\n\
             ### Another decision `##another-decision`\n\n\
             Its argument.\n\n\
             **Relies on:**\n\n\
             - `design@a-part@first-decision`\n\n\
             Below the list, it stands on `design@a-part@first-decision`.\n";
        let found = found_in(&[
            ("docs/design.md", design),
            ("parts/a-part/docs/design.md", PART_DESIGN),
        ]);
        exactly(
            &found,
            &[
                at(
                    ListsFinding::Uncited {
                        entry: "design@a-project@a-decision".into(),
                        named: "design@a-part@third-decision".into(),
                    },
                    "docs/design.md",
                    12,
                ),
                at(
                    ListsFinding::NotLast {
                        entry: "design@a-project@another-decision".into(),
                        next: 22,
                    },
                    "docs/design.md",
                    18,
                ),
                at(
                    ListsFinding::Uncited {
                        entry: "design@a-project@another-decision".into(),
                        named: "design@a-part@first-decision".into(),
                    },
                    "docs/design.md",
                    20,
                ),
            ],
        );
    }

    /// The claim: an item is one reference to a design head, a principle or an assumption: a
    /// goal, a `rejected` entry, plain text and two spans are each a finding; a head and a
    /// principle are not, and a principle's list may hold a head beside a principle.
    #[test]
    fn a_relies_on_item_is_one_reference_to_a_head_or_a_principle() {
        let principles = "# Principles\n\n\
             ### A rule `##a-rule`\n\nIts argument.\n\n**Applies to:**\n\n- `*`\n\n\
             ### A rule on a rule `##rule-on-a-rule`\n\n\
             It stands on `principle@a-rule` and on `design@a-part@first-decision`.\n\n\
             **Applies to:**\n\n- `a-part`\n\n\
             **Relies on:**\n\n\
             - `principle@a-rule`\n\
             - `design@a-part@first-decision`\n";
        let design = "# a-project — design\n\n\
             ### A decision `##a-decision`\n\n\
             It serves `goal@a-goal`, defeats `rejected@a-project@a-design`, and stands on\n\
             `principle@a-rule`.\n\n\
             **Relies on:**\n\n\
             - `goal@a-goal`\n\
             - `rejected@a-project@a-design`\n\
             - the rule above\n\
             - `principle@a-rule` `principle@a-rule`\n\
             - `principle@a-rule`\n";
        let found = found_in(&[
            ("docs/principles.md", principles),
            ("docs/design.md", design),
            ("parts/a-part/docs/design.md", PART_DESIGN),
        ]);
        exactly(
            &found,
            &[
                at(
                    ListsFinding::WrongKind {
                        entry: "design@a-project@a-decision".into(),
                        named: "goal@a-goal".into(),
                    },
                    "docs/design.md",
                    10,
                ),
                at(
                    ListsFinding::WrongKind {
                        entry: "design@a-project@a-decision".into(),
                        named: "rejected@a-project@a-design".into(),
                    },
                    "docs/design.md",
                    11,
                ),
                at(
                    ListsFinding::NotAReference {
                        entry: "design@a-project@a-decision".into(),
                        item: "the rule above".into(),
                    },
                    "docs/design.md",
                    12,
                ),
                at(
                    ListsFinding::NotAReference {
                        entry: "design@a-project@a-decision".into(),
                        item: "`principle@a-rule` `principle@a-rule`".into(),
                    },
                    "docs/design.md",
                    13,
                ),
            ],
        );
    }

    /// The claim: a `**Relies on:**` list is the last block of its entry: a paragraph, a fence or
    /// a second list after it is a finding at its label, and so is a label with no item; a list
    /// followed by blank lines and the next heading is none.
    #[test]
    fn a_relies_on_list_is_the_entry_s_last_block() {
        let design = "# a-project — design\n\n\
             ### Followed by a paragraph `##followed-by-a-paragraph`\n\n\
             It stands on `design@a-part@first-decision`.\n\n\
             **Relies on:**\n\n\
             - `design@a-part@first-decision`\n\n\
             More of its argument.\n\n\
             ### Followed by a fence `##followed-by-a-fence`\n\n\
             It stands on `design@a-part@first-decision`.\n\n\
             **Relies on:**\n\n\
             - `design@a-part@first-decision`\n\n\
             ```text\nan illustration\n```\n\n\
             ### Two lists `##two-lists`\n\n\
             It stands on `design@a-part@first-decision` and `design@a-part@second-decision`.\n\n\
             **Relies on:**\n\n\
             - `design@a-part@first-decision`\n\n\
             **Relies on:**\n\n\
             - `design@a-part@second-decision`\n\n\
             ### An empty list `##an-empty-list`\n\n\
             Its argument.\n\n\
             **Relies on:**\n\n\
             ### The last block `##the-last-block`\n\n\
             It stands on `design@a-part@first-decision`.\n\n\
             **Relies on:**\n\n\
             - `design@a-part@first-decision`\n\n\n\
             ## A subject\n";
        let found = found_in(&[
            ("docs/design.md", design),
            ("parts/a-part/docs/design.md", PART_DESIGN),
        ]);
        exactly(
            &found,
            &[
                at(
                    ListsFinding::NotLast {
                        entry: "design@a-project@followed-by-a-paragraph".into(),
                        next: 11,
                    },
                    "docs/design.md",
                    7,
                ),
                at(
                    ListsFinding::NotLast {
                        entry: "design@a-project@followed-by-a-fence".into(),
                        next: 21,
                    },
                    "docs/design.md",
                    17,
                ),
                at(
                    ListsFinding::NotLast {
                        entry: "design@a-project@two-lists".into(),
                        next: 33,
                    },
                    "docs/design.md",
                    29,
                ),
                at(
                    ListsFinding::EmptyReliesOn {
                        entry: "design@a-project@an-empty-list".into(),
                    },
                    "docs/design.md",
                    41,
                ),
            ],
        );
    }

    /// The claim: a `**Relies on:**` list on an entry of any register but `design` and
    /// `principle` is a finding at its label, reported once, naming the entry nearest above it
    /// where two entries hold it, as a spec and the criterion under it do. Mutations checked, each
    /// caught: in `elsewhere`, `if carriers.contains(&kind) {` made `if kind.name() == "design" {`,
    /// which reports the principle's list; `if site.line > at.0 {` made `if false {`, which names
    /// the spec in place of its criterion; and the loop over `anchors.registers().all()` made to
    /// skip every register, `if carriers.contains(&kind) || true {`.
    #[test]
    fn a_relies_on_list_on_another_entry_is_a_finding() {
        let rejected = "# a-project — rejected designs\n\n\
             ### A design `##a-design`\n\n\
             `live`. It lost to `design@a-part@first-decision`.\n\n\
             **Relies on:**\n\n\
             - `design@a-part@first-decision`\n";
        let spec = "# A spec\n\n## Criteria\n\n\
             ### A criterion `##a-criterion`\n\n\
             It reads `design@a-part@first-decision`.\n\n\
             **Relies on:**\n\n\
             - `design@a-part@first-decision`\n";
        let principles = "# Principles\n\n\
             ### A rule `##a-rule`\n\n\
             It stands on `design@a-part@first-decision`.\n\n\
             **Applies to:**\n\n- `*`\n\n\
             **Relies on:**\n\n\
             - `design@a-part@first-decision`\n";
        let found = found_in(&[
            ("docs/rejected.md", rejected),
            ("docs/plans/specs/a-spec/README.md", spec),
            ("docs/principles.md", principles),
            ("parts/a-part/docs/design.md", PART_DESIGN),
        ]);
        exactly(
            &found,
            &[
                at(
                    ListsFinding::Elsewhere {
                        entry: "rejected@a-project@a-design".into(),
                        label: Label::ReliesOn,
                    },
                    "docs/rejected.md",
                    7,
                ),
                at(
                    ListsFinding::Elsewhere {
                        entry: "criterion@a-spec@a-criterion".into(),
                        label: Label::ReliesOn,
                    },
                    "docs/plans/specs/a-spec/README.md",
                    9,
                ),
            ],
        );
    }

    /// The claim: an `**Applies to:**` list on an entry of any register but `principle` and
    /// `assumption` is a finding at its label, reported once, as a `**Relies on:**` list elsewhere
    /// is; a principle's is none.
    #[test]
    fn an_applies_to_list_on_another_entry_is_a_finding() {
        let design = "# a-project — design\n\n\
             ### A decision `##a-decision`\n\n\
             Its argument.\n\n\
             **Applies to:**\n\n\
             - `a-part`\n";
        let issue = "---\nkind: todo\n---\n# An issue\n\n## Summary\n\nx\n\n\
             **Applies to:**\n\n- `*`\n";
        let principles = "# Principles\n\n### A rule `##a-rule`\n\nIts argument.\n\n\
             **Applies to:**\n\n- `*`\n";
        let found = found_in(&[
            ("docs/design.md", design),
            ("notes/open-issues/an-issue.md", issue),
            ("docs/principles.md", principles),
        ]);
        exactly(
            &found,
            &[
                at(
                    ListsFinding::Elsewhere {
                        entry: "design@a-project@a-decision".into(),
                        label: Label::AppliesTo,
                    },
                    "docs/design.md",
                    7,
                ),
                at(
                    ListsFinding::Elsewhere {
                        entry: "issue@notes@an-issue".into(),
                        label: Label::AppliesTo,
                    },
                    "notes/open-issues/an-issue.md",
                    10,
                ),
            ],
        );
    }

    /// The claim: a citation in the entry's heading is a citation of its body, which runs from the
    /// heading down to the label.
    #[test]
    fn a_citation_in_the_heading_is_one_of_the_body() {
        let design = "# a-project — design\n\n\
             ### Builds on `design@a-part@first-decision` `##builds-on`\n\n\
             Its argument.\n\n\
             **Relies on:**\n\n\
             - `design@a-part@first-decision`\n";
        let found = found_in(&[
            ("docs/design.md", design),
            ("parts/a-part/docs/design.md", PART_DESIGN),
        ]);
        exactly(&found, &[]);
    }

    /// The claim: an item naming its own entry, and an item a list names a second time, are each a
    /// finding at its line.
    #[test]
    fn a_relies_on_item_names_another_entry_once() {
        let design = "# a-project — design\n\n\
             ### A decision `##a-decision`\n\n\
             It stands on `design@a-part@first-decision` and restates `design@a-project@a-decision`.\n\n\
             **Relies on:**\n\n\
             - `design@a-project@a-decision`\n\
             - `design@a-part@first-decision`\n\
             - `design@a-part@first-decision`\n";
        let found = found_in(&[
            ("docs/design.md", design),
            ("parts/a-part/docs/design.md", PART_DESIGN),
        ]);
        exactly(
            &found,
            &[
                at(
                    ListsFinding::NamesItself {
                        entry: "design@a-project@a-decision".into(),
                    },
                    "docs/design.md",
                    9,
                ),
                at(
                    ListsFinding::NamedTwice {
                        entry: "design@a-project@a-decision".into(),
                        named: "design@a-part@first-decision".into(),
                    },
                    "docs/design.md",
                    11,
                ),
            ],
        );
    }

    /// The claim: a line a reader takes for either label that the parse reads as none is a finding
    /// at its line, in an entry or outside every one, so no list escapes its checks by a near
    /// spelling. Mutation checked: in `stray`, `for line in table::near_labels(model, &doc.rel,
    /// label.text()) {` made to read no line, `for line in Vec::<u32>::new() {`; caught.
    #[test]
    fn a_near_label_is_a_finding() {
        let design = "# a-project — design\n\n\
             ### A decision `##a-decision`\n\n\
             It serves `goal@a-goal`.\n\n\
             **Relies on**:\n\n\
             - `goal@a-goal`\n";
        let readme = "# a-project\n\n> **Applies to:**\n> - `a-part`\n";
        let found = found_in(&[("docs/design.md", design), ("README.md", readme)]);
        exactly(
            &found,
            &[
                at(
                    ListsFinding::NearLabel {
                        label: Label::ReliesOn,
                        text: "**Relies on**:".into(),
                    },
                    "docs/design.md",
                    7,
                ),
                at(
                    ListsFinding::NearLabel {
                        label: Label::AppliesTo,
                        text: "> **Applies to:**".into(),
                    },
                    "README.md",
                    3,
                ),
            ],
        );
    }

    /// The claim: a list of either label outside every entry, in a home's preamble or in a
    /// document that holds no entry, is a finding at its label; one an entry holds is not.
    /// Mutations checked, each caught: in `stray`, `if !held.contains(&(doc.rel.clone(),
    /// list.line)) {` made `if false {`, the check removed; and the register loop that fills
    /// `held` made to skip every register, `anchors.registers().all().iter().take(0)`, which
    /// reports the lists the entries hold.
    #[test]
    fn a_labelled_list_outside_every_entry_is_a_finding() {
        let design = "# a-project — design\n\n\
             Its preamble.\n\n\
             **Relies on:**\n\n\
             - `design@a-part@first-decision`\n\n\
             ### A decision `##a-decision`\n\n\
             It stands on `design@a-part@first-decision`.\n\n\
             **Relies on:**\n\n\
             - `design@a-part@first-decision`\n";
        let readme = "Its Components.\n\n**Applies to:**\n\n- `a-part`\n";
        let principles = "# Principles\n\n### A rule `##a-rule`\n\nIts argument.\n\n\
             **Applies to:**\n\n- `*`\n";
        let found = found_in(&[
            ("docs/design.md", design),
            ("README.md", readme),
            ("docs/principles.md", principles),
            ("parts/a-part/docs/design.md", PART_DESIGN),
        ]);
        exactly(
            &found,
            &[
                at(
                    ListsFinding::Outside {
                        label: Label::ReliesOn,
                    },
                    "docs/design.md",
                    5,
                ),
                at(
                    ListsFinding::Outside {
                        label: Label::AppliesTo,
                    },
                    "README.md",
                    3,
                ),
            ],
        );
    }
}
