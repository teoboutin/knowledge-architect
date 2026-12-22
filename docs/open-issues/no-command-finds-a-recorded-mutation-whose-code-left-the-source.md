---
kind: question
---
# Would a one-time search for obsolete mutation recipes help maintainers?

The former development skill required exact recipes. We now favour
explaining what the test distinguishes. See
`design@methodology@reasoning-behind-tests`. A detector maintained for
every project would assume a continuing supply of quoted edits.
That premise has changed. Existing examples here could still mislead
a contributor into copying the convention or trusting an obsolete result.

## Context

- The development skill, in its source path / agent-skills / content/skills/development/SKILL.md:
  "**A recorded check quotes** the `-` and `+` lines of the mutation, the file and the function or
  type that holds them, and the verdict". The code-shape reviewer,
  path / agent-skills / content/agents/code-shape-reviewer.md, reports "for a test of logic, its
  recorded mutation" where it is missing; nothing asks whether the quoted code still exists.
- No verb of `klarch` and no `cargo x` command reads recorded mutations: `klarch --help` and
  `ls tools/xtask/src/` list none, at the intake of 2026-11-14.

Instance: the session on the record search's verdicts in this repository, 2026-11-10, C2 of its
workflow file. The code-shape reviewer wrote a script of about twenty lines that gathers each test's
doc comment recording a mutation, extracts each fragment quoted before "made", and reports those no
longer in the source; it found two records whose quoted code had changed since the mutation ran,
one stating an outcome the code no longer produced. The file proposes a command listing each
recorded mutation whose quoted fragment no longer appears in its file, which the code-shape
reviewer points to.

The rivals: a sentence in the code-shape reviewer's definition asking it to check each record's
quoted lines against the source, with no command; or no change, on one instance.

## Lead

If stale comments keep causing mistakes, try a bounded search here
before proposing a maintained command. A missing quotation tells us
where to read. It says little about what the test still catches.
