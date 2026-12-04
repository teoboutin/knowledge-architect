---
kind: question
---
# Does the quick-fixes spec still hold now that files declared citation-free are checked?

## Summary

`spec@plans@path-quickfixes` cited the milestone on per-crate changelogs, which left the plans
directory with its last slice's landing, as the work that would check that shipped text cites no
entry of this repository. That check is built. Does the quick-fixes spec still hold, accounting for
what the milestone built?

## Details

### What

The quick-fixes spec listed the milestone among the open entries that bear on its work: it
scheduled the check the closed issue `shipped-text-citing-an-entry-is-unchecked` asked for, since a
fix that wrote a project-specific anchor into shipped text would make a reference that dangles in
every installing project; the spec meets that by its criterion #shipped-text-stays-portable of
`spec@plans@path-quickfixes`, under which a respelling names the target
its span already names. The milestone built `[walk.citation-free]`, with the levels `all` and
`entries`:

- at the level `entries`, an installed copy a glob matches is read for its references alone, and a
  reference naming the project's own entries or anchors is a finding, per
  `design@check@citation-free-paths` and `design@check@installed-copies-read-at-the-level-entries`;
  the source of the shipped text under `path@agent-skills@content/` is not read at that level;
- at either level, a finding names a repair in words, never a form the file refuses, per
  `design@check@citation-free-repairs-name-admitted-forms`, and this repository's changelogs are at the level
  `all`, per
  `design@knowledge-architect@changelogs-hold-no-citation`.

The spec's rows on what `--fix` respells, on the repair text it prints, and the criterion were
written before these levels existed, and were not read against them. Questions it raises, among
others: whether a respelling may target a file a glob of `[walk.citation-free]` matches, where the
respelled span is still a finding; and whether the criterion's argument still needs to hold for the
shipped text's source, which the level `entries` does not read.

### Why it matters

A spec on hold written against a checker without citation-free files would be implemented from
statements the built record contradicts, against `design@check@citation-free-paths` and
`design@check@installed-copies-read-at-the-level-entries`.

### What would close it

Reading `spec@plans@path-quickfixes` against those heads when its work resumes, correcting it in
place, or a judgement that it holds. It leaves with that spec.
