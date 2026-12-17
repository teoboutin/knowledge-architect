//! The shared root introduction and the boundary of its ownership.

const MARKER: &str = "knowledge-architect:";

/// The change to a project's root AGENTS.md.
#[derive(Debug, PartialEq, Eq)]
pub enum Introduction {
    /// The exact block is already first, with either LF or CRLF endings.
    Current,
    /// Complete proposed file, retaining any project text byte for byte.
    Prepend(String),
}

/// Plan a root introduction using the project's validated command. The caller
/// distinguishes a missing file (empty text) from an unreadable one.
///
/// # Errors
///
/// An ambiguous, edited or displaced block needs investigation by the main session.
pub fn introduction(command: &str, existing: &str) -> Result<Introduction, String> {
    let block = include_str!("introduction.txt").replace("{command}", command);
    let crlf = block.replace('\n', "\r\n");
    let rest = existing
        .strip_prefix(&block)
        .or_else(|| existing.strip_prefix(&crlf));
    if rest
        .unwrap_or(existing)
        .to_ascii_lowercase()
        .split("<!--")
        .skip(1)
        .any(|comment| comment.trim_start().starts_with(MARKER))
    {
        return Err("inspect AGENTS.md for an edited, displaced or duplicate knowledge-architect block and reconcile it before setup".into());
    }
    if rest.is_some() {
        return Ok(Introduction::Current);
    }
    let mut prefix = if existing.contains("\r\n") {
        crlf
    } else {
        block
    };
    if !existing.is_empty() {
        prefix.push_str(if existing.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        });
    }
    Ok(Introduction::Prepend(prefix + existing))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A single block precedes project bytes and survives repeat setup.
    /// Mutation checked by replacing `prefix + existing` with `prefix`.
    #[test]
    fn preserves_prose() {
        for prose in [
            "",
            "# knowledge-architect: Usage",
            "# Local\n\nΔ",
            "# Local\r\n\r\nΔ\r\n",
        ] {
            let Introduction::Prepend(text) = introduction("cargo ka", prose).unwrap() else {
                panic!()
            };
            assert!(text.starts_with("<!-- knowledge-architect:begin -->"));
            assert!(text.contains("`cargo ka orient`"));
            assert!(text.ends_with(prose));
            assert_eq!(
                text.starts_with("<!-- knowledge-architect:begin -->\r\n"),
                prose.contains("\r\n")
            );
            assert_eq!(introduction("cargo ka", &text), Ok(Introduction::Current));
        }
    }

    /// A changed command, incomplete block or second marker needs judgement.
    /// Mutation checked by replacing `rest.unwrap_or(existing)` with `rest.unwrap_or("")`.
    #[test]
    fn refuses_ambiguous_ownership() {
        let Introduction::Prepend(text) = introduction("klarch", "").unwrap() else {
            panic!()
        };
        for ambiguous in [
            text.repeat(2),
            format!("preamble\n{text}"),
            text.replace("orient", "changed"),
            text.replace("klarch", "cargo klarch"),
            "<!-- KNOWLEDGE-ARCHITECT:end -->".into(),
        ] {
            assert!(introduction("klarch", &ambiguous).is_err());
        }
    }
}
