//! How a complaint of the manifest spells a TOML key, so that the table it names is found as the
//! manifest wrote it.

/// The header of the table `[<table>.<key>]`, its key spelled as [`toml_key`] spells it.
pub(crate) fn keyed_table(table: &str, key: &str) -> String {
    format!("[{table}.{}]", toml_key(key))
}

/// A key as TOML writes it: bare where it is a bare key of TOML, one or more ASCII letters, digits,
/// `-` and `_`, and otherwise a basic string, its `"`, its `\` and its control characters escaped.
///
/// A complaint that names a keyed table prints its key so, since the parsed key holds no quotes:
/// `[locations.a b]` is a header the manifest does not hold and TOML does not read, and
/// `[locations.a.b]` reads as a nested table. The key is the one the manifest wrote, a literal
/// string respelled as a basic string included, so a refused row is still found as written, per
/// `principle@printed-paths-with-slashes`.
pub(crate) fn toml_key(key: &str) -> String {
    let bare = !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if bare {
        return key.to_string();
    }
    let mut out = String::from("\"");
    for c in key.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\u{c}' => out.push_str("\\f"),
            '\r' => out.push_str("\\r"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The claim: a key that is no bare key is spelled as a TOML basic string, its `"`, its `\` and
    /// its control characters escaped, the empty key included, so the spelling reads back as the key.
    /// Mutations checked, each caught: in `toml_key`, `'"' => out.push_str("\\\""),` made
    /// `'"' => out.push('"'),`; `'\\' => out.push_str("\\\\"),` made `'\\' => out.push('\\'),`;
    /// and `c if c.is_control() =>` made `c if false =>`.
    #[test]
    fn a_key_that_is_no_bare_key_is_spelled_as_a_basic_string() {
        assert_eq!(toml_key("a-B_9"), "a-B_9");
        assert_eq!(toml_key(""), "\"\"");
        let key = "q\"b\\t\td\u{1}e\u{7f}";
        let spelled = toml_key(key);
        assert_eq!(spelled, "\"q\\\"b\\\\t\\td\\u0001e\\u007F\"");
        let read: toml::Table =
            toml::from_str(&format!("{spelled} = 1")).expect("the spelling is a key TOML reads");
        assert!(read.contains_key(key), "{read:?}");
    }
}
