//! Proposes the sources of a project's first edition from its AGENTS.md.
use super::Sources;

/// Proposes the files a project edits for its first edition. Assemble them before you publish
/// anything, since only that shows whether they work.
///
/// # Errors
///
/// The project's text uses syntax that the handbook would interpret.
pub fn upgrade(prose: &str) -> Result<Sources, String> {
    // New syntax that applies to a project's text has to be refused here too.
    if prose
        .lines()
        .any(|line| line.trim_start().starts_with("%%"))
        || ["{{fragment:", "{{command}}", "{{base}}", "](handbook:"]
            .iter()
            .any(|token| prose.contains(token))
    {
        return Err("inspect AGENTS.md before adoption. Move existing handbook syntax into a separate file and restore it in handbook-src/introduction.md after setup".into());
    }
    let intro =
        format!("%% Directions for the main session, such as preparing the checkout.\n{prose}");
    let mut sources = Sources::new();
    sources.insert(super::CONFIG.into(), "version = 2\n".into());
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
    fn the_projects_own_text_becomes_the_introduction() {
        let files = upgrade("# Local\r\n").unwrap();
        assert!(files["introduction.md"].ends_with("\n# Local\r\n"));
        for syntax in ["%% a comment", "{{command}}", "[page](handbook:design)"] {
            assert!(
                upgrade(&format!("# Local\n{syntax}\n")).is_err(),
                "{syntax}"
            );
        }
    }
}
