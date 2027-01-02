//! Rust: which byte ranges are prose, and which item each one belongs to. The grammar answers
//! both, for the reasons in `design@model@parsers-find-the-prose-in-source-files`.
//!
//! The grammar's node kinds are matched as strings, so the compiler does not notice a wrong or
//! renamed one. Rust files could then lose their prose without a finding. Add every kind that this
//! module starts to ask for to the list in
//! `every_rust_extractor_node_kind_is_one_the_grammar_defines`. What to look at in an upgrade is in
//! `design@model@rust-parser-keeps-every-comment`.

use tree_sitter::{Node, Parser};

use super::{md, Literals, Parsed, Prose, Scope, ScopeKind};

/// Node kinds that own a scope.
const ITEMS: [&str; 11] = [
    "function_item",
    "impl_item",
    "mod_item",
    "struct_item",
    "enum_item",
    "trait_item",
    "union_item",
    "const_item",
    "static_item",
    "type_item",
    "macro_definition",
];

/// A Rust file: one prose region per run of lines from comments or from string literals, and a
/// scope per item.
///
/// Where the grammar meets a syntax error the result holds what could be read, and
/// `Parsed::trouble` says so.
pub fn parse(text: &str, literals: Literals) -> Parsed {
    let Some(tree) = tree(text) else {
        // The parser refuses a grammar built for another version of it. No test reaches this line.
        // An empty result without a trouble would lose every citation in Rust, and nobody would
        // know.
        return Parsed {
            trouble: Some(super::Trouble::RustSyntax),
            ..Parsed::default()
        };
    };
    let root = tree.root_node();
    let mut collected = Collected {
        src: text,
        literals,
        ..Default::default()
    };
    collected.collect(root, false, 0);
    let Collected {
        mut comments,
        attributes,
        mut items,
        mut names,
        too_deep,
        ..
    } = collected;
    comments.sort_by_key(|c| c.first);
    // `Parsed::scope_at` takes the last item around a line, so of two that open on one line the
    // longer comes first.
    items.sort_by_key(|i| (i.0, std::cmp::Reverse(i.1)));

    // The grammar makes a doc comment and an attribute siblings of the item below them. An item's
    // scope reaches up over them, so that a claim in the comment and the name it documents share a
    // scope.
    let attached: std::collections::HashSet<u32> = comments
        .iter()
        .filter(|c| c.literal.is_none())
        .map(|c| c.first)
        .chain(attributes)
        .collect();
    let mut prose = runs(comments);
    let mut scopes: Vec<Scope> = Vec::new();
    for (i, (first, last, name)) in items.iter().enumerate() {
        // The scope reaches up no further than the line after the previous sibling. A comment
        // trailing that sibling on its last line is attached too, and without this bound the
        // sibling's line would be judged as part of this item.
        //
        // `prev_last < first` leaves out the enclosing items. They come earlier in `items` too and
        // end below this item's first line, so counting one would leave a nested item's doc comment
        // in the enclosing scope.
        let floor = items[..i]
            .iter()
            .filter(|(_, prev_last, _)| prev_last < first)
            .map(|(_, prev_last, _)| *prev_last + 1)
            .max()
            .unwrap_or(1);
        // Of the items that open on one line, the comment above documents the first.
        let leads = i == 0 || items[i - 1].0 != *first;
        let mut top = *first;
        while leads && top > floor && attached.contains(&(top - 1)) {
            top -= 1;
        }
        scopes.push(Scope {
            kind: ScopeKind::Item,
            name: name.clone(),
            first: top,
            last: *last,
        });
    }
    // A citation in a module doc or in a comment between items needs a scope too.
    let last_line = text.lines().count().max(1) as u32;
    scopes.insert(
        0,
        Scope {
            kind: ScopeKind::Preamble,
            name: String::new(),
            first: 1,
            last: last_line,
        },
    );

    let mut fenced = Vec::new();
    for region in &mut prose {
        let text = region.text.clone();
        let a = md::analyse(&text, region);
        region.code = a.code;
        region.links = a.links;
        fenced.extend(a.fenced);
    }
    fenced.sort_unstable();
    fenced.dedup();
    names.sort();
    names.dedup();
    // This grammar is not the compiler's, so a file that compiles can fail here. The finding
    // offers [walk] skip-files for it.
    let trouble = if too_deep {
        Some(super::Trouble::TooDeep)
    } else if root.has_error() {
        Some(super::Trouble::RustSyntax)
    } else {
        None
    };
    Parsed {
        prose,
        scopes,
        fenced,
        list_items: Vec::new(),
        names,
        inert: Vec::new(),
        // A doc comment that opens with `---` holds a thematic break.
        frontmatter: None,
        trouble,
    }
}

fn tree(text: &str) -> Option<tree_sitter::Tree> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .ok()?;
    parser.parse(text, None)
}

/// One line of prose pulled out of a source file, and where it came from.
pub(super) struct CommentLine {
    pub(super) first: u32,
    pub(super) text: String,
    /// The offset of the string literal it comes from, or `None` for a comment. A comment above an
    /// item documents it and a string inside its body does not, so only a comment extends an item's
    /// scope. `runs` gives each literal a region of its own.
    pub(super) literal: Option<usize>,
}

/// Node kinds that bind their initialiser to a name, which makes a string in it data. The case for
/// this, with the counts from Thaum, is in `design@model@parsers-find-the-prose-in-source-files`.
const BINDINGS: [&str; 3] = ["const_item", "static_item", "let_declaration"];

/// Node kinds that are a name.
const NAMES: [&str; 4] = [
    "identifier",
    "type_identifier",
    "field_identifier",
    "shorthand_field_identifier",
];

/// Collect every identifier in a pattern, the names of variants and types there included. Call it
/// on a declaration only. A name collected at a call or an import would make the caller answer for
/// what the name claims, per
/// `design@model@rust-names-count-only-where-declared`.
fn declared(node: Node, src: &str, out: &mut Vec<(u32, String)>) {
    if NAMES.contains(&node.kind()) {
        out.push((
            node.start_position().row as u32 + 1,
            src[node.byte_range()].to_string(),
        ));
        return;
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        declared(child, src, out);
    }
}

/// How deep the walk may go before it gives up on a file. The recursion follows the nesting of the
/// source, and a stack overflow would end the whole run without naming the file. Thaum's deepest
/// item was under 40.
const MAX_DEPTH: usize = 512;

/// What the walk over the syntax tree of `src` gathers.
#[derive(Default)]
struct Collected<'a> {
    src: &'a str,
    literals: Literals,
    comments: Vec<CommentLine>,
    /// Every line of each attribute.
    attributes: Vec<u32>,
    /// The first line, the last line and the name of each item.
    items: Vec<(u32, u32, String)>,
    names: Vec<(u32, String)>,
    too_deep: bool,
}

impl Collected<'_> {
    fn collect(&mut self, node: Node, in_binding: bool, depth: usize) {
        if depth > MAX_DEPTH {
            self.too_deep = true;
            return;
        }
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            if child.kind() == "attribute_item" {
                let (first, last) = (child.start_position().row, child.end_position().row);
                self.attributes.extend(first as u32 + 1..=last as u32 + 1);
            }
            match child.kind() {
                "string_literal" | "raw_string_literal"
                    if self.literals == Literals::Prose && !in_binding =>
                {
                    // The grammar splits a literal at every escape. An escape becomes a space, or
                    // the line breaks it spans, as a line continuation does, so that every later
                    // part keeps its line number.
                    let mut text = String::new();
                    let mut at = None;
                    let mut parts = child.walk();
                    for part in child.named_children(&mut parts) {
                        let source = &self.src[part.byte_range()];
                        match part.kind() {
                            "string_content" => text.push_str(source),
                            "escape_sequence" if source.contains('\n') => {
                                text.extend(source.chars().filter(|c| *c == '\n'))
                            }
                            "escape_sequence" => text.push(' '),
                            _ => continue,
                        }
                        at.get_or_insert(part.start_position().row as u32 + 1);
                    }
                    if let Some(at) = at {
                        for (i, line) in text.split('\n').enumerate() {
                            self.comments.push(CommentLine {
                                literal: Some(child.start_byte()),
                                first: at + i as u32,
                                text: line.to_string(),
                            });
                        }
                    }
                }
                "string_literal" | "raw_string_literal" => {}
                "line_comment" | "block_comment" => {
                    // A doc comment has a content node without its marker. A plain comment has
                    // none, so its marker is trimmed by hand.
                    let content = child
                        .child_by_field_name("doc")
                        .or_else(|| named_child(child, "doc_comment"));
                    // The content of a block comment keeps the `*` that opens each inner line by
                    // convention. A `*` in a `///` line opens a Markdown list and stays.
                    let block = child.kind() == "block_comment";
                    let (body, at) = match content {
                        Some(n) => (
                            if block {
                                self.src[n.byte_range()]
                                    .split('\n')
                                    .map(strip_star)
                                    .collect::<Vec<_>>()
                                    .join("\n")
                            } else {
                                self.src[n.byte_range()].to_string()
                            },
                            n.start_position().row as u32 + 1,
                        ),
                        None => (
                            strip_plain(&self.src[child.byte_range()]),
                            child.start_position().row as u32 + 1,
                        ),
                    };
                    // The content node of a line comment includes its line ending. Splitting that
                    // untrimmed gives an empty line on the row below. It would cut the comment off
                    // from the line right after it, and join it to one that follows a blank line.
                    for (i, line) in body.trim_end_matches(['\n', '\r']).split('\n').enumerate() {
                        self.comments.push(CommentLine {
                            literal: None,
                            first: at + i as u32,
                            // Only the space after the marker goes. More would flatten the
                            // indentation that Markdown reads as nesting.
                            text: line.strip_prefix(' ').unwrap_or(line).to_string(),
                        });
                    }
                }
                kind if ITEMS.contains(&kind) => {
                    // An `impl` block has no name, so it takes the name of its type.
                    let name = named_child(child, "identifier")
                        .or_else(|| child.child_by_field_name("name"))
                        .or_else(|| child.child_by_field_name("type"))
                        .or_else(|| named_child(child, "type_identifier"))
                        .map(|n| self.src[n.byte_range()].to_string())
                        .unwrap_or_else(|| kind.to_string());
                    if let Some(n) = named_child(child, "identifier") {
                        self.names
                            .push((n.start_position().row as u32 + 1, name.clone()));
                    }
                    self.items.push((
                        child.start_position().row as u32 + 1,
                        child.end_position().row as u32 + 1,
                        name,
                    ));
                    // A `const` or a `static` is an item and a binding, and this arm is the one
                    // that matches it.
                    self.collect(child, in_binding || BINDINGS.contains(&kind), depth + 1);
                }
                // An argument is not the value of the binding around its call. The message of an
                // `expect` inside a `let` is written for a reader.
                //
                // Do not add `token_tree` here. It is the body of every macro, so a string bound
                // through `vec!` would become prose while the same string in a plain array stays
                // data.
                "arguments" => self.collect(child, false, depth + 1),
                // These declare names, as the items above do.
                kind @ ("let_declaration" | "parameter" | "closure_parameters") => {
                    if let Some(pattern) = child
                        .child_by_field_name("pattern")
                        .or_else(|| child.child_by_field_name("name"))
                    {
                        declared(pattern, self.src, &mut self.names);
                    } else if child.kind() == "closure_parameters" {
                        declared(child, self.src, &mut self.names);
                    }
                    self.collect(child, in_binding || BINDINGS.contains(&kind), depth + 1);
                }
                kind => self.collect(child, in_binding || BINDINGS.contains(&kind), depth + 1),
            }
        }
    }
}

fn named_child<'a>(node: Node<'a>, kind: &str) -> Option<Node<'a>> {
    let mut cursor = node.walk();
    let found = node.children(&mut cursor).find(|c| c.kind() == kind);
    found
}

/// The text of a comment that has no content node, without its markers. Left in place, the `*`
/// that opens a line of a block comment would hide a blockquote after it. After `//` it opens a
/// list item.
fn strip_plain(text: &str) -> String {
    let t = text.trim_start();
    for marker in ["///", "//!", "//"] {
        if let Some(rest) = t.strip_prefix(marker) {
            return rest.to_string();
        }
    }
    for marker in ["/*!", "/**", "/*"] {
        if let Some(rest) = t.strip_prefix(marker) {
            let body = rest.trim_end_matches("*/");
            return body
                .split('\n')
                .map(strip_star)
                .collect::<Vec<_>>()
                .join("\n");
        }
    }
    t.to_string()
}

/// A line of a block comment without the `*` that opens it and the space after.
///
/// Without a space or the line end after it, a `*` opens emphasis and stays. `*"..."*` is how a
/// rule is quoted inside a line.
fn strip_star(line: &str) -> &str {
    let body = line.trim_start();
    match body.strip_prefix('*') {
        Some(rest) if rest.is_empty() || rest.starts_with([' ', '\t']) => {
            rest.strip_prefix([' ', '\t']).unwrap_or(rest)
        }
        _ => line,
    }
}

/// Join lines of prose that follow one another into one region, since a Markdown construct such as
/// a blockquote spans lines. A line that gives no prose, such as a blank line or one of code alone,
/// ends the region.
pub(super) fn runs(comments: Vec<CommentLine>) -> Vec<Prose> {
    let mut out: Vec<Prose> = Vec::new();
    let mut origin = None;
    for c in comments {
        // A literal stays apart from a comment or another literal on the next line. Joined, an
        // unmatched backtick in the first would pair with one in the second, and a name in
        // backticks there would be read as a plain word.
        let joins = origin == Some(c.literal);
        origin = Some(c.literal);
        match out.last_mut() {
            Some(p) if joins && p.lines.last() == Some(&(c.first - 1)) => {
                p.text.push('\n');
                p.text.push_str(&c.text);
                p.lines.push(c.first);
            }
            _ => out.push(Prose {
                text: c.text,
                lines: vec![c.first],
                // A heading in a source comment defines no entry.
                structural: false,
                code: Vec::new(),
                links: Vec::new(),
                line_starts: Default::default(),
            }),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// If an upgrade of `tree-sitter-rust` renames a node kind or a field that the extractor asks
    /// for, every Rust file could lose its prose with no finding. Keep `asked` and the list of
    /// fields in step with what `collect` asks for.
    #[test]
    fn every_rust_extractor_node_kind_is_one_the_grammar_defines() {
        let language: tree_sitter::Language = tree_sitter_rust::LANGUAGE.into();
        let asked = [
            "string_literal",
            "raw_string_literal",
            "string_content",
            "escape_sequence",
            "line_comment",
            "block_comment",
            "doc_comment",
            "arguments",
            "parameter",
            "closure_parameters",
            "attribute_item",
        ];
        for kind in ITEMS.iter().chain(&BINDINGS).chain(&NAMES).chain(&asked) {
            assert_ne!(
                language.id_for_node_kind(kind, true),
                0,
                "the grammar defines no named node kind `{kind}`"
            );
        }
        for field in ["doc", "name", "type", "pattern"] {
            assert!(
                language.field_id_for_name(field).is_some(),
                "the grammar defines no field `{field}`"
            );
        }
    }

    /// A file read as empty passes every check with nothing checked. Every tracked Rust file here
    /// that holds a comment must yield prose, and every one with a top-level function an item
    /// scope.
    #[test]
    fn every_tracked_rust_file_yields_prose() {
        let root = crate::manifest::tests::this_project();
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&root)
            .args(["ls-files", "-z", "--", "*.rs"])
            .output()
            .expect("git runs");
        assert!(out.status.success(), "git ls-files fails");
        let mut read = 0;
        for path in out.stdout.split(|b| *b == 0).filter(|p| !p.is_empty()) {
            let path = std::str::from_utf8(path).expect("a UTF-8 path");
            let Ok(text) = std::fs::read_to_string(root.join(path)) else {
                continue;
            };
            read += 1;
            let p = parse(&text);
            if text.lines().any(|l| l.trim_start().starts_with("//")) {
                assert!(
                    !p.prose.is_empty(),
                    "{path} holds a comment and yields no prose"
                );
            }
            // A line at column 0 with nothing but a visibility and qualifiers before `fn`.
            let top_level_fn = |l: &str| {
                !l.starts_with(char::is_whitespace)
                    && l.split_once("fn ").is_some_and(|(head, _)| {
                        head.split_whitespace().all(|w| {
                            w == "pub"
                                || w.starts_with("pub(")
                                || ["const", "async", "unsafe", "extern", "\"C\""].contains(&w)
                        })
                    })
            };
            if text.lines().any(top_level_fn) {
                assert!(
                    p.scopes.iter().any(|s| s.kind == ScopeKind::Item),
                    "{path} holds a top-level function and yields no item scope"
                );
            }
        }
        assert!(read > 0, "no tracked Rust file was read");
    }

    /// Reads a file as one outside the checker's own source.
    fn parse(text: &str) -> Parsed {
        super::parse(text, Literals::Prose)
    }

    #[test]
    fn in_data_mode_no_string_literal_is_prose_and_every_comment_still_is() {
        // A literal is dropped in a call, a binding and a macro alike, and the comment above stays
        // a region with its scope.
        const SRC: &str = "/// per note token-42\nfn f() {\n    let s = \"token-42\";\n    \
                           assert!(x, \"token-42 orders them\");\n    g(\"token-42\");\n}\n";
        let p = super::parse(SRC, Literals::Data);
        assert_eq!(p.prose.len(), 1, "{:?}", p.prose);
        assert_eq!(p.prose[0].lines, vec![1]);
        assert!(p.prose[0].text.contains(TOKEN));
        assert_eq!(p.scope_at(3).map(|s| s.name.as_str()), Some("f"));
    }

    /// A citation after an escape in a message must be found, on its own line.
    #[test]
    fn an_unbound_literal_is_read_whole_across_its_escapes() {
        const SRC: &str = r#"fn f() {
    g("x\n`design@a@after-newline` too");
    g("say \"`design@a@after-quote`\" here");
    g("joined \
       `design@a@after-continuation`");
    g("last `design@a@on-line-six`");
}
"#;
        let p = parse(SRC);
        // The file line of the prose line that holds the span.
        let line_of = |span: &str| {
            p.prose.iter().find_map(|r| {
                r.text
                    .split('\n')
                    .position(|l| l.contains(span))
                    .map(|i| r.lines[i])
            })
        };
        assert_eq!(
            line_of("`design@a@after-newline`"),
            Some(2),
            "{:?}",
            p.prose
        );
        assert_eq!(line_of("`design@a@after-quote`"), Some(3), "{:?}", p.prose);
        assert_eq!(
            line_of("`design@a@after-continuation`"),
            Some(5),
            "{:?}",
            p.prose
        );
        assert_eq!(line_of("`design@a@on-line-six`"), Some(6), "{:?}", p.prose);
    }

    const NAMED: &str = "fn helper_holds() {}\n";
    const WANTED: &str = "helper_holds";

    #[test]
    fn a_name_is_collected_where_it_is_declared_and_not_where_it_is_used() {
        // A caller must not owe what the name it calls claims.
        const SRC: &str = "fn helper_holds() {}\nfn caller() { helper_holds(); }\n";
        const WANTED: &str = "helper_holds";
        let lines: Vec<u32> = parse(SRC)
            .names
            .into_iter()
            .filter(|(_, n)| n == WANTED)
            .map(|(l, _)| l)
            .collect();
        assert_eq!(lines, vec![1], "the declaration only");
    }

    #[test]
    fn a_declared_variable_is_a_name() {
        const SRC: &str = "fn f() {\n    let value_seen = 1;\n}\n";
        const WANTED: &str = "value_seen";
        assert!(
            parse(SRC).names.iter().any(|(l, n)| *l == 2 && n == WANTED),
            "{:?}",
            parse(SRC).names
        );
    }

    #[test]
    fn a_name_is_collected_because_prose_cannot_reach_it() {
        let p = parse(NAMED);
        assert!(
            p.names.iter().any(|(l, n)| *l == 1 && n == WANTED),
            "{:?}",
            p.names
        );
    }

    #[test]
    fn a_doc_comment_arrives_without_its_marker() {
        let p = parse("/// One\n/// Two\nfn f() {}\n");
        assert_eq!(p.prose.len(), 1, "one contiguous run");
        assert_eq!(p.prose[0].text, "One\nTwo");
        assert_eq!(p.prose[0].lines, vec![1, 2]);
    }

    #[test]
    fn a_blank_line_ends_a_comment_run() {
        let p = parse("/// One\n\n/// Two\nfn f() {}\n");
        assert_eq!(p.prose.len(), 2);
        assert_eq!(p.prose[0].lines, vec![1]);
        assert_eq!(p.prose[1].lines, vec![3]);
    }

    #[test]
    fn a_blockquote_across_doc_lines_is_one_region() {
        // Read line by line this would be three fragments.
        const SRC: &str = "/// per the note:\n/// > A line.\n/// > continued here.\nfn f() {}\n";
        let p = parse(SRC);
        assert_eq!(p.prose.len(), 1);
        const WANT: &str = "> A line.\n> continued here.";
        assert!(p.prose[0].text.contains(WANT));
    }

    /// A token the tests look for.
    const TOKEN: &str = "token-42";

    #[test]
    fn a_named_string_is_test_data_and_an_unnamed_one_is_a_message() {
        // Bound to a name, as a figure or an address that a test expects.
        const FIXTURE: &str = "fn f() {\n    let s = \"token-42\";\n}\n";
        let fixture = parse(FIXTURE);
        assert!(
            fixture.prose.iter().all(|r| !r.text.contains(TOKEN)),
            "{:?}",
            fixture.prose
        );
        // The message of an assertion is written for a reader.
        const MESSAGE: &str = "fn f() {\n    assert!(x, \"token-42 orders them\");\n}\n";
        let message = parse(MESSAGE);
        assert!(
            message.prose.iter().any(|r| r.text.contains(TOKEN)),
            "{:?}",
            message.prose
        );
        // So is an argument, even inside a `let`.
        const INSIDE: &str = "fn f() {\n    let x = y.expect(\"token-42 orders them\");\n}\n";
        let inside = parse(INSIDE);
        assert!(
            inside.prose.iter().any(|r| r.text.contains(TOKEN)),
            "{:?}",
            inside.prose
        );
    }

    #[test]
    fn code_that_is_not_a_string_is_never_prose() {
        const SRC: &str = "fn f() -> f64 {\n    100.4 * ratio\n}\n";
        let p = parse(SRC);
        assert!(p.prose.is_empty(), "{:?}", p.prose);
    }

    #[test]
    fn a_formatted_return_type_is_not_a_blockquote() {
        // rustfmt can break a long signature so that a line opens with `>`.
        const SRC: &str = "fn f()\n-> Result<(usize, usize), E>\n{\n    todo!()\n}\n";
        let p = parse(SRC);
        assert!(p
            .prose
            .iter()
            .all(|r| !r.text.trim_start().starts_with('>')));
    }

    #[test]
    fn an_item_scope_reaches_up_over_its_doc_comment_and_attributes() {
        // A claim in the doc comment and the name below it must land in one scope, or a quote
        // written in the comment does not count for the name.
        const SRC: &str = "/// documented\n#[test]\n#[allow(\n    dead_code\n)]\nfn f() {}\n";
        let p = parse(SRC);
        let s = p.scope_at(1).expect("a scope holds the doc line");
        assert_eq!(s.kind, ScopeKind::Item);
        assert_eq!((s.first, s.last), (1, 6));
    }

    #[test]
    fn an_item_scope_does_not_reach_up_into_the_previous_item() {
        // The comment trailing `a` is attached, so without the bound on reaching up, `b` would
        // take line 1 and a claim written there would be judged against `b`. The mistake makes one
        // scope contain a sibling. A search for scopes that partly overlap does not find it.
        const SRC: &str = "fn a() {} // trailing\n/// doc for b\nfn b() {}\n";
        let p = parse(SRC);
        assert_eq!(
            p.scope_at(1).map(|s| s.name.as_str()),
            Some("a"),
            "line 1 belongs to the item written on it"
        );
        let b = p
            .scopes
            .iter()
            .find(|s| s.name == "b")
            .expect("b has a scope");
        assert_eq!((b.first, b.last), (2, 3), "b starts at its own doc comment");
    }

    #[test]
    fn a_nested_item_reaches_up_over_its_doc_comment_too() {
        // The enclosing `mod` ends after `f` begins. If the bound counted it as a previous item,
        // the doc comment would stay in the scope of `mod tests`. Most test functions sit in such
        // a module.
        const SRC: &str = "mod tests {\n    /// documented\n    fn f() {}\n}\n";
        let p = parse(SRC);
        let s = p.scope_at(2).expect("a scope holds the doc line");
        assert_eq!(s.kind, ScopeKind::Item);
        assert_eq!(s.name, "f", "the doc line belongs to the item it documents");
        assert_eq!((s.first, s.last), (2, 3));
    }

    #[test]
    fn an_item_scope_spans_the_item_and_nests() {
        let p = parse("fn outer() {\n    fn inner() {}\n}\n");
        let names: Vec<&str> = p
            .scopes
            .iter()
            .filter(|s| s.kind == ScopeKind::Item)
            .map(|s| s.name.as_str())
            .collect();
        assert_eq!(names, vec!["outer", "inner"]);
        assert_eq!(p.scope_at(2).map(|s| s.name.as_str()), Some("inner"));
        let p = parse("/// documented\nmod outer { fn inner() {}\n}\n");
        assert_eq!(p.scope_at(1).map(|s| s.name.as_str()), Some("outer"));
        assert_eq!(p.scope_at(2).map(|s| s.name.as_str()), Some("inner"));
    }

    #[test]
    fn two_literals_on_neighbouring_lines_are_two_regions() {
        const SRC: &str = "fn f() {\n    g(\"a stray ` here\");\n    g(\"see `a-name` too\");\n}\n";
        let p = parse(SRC);
        assert_eq!(p.prose.len(), 2, "{:?}", p.prose);
        assert_eq!(p.prose[1].code.len(), 1, "{:?}", p.prose);
    }

    /// The `*` of a block comment's inner line is decoration, and after `//` it opens a list item.
    #[test]
    fn a_star_opens_a_list_item_in_a_line_comment_alone() {
        let p = parse("// * an item\nfn f() {}\n\n/* one\n * two\n */\nfn g() {}\n");
        assert_eq!(p.prose[0].text, "* an item");
        assert_eq!(p.prose[1].text, "one\ntwo\n");
    }

    #[test]
    fn every_line_has_a_scope_even_outside_an_item() {
        let p = parse("//! A module doc.\n\nfn f() {}\n");
        assert_eq!(p.scope_at(1).map(|s| s.kind), Some(ScopeKind::Preamble));
    }

    #[test]
    fn a_fence_in_a_doc_comment_is_recognised() {
        // A fence in a doc comment never starts its raw line.
        const SRC: &str = "/// ```\n/// 100.1 not a citation\n/// ```\nfn f() {}\n";
        let p = parse(SRC);
        assert_eq!(p.fenced, vec![1, 2, 3]);
    }

    #[test]
    fn a_file_the_grammar_cannot_parse_says_so() {
        assert!(parse("fn f() {}\n").trouble.is_none());
        const BROKEN: &str = "fn f( {{{ unclosed\n";
        assert_eq!(
            parse(BROKEN).trouble,
            Some(crate::source::Trouble::RustSyntax)
        );
    }

    #[test]
    fn a_file_too_deep_to_walk_says_so_instead_of_aborting() {
        // Without a limit this overflows the stack, which ends the run without naming the file.
        let deep = format!(
            "fn f() -> i32 {{ {}1{} }}\n",
            "(".repeat(20_000),
            ")".repeat(20_000)
        );
        assert_eq!(parse(&deep).trouble, Some(crate::source::Trouble::TooDeep));
    }

    #[test]
    fn a_slug_in_a_source_comment_defines_nothing() {
        let p = parse("/// see the decision\nfn f() {}\n");
        assert!(p.prose.iter().all(|r| !r.structural));
    }
}
