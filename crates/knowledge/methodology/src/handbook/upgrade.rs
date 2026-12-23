//! Propose the sources of a project's first edition from its AGENTS.md.
use super::Sources;
use crate::{introduction, Introduction};

/// Propose the editable files for a project's first edition. The caller must
/// assemble them against the actual bundle before publishing any change.
///
/// # Errors
/// The previous entry cannot be carried across unambiguously.
pub fn upgrade(command: &str, existing: &str) -> Result<Sources, String> {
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
    fn recognize_only_one_known_block_with_the_pinned_command() {
        let block = include_str!("previous.txt")
            .replace("{command}", "cargo x klarch")
            .replace('\n', "\r\n");
        let text = format!("{block}# Local\r\n");
        let files = upgrade("cargo x klarch", &text).unwrap();
        let intro = &files["introduction.md"];
        assert!(intro.ends_with("# Local\r\n") && !intro.contains("orient"));
        assert!(upgrade("klarch", &text).is_err());
        assert!(upgrade("cargo x klarch", &format!("{block}{text}")).is_err());
        assert!(upgrade("cargo x klarch", &text.replace("orient", "modified")).is_err());
    }
}
