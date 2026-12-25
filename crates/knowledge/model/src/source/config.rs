//! TOML and YAML: the comments, and nothing else.
//!
//! A string in such a file is a value for some program, so it is never prose. The grammars find the
//! comments, since a `#` can also stand in a string or in the script of a CI step. See
//! `design@model@comments-of-configuration-files`.

use toml_parser::lexer::TokenKind;
use toml_parser::Source;
use tree_sitter::Parser;

use super::rs::{runs, CommentLine};
use super::{md, Parsed, Scope, ScopeKind, Trouble};

/// The comments of a TOML file.
pub(crate) fn toml(text: &str) -> Parsed {
    let source = Source::new(text);
    let tokens = source.lex().into_vec();
    let lines = Lines::of(text);
    let comments = tokens
        .iter()
        .filter(|token| token.kind() == TokenKind::Comment)
        .map(|token| lines.comment(text, token.span().start(), token.span().end()))
        .collect();
    // A template need not be valid TOML, and its comments are found all the same. Only a string that
    // never closes hides comments.
    let trouble = tokens
        .iter()
        .find(|token| {
            let quotes = match token.kind() {
                TokenKind::BasicString => "\"",
                TokenKind::LiteralString => "'",
                TokenKind::MlBasicString => "\"\"\"",
                TokenKind::MlLiteralString => "'''",
                _ => return false,
            };
            let string = &text[token.span().start()..token.span().end()];
            string.len() < 2 * quotes.len() || !string.ends_with(quotes)
        })
        .map(|token| Trouble::TomlString {
            line: lines.at(token.span().start()),
        });
    parsed(text, comments, trouble)
}

/// The comments of a YAML file. One in a script that YAML holds as a string is not among them.
pub(crate) fn yaml(text: &str) -> Parsed {
    // In YAML a comment begins a line or follows white space. Without such a `#` there is no comment
    // to miss, as in most lock files and in an OpenAPI file full of `'#/components/…'`. The grammar
    // refuses such a file above 32,767 lines, although it is sound.
    let can_hold_a_comment = text.match_indices('#').any(|(at, _)| {
        let before = text[..at].chars().next_back();
        before.is_none_or(|c| c.is_whitespace() || c == '\u{feff}')
    });
    if !can_hold_a_comment {
        return parsed(text, Vec::new(), None);
    }
    let mut parser = Parser::new();
    let tree = parser
        .set_language(&tree_sitter_yaml::LANGUAGE.into())
        .ok()
        .and_then(|()| parser.parse(text, None));
    // As in a Rust file, a grammar that the parser refuses must not look like a file without
    // comments.
    let Some(tree) = tree else {
        return parsed(text, Vec::new(), Some(Trouble::YamlSyntax));
    };
    let lines = Lines::of(text);
    let mut comments = Vec::new();
    let mut trouble = None;
    let mut cursor = tree.walk();
    // The walk goes by the cursor and not by recursion, so a deep file cannot exhaust the stack.
    'walk: loop {
        let node = cursor.node();
        if node.kind() == COMMENT {
            comments.push(lines.comment(text, node.start_byte(), node.end_byte()));
        }
        // The finding names no line. The grammar mostly takes the whole file for the faulty part.
        if node.is_error() || node.is_missing() {
            trouble = Some(Trouble::YamlSyntax);
        }
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                break 'walk;
            }
        }
    }
    parsed(text, comments, trouble)
}

/// The node kind of a comment in the YAML grammar. A test asks the grammar whether it still has it.
const COMMENT: &str = "comment";

/// Where each line of a text starts.
struct Lines(Vec<usize>);

impl Lines {
    fn of(text: &str) -> Self {
        let after_each_break = text.match_indices('\n').map(|(i, _)| i + 1);
        Lines(std::iter::once(0).chain(after_each_break).collect())
    }

    /// The one-based line of a byte offset.
    fn at(&self, offset: usize) -> u32 {
        self.0.partition_point(|&start| start <= offset) as u32
    }

    /// The comment in a byte range, without its `#`.
    fn comment(&self, text: &str, start: usize, end: usize) -> CommentLine {
        let comment = text[start..end].trim_end_matches('\r');
        CommentLine {
            first: self.at(start),
            text: comment.strip_prefix('#').unwrap_or(comment).to_string(),
            literal: None,
        }
    }
}

fn parsed(text: &str, comments: Vec<CommentLine>, trouble: Option<Trouble>) -> Parsed {
    let mut prose = runs(comments);
    let mut fenced = Vec::new();
    for region in &mut prose {
        let content = region.text.clone();
        let analysis = md::analyse(&content, region);
        region.code = analysis.code;
        region.links = analysis.links;
        fenced.extend(analysis.fenced);
    }
    Parsed {
        prose,
        scopes: vec![Scope {
            kind: ScopeKind::Preamble,
            name: String::new(),
            first: 1,
            last: text.lines().count().max(1) as u32,
        }],
        fenced,
        trouble,
        ..Parsed::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn regions(parsed: &Parsed) -> Vec<(&str, &[u32])> {
        parsed
            .prose
            .iter()
            .map(|p| (p.text.as_str(), p.lines.as_slice()))
            .collect()
    }

    #[test]
    fn toml_gives_its_comments_and_no_string() {
        let text = r##"# one
# two

a = "# no" # three
b = """
# no
"""
c = '''
# no
'''
"##;
        let parsed = toml(text);
        assert_eq!(
            regions(&parsed),
            [(" one\n two", &[1, 2][..]), (" three", &[4])]
        );
        assert_eq!(parsed.trouble, None);
    }

    #[test]
    fn yaml_gives_its_comments_and_neither_strings_nor_scripts() {
        let text = r##"# one
on: push # two
url: a#no
name: "# no"
steps:
  # three
  - run: |
      # no
      true
  # four
  - run: 'x'
"##;
        let parsed = yaml(text);
        assert_eq!(
            regions(&parsed),
            [
                (" one\n two", &[1, 2][..]),
                (" three", &[6]),
                (" four", &[10])
            ]
        );
        assert_eq!(parsed.trouble, None);
    }

    #[test]
    fn windows_line_ends_stay_out_of_the_text() {
        for parsed in [
            toml("# one\r\na = 1\r\n"),
            yaml("# one\r\na: 1\r\n"),
            yaml("\u{feff}# one\r\na: 1\r\n"),
        ] {
            assert_eq!(regions(&parsed), [(" one", &[1][..])]);
            assert_eq!(parsed.trouble, None);
        }
    }

    #[test]
    fn a_toml_string_that_never_closes_is_reported_with_its_line() {
        let line = |parsed: Parsed| match parsed.trouble {
            Some(Trouble::TomlString { line }) => line,
            other => panic!("{other:?}"),
        };
        for unclosed in [
            "a = 1\nb = \"\"\"\n# lost\n",
            "a = 1\nb = '''\n# lost\n",
            "a = 1\nb = \"x # lost\n",
            "a = 1\nb = 'x # lost\n",
        ] {
            assert_eq!(line(toml(unclosed)), 2, "{unclosed:?}");
        }
    }

    #[test]
    fn yaml_that_does_not_parse_is_reported_only_if_it_can_hold_a_comment() {
        let broken = "a: 1\nb: [1, 2\nc: }\n";
        assert_eq!(yaml(broken).trouble, None);
        assert_eq!(yaml(&format!("{broken}d: '#/x'\n")).trouble, None);
        let with_comment = format!("{broken}# lost\n");
        assert_eq!(yaml(&with_comment).trouble, Some(Trouble::YamlSyntax));
    }

    /// If this fails after an upgrade of the grammar, the limit is gone, and the finding and the
    /// design need not mention it.
    #[test]
    fn the_yaml_grammar_refuses_a_very_long_file() {
        let long = "k: v\n".repeat(33_000);
        assert_eq!(yaml(&long).trouble, None);
        assert_eq!(
            yaml(&format!("# one\n{long}")).trouble,
            Some(Trouble::YamlSyntax)
        );
    }

    #[test]
    fn a_toml_template_keeps_its_comments_and_is_sound() {
        let parsed = toml("# one\n[{{name}}]\na = {{value}} # two\nb = \"\"\n");
        assert_eq!(regions(&parsed), [(" one", &[1][..]), (" two", &[3])]);
        assert_eq!(parsed.trouble, None);
    }

    #[test]
    fn an_empty_file_is_sound() {
        for parsed in [toml(""), yaml(""), yaml("# only this\n")] {
            assert_eq!(parsed.trouble, None);
        }
    }

    /// A renamed kind would make every comment vanish without a finding.
    #[test]
    fn the_yaml_grammar_has_the_kind_we_ask_for() {
        let language: tree_sitter::Language = tree_sitter_yaml::LANGUAGE.into();
        assert_ne!(language.id_for_node_kind(COMMENT, true), 0);
    }
}
