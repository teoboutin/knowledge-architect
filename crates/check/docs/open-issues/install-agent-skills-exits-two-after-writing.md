---
kind: defect
---
# `install-agent-skills` can exit 2 after it has written files, and lists none of them

## Summary

A file the install cannot rewrite stops it after it has rewritten other files. It exits 2 and prints no
`wrote` line, though exit 2 promises an untouched tree elsewhere. The doc comment of `install_into` states
the behaviour and cites this entry. The same holds of a directory at a shipped path: the install fails on
it with `Is a directory`, possibly after earlier writes. A symbolic link at an owned path is refused before
the first write, since the install lists the namespace before `apply` writes anything.

## Details

### What

Reproduced by an adversarial reviewer over a project `init` made, committed:

- A stale primer and agent, and `chmod 000` on a stale skill: exit 2, the others rewritten. `install(...)?` in
  `install_agent_skills` of `path@check@src/commands/mod.rs` drops the list of what was written.

### Why it matters

A session reading exit 2 takes the tree as it left it, against `principle@exit-code-ladder`, and the rewritten
files reach its next commit unannounced, against `goal@agents-work-without-drift`. It strains
`design@knowledge-architect@a-typed-command-returns-its-outcome`: the command returns an `Err` in
place of an outcome that would hold what it wrote, which `check --fix` returns beside its failure.

`init` outside a worktree meets the same case, through `install_into`: with a file of the namespace it cannot
rewrite, it prints each file it wrote, then the error, exit 1, since `refuse_unwritable` covers shipped
destinations only.

### What would close it

The command listing what it wrote before a failure and exiting 1 after any write, as `check --fix` does, with a
binary test.
