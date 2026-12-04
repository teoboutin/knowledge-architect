---
kind: question
---
# Does the quick-fixes spec still hold now that the installed-file findings are in the last phase?

## Summary

`spec@plans@path-quickfixes` cited the spec of the slice that renamed the core and moved the installed-file findings to the last phase, which left the plans directory at its harvest. The
quick-fixes spec plans a rewrite of the same order of a `check --fix` run. Does it still hold, accounting for what landed?

## Details

### What

The leaving spec rewrote `design@check@fix-before-the-checks`, which no longer says an upgrade takes two runs, and `design@check@phases-gate-the-report`, whose last phase now holds the family `agents`.
It also added repair text for a reference to a missing skill of the installer's namespace, in `path@model@src/resolver.rs`, and moved the shipped text to `path@check@src/agents.rs`. The quick-fixes spec's rows on the order
of a run, and its paths, were re-pointed mechanically and not read against these.

The spec's row on a raw path's finding quotes its repair as fixed text, "write
`path@<anchor>@<path>`, `path@elsewhere@<path>` for a path outside this tree, or `path@*@<path>` for
every component's own copy", with line numbers in `path@check@src/check/references.rs`. The repair
in `judge_part` of that file now also offers `register@<anchor>@<register>` for a register's home,
and `path@elsewhere@<project>/<path>` for a file of another project, so the quotation and its line
numbers no longer match the code; the two tests it names still pin the whole line. In a file a
glob of `[walk.citation-free]` matches, at either level, that finding names a rewrite in words
instead, per `design@check@citation-free-repairs-name-admitted-forms`, since the file refuses the
`path` form under an
anchor of the project that a respelling of the raw path would write; at the level `all`, so does
every finding a span or a link raises. The spec's rows that say the grammar head gains the refusal of a `path` citation of a
skill or an agent were written before that head's paragraph on a plan document became a head of
its own, `design@model@plan-document-path-citation-refused`, which such a refusal may join instead.

### Why it matters

A spec on hold written against a superseded order would be implemented from false statements, against `design@check@fix-before-the-checks`.

### What would close it

Reading `spec@plans@path-quickfixes` against those heads when its work resumes, correcting it in place, or a judgement that it holds. It leaves with that spec.
