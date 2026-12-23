//! Translate the previous inline additions once, while both formats are known.
use super::Sources;
use crate::{
    introduction,
    project::{Activity, Condition, Role},
    Introduction, Project,
};

/// Propose the editable files for a project's first edition. The caller must
/// assemble them against the actual bundle before publishing any change.
///
/// # Errors
/// The previous entry or configuration cannot be carried across unambiguously.
pub fn upgrade(command: &str, existing: &str, legacy: Option<&str>) -> Result<Sources, String> {
    let old = include_str!("previous.txt").replace("{command}", command);
    let mut prose = existing;
    for block in [
        &old,
        &include_str!("../introduction.txt").replace("{command}", command),
    ] {
        if let Some(rest) = existing
            .strip_prefix(block)
            .or_else(|| existing.strip_prefix(&block.replace('\n', "\r\n")))
        {
            prose = rest;
            break;
        }
    }
    // Reject malformed, displaced and duplicate markers in what remains.
    if introduction(command, prose)? == Introduction::Current {
        return Err(
            "inspect AGENTS.md for a duplicate knowledge-architect block before setup".into(),
        );
    }
    if prose
        .lines()
        .any(|line| line.trim_start().starts_with("%%"))
        || ["{{fragment:", "{{command}}", "{{base}}", "](handbook:"]
            .iter()
            .any(|token| prose.contains(token))
    {
        return Err("inspect AGENTS.md before adoption. Move existing handbook syntax into a separate file and restore it in handbook-src/introduction.md after setup".into());
    }
    let mut intro =
        format!("%% Directions for the main session, such as preparing the checkout.\n{prose}");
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
                    line.contains("{{command}}")
                        || line.contains("{{base}}")
                        || line.contains("](handbook:")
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
                Role::SeedReviewer => return Err(format!(
                    "addition {id} targets the retired seed-reviewer. In .knowledge-architect/methodology.toml, scope its text to independent selection challenges before changing the role to searcher. Otherwise it will reach every investigator."
                )),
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
                    Activity::Audit => "methods/assessment",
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
    sources.insert(
        super::PROJECT.into(),
        "%% Introduce the project, its users and standards to contributors and workers.\n".into(),
    );
    sources.insert(super::INTRO.into(), intro);
    Ok(sources)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_audit_guidance_reaches_the_assessment_method() {
        let config = r#"version = 1
[[addition]]
id = "client-docs"
activity = "audit"
role = "main"
text = "Compare the examples with the client manual."
"#;
        let sources = upgrade("klarch", "", Some(config)).unwrap();
        let pages = super::super::assemble(
            &super::super::bundled(),
            &sources,
            "klarch",
            None,
            "",
            "",
            &[],
        )
        .unwrap();
        let path = std::path::Path::new(super::super::ROOT).join("methods/assessment.md");
        assert!(pages[&path].contains("Compare the examples with the client manual."));
    }

    #[test]
    fn upgrading_preserves_the_scope_of_a_selection_challenge() {
        let config = r#"version = 1
[[addition]]
id = "check-archives"
activity = "ground"
role = "seed-reviewer"
text = "Investigate missing archived formats."
"#;
        let error = upgrade("klarch", "", Some(config)).unwrap_err();
        assert!(error.contains("check-archives"), "{error}");
        let revised = config.replace("seed-reviewer", "searcher").replace(
            "Investigate missing",
            "When challenging a selection, investigate missing",
        );
        let files = upgrade("klarch", "", Some(&revised)).unwrap();
        assert!(files[super::super::CONFIG].contains(r#"target = "roles/searcher""#));
        assert!(files["additions/check-archives.md"].starts_with("When challenging a selection,"));
    }

    #[test]
    fn recognize_only_one_known_block_with_the_pinned_command() {
        let block = include_str!("previous.txt")
            .replace("{command}", "cargo x klarch")
            .replace('\n', "\r\n");
        let text = format!("{block}# Local\r\n");
        let files = upgrade("cargo x klarch", &text, None).unwrap();
        let intro = &files["introduction.md"];
        assert!(intro.ends_with("# Local\r\n") && !intro.contains("orient"));
        assert!(upgrade("klarch", &text, None).is_err());
        assert!(upgrade("cargo x klarch", &format!("{block}{text}"), None).is_err());
        assert!(upgrade("cargo x klarch", &text.replace("orient", "modified"), None).is_err());
    }
}
