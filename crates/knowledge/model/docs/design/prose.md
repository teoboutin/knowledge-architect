# Which text counts as written for a reader

A Rust file mixes explanations with data. A comment may cite a design and
expect the citation to be checked. A string may contain the same characters
because a test needs them. This area explains how the reader separates the two,
and which other kinds of file it reads.

## How do we recognise prose in a source file? `subject:parsers-find-the-prose-in-source-files`

An early checker decided line by line. A line starting with `//` was a comment
and one starting with `>` was a quotation. In Thaum, a project that uses these
tools, a return type happened to begin a line with `>` and was read as a
quotation. A number in the code was read as the number of a rule. A rule quoted
in a block comment was missed because of the `*` that opened the line. Each case
could be patched, and nothing in the approach would have revealed the next.

### Let the language's grammar answer

A Rust parser says where each comment and string begins and ends. The text of
every comment is then read as Markdown, exactly as a document is, so a heading
or a code fence means the same in both places. A Markdown document is prose
throughout, except for its HTML comments, which a reader of the page never
sees.

A scanner that tracked indentation would save the dependency. It would also
fail in silence whenever it misjudged where something ended, which is how the
line-based version failed.

### Example code is still prose

It is tempting to treat a fenced block as data. In Thaum the comments inside
such blocks cited rules on purpose, and skipping them lost 34 citations. Fences,
indented blocks and quotations are all read. A citation given purely as an
illustration needs a placeholder, as explained in
`design@model@a-reference-is-live-in-every-prose`.

### A string is data when it is bound to a name

A failing assertion can tell its reader which rule was broken. Skipping every
string lost 32 such citations in Thaum. Reading every string went wrong in the
other direction. A figure expected by a display test looked like a rule number.

| String in Rust code | Read as prose? |
| --- | --- |
| The message of an assertion | Yes |
| An argument of a function, even inside a `let` | Yes |
| The value of a `let`, `const` or `static` | No |
| A string in a macro call that forms such a value, such as `format!` | No |
| Any string in the checker's own source | No, per `design@check@checker-source-literals-are-data` |

The binding is a convention that a contributor can use. Give a value a name and
the checker leaves it alone.

We once dropped the distinction after a search found no bound string that
looked like a rule. The search had skipped strings spanning several lines, and
two of its matches were dismissed unread. The checker then reported six strings
in three crates, among them an address and a line of tool output. Before
simplifying the rule again, run the changed checker over a project that uses it
and look at what it reports.

### Do strings need reading at all?

The figures above come from one project, whose strings cite an external
specification through an extension. In December 2026 a search there also found 77 lines with a string that
cites an entry of its record, most of them in tests that name the issue of a known defect. The built-in check reads those.
In this repository only the checker's own source has such strings. Projects have meanwhile renamed ordinary code
because a string matched an identifier. The question is open in
`issue@model@string-literals-in-code-may-not-need-reading-at-all`. A change has
to say what happens to both kinds of citation.

## Why read the comments of TOML and YAML files? `subject:comments-of-configuration-files`

A comment in a `Cargo.toml` or a CI workflow often says why a setting is there and cites a design.
Until December 2026 the checker read Markdown and Rust only, so a renamed entry left such a comment
pointing nowhere. Reviewers resolved the citations in our workflows by hand, in three separate reviews.

### These two formats hold nearly all the other citations

In December 2026 we counted the lines with a citation in tracked files that the checker did not read, in four projects
that use it. TOML had 67, YAML 44, and all other files together 4, such as a shell script and `.gitattributes`. Another format needs a grammar
that finds its comments, and is worth one when citations gather there. Until then `show` lists the
citations in such files, per `design@query@reverse-lookup`.

Both formats are read in every project, without a key to turn them on. A project that
had to ask would first have to learn that its comments go unread. One that wants a file left alone names
it under `[walk]`.

### Only comments are read

A string there is a value for some program. It can name a directory or a branch that has the
name of an entry, or hold a citation as an example or a placeholder. The comments get every check that a Rust comment gets,
including the one that asks for the anchor of a path in backticks.

A script inside a CI step is a string to YAML, so a citation in a comment of that script is not checked. The four
projects had none. Put it in a YAML comment above the step. `show` lists such places, and strings, under the heading for what no check reads.
Whether full citations in strings deserve a check is open for Rust too, in
`issue@model@string-literals-in-code-may-not-need-reading-at-all`.

### A grammar finds the comments

Our first trial took the text after a `#` for a comment, with some handling of quotes. It would have had to
learn about strings over several lines and block scalars one case at a time, as in
`design@model@parsers-find-the-prose-in-source-files`. For YAML we use `tree-sitter-yaml`, since `tree-sitter` is here for Rust already.
For TOML we use `toml_parser`, the lexer below the `toml` crate, which itself drops comments.

A test asks the YAML grammar for the kind of node that a comment has, for the reason given in
`design@model@rust-parser-keeps-every-comment`.

### A template of a TOML file is not an error

A project can keep a `.toml` file with placeholders that a program fills in later. We have one ourselves. It is not valid TOML,
and its comments are still easy to find. A first version refused such a file and stopped the
whole run. Now only a string that never closes is reported, since it can swallow the comments
after it. YAML gives us no such tokens, so there a file that does not parse is reported, unless no `#` begins a line or follows white
space, since it then has no comment.

### YAML is read for the sake of CI workflows

The owner said in December 2026 that YAML support is meant for CI scripts, and that supporting exotic YAML would be far
too much effort. So a file that could hold a comment and that the grammar refuses, such as many a Helm template, stops the run until a `[walk]` row names it. We considered letting such a file
pass when it cites nothing. The other checks on its comments would then be skipped, and nobody would know.

The grammar has these limits that we know of:

- It refuses a file of more than 32,767 lines, since it counts rows in 16 bits. One without a
  comment is spared by the rule above, unless a string in it looks like one.
- It refuses a few files that other tools read, such as a quoted value continued no deeper than its key, which YAML 1.2 forbids.
- For a syntax error it mostly takes the whole file for the faulty part, so the finding names no line.
- About 250 nested blocks make `tree-sitter` abort the process, and nothing names the file. We know of no such file, and guard against none.

In December 2026 it accepted all 602 YAML files that we found in a Cargo registry.

- `relies-on` `design@model@parsers-find-the-prose-in-source-files`

## What do we take from the Markdown parser? `subject:markdown-events-not-a-tree`

Our code once found links, lists and code spans with readers of its own, though
pulldown-cmark had already parsed the same text. Two readings can disagree. A
link whose text went on to the next line was never checked, because our reader
saw one line at a time.

The parser now decides where a section, a list item, a code block, a link or a
code span is, and which lines an HTML comment fills. We keep these with their
positions in the file and drop the rest of what it reports.

### Why not keep the whole tree?

No reader has needed one. They ask which section holds a line, or whether some
text is code, and a sorted list of positions answers that. An operation that has
to move freely between a list, its items and their paragraphs would be a reason
to build the tree.

### Where do we still read the text ourselves?

| What we read | Why the parser does not decide |
| --- | --- |
| How a heading or a `relies-on` bullet is written | We accept fewer spellings than Markdown, and a finding has to show what the author typed. See `design@model@headings-open-with-hash-marks`. |
| A citation complete on one line | A stray backtick would hide the next citation. See `design@model@a-span-is-one-line`. |
| Citations in a code block | Those complete on one line are checked, and the parser marks no span there. See `design@model@a-reference-is-live-in-every-prose`. |
| Quotations between quotation marks | Markdown has no such structure. |
| Where a paragraph ends, for a quotation left open | One short pattern does it. From reading the code, we expect that the parser's events would need as much. |

Before adding a pattern for something that Markdown defines, see whether the
parser already reports it.

## Why read Rust with `tree-sitter`? `subject:rust-parser-keeps-every-comment`

Most Rust parsers serve a compiler, for which an ordinary comment means
nothing. Here the comments are what we came for.

### Every comment comes with its position

`tree-sitter-rust` keeps documentation comments, line comments and block
comments in one tree with their positions in the file. A single pass can then
find the prose, relate a comment to the item it documents and report the right
line.

| Alternative | What we would give up |
| --- | --- |
| `syn` | It parsed all 68 Rust files of Thaum when we tried it, and it discards ordinary comments. A second reader would have to find those in the raw text and agree with the first. |
| The syntax crate of rust-analyzer | It keeps comments. We expected frequent interface changes, since it is published as part of that tool. We have not measured how often they occur. |

A stable parser that preserves comments would reopen the choice.

### What to check when upgrading

The reader asks the grammar for node kinds by name, and Rust's compiler cannot
notice when one is renamed. A renamed kind would make comments vanish quietly.
One test compares every name we use with those the grammar defines. Another
expects each Rust file of this repository that contains a comment to yield
prose. The Markdown parser needs neither, because its events are Rust types and
a renamed one fails to compile.

Those tests protect this workspace, where the versions are built together.
In another build the parser could refuse a grammar made for another version of
it. Every Rust file is then reported as one that could not be parsed, under
`design@model@a-failed-parse-is-loud`. We know of no build where it happens, and
no test covers it. If a sound project gets that finding on all its Rust files,
compare the two versions before looking at the files.

- `relies-on` `design@model@parsers-find-the-prose-in-source-files`

## Where does a Rust name count as a claim? `subject:rust-names-count-only-where-declared`

An extension may let a test state the rule it covers in its own name, such as
`rule_042_rejects_empty_input`. The name is code, so reading prose never finds
it. The model collects names separately for such an extension.

### Collect the declaration and leave its uses

The author of a function chooses its name once. Every import and call then
repeats it because the language requires that. If each repetition counted as a
citation, a caller would owe an explanation of a rule it may know nothing
about, in a place with no room for one. Only the declaration is collected.

### Nothing in the built-in checks reads these names

The model offers them for extensions, and Thaum's rules were the case that
called for them. Before removing the collection as unused, look at the
extensions that build on this crate. Prose that mentions a Rust item raises a
different question, discussed in
`issue@model@a-rust-item-named-in-prose-has-no-checked-form`.
