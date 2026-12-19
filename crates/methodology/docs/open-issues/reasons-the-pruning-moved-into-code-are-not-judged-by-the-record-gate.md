---
kind: todo
---
# The reasons the two pruning passes moved beside code and instructions are not yet judged by the record gate

## Summary

Reapply the record gate to surviving explanations moved into code or guidance.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

The two pruning passes of this repository's design record moved the reason of each removed head
beside the code or the instruction it explained, as the rule then read. The record gate of
decision “record-gate” now writes such a reason only where a developer will need it,
could not tell it by reading the files the work loads or requires, and is likely to reverse the choice. The
moved reasons are not yet judged by it.

## Details

### What

The two commits: "[all] The pruning removes the design heads and the `rejected` entries that fail
every entry or recording test", and "[all] The second pruning pass removes the design heads and the
`rejected` entries that fail every entry or recording test as the repaired tests read them". Their
diffs outside the design and `rejected` homes list the sites, `git show --stat <commit>` on each:
Rust source files of the `check`, `cli`, `model`, `query` and `history` Components,
`path@cli@Cargo.toml`, `%%` lines of installed skills, agents and fragments, the root `CLAUDE.md`,
and principles.

Leads from the review before the merge of the branch that opened this entry, which judged how
faithfully the reasons moved: the comment at `--redact` in `path@cli@src/cli/transcript.rs` dropped
why the residual leak is tolerable, that the repository's own address publishes it anyway; the `%%`
line of the retrospective-intake skill on taking the project file dropped that it keeps the
recurrence of a caught slip reaching this repository.

### Why it matters

A moved reason that fails the gate costs every session that reads its file, and is one more
statement to keep true, against `principle@preserve-knowledge-for-future-decisions`.

### What would close it

Each reason those two commits wrote beside code or an instruction is judged by the gate: kept, or
deleted, its argument staying in the history.
