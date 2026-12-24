---
kind: opportunity
---
# A string that lost its line continuation passes every gate

A long message in Rust is often written over several lines, each ending with `\`. Without the `\`, the line break and the indentation become
part of the message. It then prints a line break or a run of spaces in the middle of a sentence. rustfmt, Clippy and the tests accept it.

It happened four times in November 2026, in messages users read. Reviewers found each, and one repair introduced the next.

## Leads

A test could refuse a string in quotes that holds a line break followed by eight or more spaces. On 24 December 2026 we counted 24 strings with a
line break in our Rust code. Two would break that rule. One is a YAML text that a test expects. The other, in the tests of
`cargo-reader`, looks like a fifth case, without effect there.
The count used a regular expression to find the strings. A test needs something as good to skip comments and raw strings.
