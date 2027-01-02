---
kind: opportunity
---
# A project cannot store its mutations and run them all

`mutate run` takes one mutation. Agents who try several write a loop around it, and nothing is
left for the next contributor. The owner wants more. Nobody has designed it yet.

## What the owner described

On 17 December 2026: "In particular I'd imagine a way to store recorded mutations with the tests that are
epected to fail in a project so that mutate can test them all autonomously, in an occasional long job."

They had mentioned "a list of recorded ones" already when the tool was taken in. We then waited for a second
real use. Six in ten of the calls we counted since are a loop or a script over several mutations, so
the wait is over.

## What the loops ran into

- A filter kept only the lines of the baseline and hid the verdicts of eleven mutations. The batch ran again. That was on
  12 November 2026, in a list of 36. On 7 December about 13 were hidden the same way.
- A run was stopped during its baseline and left its record. Every one of the next eleven mutations was then refused. The
  batch gave no verdict at all.
- Each mutation pays for its own baseline and build, even if the command is the same.

## What a design has to settle

- **Which outcome is expected.** With the expected tests recorded, a run can compare them with the failed tests it now recognises. A mutation caught by
  another test is then visible too.
- **Which failed tests count.** If a failed test itself runs tests and prints their failures, `mutate` counts and names those too. A reviewer provoked it: 3 of 11 failed in place of 1 of 2.
  The gates already tell the two apart, in `path@gates@src/distill.rs`. Nobody has met it and the verdict is right, so we left it until names are compared.
- **How a stored mutation goes stale.** The text it replaces can change, move or occur twice, and the test can be renamed. None of these is
  a surviving mutation, and a report has to keep them apart.
- **Where it is stored.** A mutation quoted in a comment of the same file makes its text occur twice, so the tool refuses it unless
  `--line` says which one is meant. That has happened, and a stored line number goes stale with each edit above it.
- **What is worth storing.** The owner does not want one test for each possible mutation, or coverage measured in mutations. They
  found that agents overused the tool. A long list of doubtful value would bring that back.

An empty test selection no longer gives a verdict when the command is `cargo test` or nextest itself. Behind `sh -c` the tool cannot tell in advance. It then prints
`SURVIVED` with the remark that no test ran, and exits 0. An unattended list has to look for that remark, or it repeats the most frequent false result.
See `design@mutate@a-verdict-shows-its-evidence`.
