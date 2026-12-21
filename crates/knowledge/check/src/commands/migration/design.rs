//! Translate only the layout. Preserve prose, existing names and source order.
use super::*;
use crate::model::table::{is_entity_id, DesignRegister, Home};
use std::io::Write;

/// One preview or application of the design conversion.
#[derive(Debug, Default)]
pub struct DesignMigration {
    /// True if application was requested.
    pub applied: bool,
    /// Proposed changes, or completed changes when applying.
    pub changes: BTreeMap<PathBuf, Vec<String>>,
    /// Sources that need attention.
    pub problems: BTreeMap<PathBuf, String>,
    /// Incoming links to check when a design file moves.
    pub links: BTreeSet<(PathBuf, u32, PathBuf)>,
}

struct Edit {
    source: PathBuf,
    destination: PathBuf,
    text: String,
    map: Option<(PathBuf, String)>,
    summary: Vec<String>,
}

fn allocate(title: &str, reserved: &mut BTreeSet<String>) -> String {
    let mut stem = title
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
        .to_ascii_lowercase();
    if stem.is_empty() {
        stem.push_str("group");
    }
    let mut id = stem.clone();
    let mut suffix = 2;
    while !reserved.insert(id.clone()) {
        id = format!("{stem}-{suffix}");
        suffix += 1;
    }
    id
}

fn document<'a>(model: &'a Model, path: &Path) -> Result<&'a crate::model::Document, String> {
    model
        .documents()
        .iter()
        .find(|d| d.rel == path)
        .ok_or_else(|| format!("cannot read {}", slashed(path)))
}

fn plan(model: &Model, home: &Home, design: &DesignRegister) -> Result<Vec<Edit>, String> {
    for path in &design.unreadable {
        // Git still lists the removed source until the owner stages the move.
        if path == &home.file
            && design.map.is_some()
            && design
                .areas
                .iter()
                .any(|area| area.id.as_deref() == Some("general"))
            && matches!(
                document(model, path)?.parsed.trouble,
                Some(crate::model::document::Trouble::Missing)
            )
        {
            continue;
        }
        return Err(format!("cannot parse {}", slashed(path)));
    }
    let single = design.areas.iter().any(|area| area.id.is_none());
    if single && (design.areas.len() != 1 || design.map.is_some()) {
        return Err("both design home shapes exist. Reconcile them first".into());
    }
    let mut reserved = BTreeSet::new();
    for area in &design.areas {
        let id = area.id.as_deref().unwrap_or("general");
        if !id.split('/').all(is_entity_id) || !reserved.insert(id.to_owned()) {
            return Err(format!("repair the area name {id:?}"));
        }
    }
    for group in design.areas.iter().flat_map(|area| &area.groups) {
        if let Some(id) = &group.id {
            if !is_entity_id(id) || !reserved.insert(id.clone()) {
                return Err(format!(
                    "repair invalid or conflicting group name {id:?} at {}",
                    group.site
                ));
            }
        }
    }
    let mut edits = vec![];
    for area in &design.areas {
        let doc = document(model, &area.site.file)?;
        let mut summary = vec![];
        let mut markers = BTreeMap::new();
        for group in &area.groups {
            if group.id.is_some() {
                continue;
            }
            let id = allocate(&group.title, &mut reserved);
            summary.push(format!("line {}  group:{id}", group.site.line));
            markers.insert(group.site.line, id);
        }
        let mut text = String::new();
        for (line, raw) in (1u32..).zip(doc.text.split_inclusive('\n')) {
            if let Some(id) = markers.get(&line) {
                let title = raw.trim_end();
                let title = title
                    .trim_end_matches('#')
                    .strip_suffix(' ')
                    .map_or(title, str::trim_end);
                text.push_str(title);
                text.push_str(&format!(" `group:{id}`"));
                text.push_str(&raw[title.len()..]);
            } else {
                text.push_str(raw);
            }
        }
        let (destination, map) = if single {
            if doc.observations.iter().any(|o| matches!(&o.what, Observation::Link(link) if !resolve::has_scheme(link) && !link.starts_with(['#','/']))) {
                return Err(format!("inspect relative links in {} before moving this file",slashed(&doc.rel)));
            }
            let dest = home.dir.join("general.md");
            summary.insert(
                0,
                format!(
                    "move to {} and create {}",
                    slashed(&dest),
                    slashed(&home.readme)
                ),
            );
            let map = format!(
                "# Design of {}\n\n- `design-area@{}@general`\n",
                design.component, design.component
            );
            (dest, Some((home.readme.clone(), map)))
        } else {
            (doc.rel.clone(), None)
        };
        if !summary.is_empty() {
            edits.push(Edit {
                source: doc.rel.clone(),
                destination,
                text,
                map,
                summary,
            });
        }
    }
    if let Some((path, _)) = &design.map {
        let doc = document(model, path)?;
        let mut lines: Vec<String> = doc.text.split_inclusive('\n').map(str::to_owned).collect();
        let mut summary = vec![];
        for obs in &doc.observations {
            let Observation::Link(target) = &obs.what else {
                continue;
            };
            let file = target.split('#').next().unwrap_or_default();
            let Some(id) = file.strip_suffix(".md") else {
                continue;
            };
            if !design.areas.iter().any(|a| a.id.as_deref() == Some(id)) {
                continue;
            }
            if target.contains('#') {
                return Err(format!(
                    "preserve the heading destination of {target} manually at line {}",
                    obs.line
                ));
            }
            let row = &mut lines[obs.line as usize - 1];
            let end = format!("]({target})");
            let Some((left, right)) = row.split_once(&end) else {
                return Err(format!("inspect the map link at line {}", obs.line));
            };
            let Some((prefix, title)) = left.rsplit_once('[') else {
                return Err(format!("inspect the map label at line {}", obs.line));
            };
            if !matches!(prefix.trim(), "" | "-" | "*" | "+") || title.contains(']') {
                return Err(format!("expected a simple map link at line {}", obs.line));
            }
            let citation = format!("design-area@{}@{id}", design.component);
            let bullet = if prefix.trim().is_empty() {
                "- "
            } else {
                prefix
            };
            *row = format!("{bullet}`{citation}` — {title}{right}");
            summary.push(format!("line {}  {citation}", obs.line));
        }
        if !summary.is_empty() {
            edits.push(Edit {
                source: path.clone(),
                destination: path.clone(),
                text: lines.concat(),
                map: None,
                summary,
            });
        }
    }
    Ok(edits)
}

fn create(path: &Path, text: &str) -> std::io::Result<()> {
    std::fs::File::create_new(path)?.write_all(text.as_bytes())
}

impl Edit {
    fn apply(&self, root: &Path) -> std::io::Result<()> {
        let source = root.join(&self.source);
        if let Some((path, map)) = &self.map {
            std::fs::create_dir(root.join(path.parent().unwrap()))?;
            create(&root.join(&self.destination), &self.text)?;
            create(&root.join(path), map)?;
            std::fs::remove_file(source)
        } else {
            std::fs::write(source, &self.text)
        }
    }
}

/// Preview or apply the migration of authored design documents.
///
/// # Errors
/// Invalid declarations or an unreadable working tree prevent planning.
pub fn migrate_design(
    manifest: &Manifest,
    checker: &[&Path],
    apply: bool,
) -> Result<DesignMigration, String> {
    if !manifest.complaints().is_empty() {
        return Err("resolve manifest findings before migrating design".into());
    }
    let root = manifest.root();
    let model = Model::build(manifest, checker).map_err(|e| e.to_string())?;
    let anchors = Anchors::of(manifest, model.listing());
    let prefix = crate::git::worktree_prefix(root).map_err(|e| e.to_string())?;
    let mut protected = crate::git::worktree_clean(root).map_err(|e| e.to_string())?;
    protected.extend(crate::git::hidden_index_entries(root).map_err(|e| e.to_string())?);
    let mut report = DesignMigration {
        applied: apply,
        ..Default::default()
    };
    let mut edits = vec![];
    for (anchor, register, home) in anchors.instances() {
        if register.name != "design" {
            continue;
        }
        let Some(design) = DesignRegister::read(&model, &anchors, anchor) else {
            continue;
        };
        match plan(&model, &home, &design) {
            Ok(planned) => edits.extend(planned),
            Err(reason) => {
                report.problems.insert(home.dir, reason);
            }
        }
    }
    for edit in &edits {
        let name = format!("{prefix}{}", slashed(&edit.source));
        if model.untracked().contains(&edit.source)
            || protected.iter().any(|n| n == name.as_bytes())
        {
            report.problems.insert(
                edit.source.clone(),
                "uncommitted or hidden from Git status".into(),
            );
        }
        if let Some((map, _)) = &edit.map {
            let parent = map.parent().ok_or("missing design directory")?;
            let dir = root.join(parent);
            if dir.symlink_metadata().is_ok() {
                report.problems.insert(
                    edit.source.clone(),
                    format!("destination {} already exists", slashed(parent)),
                );
            }
            for path in [map, &edit.destination] {
                if crate::git::ignores(root, &slashed(path)).map_err(|e| e.to_string())? {
                    report
                        .problems
                        .insert(path.clone(), "destination is ignored by Git".into());
                }
            }
            for doc in model.documents() {
                for obs in &doc.observations {
                    if let Observation::Link(target) = &obs.what {
                        let file = target.split('#').next().unwrap_or_default();
                        if doc
                            .rel
                            .parent()
                            .is_some_and(|parent| parent.join(file) == edit.source)
                        {
                            report.links.insert((
                                doc.rel.clone(),
                                obs.line,
                                edit.destination.clone(),
                            ));
                        }
                    }
                }
            }
        }
    }
    if apply && !report.problems.is_empty() {
        return Ok(report);
    }
    for edit in edits {
        if apply {
            if let Err(e) = edit.apply(root) {
                report.problems.insert(edit.source, e.to_string());
                break;
            }
        }
        report.changes.insert(edit.source, edit.summary);
    }
    Ok(report)
}
