//! What adopting the handbook writes, for `init` and for `setup --handbook`.
//!
//! The order of the writes matters when a run breaks off. The editable sources, which hold a copy of the
//! project's AGENTS.md, come before the manifest, which makes the generator the owner of the handbook.
//! The new AGENTS.md comes last. `propose` sets that order for `setup`, and `init` in command.rs its
//! own.
use super::{git, message, metadata, read, slashed, Edit, Manifest, Path, Plan};
use knowledge_architect_methodology::handbook::{assemble, bundled, upgrade, Harness, Orientation};
use knowledge_architect_model::{
    goal_titles,
    handbook::{DEFINITIONS, OUTPUT, SOURCE},
    Model, MANIFEST_NAME,
};

pub(crate) fn initial(
    manifest: &Manifest,
    repository: Option<&Path>,
    planned: impl Fn(&Path) -> bool,
) -> Result<Vec<Edit>, String> {
    // `init` writes a goals home without a goal. Where one already held goals,
    // the check it ends with adds them, or the next `generate`.
    let (mut files, entry) = files(manifest, repository, planned, "")?;
    files.push(entry);
    Ok(files)
}

/// The files of the handbook, and AGENTS.md apart from them because it has to be written last.
/// `planned` accepts the paths that the caller is about to write, so that a link to one is no error.
fn files(
    manifest: &Manifest,
    repository: Option<&Path>,
    planned: impl Fn(&Path) -> bool,
    goals: &str,
) -> Result<(Vec<Edit>, Edit), String> {
    let root = manifest.root();
    super::directory(&root.join(".knowledge-architect"))?;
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
        let path = root.join(dir);
        let occupied = metadata(&path)?.is_some_and(|m| !m.is_dir()) || holds_files(&path)?;
        if occupied || tracked.is_some() {
            return Err(format!(
                "inspect {dir} and move existing material aside before adoption. An interrupted run can have left it"
            ));
        }
    }
    let entry = Path::new("AGENTS.md");
    let before = read(root, entry)?;

    let sources = upgrade(before.as_deref().unwrap_or_default())?;
    let missing: Vec<_> = manifest
        .missing_descriptions()
        .map(|(_, name)| name)
        .collect();
    if !missing.is_empty() {
        return Err(format!("supply a one-line description in {MANIFEST_NAME} for {} before adopting the handbook. Write a component as `{{ path = \"io\", description = \"Read and write measurements\" }}`, and add `description` to the table of a location.",missing.join(", ")));
    }
    let mut edition = assemble(
        &bundled(),
        &sources,
        manifest.command(),
        manifest.base(),
        &Orientation {
            map: &manifest.project_map(),
            goals,
            discovery_rows: &manifest.discovery_rows(),
        },
        &Harness::selected(&manifest.harnesses()),
    )?;
    knowledge_architect_model::handbook::navigation(&edition, |path| {
        planned(path)
            || sources
                .keys()
                .any(|key| Path::new(SOURCE).join(key) == path)
            || root.join(path).exists()
    })?;
    let entry_text = edition
        .remove(entry)
        .ok_or("missing generated introduction")?;
    let edits: Vec<Edit> = sources
        .into_iter()
        .map(|(key, text)| (Path::new(SOURCE).join(key), text))
        .chain(edition)
        .map(|(path, after)| Edit {
            path,
            before: None,
            after,
        })
        .collect();
    if let Some(base) = repository {
        let names: Vec<String> = std::iter::once(entry)
            .chain(edits.iter().map(|edit| edit.path.as_path()))
            .map(|rel| slashed(&prefix.join(rel)))
            .collect();
        let ignored = git::ignored(base, &names).map_err(message)?;
        let covered = git::covered_by_gitignore_files(base, &names).map_err(message)?;
        if let Some(name) = names
            .iter()
            .find(|name| ignored.contains(*name) || covered.contains(*name))
        {
            return Err(format!("make {name} visible to Git before setup. Git cannot look inside an ignored directory: for one such as `.claude/`, write `.claude/*` followed by `!.claude/agents/`"));
        }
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

/// Whether a directory holds anything but directories. Removing the files that a failed run
/// listed leaves empty ones, which the next run can use.
fn holds_files(dir: &Path) -> Result<bool, String> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(format!("{}: {e}", dir.display())),
    };
    for entry in entries {
        let entry = entry.map_err(message)?;
        if !entry.file_type().map_err(message)?.is_dir() || holds_files(&entry.path())? {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(super) fn propose(manifest: &Manifest, plan: &mut Plan) -> Result<(), String> {
    let root = manifest.root();
    let model = Model::build(manifest, &[]).map_err(message)?;
    // Goals of 0.12 are converted after this step, with the handbook at hand, so do not refuse.
    // Never write a list that looks complete and is not.
    let goals = goal_titles(manifest, &model).unwrap_or_else(|reason| {
        let command = manifest.command();
        plan.note = Some(format!(
            "AGENTS.md does not list the goals yet: {reason}. Repair the goals, then run `{command} generate`."
        ));
        format!(
            "- The titles are missing, because {reason}. Read every goal in the files above, until \
             `{command} generate` has written this list.\n"
        )
    });
    let (files, entry) = files(manifest, Some(root), |_| false, &goals)?;
    plan.edits.extend(files);
    let path = Path::new(MANIFEST_NAME);
    let text = read(root, path)?.ok_or("missing project manifest")?;
    let mut doc = text.parse::<toml_edit::DocumentMut>().map_err(message)?;
    doc["project"]["handbook"] = toml_edit::value("v1");
    let after = doc.to_string();
    let parsed = Manifest::parse(root, &after).map_err(message)?;
    if let Some(reason) = crate::create::command::first_complaint(&parsed) {
        return Err(reason);
    }
    plan.edits.push(Edit {
        path: path.into(),
        before: Some(text),
        after,
    });
    plan.edits.push(entry);
    Ok(())
}
