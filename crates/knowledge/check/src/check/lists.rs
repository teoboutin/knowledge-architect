//! Labelled lists of an earlier record format, such as `**Relies on:**`.
//!
//! They declare nothing today, and a reader could still take one for a dependency or a scope. So
//! report them in every Markdown document, also where the entry they described has gone.

pub(crate) mod finding;

use std::collections::BTreeSet;

use crate::model::{table, Document, Found, Model};
use crate::Finding;
use finding::{Label, ListsFinding};

pub(crate) fn check(model: &Model) -> Vec<Finding> {
    let mut out = Vec::new();
    for doc in model.documents().iter().filter(|d| d.is_markdown()) {
        // Add a new label here too. The compiler does not ask for it.
        for label in [Label::Constrains, Label::ReliesOn] {
            for line in label_lines(model, doc, label) {
                let text = doc.text.lines().nth(line as usize - 1).unwrap_or_default();
                let kind = ListsFinding::RetiredLabel {
                    label,
                    text: text.trim().to_string(),
                };
                out.push(Found::at(kind, &doc.rel, line).into());
            }
        }
    }
    out
}

/// The lines where `label` stands alone, and those where a similar spelling introduces a list. The
/// same words at the start of a sentence are ordinary prose.
fn label_lines(model: &Model, doc: &Document, label: Label) -> BTreeSet<u32> {
    let near = table::near_labels(model, &doc.rel, label.text());
    table::labelled_lists_in(model, &doc.rel, label.text())
        .iter()
        .map(|list| list.line)
        .chain(
            near.into_iter()
                .filter(|line| introduces_a_list(doc, *line)),
        )
        .collect()
}

/// Whether a list item is the next content after `line`. A blank line in a block quote still has
/// its marker.
fn introduces_a_list(doc: &Document, line: u32) -> bool {
    let blank = |text: &str| {
        text.trim_matches(|c: char| c == '>' || c.is_whitespace())
            .is_empty()
    };
    (line + 1..)
        .zip(doc.text.lines().skip(line as usize))
        .find(|(_, text)| !blank(text))
        .is_some_and(|(next, _)| doc.parsed.list_items.contains(&next))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    // Write each fixture inline. The checker does not read the strings of its own source, per
    // `design@check@checker-source-literals-are-data`.

    /// The line, label and quoted text of each finding.
    fn found(path: &str, text: &str) -> Vec<(u32, Label, String)> {
        let model = Model::from_documents(vec![(PathBuf::from(path), text.to_string())]);
        check(&model)
            .into_iter()
            .map(|finding| match finding {
                Finding::Lists(Found {
                    kind: ListsFinding::RetiredLabel { label, text },
                    source: Some(source),
                    ..
                }) => {
                    assert_eq!(source.path(), Some(std::path::Path::new(path)));
                    (source.line().expect("a line"), label, text)
                }
                other => panic!("another finding: {other:?}"),
            })
            .collect()
    }

    /// The label alone is enough, in any document and without items below it.
    #[test]
    fn a_retired_label_is_a_finding_wherever_it_stands() {
        for (label, text) in [
            (Label::Constrains, "**Constrains:**"),
            (Label::ReliesOn, "**Relies on:**"),
        ] {
            let expected = |line| vec![(line, label, text.to_string())];
            let subject = format!(
                "# Area\n\n## Topic `subject:one-topic`\n\n### Why\n\nReason.\n\n{text}\n\n- `goal@a-goal`\n"
            );
            assert_eq!(found("docs/design/area.md", &subject), expected(9));
            let goal = format!("# Goals\n\n### A goal `##a-goal`\n\n{text}\n\n- `*`\n");
            assert_eq!(found("docs/goals.md", &goal), expected(5));
            assert_eq!(found("README.md", &format!("{text}\n")), expected(1));
        }
    }

    /// People must stay free to write these words in a sentence, a fenced example or a Rust
    /// comment.
    #[test]
    fn a_near_label_is_a_finding_only_where_it_introduces_a_list() {
        assert_eq!(
            found(
                "docs/design/area.md",
                "# Area\n\n**Relies on**:\n\n- `design@a-project@one-topic`\n"
            ),
            [(3, Label::ReliesOn, "**Relies on**:".to_string())]
        );
        assert_eq!(
            found("README.md", "> **Constrains**:\n>\n> - `a-part`\n"),
            [(1, Label::Constrains, "> **Constrains**:".to_string())]
        );
        for (path, text) in [
            ("a.md", "Constrains: any run on Linux.\n\nMore.\n"),
            ("a.md", "```\n**Relies on:**\n\n- an illustration\n```\n"),
            ("src/lib.rs", "//! **Relies on:**\n//!\n//! - a thing\n"),
        ] {
            assert_eq!(found(path, text), [], "{text}");
        }
    }

    #[test]
    fn a_current_declaration_is_silent() {
        let text = "# Area\n\n## Topic `subject:one-topic`\n\n### Why\n\n\
                    - `relies-on` `design@a-project@other-topic`\n  It supplies the clock.\n";
        assert_eq!(found("docs/design/area.md", text), []);
    }
}
