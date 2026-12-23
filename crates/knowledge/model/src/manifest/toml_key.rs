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
/// `design@knowledge-architect@printed-paths-with-slashes`.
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
    /// its control characters escaped, the empty key included, so the spelling reads back as the key;
    /// a letter outside ASCII makes a key no bare key, and a backspace, a line feed, a form feed and
    /// a carriage return take TOML's short escapes. Mutations checked, each caught: in `toml_key`,
    /// `'"' => out.push_str("\\\""),` made `'"' => out.push('"'),`;
    /// `'\\' => out.push_str("\\\\"),` made `'\\' => out.push('\\'),`;
    /// `c if c.is_control() =>` made `c if false =>`; `.all(|c| c.is_ascii_alphanumeric()` made
    /// `.all(|c| c.is_alphanumeric()`; and each of the arms `'\u{8}' => out.push_str("\\b"),`,
    /// `'\n' => out.push_str("\\n"),`, `'\u{c}' => out.push_str("\\f"),` and
    /// `'\r' => out.push_str("\\r"),` removed.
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

    /// Every complaint of a manifest declaring `extra` between its project and its walk, as its
    /// statement and its repair joined by ` → `, rendered by its kind's texts: the claims here are
    /// how a text spells a key that a brick holds as the manifest's parse gives it.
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

    /// The claim: a location's path refused for its spelling names the location's table with its
    /// key as TOML writes it. Mutation checked: in `normalise_paths`,
    /// `&format!("{} path", keyed_table("locations", name)),` made
    /// `&format!("[locations.{name}] path"),`; caught.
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

    /// The claim: a complaint of a register's declaration names its table with its key as TOML
    /// writes it, a name the id grammar refuses later included. Mutation checked: in
    /// `ManifestFinding::texts`, `let registers = |name: &str| keyed_table("registers", name);`
    /// made `let registers = |name: &str| format!("[registers.{name}]");`; caught.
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

    /// The claim: the repair of a location carrying a name that is no register names the table
    /// that would declare it as TOML writes it. Mutation checked: in `ManifestFinding::texts`, the
    /// arm of `LocationUnknownRegister`, `registers(register),` made
    /// `format!("[registers.{register}]"),`; caught.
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
