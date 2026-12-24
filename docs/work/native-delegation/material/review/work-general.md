# General review of agent definition generation (c463eb986, 573d28057, at 63a6d5231)

Conclusion. The ordinary paths work. Repair findings 1 and 2 before integration:
one stages files the design says are refused, the other stops an adopted
project from regenerating at all. Findings 3 and 4 are small. 5 to 7 are
choices, risks or test gaps.

All cases ran with the built `klarch` on docs-only projects under `t/`.
"Adopted, before upgrade" is simulated: a new project whose definitions were
removed and committed. I did not build the older binary.

## Findings

### 1. `generate --staged` stages definitions that Git ignores (demonstrated defect)

`refuse_ignored` is called from `check_destinations`
(crates/knowledge/check/src/commands/mod.rs:761). `generate` and `check --fix`
use that. `index_staged` (commands/history/tree.rs:697) has its own
destination checks and never asks.

Case `t/Dg`: adopted project, no definitions yet, `.claude/` in .gitignore.

1. `check --staged` reports them missing and says run `generate --staged`.
2. `generate --staged` exits 0 and stages 11 ignored files.
3. `check --staged` and `check` stop at phase 2 with 11 "git tracks this file
   and the ignore rules also cover it". `generate` and `generate --staged` now
   refuse because the model is incomplete.
4. I committed the result. `commits` passed it.

The user followed the printed instruction and lost checks of phases 3 and 4.
They must narrow the rule or untrack the files by hand. Untracking alone
returns them to step 1. Before this change the ignored-handbook case was
caught by the "overly broad" check, which does not cover definitions.
`design@check@agents-table` promises "Generation refuses an ignored page and
names it", and the comment on `refuse_ignored` calls ignoring `.claude/` common.
The test in cli/tests/setup.rs covers only `generate`.

Repair: ask the same question in `index_staged`. Coverage there comes from
the working tree's ignore files, as the record already accepts elsewhere.

### 2. A working relative link in a role or role addition now blocks generation (demonstrated regression)

A project role or an addition to a role is published twice with different
bases: the handbook page and the definition, whose links resolve from the root.
`handbook:` links are rewritten for each. An ordinary Markdown link is not.

- `t/R1`: role source with `[goals](../../../../docs/goals.md)`, correct from
  `.knowledge-architect/handbook/roles/project/observer.md`. `generate` exits 2:
  ".claude/agents/knowledge-architect/observer.md:19 has an unresolved link".
- `t/R2`: the same link written from the root fails on the handbook page.
- `t/R4`: an addition to `roles/correctness` fails the same way. With
  `harness = []` the same sources generate and pass, which is the old behaviour.

So no Markdown link to a project file can satisfy both outputs. The project
cannot regenerate anything until it removes the link. The message says
"Check the source relative to the generated page", which is wrong for a
definition, and correcting the link as it suggests breaks the other page.

The handbook reference does advise giving other paths as text, but for shared
text, giving AGENTS.md and worker roles as the reason. A role page had one
destination, so its author had no reason to apply this. The Migration entry
in crates/cli/CHANGELOG.md does not mention it.

Choices: rewrite relative links when building the definition, or keep the
refusal, explain it in the message ("give the path as text") and add it to the
migration entry and the reference. Rewriting serves upgrades better.

### 3. Placeholders and links in a description reach the agent raw (demonstrated defect, narrow)

`assemble` (methodology/src/handbook.rs, definitions loop) passes only the
text through `navigation`. The description goes straight to `render`.

Case `t/R3`: description `Use {{command}} check and [plan](handbook:methods/plan.md)`.
The handbook index renders `Use klarch check and [plan](methods/plan.md)`.
The definition contains the raw source, and `check` passes. This description
is what a main session uses to choose the agent. Bundled descriptions contain
neither form today, so only projects are affected. Expand the description
too, or refuse these forms in a role description.

### 4. Two statements of ownership are out of date (demonstrated)

- `klarch setup --handbook` prints "Generation owns AGENTS.md and everything in
  .knowledge-architect/handbook" (create/src/setup.rs:355). The preview is where
  a user agrees to the ownership transfer.
- crates/cli/README.md, "Project adoption", says the same, then "Setup never
  takes ownership of unrelated harness files".

Both omit the two directories whose unknown files are deleted. The changelog
and setup reference are correct.

### 5. Name collisions are refused only between roles (risk, partly documented)

`t/I`: a project has `.claude/agents/observer.md` and a handbook role
`observer`. The upgrade adds a second agent named `observer`. `t/U`: an old
flat `knowledge-architect-spec-first-reviewer.md` stays beside the new one
after `setup --handbook --apply`. `check` passes in both. According to the
project's own record, Claude Code then loads one silently, so the wrong brief
can run.

The changelog warns about the old agents. It says nothing about project roles,
which get an agent under their bare id without asking. Those ids can also equal
a harness's built-in agent names; I did not test what a harness does then.
A finding when another file in the agents directory declares the same name
would close this. It could be an issue if left for later.

### 6. Upgrading can delete a file that adoption would have refused (design choice to confirm)

`t/B`, `t/Bf`: files already in `.claude/agents/knowledge-architect/` of an
adopted project, tracked or not, are deleted by `generate` or `check --fix`.
`init` and `setup --handbook` refuse the same directory. An untracked file
is not recoverable. `check` names the file first, the output says "retired",
the changelog warns, and the directory name makes this unlikely. It matches
how the handbook directory behaves. I would accept it.

A related choice for the owner: a project that wants Claude workers and
keeps `.claude/` ignored can no longer pass `check`. The only way to decline
definitions is a list without `claude`, which also disables those workers
(cli/src/cli/operation/workers.rs). The missing table means Claude, so such
projects meet this on upgrade. The refusal could say that `.claude/` must
become `.claude/*` with `!.claude/agents/`, because Git cannot re-include
below an ignored directory. That form works (`t/Dn`).
A symlinked `.claude` or `.claude/agents` kept through `[walk] skip-files` now
fails too (`t/C2`, `t/C3`), with a clear path but the advice to repair
"handbook sources".

### 7. Test gaps

I applied three mutations together and ran the tests of the cli, create,
methodology, model, check and testing crates.

| Mutation | Result |
| --- | --- |
| Definition omits project additions | Caught |
| `init` accepts a component inside a definition directory (command.rs) | Survived |
| `apply` stops protecting case variants of the definition directories | Survived. The model function alone is tested. |

Also untested: `generate --staged` with an ignored directory (finding 1),
`--staged` when the selection changes (works by hand), and placeholders in a
description (finding 3).

## Architecture

One place decides ownership, and `apply`, `retired`, the walk and `commits`
ask it. That is a real improvement over the repeated tests. Rendering is
isolated in definition.rs with a small interface.

- Adding a harness touches `HARNESSES` in the model's manifest, `DEFINITIONS` in
  edition.rs, and `named`, `path` and `render` in definition.rs. The directories
  are spelled in both crates, with nothing tying them. For the current two, the
  setup test would expose a divergence. A harness accepted by the manifest but
  absent from `Harness::named` is dropped silently by `filter_map`. A test that
  every declared harness has a definition path under `DEFINITIONS` would settle it.
- The conversion from manifest harnesses to `Harness` is repeated in
  check/handbook.rs and create/adopt.rs. Minor.
- Finding 1 comes from two writers with separate destination checks. A shared
  check would prevent the next such gap.

## What withstood trial

- `init`, then `check`: passes. Upgrade by `generate`, by `check --fix` and by
  `generate --staged` without ignore rules: all reach a passing check.
- Changing the selection from claude to codex, in the tree and in the index:
  old definitions retired, new ones written.
- A project's own agents beside ours stayed untouched. Nested stray files
  and a binary file in our directory were retired. An empty directory remains.
- Hand edit of a definition: reported, with where to move the change.
- Ignored directory with `generate`, `check --fix` and `setup`: refused before
  any write, also through .git/info/exclude and a parent .gitignore.
- A file where our directory belongs, and symlinks: refused, nothing written.
- `[walk] skip-dirs` or `exclude` naming `.claude`: still checked and generated.
- A project in a subdirectory; `commits` on a branch adding the definitions.
- YAML and TOML quoting: the test reads files back independently and is sound.

## Not established

- Whether Claude Code and Codex discover these files in a subdirectory and
  deliver them. No harness was launched.
- Upgrade from an actual older binary, and behaviour on Windows or macOS.
- The prose of roles, methods and design records, left to other reviewers.

Mutations were reverted and the checkout is clean. The gates were not repeated.
mut1.log in this directory holds the mutation run.
