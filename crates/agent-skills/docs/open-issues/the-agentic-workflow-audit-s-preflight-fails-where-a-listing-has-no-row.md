---
kind: defect
---
# The agentic-workflow audit's preflight is told to fail when a listing it saves has no row, which a project with no issue or no tripwire meets

## Summary

The preflight of the saved workflow `knowledge-architect-agentic-workflow-audit` runs the checker's
`issues` and `tripwires` and tells its agent "Return done true only if every command succeeded";
both commands exit 1 when they list no row, as in a project with no issue or no tripwire, so an
agent that reads exit 1 as a failure returns `done: false`, and the script throws `preflight
failed`, ending the pass before any auditor runs. The commands' exit codes are measured; the
agent's reading of the instruction is not observed, and is labelled an assumption below.

## Details

### What

The preflight's prompt, in the call of `agent` under `phase('preflight')` of
`path@agent-skills@content/workflows/agentic-workflow-audit.js`, asks the agent to run, in the slot
of `reading`, the checker command with `issues` and with `tripwires`, saving each output, and ends
with "Edit nothing else. Return done true only if every command succeeded, with the take." The
script then throws `new Error('preflight failed: ' + …)` where `pre.done` is false.

`cargo klarch issues` and `cargo klarch tripwires` exit 1 when they list no row, printing the header
and `(no entry)`: `path@cli@README.md`, its table of exit codes, row `1`, says "`issues` or
`tripwires` with no row", and `print_rows` in `path@query@src/rows.rs` prints `(no entry)` for an
empty listing. Reproduced on 2026-12-06 with the binary built from this checkout:

```sh
klarch init --name mockproj .          # in a new git repository; exit 0, "PASSED: no findings"
klarch issues;    echo $?              # "kind  anchor  id  title  last change", "(no entry)", 1
klarch tripwires; echo $?              # "anchor  id  title  guarding", "(no entry)", 1
cargo klarch tripwires zzqqnomatch     # in this repository, a filter no row matches: exit 1
```

A project created by `klarch init` holds no issue and no tripwire, so both listings exit 1 there.
`assumption`: an agent given "every command succeeded" counts an exit code of 1 as a command that
did not succeed, and returns `done: false`; the words allow that act and the other, so the outcome
depends on the agent's reading. No run of the workflow was made, per
`instructions@verify-before-relying`, which builds no run to observe how an agent follows the
workflow's instructions.

Ruled out: the other saved workflow that runs these listings, the tripwire audit, by a search of
`path@agent-skills@content/workflows/` for `issues` and `tripwires`. The preflights of
`path@agent-skills@content/workflows/tripwire-audit.js` run the same listings with no clause on
every command succeeding, and its second preflight says how to read a listing that prints only
`(no entry)`. The check-worktrees step of the agentic-workflow audit carries the same clause, but
runs only the pool's `worktree take`, which exits 0 on success.

### Why it matters

A pass of the agentic-workflow axis runs when the owner asks for it or a pin move crosses a version
whose Migration entry names it, per `skill@knowledge-architect-project-audit`; in a young project,
with no issue or no tripwire yet, its preflight may end before any auditor runs, and the session
must then find that the failure was a listing's exit code. It strains
`goal@every-target-project-can-adopt-it`, which serves a new project first, the kind most likely
to hold no issue or no tripwire.

### What would close it

An edit of the preflight's prompt, argued from a target project's side under
`path@agent-skills@CLAUDE.md`, "Editing an installed skill or agent", that counts a listing's exit 1
with `(no entry)` as a command that succeeded, as the tripwire audit's preflight reads such a
listing, followed by `cargo klarch install-agent-skills` and an `agent-skills` changelog entry; or a
reading of the clause, in a run of the workflow on a project with no issue made for another reason,
that shows the agent returns `done: true`, which turns this entry into an `observation` closed on
that run.
