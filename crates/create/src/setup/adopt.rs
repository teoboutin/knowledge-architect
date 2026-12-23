//! A project grants ownership through the manifest, after publishing the editable sources and before replacing AGENTS.md.
use super::{git, message, metadata, read, slashed, Edit, Manifest, Path, Plan};
use crate::model::{
    handbook::{DEFINITIONS, OUTPUT, SOURCE},
    MANIFEST_NAME,
};
use knowledge_architect_methodology::handbook::{assemble, bundled, upgrade, Harness};

const OLD: &str = ".knowledge-architect/methodology.toml";

pub(crate) fn initial(
    manifest: &Manifest,
    repository: Option<&Path>,
    planned: impl Fn(&Path) -> bool,
) -> Result<Vec<Edit>, String> {
    let root = manifest.root();
    if read(root, Path::new(OLD))?.is_some() {
        return Err(format!("inspect {OLD} before initialization. Move existing additions aside and integrate them in {SOURCE}."));
    }
    let (mut files, entry) = files(manifest, repository, None, planned)?;
    files.push(entry);
    Ok(files)
}

fn files(
    manifest: &Manifest,
    repository: Option<&Path>,
    legacy: Option<&str>,
    planned: impl Fn(&Path) -> bool,
) -> Result<(Vec<Edit>, Edit), String> {
    let root = manifest.root();
    super::directory(&root.join(".knowledge-architect"))?;
    let mut edits = Vec::new();
    let prefix = repository
        .map(|dir| root.strip_prefix(dir).map_err(message))
        .transpose()?
        .unwrap_or(Path::new(""));
    for dir in [SOURCE, OUTPUT].into_iter().chain(DEFINITIONS) {
        let tracked = repository
            .map(|base| git::indexed_under(base, &prefix.join(dir)))
            .transpose()
            .map_err(message)?
            .flatten();
        if metadata(&root.join(dir))?.is_some() || tracked.is_some() {
            return Err(format!(
                "inspect {dir} and move existing material aside before adoption"
            ));
        }
    }
    let visible = |rel: &Path| -> Result<(), String> {
        if let Some(base) = repository {
            let name = slashed(&prefix.join(rel));
            if git::ignores(base, &name).map_err(message)?
                || git::gitignore_files_cover(base, &name).map_err(message)?
            {
                return Err(format!("make {name} visible to Git before setup. Git cannot look inside an ignored directory: for one such as `.claude/`, write `.claude/*` followed by `!.claude/agents/`"));
            }
        }
        Ok(())
    };
    let entry = Path::new("AGENTS.md");
    visible(entry)?;
    let before = read(root, entry)?;

    let sources = upgrade(
        manifest.command(),
        before.as_deref().unwrap_or_default(),
        legacy,
    )?;
    let missing: Vec<_> = manifest
        .missing_descriptions()
        .map(|(_, name)| name)
        .collect();
    if !missing.is_empty() {
        return Err(format!("supply a one-line description in {MANIFEST_NAME} for {} before adopting the handbook. Run the checker for individual repairs.",missing.join(", ")));
    }
    let mut edition = assemble(
        &bundled(),
        &sources,
        manifest.command(),
        manifest.base(),
        &manifest.project_map(),
        &manifest.discovery_rows(),
        &Harness::selected(&manifest.harnesses()),
    )?;
    crate::model::handbook::navigation(&edition, |path| {
        planned(path)
            || sources
                .keys()
                .any(|key| Path::new(SOURCE).join(key) == path)
            || (path != Path::new(OLD) && root.join(path).exists())
    })?;
    let entry_text = edition
        .remove(entry)
        .ok_or("missing generated introduction")?;
    for (path, after) in sources
        .into_iter()
        .map(|(key, text)| (Path::new(SOURCE).join(key), text))
        .chain(edition)
    {
        visible(&path)?;
        edits.push(Edit {
            path,
            before: None,
            after,
        });
    }
    Ok((
        edits,
        Edit {
            path: entry.into(),
            before,
            after: entry_text,
        },
    ))
}

pub(super) fn propose(manifest: &Manifest, plan: &mut Plan) -> Result<(), String> {
    let root = manifest.root();
    let legacy = read(root, Path::new(OLD))?;
    let (files, entry) = files(manifest, Some(root), legacy.as_deref(), |_| false)?;
    plan.edits.extend(files);
    let path = Path::new(MANIFEST_NAME);
    let text = read(root, path)?.ok_or("missing project manifest")?;
    let mut doc = text.parse::<toml_edit::DocumentMut>().map_err(message)?;
    doc["project"]["handbook"] = toml_edit::value("v1");
    let after = doc.to_string();
    let parsed = Manifest::parse(root, &after).map_err(message)?;
    if let Some(reason) = crate::command::first_complaint(&parsed) {
        return Err(reason);
    }
    plan.edits.push(Edit {
        path: path.into(),
        before: Some(text),
        after,
    });
    plan.edits.push(entry);
    if let Some(old) = legacy {
        plan.retire.push((OLD.into(), old));
    }
    Ok(())
}
