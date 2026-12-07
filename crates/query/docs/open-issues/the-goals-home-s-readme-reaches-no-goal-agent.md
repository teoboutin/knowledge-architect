---
kind: defect
---
# A goals home in the directory shape gives no goal agent its README, where the definitions its goals share sit

## Summary

`klarch worklist --out` gives each goal agent, above each goals file's goals, the text of that file
above its first goal, per `design@query@goal-context-once`. In a goals home in the directory shape,
the definitions the goals share sit in the home's `README.md`, as the installed goal-setting skill
places them, and the README holds no goal, so no goal agent reads them: a goal is graded with its
words in their common sense where a definition narrows them.

## Details

### What

`graph` in `path@query@src/graph.rs` builds one group per goals file and sets its `prose` to
`above_line` over that file's own text, up to its first goal; `path@query@src/worklist/write.rs`
writes it under the label "The goals file above its first goal". A file of the home that holds no
goal, the directory home's `README.md`, yields no group, so its text is given to no agent.

`skill@knowledge-architect-goal-setting@goal-entry-shape` says the head of the root's goals home, in
a directory its `README.md`, "also holds the definitions its goals share". This repository's goals
home, `register@goal`, is in that shape: its `README.md` holds 589 words (`wc -w`),
its definitions among them, "**a tool**: a program, a command or a library function that runs
without an agent's judgement" included, and no goal, while its six goals files hold 2 to 6 goals
each (`grep -c '^## ' docs/goals/*.md`).

Reproduction, on main at the tag v0.11.0 plus 412 commits: write a file holding one word, then

```sh
cargo klarch worklist --out <dir> --work <the file> --component query
grep -c '^## Goals' <dir>/agent-*/entries.md
grep -rl 'a tool\*\*: a program' <dir>
```

The first `grep` counts six goals groups in the first agent, each headed "The goals file above its
first goal" with the title and first paragraph of its own file; the second finds no file.

The instance that showed it: the standing answers on missed entries and on caught slips of
2026-11-27-knowledge-architect-changelog-command-slice-klarch-workflow, received by this
repository's intake of seventy-nine files: a reading put to the owner, D16, rested on a premise that
the definition of "a tool" defeated, and the design-conformance review found it after the owner had been
asked. Not established: whether a goal agent given the definition would have graded that work
otherwise.

Ruled out: the definitions do not reach the cluster agents either, which are given each goal's title
line alone, per `design@query@goal-context-once`; and `design@query@record-is-every-register-entry`
keeps a home's prose outside every entry out of the record's entries, so no seed or pull-in can
select it.

### Why it matters

`goal@records-reach-their-reader` asks that a recorded item reach the work it bears on, and a goal
reaches the record search's grading only through its goal agent: a goal agent that reads "a tool" in
its common sense can grade `constrains` a work the defined sense rules out, or miss a `conflicts`.
Every project whose goals home is a directory, the shape the installed skill offers for a home that
holds several files, meets it at every search.

### What would close it

A change to `graph` in `path@query@src/graph.rs`, under `skill@klarch-development`, that gives the
goal agents the text of a directory goals home's `README.md` beside each goals file's text, either
above each goals group or once per goal agent, the choice weighed against the word bound of
`design@query@worklist-bound-is-40000-words`; `design@query@goal-context-once` worded to name it;
and a test over a mock project whose goals home is a directory with definitions in its README, which
fails before the change.

