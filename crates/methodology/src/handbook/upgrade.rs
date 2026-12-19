//! Translate the previous inline additions once, while both formats are known.
use super::Sources;
use crate::{introduction, Activity, Condition, Introduction, Project, Role};

/// Propose the editable files for a project's first edition. The caller must
/// assemble them against the actual bundle before publishing any change.
///
/// # Errors
/// The previous entry or configuration cannot be carried across unambiguously.
pub fn upgrade(command: &str, existing: &str, legacy: Option<&str>) -> Result<Sources, String> {
    let prose = match introduction(command, existing)? {
        Introduction::Prepend(_) => existing,
        Introduction::Current => {
            let Introduction::Prepend(block) = introduction(command, "")? else {
                unreachable!()
            };
            existing
                .strip_prefix(&block)
                .or_else(|| existing.strip_prefix(&block.replace('\n', "\r\n")))
                .ok_or("inspect existing AGENTS.md before adoption")?
        }
    };
    if prose
        .lines()
        .any(|line| line.trim_start().starts_with("%%"))
        || ["{{fragment:", "{{command}}", "](handbook:"]
            .iter()
            .any(|token| prose.contains(token))
    {
        return Err("inspect AGENTS.md before adoption. Move existing handbook syntax into a separate file and restore it in handbook-src/introduction.md after setup".into());
    }
    let mut intro = format!("%% Introduce this project here. This source may be empty.\n{prose}");
    let mut catalog = String::from("version = 2\n");
    let mut sources = Sources::new();
    if let Some(text) = legacy {
        Project::parse(text)?;
        let old: crate::project::Source = toml::from_str(text).map_err(|e| e.to_string())?;
        for body in old
            .fragments
            .values()
            .chain(old.addition.iter().map(|a| &a.text))
        {
            let mut fence = crate::project::Fence::default();
            if body.lines().any(|line| {
                if fence.fenced(line) {
                    line.contains("{{fragment:")
                } else {
                    line.contains("{{command}}") || line.contains("](handbook:")
                }
            }) {
                return Err("inspect .knowledge-architect/methodology.toml before adoption. Resolve fenced fragment references or literal handbook substitutions that would change meaning.".into());
            }
        }
        if !old.fragments.is_empty() {
            catalog.push_str("\n[fragments]\n");
        }
        for (id, body) in old.fragments {
            let path = format!("fragments/{id}.md");
            catalog.push_str(&format!("{id} = \"{path}\"\n"));
            sources.insert(path, body);
        }
        for addition in old.addition {
            let id = addition.id;
            let mut body = addition.text;
            if !addition.when.is_empty() {
                let conditions = addition
                    .when
                    .into_iter()
                    .map(|c| match c {
                        Condition::InputChanged => "an input has changed",
                        Condition::ReportRejected => "a report failed validation",
                        Condition::DecisionPending => "a decision is pending",
                    })
                    .collect::<Vec<_>>()
                    .join(" or ");
                body = format!("Apply when {conditions}.\n\n{body}");
            }
            let target = match addition.role {
                Role::SeedReviewer => "roles/seed-reviewer",
                Role::Searcher => "roles/searcher",
                Role::Main => match addition.activity {
                    Activity::Session => {
                        intro.push_str(&format!("\n\n## Project addition · {id}\n\n{body}"));
                        continue;
                    }
                    Activity::Ground => "methods/investigate",
                    Activity::Development | Activity::Bounded | Activity::Execution => {
                        "methods/implement"
                    }
                    Activity::Planning => "methods/plan",
                    Activity::Design | Activity::Goals | Activity::Components => "methods/design",
                    Activity::Recording | Activity::Issues => "methods/record",
                    Activity::Review => "methods/review",
                    Activity::Setup => "references/setup",
                    Activity::Configuration => "references/handbook",
                    Activity::Audit => "references/audit",
                    Activity::Intake | Activity::Retrospective => "references/retrospective",
                },
            };
            let path = format!("additions/{id}.md");
            catalog.push_str(&format!(
                "\n[[addition]]\nid = \"{id}\"\ntarget = \"{target}\"\nsource = \"{path}\"\n"
            ));
            sources.insert(path, body);
        }
    }
    sources.insert(super::CONFIG.into(), catalog);
    sources.insert(super::INTRO.into(), intro);
    Ok(sources)
}
