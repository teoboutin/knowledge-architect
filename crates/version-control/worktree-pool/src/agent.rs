//! The names a take accepts for its agents.

/// Check an agent's name and return it. It becomes the name of the agent's scratch directory, so it
/// is one or more ASCII letters, digits, `-` and `_`, which rules out `..` and every path
/// separator.
///
/// A program can call it while it parses its arguments. [`crate::take`] checks each name again.
///
/// # Errors
///
/// The name is empty or holds another character. The message names it.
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

    #[test]
    fn an_agent_is_a_plain_word() {
        assert_eq!(parse_agent("code_claims-1").as_deref(), Ok("code_claims-1"));
        for refused in ["..", "a/b", "a b", "", "a=full", "é"] {
            assert!(parse_agent(refused).is_err(), "{refused:?} is refused");
        }
    }
}
