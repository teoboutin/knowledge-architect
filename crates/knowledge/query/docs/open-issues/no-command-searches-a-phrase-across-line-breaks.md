---
kind: opportunity
---
# No command searches a phrase across a line break and inline markup

A contributor who checks that a phrase is gone can find nothing because it is
split across two lines or by emphasis marks. The claim that it is gone is then false,
and only a reviewer who searches again notices. See
`design@methodology@weighing-investigation-results` for when a negative
result needs another check. A shared search would spare each session from
devising its own.

The owner accepted the task in November 2026. On 25 December 2026 they deferred it, because they want to propose "a powerful and generic
search feature which would handle that, among other useful features". Do not build this one alone before that discussion.
Bring it the cases below, and `issue@query@no-command-searches-the-entries-or-lists-an-audit-s-work`.

## What went wrong

- A session claimed that a rewritten rule left no "never an issue" behind,
  after a plain `grep`. Three reviewers showed that both sentences were
  wrapped, so `grep` could not find them. You can see one in
  `git show bb93531b:crates/agent-skills/content/skills/planning/SKILL.md`.
  `grep` finds nothing there, and `perl -0ne` with `\s+` between the words does.
- In another project a branch narrowed or reversed four design subjects, and
  the session wrote its own search for their former wording. Its first repair
  searched for one wording and missed a stale restatement of another, in a
  generated document and in another subject. A second review caught it.

## What the command would do

It takes a phrase and a set of paths or a revision, and prints each hit with
its file and line. Any run of whitespace can stand between two words, a line
break included. Emphasis marks and backticks are ignored. In a Rust comment the next line
begins with `//`, which has to be ignored too.

The other project asked for the files the checker reads as the default, so
Markdown and the comments and string literals of Rust. It also asked for the
commit messages of a range. Those would not help with the second case, since
the texts to repair are in the tree.

It belongs in `klarch`, per `design@knowledge-architect@one-program-for-the-tools`.
It reads files and judges nothing, so `query` can hold it, per
`design@query@query-depends-on-no-check`. Whether it is a command of its own
or an option of an existing one is open.
