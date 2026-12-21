//! Labelled lists from the previous record format that a reader could still take for declarations.
//!
//! A premise is now declared where the argument uses it, and the scope of a principle or an
//! assumption is explained in its text. A list left behind would seem to state a dependency or a
//! scope while no reader acts on it. Each one is a finding naming what replaces it, in every
//! Markdown document, since the list can outlive the entry it described.
//!
//! The subject reader judges the current declarations and `references` resolves their targets.

pub(crate) mod finding;

use std::collections::BTreeSet;

use crate::model::{table, Document, Found, Model};
use crate::Finding;
use finding::{Label, ListsFinding};

pub(crate) fn check(model: &Model) -> Vec<Finding> {
    let mut out = Vec::new();
    for doc in model.documents().iter().filter(|d| d.is_markdown()) {
        for label in [Label::AppliesTo, Label::Constrains, Label::ReliesOn] {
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

/// The lines where `label` stands alone, and those where a near spelling introduces a list.
/// The same words opening an ordinary sentence declare nothing and never did.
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

/// Whether the first line with content after `line` is a list item. A blank line inside a block
/// quote still carries its marker.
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

    // Every fixture spells its text inline: the checker reads no string literal of its own
    // source, per `design@check@checker-source-literals-are-data`.

    /// The findings over one document, each as its line, its label and the text it quotes.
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

    /// The claim: each retired label is one finding at its line whatever holds it, a subject, a
    /// goal or a document with no entry, and with or without items.
    #[test]
    fn a_retired_label_is_a_finding_wherever_it_stands() {
        for (label, text) in [
            (Label::AppliesTo, "**Applies to:**"),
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

    /// The claim: a near spelling is a finding where it introduces a list, in a block quote too,
    /// and the finding quotes it as written. The same words in a sentence, in a fence or in a
    /// Rust comment are none, so applicability can be explained in prose.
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
            found("README.md", "> **Applies to**:\n>\n> - `a-part`\n"),
            [(1, Label::AppliesTo, "> **Applies to**:".to_string())]
        );
        for (path, text) in [
            ("a.md", "Applies to: any run on Linux.\n\nMore.\n"),
            ("a.md", "```\n**Relies on:**\n\n- an illustration\n```\n"),
            ("src/lib.rs", "//! **Relies on:**\n//!\n//! - a thing\n"),
        ] {
            assert_eq!(found(path, text), [], "{text}");
        }
    }

    /// The claim: a declaration in the current form is none of this family's findings.
    #[test]
    fn a_current_declaration_is_silent() {
        let text = "# Area\n\n## Topic `subject:one-topic`\n\n### Why\n\n\
                    - `relies-on` `design@a-project@other-topic`\n  It supplies the clock.\n";
        assert_eq!(found("docs/design/area.md", text), []);
    }
}
