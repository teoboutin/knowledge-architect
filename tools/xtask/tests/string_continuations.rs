//! A long message is often written over several lines that each end with `\`. Without the `\`, the
//! line break and the indentation become part of the message, and rustfmt and Clippy accept it. An
//! edit can also lose the line break with the `\`. Then a run of spaces is left inside one line.

use std::path::Path;
use std::process::Command;
use tree_sitter::Parser;

// Ties this test to its checkout, per `design@knowledge-architect@a-build-is-tied-to-its-checkout`.
// This package has no library that would.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

/// The numbers of the lines that lack their `\` at the end, or that hold the indentation of a line
/// joined to them. Raw strings are left out, since a text can need this shape.
fn lost_continuations(source: &str) -> Vec<usize> {
    // Texts in our tests are themselves indented by up to six spaces, so a smaller number would
    // report them. With eight, a slip goes unnoticed in the one continued line in twenty that has
    // less indentation.
    const INDENTATION: usize = 8;
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .expect("the Rust grammar loads");
    let tree = parser.parse(source, None).expect("the parser answers");
    let mut lines = Vec::new();
    let mut nodes = vec![tree.root_node()];
    while let Some(node) = nodes.pop() {
        // The grammar makes `\` and the line break after it an escape sequence, so a break that is
        // left in the content has no `\`.
        let raw = node
            .parent()
            .is_some_and(|parent| parent.kind() == "raw_string_literal");
        if node.kind() == "string_content" && !raw {
            let first = source[..node.start_byte()].matches('\n').count() + 1;
            for (nth, line) in source[node.byte_range()].split('\n').enumerate() {
                let text = line.trim_start_matches(' ');
                if nth > 0 && line.len() - text.len() >= INDENTATION {
                    lines.push(first + nth - 1);
                }
                if holds_indentation(text) {
                    lines.push(first + nth);
                }
            }
        }
        nodes.extend(node.children(&mut node.walk()));
    }
    lines.sort_unstable();
    lines
}

/// Whether a run of spaces inside `text` is long enough to be the indentation of a joined line.
/// Tests of our tables hold runs of up to twelve spaces, and longer ones before a `{` that fills a
/// column, so a slip of either shape goes unnoticed.
fn holds_indentation(text: &str) -> bool {
    text.split_once(&" ".repeat(13)).is_some_and(|(_, rest)| {
        let next = rest.trim_start_matches(' ');
        !next.is_empty() && !next.starts_with('{') || holds_indentation(next)
    })
}

#[test]
fn only_a_quoted_string_without_its_backslash_is_reported() {
    let source = r##"
// "a comment
//             with a quote
/* "another
             comment" */
fn f() {
    let quote = '"';
    let right = "one \
                 two\n\
                 three";
    let raw = r#"one
                 two"#;
    let fixture = "a:
      - b";
    let wrong = "one \
                 two
                 three";
    panic!(
        "{right}

         {wrong}"
    );
    let joined = "a version is three numbers joined by `.`, with no leading              zero";
    let table = "two            not an id
      three                        {grammar}";
}
"##;
    assert_eq!(lost_continuations(source), [16, 20, 23]);
}

#[test]
fn every_string_over_several_lines_has_its_backslashes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = Command::new("git")
        .args(["ls-files", "-z", "*.rs"])
        .current_dir(&root)
        .output()
        .expect("git runs");
    assert!(out.status.success(), "{out:?}");
    let list = String::from_utf8(out.stdout).expect("UTF-8 names");
    let mut read = 0;
    let mut lost = Vec::new();
    for name in list.split_terminator('\0') {
        // Git still lists a file that was moved or deleted and not staged.
        let Ok(source) = std::fs::read_to_string(root.join(name)) else {
            continue;
        };
        read += 1;
        lost.extend(
            lost_continuations(&source)
                .iter()
                .map(|line| format!("{name}:{line}")),
        );
    }
    assert!(read > 0, "no Rust file was read");
    assert!(
        lost.is_empty(),
        "These strings would print the indentation of the source, since a line lost the `\\` at \
         its end. Put it back, or use a raw string if the text needs the spaces:\n{}",
        lost.join("\n")
    );
}
