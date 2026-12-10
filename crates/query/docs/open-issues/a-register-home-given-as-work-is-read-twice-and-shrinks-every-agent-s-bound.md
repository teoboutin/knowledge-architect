---
kind: defect
---
# A register's home given as a file of the work is read twice, and its words leave every agent's bound

## Summary

`worklist --out` accepts, as a `--work` file, a design home, a `rejected` home or any other file
that holds entries of a register the search reads. Those the selection holds already reach the
agents through the work list, the seed review reads the titles of the others, and every agent reads
the work whole, so the file is read again by every agent, and its words come out of every agent's
bound. Over this repository, adding two register homes to a
270-word work took the search from 26 agents to 47. Such a file never belongs in the work: the
search reaches its entries on its own.

## Details

### What

`work_load` in `path@query@src/worklist/inputs.rs` counts the words of every `--work` file and subtracts
them from the bound, per `design@query@clusters-packed-under-a-word-bound`, whatever the file holds.
Nothing in `worklist` tells a file of the work from a home of a register the work list reads, and
the steps of the record search, which the skill of each occasion hosts, give the work as "the files
of the work" with no exclusion, so the session that dispatches the search meets no
refusal and no notice.

Measured over this repository, on the branch `release-0.11.0`, on the owner's machine, with
`cargo klarch`:

```sh
cargo klarch worklist --out <dir-a> --work crates/cli/CRATES-IO.md --subject x-y
# the work holds 270 words, which leaves 39730 of the 40000-word bound; 26 agents
cargo klarch worklist --out <dir-b> --work crates/cli/CRATES-IO.md \
  --work crates/agent-skills/docs/design/project-configuration.md \
  --work crates/agent-skills/docs/rejected.md --subject x-y
# the work holds 21512 words, which leaves 18488 of the 40000-word bound; 47 agents
```

The occasion that found it: the in-change record search of the commit "[agent-skills, cli,
knowledge-architect] No published text offers a project with no Rust a way to run the checker" was
given as its work a
2001-byte draft of the commit message, `path@cli@CRATES-IO.md`, a document of the design home,
`path@agent-skills@docs/design/project-configuration.md`, the `rejected` home
`register@agent-skills@rejected` and the source of the setup skill,
`path@agent-skills@content/skills/setup/SKILL.md`. The work held 27205 words, which left 12795 of
the 40000-word bound, and the search ran 62 cluster agents. The owner reported that a search over
this repository usually takes around 35.

Ruled out: duplicated entries in the work list. Every one of the 1309 lines of that search's
`agents.txt` names a distinct entry.

### Why it matters

It strains `design@query@clusters-packed-under-a-word-bound`, which subtracts the work's words
from the bound because every agent reads the work: a register home in the work adds no text an
agent lacks, and costs every agent its words. The cost is paid once per agent, so it grows with the
size of the record: in the second measurement above, each of the 47 agents reads 21242 words of
the two register homes, the work's 21512 words less the 270 of `path@cli@CRATES-IO.md`, entries
the work list already gives to the agents that grade them. Each agent also grades
its own entries against a work that holds the whole home they come from, which no verdict needs.

### What would close it

`worklist --out` refuses, or names in a notice, a `--work` file that holds entries of a register
the work list reads, a design home, a `rejected` home, a tripwires home, the goals home or an issue
entry among them, with the repair of giving the draft that quotes the sentences at stake instead;
a test drives `worklist` with such a file and asserts the refusal or the notice. Refusal or notice,
and whether the steps of the record search or the inputs each dispatching skill names state the
rule as well, is decided by the work that closes this entry.
