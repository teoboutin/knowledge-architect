//! The labelled lists an entry carries: a principle's `**Constrains:**` list.
//!
//! **Every principle carries a `**Constrains:**` bullet list**, naming the Components whose design
//! it constrains: one or more Component names in backticks, or `*`, in backticks, for every
//! Component. A principle without the list, a list with no item, and an item that is not one
//! Component's name or `*` in backticks are each a finding. The list is what a search reads to
//! decide which work a principle binds, and that reading takes only the items that name a
//! Component or `*`, since it runs no check: an item it cannot read would leave the principle
//! out of a search that should read it, with nothing to say so.
//!
//! The parse is the model's, `table::labelled_lists`, so a reader of the list and this check read
//! the same items. This module holds the checks of the lists alone, apart from `references` and
//! `registers`, each a subject of its own.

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
