//! The labelled lists an entry carries: a principle's `**Constrains:**` list, and the
//! `**Relies on:**` list of a design head or a principle.
//!
//! **Every principle carries one `**Constrains:**` bullet list**, naming the Components whose
//! design it constrains: one or more Component names in backticks, or `*`, in backticks, for every
//! Component. A principle without the list, a second list, a list with no item, and an item that is
//! not one Component's name or `*` in backticks are each a finding. One list per principle, read
//! by one parse, gives every reader of the list the same Components; an item that is not a
//! Component's name would name nothing a reader can act on. A list on an entry of any other
//! register is a finding too: the record search reads the list of a principle alone, so a list
//! elsewhere would name Components no reader acts on.
//!
//! **A design head or a principle may carry one `**Relies on:**` bullet list, its last block**,
//! naming the design heads and principles it stands on: if one were reversed, the entry would have
//! to be argued again. Each item is one reference to a design head or a principle, also cited in
//! the entry's body, everything above the label: the reason for a reliance lives in the argument,
//! and the list only marks which of its citations are premises. A list on an entry of any other
//! register, an item that is not one such reference, an item the body does not cite, an item naming
//! the entry itself or named a second time, a list with no item, and a list that is not the entry's
//! last block are each a finding. The last-block rule also refuses a second list, which is not the
//! last block either.
//!
//! **A label no check of an entry reads is a finding, for both labels**, in every Markdown
//! document: a list outside every entry of every register, and a line a reader takes for a label
//! that the parse reads as none, such as `**Relies on**:` or a label in a block quote. Either
//! would otherwise hold a list a reader sees and no check judges.
//!
//! The parse is the model's, `table::labelled_lists`, so any reader of the list and this check
//! read the same items. This module holds the checks of the lists alone, apart from `references`
//! and `registers`, each a subject of its own.

pub(crate) mod finding;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use crate::model::declared::PRINCIPLE_REGISTER;
use crate::model::document::Observation;
use crate::model::table::{self, Anchors, Candidate, Entities, Kind, LabelledList, Site};
use crate::model::{Manifest, Model};
use crate::Finding;

use super::Inputs;

/// The repair of every finding on a `**Constrains:**` list: what the list holds.
const CONSTRAINS_REPAIR: &str = "list under a line holding `**Constrains:**` alone, one bullet \
     per Component whose design the principle constrains, each the Component's name in backticks \
     as a reference names it, or the one item `*`, in backticks, for every Component";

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
    let mut out = constrains(model, &entities, &components);
    out.extend(elsewhere(
        model,
        anchors,
        &entities,
        table::CONSTRAINS_LABEL,
        &[Kind::new(PRINCIPLE_REGISTER)],
        "a principle carries",
        "delete the list: a principle names the Components whose design it constrains with that \
         list, and no other entry constrains a Component's design",
    ));
    out.extend(relies_on(model, anchors, &entities));
    out.extend(stray(model, anchors, &entities));
    out
}

/// The two labels, each with the repair of a near label and of a list outside every entry.
const LABELS: [(&str, &str); 2] = [
    (
        table::CONSTRAINS_LABEL,
        "move it into the principle whose Components it names, or delete it: only a principle \
         carries a `**Constrains:**` list",
    ),
    (
        table::RELIES_ON_LABEL,
        "move it to the end of the design head or the principle that stands on its items, or \
         delete it: only a design head or a principle carries a `**Relies on:**` list",
    ),
];

/// The findings on a label in no place a check reads it, in every Markdown document: a line a
/// reader takes for a label that the parse reads as none, and a list that stands outside every
/// entry of every register, which no check of an entry would read.
fn stray(model: &Model, anchors: &Anchors, entities: &Entities) -> Vec<Finding> {
    let mut out = Vec::new();
    for (label, outside) in LABELS {
        // Every label some entry's section holds, whatever the register: the others stand
        // outside every entry.
        let mut held: BTreeSet<(PathBuf, u32)> = BTreeSet::new();
        for register in anchors.registers().all() {
            for (_, _, sites) in entities.of_kind(&Kind::new(&register.name)) {
                let Some(site) = sites.first() else { continue };
                for list in table::labelled_lists(model, site, label) {
                    held.insert((site.file.clone(), list.line));
                }
            }
        }
        for doc in model.documents().iter().filter(|d| d.is_markdown()) {
            for line in table::near_labels(model, &doc.rel, label) {
                let text = doc.text.lines().nth(line as usize - 1).unwrap_or_default();
                out.push(Finding::at(
                    "lists",
                    "stray",
                    &doc.rel,
                    line,
                    format!(
                        "`{}` reads as the label `{label}` and is none, so no check reads its list",
                        text.trim()
                    ),
                    format!("write `{label}` alone on its line, its items as bullets below it"),
                ));
            }
            for list in table::labelled_lists_in(model, &doc.rel, label) {
                if !held.contains(&(doc.rel.clone(), list.line)) {
                    out.push(Finding::at(
                        "lists",
                        "stray",
                        &doc.rel,
                        list.line,
                        format!("a `{label}` list stands outside every entry"),
                        outside,
                    ));
                }
            }
        }
    }
    out
}

/// The findings on each principle's `**Constrains:**` list.
fn constrains(model: &Model, entities: &Entities, components: &[&str]) -> Vec<Finding> {
    let mut out = Vec::new();
    for (_, id, sites) in entities.of_kind(&Kind::new(PRINCIPLE_REGISTER)) {
        let Some(site) = sites.first() else { continue };
        let lists = table::labelled_lists(model, site, table::CONSTRAINS_LABEL);
        if lists.is_empty() {
            out.push(Finding::at(
                "lists",
                "constrains",
                &site.file,
                site.line,
                format!("the principle `{id}` carries no `**Constrains:**` list"),
                CONSTRAINS_REPAIR,
            ));
        }
        // A second list is reported at its label, the first standing as the principle's list.
        for list in lists.iter().skip(1) {
            out.push(Finding::at("lists", "constrains", 
                &site.file,
                list.line,
                format!(
                    "the principle `{id}` carries a second `**Constrains:**` list, beside the one at \
                     line {}",
                    lists[0].line
                ),
                "merge the two into one list: a principle carries one `**Constrains:**` list",
            ));
        }
        for list in &lists {
            if list.items.is_empty() {
                out.push(Finding::at(
                    "lists",
                    "constrains",
                    &site.file,
                    list.line,
                    format!("the `**Constrains:**` list of the principle `{id}` holds no item"),
                    CONSTRAINS_REPAIR,
                ));
            }
            for item in &list.items {
                let named = item
                    .backticked()
                    .is_some_and(|name| name == "*" || components.contains(&name));
                if !named {
                    out.push(Finding::at(
                        "lists",
                        "constrains",
                        &site.file,
                        item.line,
                        format!(
                            "the `**Constrains:**` list of the principle `{id}` holds an item \
                             that names no Component: {}",
                            item.text
                        ),
                        format!(
                            "{CONSTRAINS_REPAIR}; this project's Components are {}",
                            components
                                .iter()
                                .map(|c| format!("`{c}`"))
                                .collect::<Vec<_>>()
                                .join(", ")
                        ),
                    ));
                }
            }
        }
    }
    out
}

/// The repair of a finding on an item of a `**Relies on:**` list: what an item is.
const RELIES_ON_REPAIR: &str = "list under a line holding `**Relies on:**` alone, the last block \
     of a design head or a principle, one bullet per design head or principle the entry stands on, \
     each its reference in backticks and nothing else, and each cited in the entry's body above \
     the label, where its argument says why the entry stands on it";

/// The findings on every `**Relies on:**` list: on a design head's or a principle's, its items and
/// its place; on any other entry's, the list itself.
fn relies_on(model: &Model, anchors: &Anchors, entities: &Entities) -> Vec<Finding> {
    let carriers = [Kind::new("design"), Kind::new(PRINCIPLE_REGISTER)];
    let mut out = Vec::new();
    for kind in &carriers {
        for (anchor, id, sites) in entities.of_kind(kind) {
            let Some(site) = sites.first() else { continue };
            let entry = table::spelled(kind.name(), anchor, id);
            for list in table::labelled_lists(model, site, table::RELIES_ON_LABEL) {
                out.extend(carried(model, anchors, site, &entry, &list));
            }
        }
    }
    out.extend(elsewhere(
        model,
        anchors,
        entities,
        table::RELIES_ON_LABEL,
        &carriers,
        "a design head and a principle carry",
        "delete the list, and keep in the entry's text each citation it names; a design head or a \
         principle marks what it stands on with that list",
    ));
    out
}

/// The findings on a list labelled `label` in an entry of any register but `carriers`, each
/// reported once at its label with `repair`, saying that only `carriers_say` such a list: an
/// entry nested in another, a plan's item in its plan document, is the one named, as the entry
/// whose heading is nearest above the list.
fn elsewhere(
    model: &Model,
    anchors: &Anchors,
    entities: &Entities,
    label: &str,
    carriers: &[Kind],
    carriers_say: &str,
    repair: &str,
) -> Vec<Finding> {
    let mut found: BTreeMap<(PathBuf, u32), (u32, String)> = BTreeMap::new();
    for register in anchors.registers().all() {
        let kind = Kind::new(&register.name);
        if carriers.contains(&kind) {
            continue;
        }
        for (anchor, id, sites) in entities.of_kind(&kind) {
            let Some(site) = sites.first() else { continue };
            for list in table::labelled_lists(model, site, label) {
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
        .map(|((file, line), (_, entry))| {
            Finding::at(
                "lists",
                "elsewhere",
                &file,
                line,
                format!("`{entry}` carries a `{label}` list, which only {carriers_say}"),
                repair,
            )
        })
        .collect()
}

/// The findings on one `**Relies on:**` list of the design head or the principle `entry`, defined
/// at `site`: a list with no item, an item that is not one reference to a design head or a
/// principle, an item the body above the label does not cite, and a list that is not the entry's
/// last block.
fn carried(
    model: &Model,
    anchors: &Anchors,
    site: &Site,
    entry: &str,
    list: &LabelledList,
) -> Vec<Finding> {
    let mut out = Vec::new();
    if list.items.is_empty() {
        out.push(Finding::at(
            "lists",
            "carried",
            &site.file,
            list.line,
            format!("the `**Relies on:**` list of `{entry}` holds no item"),
            RELIES_ON_REPAIR,
        ));
    }
    let cited = body_citations(model, anchors, site, list.line);
    let mut listed: Vec<(String, String, String)> = Vec::new();
    for item in &list.items {
        let named = item
            .backticked()
            .map(|span| table::candidate(span, anchors));
        let Some(Candidate::Reference { kind, anchor, id }) = named else {
            out.push(Finding::at(
                "lists",
                "carried",
                &site.file,
                item.line,
                format!(
                    "the `**Relies on:**` list of `{entry}` holds an item that is not one \
                     reference to a design head or a principle: {}",
                    item.text
                ),
                RELIES_ON_REPAIR,
            ));
            continue;
        };
        if kind.name() != "design" && kind.name() != PRINCIPLE_REGISTER {
            out.push(Finding::at(
                "lists",
                "carried",
                &site.file,
                item.line,
                format!(
                    "the `**Relies on:**` list of `{entry}` names `{}`, which is neither a design \
                     head nor a principle",
                    item.text.trim_matches('`')
                ),
                RELIES_ON_REPAIR,
            ));
            continue;
        }
        let key = (kind.name().to_string(), anchor.to_string(), id.to_string());
        if table::spelled(kind.name(), anchor, id) == entry {
            out.push(Finding::at(
                "lists",
                "carried",
                &site.file,
                item.line,
                format!("the `**Relies on:**` list of `{entry}` names the entry itself"),
                "remove the item: an entry stands on other entries, and its own reversal argues \
                 it again whatever its list holds",
            ));
            continue;
        }
        if listed.contains(&key) {
            out.push(Finding::at(
                "lists",
                "carried",
                &site.file,
                item.line,
                format!(
                    "the `**Relies on:**` list of `{entry}` names `{}` a second time",
                    item.text.trim_matches('`')
                ),
                "remove the second item: a list names each entry it stands on once",
            ));
            continue;
        }
        listed.push(key.clone());
        if !cited.contains(&key) {
            out.push(Finding::at(
                "lists",
                "carried",
                &site.file,
                item.line,
                format!(
                    "the `**Relies on:**` list of `{entry}` names `{}`, which the entry's body \
                     does not cite",
                    item.text.trim_matches('`')
                ),
                "cite it in the body, above the label, in the sentence of the argument that \
                 says why the entry stands on it, or remove the item: the list only marks which \
                 citations of the body are premises",
            ));
        }
    }
    if let Some(next) = list.followed_by {
        out.push(Finding::at(
            "lists",
            "carried",
            &site.file,
            list.line,
            format!(
                "the `**Relies on:**` list of `{entry}` is not the last block of the entry: line \
                 {next} follows it"
            ),
            "move the list to the end of the entry, after its body, and merge a second list into \
             it: an entry carries one `**Relies on:**` list, its last block",
        ));
    }
    out
}

/// Every reference the entry defined at `site` writes above the line `label`, from its heading
/// down, as `(kind, anchor, id)`: the body a `**Relies on:**` item must be cited in.
fn body_citations(
    model: &Model,
    anchors: &Anchors,
    site: &Site,
    label: u32,
) -> Vec<(String, String, String)> {
    let Some(doc) = model.documents().iter().find(|d| d.rel == site.file) else {
        return Vec::new();
    };
    doc.observations
        .iter()
        .filter(|l| l.line >= site.line && l.line < label)
        .filter_map(|l| match &l.what {
            Observation::Span(span) => match table::candidate(span, anchors) {
                Candidate::Reference { kind, anchor, id } => {
                    Some((kind.name().to_string(), anchor.to_string(), id.to_string()))
                }
                _ => None,
            },
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    // Every fixture spells its text inline: the checker reads no string literal of its own
    // source, per `design@check@checker-source-literals-are-data`.

    /// The findings over a principles home of the root holding `text`, in a project whose root is
    /// `a-project`, with a Component `a-part` and a location `notes`, an anchor that is no
    /// Component.
    fn found(text: &str) -> Vec<String> {
        found_in(&[("docs/principles.md", text)])
    }

    /// The findings over the documents `docs`, each a path and its text, in the project `found`
    /// describes.
    fn found_in(docs: &[(&str, &str)]) -> Vec<String> {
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
            .iter()
            .map(|f| f.to_string())
            .collect()
    }

    /// The claim: a principle owes one `**Constrains:**` list of Components: no list, a second
    /// list, a list with no item, and an item naming an anchor that is no Component or nothing at
    /// all, are each a finding at its line; the root's and a Component's names and `*` are not.
    /// Mutations checked, each caught: in `constrains`, `if lists.is_empty() {` made `if false {`;
    /// `for list in lists.iter().skip(1) {` made `for list in lists.iter().skip(2) {`; and
    /// `name == "*" ||` removed; in `check_under`, `.filter(|a| a.is_component)` made
    /// `.filter(|a| a.is_component || true)`, which admits `notes`.
    #[test]
    fn a_principle_owes_one_constrains_list_of_components() {
        let text = "# Principles\n\n\
                    ### No list `##no-list`\n\nIts argument.\n\n\
                    ### Two lists `##two-lists`\n\n**Constrains:**\n\n- `a-part`\n\n\
                    More argument.\n\n**Constrains:**\n\n- `a-project`\n\n\
                    ### An empty list `##an-empty-list`\n\n**Constrains:**\n\nProse.\n\n\
                    ### Names no Component `##names-no-component`\n\n**Constrains:**\n\n\
                    - `notes`\n- `nowhere`\n- `a-project`\n- `a-part`\n- `*`\n";
        let found = found(text);
        let expected = [
            "docs/principles.md:3  the principle `no-list` carries no `**Constrains:**` list",
            "docs/principles.md:15  the principle `two-lists` carries a second `**Constrains:**` \
             list, beside the one at line 9",
            "docs/principles.md:21  the `**Constrains:**` list of the principle `an-empty-list` \
             holds no item",
            "docs/principles.md:29  the `**Constrains:**` list of the principle \
             `names-no-component` holds an item that names no Component: `notes`",
            "docs/principles.md:30  the `**Constrains:**` list of the principle \
             `names-no-component` holds an item that names no Component: `nowhere`",
        ];
        assert_eq!(found.len(), expected.len(), "{found:#?}");
        for start in expected {
            assert_eq!(
                found.iter().filter(|f| f.starts_with(start)).count(),
                1,
                "{start}\n{found:#?}"
            );
        }
    }

    /// Asserts that `found` holds exactly the findings that start with each of `expected`, each
    /// once.
    fn exactly(found: &[String], expected: &[&str]) {
        assert_eq!(found.len(), expected.len(), "{found:#?}");
        for start in expected {
            assert_eq!(
                found.iter().filter(|f| f.starts_with(start)).count(),
                1,
                "{start}\n{found:#?}"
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
    /// Mutations checked, each caught: in `carried`, `if !cited.contains(` made
    /// `if false && !cited.contains(`, the check removed; and in `body_citations`,
    /// `l.line >= site.line && l.line < label` made `l.line >= site.line`, which counts the
    /// list's own items as citations.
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
                "docs/design.md:12  the `**Relies on:**` list of `design@a-project@a-decision` \
                 names `design@a-part@third-decision`, which the entry's body does not cite",
                "docs/design.md:18  the `**Relies on:**` list of \
                 `design@a-project@another-decision` is not the last block of the entry: line 22 \
                 follows it",
                "docs/design.md:20  the `**Relies on:**` list of \
                 `design@a-project@another-decision` names `design@a-part@first-decision`, which \
                 the entry's body does not cite",
            ],
        );
    }

    /// The claim: an item is one reference to a design head or a principle: a goal, a `rejected`
    /// entry, plain text and two spans are each a finding; a head and a principle are not, and a
    /// principle's list may hold a head beside a principle. Mutations checked, each caught: in
    /// `carried`, `if kind.name() != "design" && kind.name() != PRINCIPLE_REGISTER {` made
    /// `if false {`, which admits the goal and the `rejected` entry; and
    /// `&& kind.name() != PRINCIPLE_REGISTER` removed, which refuses the principle.
    #[test]
    fn a_relies_on_item_is_one_reference_to_a_head_or_a_principle() {
        let principles = "# Principles\n\n\
             ### A rule `##a-rule`\n\nIts argument.\n\n**Constrains:**\n\n- `*`\n\n\
             ### A rule on a rule `##rule-on-a-rule`\n\n\
             It stands on `principle@a-rule` and on `design@a-part@first-decision`.\n\n\
             **Constrains:**\n\n- `a-part`\n\n\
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
                "docs/design.md:10  the `**Relies on:**` list of `design@a-project@a-decision` \
                 names `goal@a-goal`, which is neither a design head nor a principle",
                "docs/design.md:11  the `**Relies on:**` list of `design@a-project@a-decision` \
                 names `rejected@a-project@a-design`, which is neither a design head nor a \
                 principle",
                "docs/design.md:12  the `**Relies on:**` list of `design@a-project@a-decision` \
                 holds an item that is not one reference to a design head or a principle: the \
                 rule above",
                "docs/design.md:13  the `**Relies on:**` list of `design@a-project@a-decision` \
                 holds an item that is not one reference to a design head or a principle: \
                 `principle@a-rule` `principle@a-rule`",
            ],
        );
    }

    /// The claim: a `**Relies on:**` list is the last block of its entry: a paragraph, a fence or
    /// a second list after it is a finding at its label, and so is a label with no item; a list
    /// followed by blank lines and the next heading is none. Mutations checked, each caught: in
    /// `carried`, `if let Some(next) = list.followed_by {` made `if let Some(next) = None::<u32> {`,
    /// the check removed; and `if list.items.is_empty() {` made `if false {`.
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
                "docs/design.md:7  the `**Relies on:**` list of \
                 `design@a-project@followed-by-a-paragraph` is not the last block of the entry: \
                 line 11 follows it",
                "docs/design.md:17  the `**Relies on:**` list of \
                 `design@a-project@followed-by-a-fence` is not the last block of the entry: line 21 \
                 follows it",
                "docs/design.md:29  the `**Relies on:**` list of `design@a-project@two-lists` is \
                 not the last block of the entry: line 33 follows it",
                "docs/design.md:41  the `**Relies on:**` list of `design@a-project@an-empty-list` \
                 holds no item",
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
             **Constrains:**\n\n- `*`\n\n\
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
                "docs/rejected.md:7  `rejected@a-project@a-design` carries a `**Relies on:**` \
                 list, which only a design head and a principle carry",
                "docs/plans/specs/a-spec/README.md:9  `criterion@a-spec@a-criterion` carries a \
                 `**Relies on:**` list, which only a design head and a principle carry",
            ],
        );
    }

    /// The claim: a `**Constrains:**` list on an entry of any register but `principle` is a
    /// finding at its label, reported once, as a `**Relies on:**` list elsewhere is; a principle's
    /// is none. Mutation checked: in `check_under`, the call of `elsewhere` for
    /// `table::CONSTRAINS_LABEL` given the carriers `&[Kind::new(PRINCIPLE_REGISTER),
    /// Kind::new("design")]`, which admits the head's list; caught.
    #[test]
    fn a_constrains_list_on_another_entry_is_a_finding() {
        let design = "# a-project — design\n\n\
             ### A decision `##a-decision`\n\n\
             Its argument.\n\n\
             **Constrains:**\n\n\
             - `a-part`\n";
        let issue = "---\nkind: todo\n---\n# An issue\n\n## Summary\n\nx\n\n\
             **Constrains:**\n\n- `*`\n";
        let principles = "# Principles\n\n### A rule `##a-rule`\n\nIts argument.\n\n\
             **Constrains:**\n\n- `*`\n";
        let found = found_in(&[
            ("docs/design.md", design),
            ("notes/open-issues/an-issue.md", issue),
            ("docs/principles.md", principles),
        ]);
        exactly(
            &found,
            &[
                "docs/design.md:7  `design@a-project@a-decision` carries a `**Constrains:**` \
                 list, which only a principle carries",
                "notes/open-issues/an-issue.md:10  `issue@notes@an-issue` carries a \
                 `**Constrains:**` list, which only a principle carries",
            ],
        );
    }

    /// The claim: a citation in the entry's heading is a citation of its body, which runs from the
    /// heading down to the label. Mutation checked: in `body_citations`,
    /// `.filter(|l| l.line >= site.line && l.line < label)` made
    /// `.filter(|l| l.line > site.line && l.line < label)`; caught.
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
    /// finding at its line. Mutations checked, each caught: in `carried`,
    /// `if table::spelled(kind.name(), anchor, id) == entry {` made `if false {`; and
    /// `if listed.contains(&key) {` made `if false {`.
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
                "docs/design.md:9  the `**Relies on:**` list of `design@a-project@a-decision` \
                 names the entry itself",
                "docs/design.md:11  the `**Relies on:**` list of `design@a-project@a-decision` \
                 names `design@a-part@first-decision` a second time",
            ],
        );
    }

    /// The claim: a line a reader takes for either label that the parse reads as none is a finding
    /// at its line, in an entry or outside every one, so no list escapes its checks by a near
    /// spelling. Mutation checked: in `stray`, `for line in table::near_labels(model, &doc.rel,
    /// label) {` made to read no line, `for line in Vec::<u32>::new() {`; caught.
    #[test]
    fn a_near_label_is_a_finding() {
        let design = "# a-project — design\n\n\
             ### A decision `##a-decision`\n\n\
             It serves `goal@a-goal`.\n\n\
             **Relies on**:\n\n\
             - `goal@a-goal`\n";
        let readme = "# a-project\n\n> **Constrains:**\n> - `a-part`\n";
        let found = found_in(&[("docs/design.md", design), ("README.md", readme)]);
        exactly(
            &found,
            &[
                "docs/design.md:7  `**Relies on**:` reads as the label `**Relies on:**` and is \
                 none, so no check reads its list",
                "README.md:3  `> **Constrains:**` reads as the label `**Constrains:**` and is none, \
                 so no check reads its list",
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
        let readme = "Its Components.\n\n**Constrains:**\n\n- `a-part`\n";
        let principles = "# Principles\n\n### A rule `##a-rule`\n\nIts argument.\n\n\
             **Constrains:**\n\n- `*`\n";
        let found = found_in(&[
            ("docs/design.md", design),
            ("README.md", readme),
            ("docs/principles.md", principles),
            ("parts/a-part/docs/design.md", PART_DESIGN),
        ]);
        exactly(
            &found,
            &[
                "docs/design.md:5  a `**Relies on:**` list stands outside every entry",
                "README.md:3  a `**Constrains:**` list stands outside every entry",
            ],
        );
    }
}
