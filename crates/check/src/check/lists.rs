//! The labelled lists an entry carries: a principle's `**Constrains:**` list.
//!
//! **Every principle carries one `**Constrains:**` bullet list**, naming the Components whose
//! design it constrains: one or more Component names in backticks, or `*`, in backticks, for every
//! Component. A principle without the list, a second list, a list with no item, and an item that is
//! not one Component's name or `*` in backticks are each a finding. One list per principle, read
//! by one parse, gives every reader of the list the same Components; an item that is not a
//! Component's name would name nothing a reader can act on.
//!
//! The parse is the model's, `table::labelled_lists`, so any reader of the list and this check
//! read the same items. This module holds the checks of the lists alone, apart from `references`
//! and `registers`, each a subject of its own.

use crate::model::declared::PRINCIPLE_REGISTER;
use crate::model::table::{self, Anchors, Entities, Kind};
use crate::model::{Finding, Manifest, Model};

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
    let mut out = Vec::new();
    for (_, id, sites) in entities.of_kind(&Kind::new(PRINCIPLE_REGISTER)) {
        let Some(site) = sites.first() else { continue };
        let lists = table::labelled_lists(model, site, table::CONSTRAINS_LABEL);
        if lists.is_empty() {
            out.push(Finding::at(
                &site.file,
                site.line,
                format!("the principle `{id}` carries no `**Constrains:**` list"),
                CONSTRAINS_REPAIR,
            ));
        }
        // A second list is reported at its label, the first standing as the principle's list.
        for list in lists.iter().skip(1) {
            out.push(Finding::at(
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
        let manifest = Manifest::parse(
            std::path::Path::new("/nowhere"),
            "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\n\
             components = [\"parts/a-part\"]\n\n\
             [locations.notes]\npath = \"notes\"\nregisters = [\"issue\"]\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n",
        )
        .expect("a declaration");
        let anchors = Anchors::of(&manifest, &[] as &[PathBuf]);
        let model = Model::from_documents(vec![(
            PathBuf::from("docs/principles.md"),
            text.to_string(),
        )]);
        check_under(&model, &anchors)
            .iter()
            .map(|f| f.to_string())
            .collect()
    }

    /// The claim: a principle owes one `**Constrains:**` list of Components: no list, a second
    /// list, a list with no item, and an item naming an anchor that is no Component or nothing at
    /// all, are each a finding at its line; the root's and a Component's names and `*` are not.
    /// Mutations checked, each caught: in `check_under`, `if lists.is_empty() {` made `if false {`; `for list in lists.iter().skip(1) {` made
    /// `for list in lists.iter().skip(2) {`; `.filter(|a| a.is_component)` made
    /// `.filter(|a| a.is_component || true)`, which admits `notes`; and `name == "*" ||` removed.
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
}
