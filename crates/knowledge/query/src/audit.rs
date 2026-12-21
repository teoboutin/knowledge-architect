//! The entry inventory for one pass, independent of changed paths.
use crate::model::{
    declared::{ASSUMPTION_REGISTER, PRINCIPLE_REGISTER, REJECTED_REGISTER, TRIPWIRE_REGISTER},
    document::Observation,
    table::{candidate, records, spelled, Anchors, Candidate, DesignRegister, Entities, Kind},
};
use crate::{Manifest, Model};
use std::collections::BTreeMap;
use std::path::Path;

/// Return each audit subject and its checkout-relative reading location.
/// The caller supplies the configured manifest of the checkout being audited.
/// A tripwire includes the locations of guarded entries where resolvable.
///
/// # Errors
///
/// Unknown axis, incomplete model or a definition without a readable site.
pub fn audit_inventory(
    manifest: &Manifest,
    checker: &[&Path],
    kind: &str,
) -> Result<Vec<(String, String)>, String> {
    if !matches!(kind, "design-record" | "tripwire") {
        return Err("expected design-record or tripwire audit".into());
    }
    let model = Model::build(manifest, checker).map_err(|e| e.to_string())?;
    crate::model::foundation::complete_working_tree(manifest, &model)?;
    let anchors = Anchors::of(manifest, model.listing());
    let entities = Entities::build(&model, &anchors);
    if kind == "tripwire" {
        return tripwires(&model, &anchors, &entities);
    }
    let mut result = Vec::new();
    for component in manifest.components().all() {
        let anchor = anchors
            .by_name(&component.name)
            .ok_or("missing audit component")?;
        for name in [
            "design",
            PRINCIPLE_REGISTER,
            ASSUMPTION_REGISTER,
            REJECTED_REGISTER,
        ] {
            let kind = Kind::new(name);
            let Some(home) = anchors.home(anchor, &kind) else {
                continue;
            };
            let mut order = BTreeMap::new();
            if name == "design" {
                let design = DesignRegister::read(&model, &anchors, anchor)
                    .ok_or("missing design register")?;
                for (rank, area) in design.areas.into_iter().enumerate() {
                    order.insert(area.site.file, rank);
                }
            } else if let Some(index) = model.documents().iter().find(|d| d.rel == home.readme) {
                for (i, (_, target)) in index
                    .observations_of(|obs| match obs {
                        Observation::Link(s) => Some(s),
                        _ => None,
                    })
                    .enumerate()
                {
                    let file = target.split('#').next().unwrap_or_default();
                    if !file.is_empty()
                        && !crate::model::resolve::has_scheme(file)
                        && !file.starts_with('/')
                    {
                        order.entry(home.dir.join(file)).or_insert(i);
                    }
                }
            }
            let mut entries = Vec::new();
            for (owner, id, sites) in entities.of_kind(&kind) {
                if owner != component.name {
                    continue;
                }
                let [site] = sites else {
                    return Err(format!("ambiguous audit site for {id}"));
                };
                // A missing README link is itself a possible defect. Never let
                // this hide an entry from the pass.
                let rank = order.get(&site.file).copied().unwrap_or(usize::MAX);
                entries.push((
                    rank,
                    &site.file,
                    site.line,
                    spelled(name, owner, id),
                    site.to_string(),
                ));
            }
            entries.sort();
            result.extend(entries.into_iter().map(|(_, _, _, id, at)| (id, at)));
        }
    }
    Ok(result)
}

fn tripwires(
    model: &Model,
    anchors: &Anchors,
    entities: &Entities,
) -> Result<Vec<(String, String)>, String> {
    let kind = Kind::new(TRIPWIRE_REGISTER);
    let mut rows = records(model, anchors, entities, &kind);
    if rows.len() != entities.of_kind(&kind).len() {
        return Err("unreadable tripwire in the audit inventory".into());
    }
    rows.sort_by(|a, b| (&a.anchor, &a.id).cmp(&(&b.anchor, &b.id)));
    Ok(rows
        .into_iter()
        .map(|row| {
            let id = spelled(TRIPWIRE_REGISTER, &row.anchor, &row.id);
            let guards: Vec<_> = row
                .guards
                .iter()
                .map(|reference| {
                    if let Candidate::Reference { kind, anchor, id } = candidate(reference, anchors)
                    {
                        if let [site] = entities.sites(&kind, anchor, id) {
                            return format!("{reference} at {site}");
                        }
                    }
                    format!("{reference} (unresolved)")
                })
                .collect();
            let reading = if guards.is_empty() {
                "no guard identified".to_string()
            } else {
                guards.join(", ")
            };
            (id, format!("{} — guarding {reading}", row.site))
        })
        .collect())
}

#[cfg(test)]
mod tests;
