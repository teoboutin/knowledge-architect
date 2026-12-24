//! The names a take accepts for its agents.

/// Read one agent's name, which names its scratch directory: one or more ASCII letters, digits,
/// `-` and `_`, so that it is a directory name on every system and never `..`.
/// A binary's declaration of the argument calls it while parsing, and [`crate::take`] checks each
/// name again, since its arguments can be built without the declaration.
///
/// # Errors
///
/// An `Err` naming the agent where the name is empty or holds another character.
pub fn parse_agent(text: &str) -> Result<String, String> {
    let plain = !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if plain {
        Ok(text.to_string())
    } else {
        Err(format!(
            "the agent `{text}` is refused: a name is one or more ASCII letters, digits, `-` and `_`"
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A name becomes a directory name, so `..` and separators are refused.
    #[test]
    fn an_agent_is_a_plain_word() {
        assert_eq!(parse_agent("code_claims-1").as_deref(), Ok("code_claims-1"));
        for refused in ["..", "a/b", "a b", "", "a=full", "é"] {
            assert!(parse_agent(refused).is_err(), "{refused:?} is refused");
        }
    }
}
