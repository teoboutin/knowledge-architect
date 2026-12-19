//! A project grants ownership through the manifest, after publishing the editable sources and before replacing AGENTS.md.
use super::{git, message, metadata, read, slashed, Edit, Manifest, Path, Plan};
use crate::model::{
    handbook::{OUTPUT, SOURCE},
    MANIFEST_NAME,
};
use knowledge_architect_methodology::handbook::{assemble, bundled, upgrade};

const OLD: &str = ".knowledge-architect/methodology.toml";

pub(super) fn propose(manifest: &Manifest, plan: &mut Plan) -> Result<(), String> {
    let root = manifest.root();
    for dir in [SOURCE, OUTPUT] {
        if metadata(&root.join(dir))?.is_some()
            || git::indexed_under(root, Path::new(dir))
                .map_err(message)?
                .is_some()
        {
            return Err(format!(
                "inspect {dir} and move existing material aside before adoption"
            ));
        }
    }
    let entry = Path::new("AGENTS.md");
    let before = read(root, entry)?;
    let legacy = read(root, Path::new(OLD))?;
    let sources = upgrade(
        manifest.command(),
        before.as_deref().unwrap_or_default(),
        legacy.as_deref(),
    )?;
    let mut edition = assemble(&bundled(), &sources, manifest.command())?;
    let entry_text = edition
        .remove(entry)
        .ok_or("missing generated introduction")?;
    for (path, after) in sources
        .into_iter()
        .map(|(key, text)| (Path::new(SOURCE).join(key), text))
        .chain(edition)
    {
        let name = slashed(&path);
        if git::ignores(root, &name).map_err(message)?
            || git::gitignore_files_cover(root, &name).map_err(message)?
        {
            return Err(format!("make {name} visible to Git before setup"));
        }
        plan.edits.push(Edit {
            path,
            before: None,
            after,
        });
    }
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
    plan.edits.push(Edit {
        path: entry.into(),
        before,
        after: entry_text,
    });
    if let Some(old) = legacy {
        plan.retire.push((OLD.into(), old));
    }
    Ok(())
}
