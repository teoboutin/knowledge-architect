//! Assembles the handbook edition of a project from the bundled sources and its own. It reads no
//! file.
//!
//! The project and the bundle each have their own fragments, so a project cannot change a shared
//! text by using the same name.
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
/// The generated files by their path in the project.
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
    /// The agent that a harness launches for this role, if its name differs from the id.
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
    /// Only a role has one.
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
        // Expand a replacement with the project's fragments, before the bundle uses it. Only the
        // finished text crosses over.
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
        // A new kind needs its title in `catalog` too, or no list would show its pages.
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
                    // A harness finds an agent by name. Of two it would load one and say nothing
                    // about the other.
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

    /// The pages of one kind for the handbook index, one line for each with a link.
    fn list(&self, kind: &str) -> String {
        self.lines(kind, |id| format!("[{id}]({kind}/{id}.md)"))
    }

    /// The same for AGENTS.md, where a line has the file's path below the directory of its kind.
    /// The text above the list names that directory once, since every session and every agent reads
    /// this page. See `design@methodology@root-introduction`.
    fn short_list(&self, kind: &str) -> String {
        self.lines(kind, |id| format!("{id}.md"))
    }

    fn lines(&self, kind: &str, name: impl Fn(&str) -> String) -> String {
        let prefix = format!("{kind}/");
        self.pages
            .iter()
            .filter_map(|(key, page)| Some((key.strip_prefix(&prefix)?, page)))
            .map(|(id, page)| format!("- {} — {}\n", name(id), page.description))
            .collect()
    }

    fn catalog(&self) -> String {
        let mut text = String::new();
        for (kind, title) in [
            ("methods", "Methods"),
            ("references", "References"),
            ("roles", "Worker roles"),
        ] {
            let list = self.list(kind);
            if !list.is_empty() {
                text.push_str(&format!("\n## {title}\n\n{list}"));
            }
        }
        text
    }
}

/// What the introduction says about this project in particular, from its manifest and its record.
#[derive(Clone, Copy, Debug, Default)]
pub struct Orientation<'a> {
    /// The components and locations, as a text diagram.
    pub map: &'a str,
    /// The titles of the goals, as a Markdown list. Empty if there are none.
    pub goals: &'a str,
    /// Table rows for the registers the project declares.
    pub discovery_rows: &'a str,
}

/// The goals as AGENTS.md shows them. Readers could take the titles alone for the commitments, so
/// the passage names the command that shows the goal. See
/// `design@knowledge@goal-titles-on-arrival`.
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

/// Puts each list on the line of the shared text that holds its place, beside the text that
/// explains how to use it.
///
/// It reads each line once. A title or a description of the project can hold the same braces, and has
/// to stay as it was written.
fn fill(text: &str, places: &[(&str, String)]) -> Result<String, String> {
    for (place, _) in places {
        let found = text.lines().filter(|line| line == place).count();
        if found != 1 {
            return Err(format!(
                "AGENTS.md needs one line that holds only {place}, and its sources have {found}"
            ));
        }
    }
    let mut filled = Vec::new();
    for line in text.lines() {
        match places.iter().find(|(place, _)| line == *place) {
            // Without rows of its own, a table has to go on without a blank line.
            Some((_, list)) if list.trim().is_empty() => {}
            Some((_, list)) => filled.push(list.trim_end()),
            None => filled.push(line),
        }
    }
    Ok(filled.join("\n"))
}

/// Generates the whole edition: AGENTS.md, the handbook and an agent definition of each role for
/// each of the harnesses.
///
/// Pass every source file, and stop at one that you cannot read. A file that the configuration
/// declares and that is missing here is an error, and so is one that it does not declare. Nothing
/// here can notice an undeclared file that you left out.
///
/// `comparison` is the revision in the examples of the handbook. Without it they use `main`, the
/// branch that setup creates.
///
/// # Errors
///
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
    // The project first, since the bundle's texts take up its replacements.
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
    // AGENTS.md. Why it holds this and in this order is `design@methodology@root-introduction`.
    let shared_text = fill(
        &paragraphs(&[&shared.common, &shared.main]),
        &[
            ("{{goals}}", goals_passage(orientation.goals, command)),
            ("{{discovery-rows}}", orientation.discovery_rows.into()),
            ("{{map}}", format!("```text\n{}```", orientation.map)),
            ("{{methods}}", assembly.short_list("methods")),
            ("{{references}}", assembly.short_list("references")),
        ],
    )?;
    let root = paragraphs(&[&introduction.common, &introduction.main, &shared_text]);
    let mut edition = Edition::new();
    edition.insert("AGENTS.md".into(), root);
    edition.insert(
        format!("{ROOT}/README.md").into(),
        format!("# Handbook\n{}", assembly.catalog()),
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
            let text = framed(definition::LINKS);
            let published = framed(&format!(
                "Links in this role are relative to its file in that checkout,\n`{ROOT}/{key}.md`."
            ));
            definitions.push((key.clone(), agent, page.description, text));
            body = published;
        }
        edition.insert(format!("{ROOT}/{key}.md").into(), format!("{body}\n"));
    }
    let destinations = edition.keys().cloned().collect::<BTreeSet<_>>();
    // Do this before the loop below replaces the placeholders in the pages. An agent never learns
    // which file its text came from, so its links start at the root, as in AGENTS.md. A project
    // wrote its links for the page.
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
                    let path = harness.path(&agent);
                    let text = definition::with_fingerprint(&text, &path);
                    let rendered = harness.render(&agent, description.trim_end(), &text)?;
                    Ok((path, rendered))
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

/// Separates the title of a role from the rest. The opening goes between them, so that the page
/// still begins with its title.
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

// The revision as one literal argument for a shell. The name of a branch can hold a dollar sign or
// a quote.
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

// Fills the placeholders and turns `handbook:` links into relative ones, outside fences. Sources
// use that scheme because one fragment can appear in pages at several depths.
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

/// The sources shipped with this build.
///
/// A new file has to be added to this list and to the bundle's methodology.toml. Assembling refuses
/// one that is in only one of the two.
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
        "discuss.md",
        "discussions.md",
        "fitness.md",
        "foundations-role.md",
        "foundations.md",
        "general.md",
        "implement.md",
        "introduction.md",
        "issues.md",
        "mandatory.md",
        "project.md",
        "investigate.md",
        "gather-by-subject.md",
        "grounding.md",
        "habits.md",
        "design-examples.md",
        "organisation.md",
        "knowledge.md",
        "methodology.toml",
        "oracles.md",
        "outside-sources.md",
        "plan.md",
        "premortem.md",
        "condition.md",
        "contribute.md",
        "concurrent-work.md",
        "branch-shape.md",
        "integration.md",
        "presentation.md",
        "principles.md",
        "prose.md",
        "record.md",
        "recovery.md",
        "retrospective.md",
        "reviewer-beyond.md",
        "reviewer-checks.md",
        "reviewer-duties.md",
        "reviewer-end.md",
        "review.md",
        "searcher.md",
        "setup-harnesses.md",
        "setup-tools.md",
        "setup.md",
        "specification.md",
        "transcript.md",
    )
}
