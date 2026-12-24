//! Assemble an edition solely from the selected tree and the pinned bundle.
//! Each source set gets its own fragments, so project declarations cannot
//! accidentally change a shared fragment with the same name.
mod definition;
mod upgrade;
use crate::expand::{name, Expander};
pub use definition::Harness;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
pub use upgrade::upgrade;

/// Source files relative to their source directory.
pub type Sources = BTreeMap<String, String>;
/// Complete set of generated project-relative paths and their contents.
pub type Edition = BTreeMap<PathBuf, String>;

const ROOT: &str = ".knowledge-architect/handbook";
const LOCAL: &str = ".knowledge-architect/handbook-src";
const CONFIG: &str = "methodology.toml";
const PROJECT: &str = "project.md";
const INTRO: &str = "introduction.md";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Catalog {
    version: u32,
    #[serde(default)]
    fragments: BTreeMap<String, String>,
    #[serde(default)]
    replaceable: BTreeMap<String, String>,
    #[serde(default)]
    replace: BTreeMap<String, String>,
    #[serde(default)]
    method: Vec<Document>,
    #[serde(default)]
    reference: Vec<Document>,
    #[serde(default)]
    role: Vec<Document>,
    #[serde(default)]
    addition: Vec<Addition>,
    frame: Option<Frame>,
}

/// Text around a role, on its page and in its agent definitions.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Frame {
    opening: String,
    conditions: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    id: String,
    description: String,
    source: String,
    /// Name of the agent a harness launches for this role.
    agent: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Addition {
    id: String,
    target: String,
    source: String,
}

struct Page {
    description: String,
    body: String,
    /// Roles alone have one.
    agent: Option<String>,
}

#[derive(Default)]
struct Assembly {
    pages: BTreeMap<String, Page>,
    replacements: BTreeMap<String, String>,
    additions: Vec<(String, String, String)>,
}

struct Inputs<'a> {
    files: &'a Sources,
    used: BTreeSet<String>,
}

impl<'a> Inputs<'a> {
    fn read(&mut self, path: &str) -> Result<&'a str, String> {
        if !path.ends_with(".md")
            || path.contains(['\\', ':'])
            || path.split('/').any(|p| matches!(p, "" | "." | ".."))
        {
            return Err(format!("{CONFIG}: invalid relative Markdown path {path:?}"));
        }
        self.used.insert(path.into());
        self.files
            .get(path)
            .map(String::as_str)
            .ok_or_else(|| format!("{CONFIG}: missing source {path}"))
    }
}

struct Opening {
    common: String,
    main: String,
    frame: Option<Frame>,
}

impl Assembly {
    fn add(&mut self, files: &Sources, project: bool) -> Result<Opening, String> {
        let raw = files
            .get(CONFIG)
            .ok_or_else(|| format!("missing {CONFIG}"))?;
        let catalog: Catalog = toml::from_str(raw).map_err(|e| format!("{CONFIG}: {e}"))?;
        if catalog.version != 2 {
            return Err(format!("{CONFIG}: expected version 2"));
        }
        let mut inputs = Inputs {
            files,
            used: BTreeSet::from([CONFIG.to_string()]),
        };
        if project && !catalog.replaceable.is_empty() {
            return Err(format!("{CONFIG}: only the bundle declares [replaceable]"));
        }
        if project && catalog.frame.is_some() {
            return Err(format!("{CONFIG}: only the bundle declares [frame]"));
        }
        if !project && !catalog.replace.is_empty() {
            return Err(format!("{CONFIG}: only the project declares [replace]"));
        }
        let mut fragments = BTreeMap::new();
        for (id, path) in &catalog.fragments {
            name(id)?;
            fragments.insert(id.clone(), inputs.read(path)?.into());
        }
        for (id, path) in &catalog.replaceable {
            name(id)?;
            if fragments.contains_key(id) {
                return Err(format!("{CONFIG}: {id} is both private and replaceable"));
            }
            let default = inputs.read(path)?;
            fragments.insert(
                id.clone(),
                self.replacements
                    .remove(id)
                    .unwrap_or_else(|| default.into()),
            );
        }
        let mut expander = Expander::new(&fragments).map_err(|e| format!("{CONFIG}: {e}"))?;
        let mut read = |path: &str, empty| {
            expander
                .document(inputs.read(path)?, empty)
                .map_err(|e| format!("{path}: {e}"))
        };
        // Resolve local helpers before selecting the shared procedure. Only the
        // finished text crosses scopes. Fenced examples remain literal in both.
        for (id, path) in &catalog.replace {
            name(id)?;
            self.replacements.insert(id.clone(), read(path, false)?);
        }
        let opening = Opening {
            main: read(INTRO, project)?,
            common: read(PROJECT, project)?,
            frame: catalog
                .frame
                .map(|frame| {
                    Ok::<_, String>(Frame {
                        opening: read(&frame.opening, false)?,
                        conditions: read(&frame.conditions, false)?,
                    })
                })
                .transpose()?,
        };
        let namespace = if project { "project/" } else { "" };
        for (kind, docs) in [
            ("methods", catalog.method),
            ("references", catalog.reference),
            ("roles", catalog.role),
        ] {
            for doc in docs {
                if kind == "references" {
                    if !project && doc.id.starts_with("project/") {
                        return Err(format!(
                            "{CONFIG}: references/project/ is reserved for project references"
                        ));
                    }
                    for segment in doc.id.split('/') {
                        name(segment)?;
                    }
                } else {
                    name(&doc.id)?;
                }
                let key = format!("{kind}/{namespace}{}", doc.id);
                if doc.description.trim().is_empty()
                    || doc.description.contains(['\n', '\r'])
                    || doc.description.trim().starts_with("%%")
                {
                    return Err(format!("{CONFIG}: give {key} a one-line description"));
                }
                let agent = if kind == "roles" {
                    let chosen = doc.agent.as_deref().unwrap_or(&doc.id);
                    name(chosen)?;
                    let agent = if project {
                        chosen.to_owned()
                    } else {
                        format!("knowledge-architect-{chosen}")
                    };
                    // A harness finds an agent by name. With two, it would
                    // load one and say nothing about the other.
                    if self
                        .pages
                        .values()
                        .any(|page| page.agent.as_ref() == Some(&agent))
                    {
                        return Err(format!("{CONFIG}: two roles name their agent {agent}"));
                    }
                    Some(agent)
                } else if doc.agent.is_some() {
                    return Err(format!("{CONFIG}: only a role names an agent, not {key}"));
                } else {
                    None
                };
                let body = read(&doc.source, false)?;
                if self
                    .pages
                    .insert(
                        key.clone(),
                        Page {
                            description: doc.description,
                            body,
                            agent,
                        },
                    )
                    .is_some()
                {
                    return Err(format!("{CONFIG}: duplicate {key}"));
                }
            }
        }
        let mut ids = BTreeSet::new();
        for addition in catalog.addition {
            name(&addition.id)?;
            if !project || !ids.insert(addition.id.clone()) {
                return Err(format!(
                    "{CONFIG}: invalid or duplicate project addition {}",
                    addition.id
                ));
            }
            let body = read(&addition.source, false)?;
            self.additions.push((addition.target, addition.id, body));
        }
        if let Some(extra) = files.keys().find(|f| !inputs.used.contains(*f)) {
            return Err(format!("{CONFIG}: undeclared source {extra}"));
        }
        Ok(opening)
    }

    fn catalog(&self, base: &str, roles: bool) -> String {
        let mut text = String::new();
        for (kind, title) in [
            ("methods", "Methods"),
            ("references", "References"),
            ("roles", "Worker roles"),
        ] {
            if kind == "roles" && !roles {
                continue;
            }
            let mut first = true;
            for (key, page) in &self.pages {
                if let Some(id) = key.strip_prefix(&format!("{kind}/")) {
                    if first {
                        text.push_str(&format!("\n## {title}\n\n"));
                        first = false;
                    }
                    text.push_str(&format!(
                        "- [{id}]({base}{key}.md) — {}\n",
                        page.description
                    ));
                }
            }
        }
        text
    }
}

/// What the introduction tells a newcomer about this project in particular,
/// read from its manifest and its record.
#[derive(Clone, Copy, Debug, Default)]
pub struct Orientation<'a> {
    /// The components and locations, as a text diagram.
    pub map: &'a str,
    /// The goals by title, as a Markdown list. Empty while there is none.
    pub goals: &'a str,
    /// Table rows for the registers the project declares.
    pub discovery_rows: &'a str,
}

/// Lead a reader from a title to the goal. The list alone could pass for the
/// commitments. See `design@knowledge@goal-titles-on-arrival`.
fn goals_passage(titles: &str, command: &str) -> String {
    if titles.is_empty() {
        return "The project has recorded no goals yet. Ask the owner what it must achieve before a\n\
                choice that depends on it, and see the foundations reference below.\n"
            .into();
    }
    format!(
        "Use these titles to notice which goals your task touches. A title can\n\
         leave out a condition. `{command} show goal@<id>` gives the goal with the\n\
         introductions that govern it.\n\n{titles}"
    )
}

/// Generate the whole edition, including the root entry point. The caller
/// must supply the complete source inventory and reject unreadable files.
/// The optional comparison revision fills the shell argument in handbook
/// examples. Without a declaration use the branch created by setup.
/// Each role also gets an agent definition for each of the harnesses.
///
/// # Errors
/// A source is missing, malformed, ambiguous or does not expand.
pub fn assemble(
    bundle: &Sources,
    project: &Sources,
    command: &str,
    comparison: Option<&str>,
    orientation: &Orientation<'_>,
    harnesses: &[Harness],
) -> Result<Edition, String> {
    let comparison = comparison_argument(comparison.unwrap_or("main"));
    let mut assembly = Assembly::default();
    let introduction = assembly
        .add(project, true)
        .map_err(|e| format!("{LOCAL}/{e}"))?;
    let shared = assembly
        .add(bundle, false)
        .map_err(|e| format!("bundled handbook: {e}"))?;
    if let Some(id) = assembly.replacements.keys().next() {
        return Err(format!(
            "{LOCAL}/{CONFIG}: {id} is not a replaceable procedure"
        ));
    }
    for (target, id, body) in assembly.additions.drain(..) {
        let page = assembly.pages.get_mut(&target).ok_or_else(|| {
            format!("{LOCAL}/{CONFIG}: addition {id} has unknown target {target}")
        })?;
        page.body
            .push_str(&format!("\n\n## Project addition · {id}\n\n{body}"));
    }
    // See `design@methodology@root-introduction`. Assemble from the same
    // sources before resolving links relative to each published destination.
    let guide = shared
        .common
        .replace("{{discovery-rows}}\n", orientation.discovery_rows)
        .replace("{{goals}}\n", &goals_passage(orientation.goals, command));
    let navigation_guide = format!(
        "## Project map\n\nEach component has its own design, grounding and issues. Use the name before the path in citations.\nWhen a choice may be shared, look for its rationale in the enclosing component.\n\n```text\n{}```\n{}",
        orientation.map,
        assembly.catalog("handbook:", false)
    );
    let mut root = paragraphs(&[
        &introduction.common,
        &introduction.main,
        &guide,
        &shared.main,
        &navigation_guide,
    ]);
    root.push_str(&format!("\n## Local tools\n\nRead the [handbook index]({ROOT}/README.md) for worker roles. Run `{command} --help` for operations. Check `.knowledge-architect/local.md` in the principal checkout for machine-specific instructions if present. In a linked worktree, find the principal checkout in the first entry of `git worktree list`.\n"));
    let mut edition = Edition::new();
    edition.insert("AGENTS.md".into(), root);
    edition.insert(
        format!("{ROOT}/README.md").into(),
        format!("# Handbook\n{}", assembly.catalog("", true)),
    );
    let mut definitions = Vec::new();
    for (key, page) in assembly.pages {
        let mut body = page.body;
        if let (Some(agent), Some(frame)) = (page.agent, &shared.frame) {
            let framed = |links: &str| {
                let (title, role) = titled(&body);
                let opening = format!("{}\n{links}", frame.opening.trim_end());
                paragraphs(&[title, &opening, role, &frame.conditions])
            };
            let text = framed("Links in this role start at the root of that checkout.");
            let published = framed(&format!(
                "Links in this role are relative to its file in that checkout,\n`{ROOT}/{key}.md`."
            ));
            definitions.push((key.clone(), agent, page.description, text));
            body = published;
        }
        edition.insert(format!("{ROOT}/{key}.md").into(), format!("{body}\n"));
    }
    let destinations = edition.keys().cloned().collect::<BTreeSet<_>>();
    // Before the pages lose their placeholders. Links start at the root,
    // as in AGENTS.md, since the agent never learns which file its
    // definition came from. A project wrote its links for the page.
    let from_root = |text: &str| {
        navigation(
            text,
            &format!("{ROOT}/"),
            &destinations,
            command,
            &comparison,
        )
    };
    let mut defined = Edition::new();
    for (key, agent, description, text) in definitions {
        let page = PathBuf::from(format!("{ROOT}/{key}.md"));
        let render = || {
            let text = definition::rebase(&from_root(&text)?, &page);
            // The index shows the description, so its links start there.
            let index = PathBuf::from(format!("{ROOT}/README.md"));
            let description = definition::rebase(&from_root(&description)?, &index);
            harnesses
                .iter()
                .map(|harness| {
                    Ok((
                        harness.path(&agent),
                        harness.render(&agent, description.trim_end(), &text)?,
                    ))
                })
                .collect::<Result<Vec<_>, String>>()
        };
        defined.extend(render().map_err(|why| format!("definition of {agent}: {why}"))?);
    }
    for (path, text) in &mut edition {
        let base = if path.as_path() == std::path::Path::new("AGENTS.md") {
            format!("{ROOT}/")
        } else {
            "../".repeat(
                path.strip_prefix(ROOT)
                    .map_err(|_| "invalid handbook destination")?
                    .components()
                    .count()
                    - 1,
            )
        };
        *text = navigation(text, &base, &destinations, command, &comparison)
            .map_err(|why| format!("{}: {why}", path.display()))?;
    }
    edition.extend(defined);
    Ok(edition)
}

/// Separate the title of a role from the rest, so its page still opens with it.
fn titled(role: &str) -> (&str, &str) {
    match role.trim().split_once('\n') {
        Some((title, rest)) if title.starts_with("# ") => (title, rest.trim_start()),
        _ => ("", role.trim()),
    }
}

fn paragraphs(parts: &[&str]) -> String {
    parts
        .iter()
        .copied()
        .filter(|s| !s.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

// A Git ref can contain shell punctuation, including dollar signs and
// single quotes. Keep the revision a single literal argument in previews.
fn comparison_argument(revision: &str) -> String {
    if revision
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b"_-./:@%+,=".contains(&b))
    {
        revision.to_owned()
    } else {
        format!("'{}'", revision.replace('\'', "'\\''"))
    }
}

// Source links use a stable scheme because the same fragment may appear
// at multiple depths. Resolve only in prose, after all destinations exist.
fn navigation(
    text: &str,
    base: &str,
    destinations: &BTreeSet<PathBuf>,
    command: &str,
    comparison: &str,
) -> Result<String, String> {
    let mut output = String::new();
    let mut fence = crate::expand::Fence::default();
    for (index, line) in text.lines().enumerate() {
        if fence.fenced(line) {
            output.push_str(line);
        } else {
            let replaced = line
                .replace("{{command}}", command)
                .replace("{{base}}", comparison);
            let mut rest = replaced.as_str();
            while let Some((before, after)) = rest.split_once("](handbook:") {
                let (target, tail) = after
                    .split_once(')')
                    .ok_or_else(|| format!("incomplete handbook link at line {}", index + 1))?;
                let file = target.split('#').next().unwrap_or_default();
                if !destinations.contains(&PathBuf::from(format!("{ROOT}/{file}"))) {
                    return Err(format!(
                        "unknown handbook destination {target} at line {}",
                        index + 1
                    ));
                }
                output.push_str(before);
                output.push_str(&format!("]({base}{target})"));
                rest = tail;
            }
            output.push_str(rest);
        }
        output.push('\n');
    }
    Ok(output)
}

#[cfg(test)]
mod tests;

/// Sources shipped with this build, independent of the checkout being read.
pub fn bundled() -> Sources {
    macro_rules! files{
        ($($path:literal),+$(,)?)=>{ Sources::from([$(($path.into(),include_str!(concat!("handbook/bundle/",$path)).into())),+]) };
    }
    files!(
        "agent-conditions.md",
        "agent-opening.md",
        "architecture-role.md",
        "architecture.md",
        "assessment.md",
        "assess-knowledge.md",
        "assess-methodology.md",
        "author.md",
        "authoring.md",
        "cold.md",
        "correctness.md",
        "instructions.md",
        "design.md",
        "findings.md",
        "fitness.md",
        "foundations-role.md",
        "foundations.md",
        "general.md",
        "implement.md",
        "introduction.md",
        "mandatory.md",
        "project.md",
        "investigate.md",
        "grounding.md",
        "design-examples.md",
        "organisation.md",
        "knowledge.md",
        "methodology.toml",
        "oracles.md",
        "plan.md",
        "condition.md",
        "contribute.md",
        "concurrent-work.md",
        "integration.md",
        "presentation.md",
        "prose.md",
        "record.md",
        "recovery.md",
        "retrospective.md",
        "review.md",
        "searcher.md",
        "setup.md",
        "specification.md",
        "transcript.md",
    )
}
