---
kind: question
---
# Which documentation structures should the model derive from the Markdown parse?

The model already runs pulldown-cmark over Markdown. It retains selected
observations from events and source offsets in `path@model@src/source/md.rs`.
Other code reconstructs parts of Markdown from lines. Two readings can
disagree on whether the text even has the structure we give it. See
`issue@model@a-heading-line-markdown-renders-as-no-heading-defines-an-entry`
and `issue@model@a-link-target-s-escapes-and-a-title-s-parentheses-are-read-unlike-commonmark`.

## Lead

Trace headings, lists, links and code spans from source through checks
and queries. Compare retaining more events with building a shared tree
where callers need nesting and source ranges. A parser can identify
a list item while project rules still restrict how to spell a reliance.
Keep the ability to diagnose unsupported forms and preserve original
text. Consider the different role of illustrations where a citation can
still name real knowledge but an example must never declare a relationship.
