//! The names and slot preferences a take accepts.

/// One entry of a take: an agent's name, and the kind of slot it prefers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentEntry {
    /// The agent's name, the name of its scratch directory: one or more ASCII letters, digits, `-`
    /// and `_`.
    pub name: String,
    /// A word the slot's next take prefers: a free slot whose last take had that word is taken
    /// before any other. The same characters as `name`.
    pub kind: Option<String>,
}

/// Read one agent's entry of a take, `<name>` or `<name>=<kind>`, each word one or more ASCII
/// letters, digits, `-` and `_`, so that each is a directory name on every system and never `..`.
/// A binary's declaration of the argument calls it while parsing, and [`crate::take`] checks each
/// entry again, since its arguments can be built without the declaration.
///
/// # Errors
///
/// An `Err` naming the entry where a word is empty or holds another character.
pub fn parse_agent(text: &str) -> Result<AgentEntry, String> {
    let (name, kind) = match text.split_once('=') {
        Some((name, kind)) => (name, Some(kind)),
        None => (text, None),
    };
    let entry = AgentEntry {
        name: name.to_string(),
        kind: kind.map(str::to_string),
    };
    check_entry(&entry)?;
    Ok(entry)
}

/// Refuse an entry whose name or kind is not a word of [`parse_agent`].
pub(crate) fn check_entry(entry: &AgentEntry) -> Result<(), String> {
    let word = |w: &str| {
        !w.is_empty()
            && w.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    };
    if !word(&entry.name) || !entry.kind.as_deref().is_none_or(word) {
        let shown = match &entry.kind {
            Some(kind) => format!("{}={kind}", entry.name),
            None => entry.name.clone(),
        };
        return Err(format!(
            "the agent `{shown}` is refused: an agent's name and its kind are each one or more \
             ASCII letters, digits, `-` and `_`"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The claim: an agent's entry is a name and an optional kind, each one or more ASCII letters,
    /// digits, `-` and `_`; any other character, an empty word and `..` are refused. Mutation
    /// checked, in `check_entry`: `|| b == b'_'` made `|| b == b'.'`, which accepts `..`; caught.
    #[test]
    fn an_agent_entry_is_a_name_and_a_kind_of_plain_words() {
        assert_eq!(
            parse_agent("adversarial-1=full_build"),
            Ok(AgentEntry {
                name: "adversarial-1".to_string(),
                kind: Some("full_build".to_string()),
            })
        );
        assert_eq!(parse_agent("code_claims").map(|e| e.kind), Ok(None));
        for refused in ["..", "a/b", "a b", "", "a=", "=k", "a=b=c", "é", "a=.."] {
            assert!(parse_agent(refused).is_err(), "{refused:?} is refused");
        }
    }
}
