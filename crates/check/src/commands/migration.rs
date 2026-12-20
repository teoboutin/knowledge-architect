//! Inventory the compatibility window in the selected tree. A site is a lead for a reader.
//! Only a check with the flag removed establishes that the project can leave the window.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::extension::Extension;
use crate::model::{
    declared::{Registers, Shape, ISSUE_REGISTER, REJECTED_REGISTER, TRIPWIRE_REGISTER},
    document::Observation,
    listing::{survey, Survey},
    resolve, slashed,
    table::{candidate, Anchors, Candidate, Entities, IssueBody, Kind, REGISTER_KIND},
    MANIFEST_NAME,
};
use crate::{Manifest, Model};

/// Observations grouped by what an adopter has to reconsider, then by source.
#[derive(Debug, Default)]
pub struct Migration {
    /// Whether the sources came from the Git index.
    pub staged: bool,
    /// Explicit location declarations, surviving homes, definitions and citations.
    pub registers: BTreeMap<String, BTreeSet<(PathBuf, u32, String)>>,
    /// Retired register listings in the selected tree.
    pub indexes: BTreeSet<PathBuf>,
    /// Entries using the earlier Summary and Details layout.
    pub issues: BTreeSet<PathBuf>,
    /// Unresolved instruction targets and every site mentioning them.
    pub instructions: BTreeMap<String, Vec<(PathBuf, u32)>>,
    /// Navigation and prose that might need updating when a home disappears.
    pub leads: BTreeSet<(PathBuf, u32, String)>,
    /// Problems that could hide other sites.
    pub gaps: BTreeSet<String>,
}

/// Inspect the selected tree without touching it or requiring it to pass all checks.
///
/// # Errors
///
/// Refuse an unreadable tree or a manifest that cannot select the compatibility reader.
pub fn migration(
    manifest: &Manifest,
    staged: bool,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<Migration, String> {
    if staged {
        let (selected, model, facts) =
            super::history::migration_tree(manifest.root(), checker, extensions)?;
        inventory(&selected, &model, &facts, true)
    } else {
        let model =
            Model::build(manifest, checker).map_err(|e| format!("cannot read the project: {e}"))?;
        let facts =
            survey(manifest, &model).map_err(|e| format!("cannot survey the project: {e}"))?;
        inventory(manifest, &model, &facts, false)
    }
}

fn inventory(
    manifest: &Manifest,
    model: &Model,
    facts: &Survey,
    staged: bool,
) -> Result<Migration, String> {
    if !manifest.complaints().is_empty() {
        return Err("migration scan incomplete. Resolve the manifest findings from check in the selected tree".into());
    }
    if !manifest.legacy_records() {
        return Err(
            "legacy-records is off in the selected tree. Use check to verify the strict format"
                .into(),
        );
    }
    let anchors = Anchors::of(manifest, &facts.present);
    let entities = Entities::build(model, &anchors);
    let mut report = Migration {
        staged,
        ..Migration::default()
    };
    for path in facts
        .refused
        .iter()
        .chain(facts.links.iter().map(|link| &link.rel))
    {
        report.gaps.insert(format!(
            "{}  outside the accepted walk, inspect with check",
            slashed(path)
        ));
    }
    for (name, location) in manifest.locations() {
        for kind in location
            .registers
            .iter()
            .filter(|k| Registers::is_legacy(k))
        {
            report.registers.entry(kind.clone()).or_default().insert((
                MANIFEST_NAME.into(),
                0,
                format!("location {name} opts into {kind}"),
            ));
        }
    }
    let mut homes = Vec::new();
    for (_, register, home) in anchors.instances() {
        if matches!(register.shape, Shape::File | Shape::Directory | Shape::Plan)
            && listed_index(manifest.root(), &home.index, facts, staged)
        {
            report.indexes.insert(home.index);
        }
        if Registers::is_legacy(&register.name) {
            for path in [home.file, home.dir] {
                if facts.present.contains(&path) {
                    homes.push(path.clone());
                    report
                        .registers
                        .entry(register.name.clone())
                        .or_default()
                        .insert((path, 0, "home".into()));
                }
            }
        }
    }
    for kind in [REJECTED_REGISTER, TRIPWIRE_REGISTER] {
        for (_, id, sites) in entities.of_kind(&Kind::new(kind)) {
            for site in sites {
                report.registers.entry(kind.into()).or_default().insert((
                    site.file.clone(),
                    site.line,
                    format!("defines {id}"),
                ));
            }
        }
    }
    let issues: BTreeSet<_> = entities
        .of_kind(&Kind::new(ISSUE_REGISTER))
        .into_iter()
        .flat_map(|(_, _, sites)| sites.iter().map(|s| &s.file))
        .collect();
    for doc in model.documents() {
        if let Some(problem) = &doc.parsed.trouble {
            report
                .gaps
                .insert(format!("{}  {problem:?}", slashed(&doc.rel)));
        }
        if issues.contains(&doc.rel) && IssueBody::read(doc) == IssueBody::LegacySummary {
            report.issues.insert(doc.rel.clone());
        }
        for item in &doc.observations {
            let lead = |value: &str| (doc.rel.clone(), item.line, value.to_owned());
            let reaches_home = |target: &Path| homes.iter().any(|home| target.starts_with(home));
            let span = match &item.what {
                Observation::Span(span) => span,
                Observation::Link(link)
                    if doc.is_markdown() && resolve::is_navigation(&doc.rel) =>
                {
                    let file = link.split('#').next().unwrap_or_default();
                    if !file.is_empty()
                        && !resolve::has_scheme(file)
                        && resolve::refused(file).is_none()
                        && doc
                            .rel
                            .parent()
                            .is_some_and(|dir| reaches_home(&dir.join(file)))
                    {
                        report.leads.insert(lead(link));
                    }
                    continue;
                }
                Observation::UnquotedReference { token, .. } => {
                    if matches!(candidate(token, &anchors), Candidate::Reference {kind, id, ..} if Registers::is_legacy(kind.name()) || (kind.is_register() && Registers::is_legacy(id)))
                    {
                        report.leads.insert(lead(token));
                    }
                    continue;
                }
                Observation::WrappedSpan(_) => {
                    report.gaps.insert(format!(
                        "{}:{}  split citation across lines",
                        slashed(&doc.rel),
                        item.line
                    ));
                    continue;
                }
                _ => continue,
            };
            match candidate(span, &anchors) {
                Candidate::LegacyInstruction(_) => report
                    .instructions
                    .entry(span.clone())
                    .or_default()
                    .push((doc.rel.clone(), item.line)),
                Candidate::Reference { kind, anchor, id } if kind.is_path() => {
                    if anchors
                        .by_name(anchor)
                        .is_some_and(|a| reaches_home(&a.path.join(id)))
                    {
                        report.leads.insert(lead(span));
                    }
                }
                Candidate::Reference { kind, id, .. } => {
                    let name = if kind.name() == REGISTER_KIND {
                        id
                    } else {
                        kind.name()
                    };
                    if Registers::is_legacy(name) {
                        report.registers.entry(name.into()).or_default().insert((
                            doc.rel.clone(),
                            item.line,
                            format!("cites {span}"),
                        ));
                    }
                }
                _ => {}
            }
        }
    }
    for finding in entities.definition_findings() {
        report.gaps.insert(format!(
            "{}  check the entry definition",
            finding.location()
        ));
    }
    for sites in report.instructions.values_mut() {
        sites.sort();
    }
    Ok(report)
}

/// Only a match against the rendering for this home authorizes removal.
/// A shared banner alone cannot distinguish a generated file from an edited one.
#[derive(Debug, Default)]
pub struct RegisterMigration {
    /// Whether verified files were removed.
    pub applied: bool,
    /// Files eligible for removal in preview, or successfully removed on application.
    pub verified: BTreeSet<PathBuf>,
    /// Files needing attention, including failures after a partial application.
    pub retained: BTreeMap<PathBuf, String>,
}

/// Preview or apply the retirement of register indexes in the working tree.
///
/// # Errors
///
/// An invalid declaration or unreadable project prevents identifying candidate files.
/// Once conversion starts, report every individual failure with the other results.
pub fn migrate_registers(
    manifest: &Manifest,
    checker: &[&Path],
    apply: bool,
) -> Result<RegisterMigration, String> {
    if !manifest.complaints().is_empty() {
        return Err("resolve the manifest findings from check before migrating registers".into());
    }
    let model =
        Model::build(manifest, checker).map_err(|e| format!("cannot read the project: {e}"))?;
    let facts = survey(manifest, &model).map_err(|e| format!("cannot survey the project: {e}"))?;
    let mut report = RegisterMigration {
        applied: apply,
        ..Default::default()
    };
    for (path, expected) in crate::model::generated::file_register_indexes(
        &model,
        manifest,
        &facts.present,
        &facts.directories,
    ) {
        if !listed_index(manifest.root(), &path, &facts, false) {
            continue;
        }
        match retire_index(manifest.root(), &path, &expected, apply) {
            Ok(()) => {
                report.verified.insert(path);
            }
            Err(reason) => {
                report.retained.insert(path, reason);
            }
        }
    }
    Ok(report)
}

// Git still lists a working file removed since staging. A staged inventory
// never consults the checkout, even for an apparently missing file.
fn listed_index(root: &Path, path: &Path, facts: &Survey, staged: bool) -> bool {
    (facts.present.contains(path) || facts.links.iter().any(|link| link.rel == path))
        && (staged
            || !root
                .join(path)
                .symlink_metadata()
                .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound))
}

fn retire_index(root: &Path, path: &Path, expected: &str, apply: bool) -> Result<(), String> {
    let mut file = root.to_path_buf();
    for part in path.components() {
        let std::path::Component::Normal(name) = part else {
            return Err("unexpected register path".into());
        };
        file.push(name);
        let metadata = file.symlink_metadata().map_err(|e| e.to_string())?;
        if metadata.is_symlink() {
            return Err("symbolic link in register path".into());
        }
    }
    if !file.is_file() {
        return Err("expected a regular file".into());
    }
    let contents = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
    if !crate::currency::current(&contents, expected) {
        return Err("contents differ from the former listing for this register".into());
    }
    if apply {
        std::fs::remove_file(file).map_err(|e| e.to_string())?;
    }
    Ok(())
}
