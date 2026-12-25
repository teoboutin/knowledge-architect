//! How a complaint about the manifest spells a TOML key, so that the reader finds the table it
//! names.

/// The header of the table `[<table>.<key>]`, its key spelled as [`toml_key`] spells it.
pub(crate) fn keyed_table(table: &str, key: &str) -> String {
    format!("[{table}.{}]", toml_key(key))
}

/// A key as TOML writes it. It stays bare if it holds only ASCII letters, digits, `-` and `_` and
/// is not empty. Any other key becomes a basic string, its quotes, backslashes and control
/// characters escaped, even if the manifest wrote it as a literal string.
///
/// Use this wherever a complaint names a keyed table. The parsed key holds no quotes, so printing
/// it bare could give `[locations.a b]`, which TOML does not read, or `[locations.a.b]`, which is a
/// nested table.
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

    /// A letter outside ASCII is alphanumeric to Rust and still not allowed in a bare key. Reading
    /// the spelling back catches a wrong escape.
    #[test]
    fn a_key_that_is_no_bare_key_is_spelled_as_a_basic_string() {
        assert_eq!(toml_key("a-B_9"), "a-B_9");
        assert_eq!(toml_key(""), "\"\"");
        for (key, expected) in [
            (
                "q\"b\\t\td\u{1}e\u{7f}",
                "\"q\\\"b\\\\t\\td\\u0001e\\u007F\"",
            ),
            ("\u{e9}t\u{e9}", "\"\u{e9}t\u{e9}\""),
            ("a\u{8}b\nc\u{c}d\re", "\"a\\bb\\nc\\fd\\re\""),
        ] {
            let spelled = toml_key(key);
            assert_eq!(spelled, expected, "{key:?}");
            let read: toml::Table = toml::from_str(&format!("{spelled} = 1"))
                .expect("the spelling is a key TOML reads");
            assert!(read.contains_key(key), "{read:?}");
        }
    }

    /// Every complaint of a manifest that declares `extra`, its statement and its repair joined by
    /// ` → `.
    fn complaints_of(extra: &str) -> Vec<String> {
        let text = format!(
            "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
             {extra}[walk]\nskip-dirs = []\nskip-files = []\n"
        );
        crate::manifest::Manifest::parse(std::path::Path::new("/nowhere"), &text)
            .expect("a declaration")
            .complaints()
            .iter()
            .map(|f| {
                assert!(
                    matches!(f, crate::ModelFinding::Manifest(_)),
                    "a finding of the manifest's resolution: {f:?}"
                );
                let (what, action) = f.texts(&crate::RenderContext::default());
                format!("{what} → {action}")
            })
            .collect()
    }

    #[test]
    fn a_refused_location_path_names_the_table_as_toml_writes_it() {
        let found = complaints_of("[locations.\"a b\"]\npath = \"x/../y\"\nregisters = []\n\n");
        assert!(
            found.iter().any(
                |c| c.starts_with("`x/../y` in [locations.\"a b\"] path spells a `..` segment")
            ),
            "{found:#?}"
        );
    }

    /// The name itself is refused too, but only after this complaint.
    #[test]
    fn a_register_declaration_s_complaint_names_the_table_as_toml_writes_it() {
        let found = complaints_of("[registers.\"odd name\"]\nshape = \"file\"\n\n");
        assert!(
            found
                .iter()
                .any(|c| c.starts_with("[registers.\"odd name\"] declares scope nothing")),
            "{found:#?}"
        );
    }

    #[test]
    fn the_repair_of_an_unknown_carried_register_names_its_table_as_toml_writes_it() {
        let found = complaints_of("[locations.plain]\npath = \"one\"\nregisters = [\"a b\"]\n\n");
        assert!(
            found.iter().any(|c| c.starts_with(
                "[locations.plain] carries `a b`, which is no register → declare or repair it in \
                 [registers.\"a b\"], or name one of"
            )),
            "{found:#?}"
        );
    }
}
