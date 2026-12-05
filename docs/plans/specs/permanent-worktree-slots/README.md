# Permanent worktree slots: `klarch worktree` keeps a pool of detached worktrees per clone, and the installed text takes one wherever an agent works in a worktree

## Status and audience

This spec is the plan of the work that adds the command `klarch worktree`, which keeps a pool of
permanent detached worktrees, "slots", under git's common directory, leases one to each agent that
needs a worktree, and keeps each slot's build output between leases, so a reused slot builds
incrementally. The installed text then names the command wherever it tells a session or an agent
to make a worktree. It leaves the repository in a commit of its own, after its harvest and the
review before the merge, cited as `spec@plans@permanent-worktree-slots`.

- It is written for a session that did not witness the design discussion that produced it.
- Where it and a design home disagree on a point its section "What is already decided" does not
  list as reversed or rewritten, the design home wins, and the disagreement is a defect of this
  spec.
- Every name it uses is defined in it, under Names or New names, in one place, or exists in the
  tree.
- Where the owner's word is awaited, `skill@knowledge-architect-planning@working-a-slice` says what
  waits. No default awaits the owner at the commit that adds this spec.
- It was assembled from the transcript of one session. The discussion begins at the owner's pasted
  message that opens "I've got a proposal to improve the workflow on the review aspect", and ends
  at the owner's word on the last checkpoint table, "agreed on this table". Find the session by that
  opening message. It holds seven messages of the owner, the rounds below, each named by its
  opening words; "the reply to round n" is every message of the session between round n and round
  n+1.

| round | the owner's message opens with |
| --- | --- |
| 1 | "I've got a proposal to improve the workflow on the review aspect" (pasted) |
| 2 | "slot-persistence agreed" |
| 3 | "target-dir-sentence agreed to keep" |
| 4 | "slot-naming agreed on --kind" |
| 5 | "hmm call it worktree-pool" |
| 6 | "agreed on the change to scratch-in-command" |
| 7 | "agreed on this table" |

The threads and the arguments are in [deliberation](deliberation.md). The generated lines of the
discussion's record search are [the discussion's search](search/discussion-1.txt).

## How the work is done

Per `skill@knowledge-architect-planning@working-a-slice`, the work of a spec.

## Names

| name | what it is |
| --- | --- |
| the pool | the set of slots of one clone, under `<common>/klarch/` |
| slot | one permanent linked worktree of the pool, `<common>/klarch/worktrees/<n>`, `<n>` a number from 1 |
| `<common>` | git's common directory of the clone, what `git rev-parse --path-format=absolute --git-common-dir` prints; in a clone whose `.git` is a directory, that directory |
| lease | a slot's state between a `take` and its `release`: the file `<common>/worktrees/<id>/locked` exists, `<id>` the name git gave the slot's worktree record |
| take | `klarch worktree take`: leases one slot per agent named, at one commit, and prints the paths |
| release | `klarch worktree release`: ends a lease and leaves the slot and its scratch as they are |
| kind | a word an agent's entry of a `take` may carry, such as `full`, which prefers a free slot whose last take had that word |
| take id | the name of one `take`, one batch of agents such as one review, under which its scratch directories sit |
| scratch directory | `<common>/klarch/scratch/<take id>/<agent>/`, one per agent of a take |
| the pin | `-c core.excludesFile=/dev/null`, which `Invocation::run` in `path@git@src/git.rs` gives every git invocation of the library, per `design@git@per-user-ignore-file-pinned` |
| the review invariant | the bullet of `skill@knowledge-architect-review@review-invariants` that gives a subagent its own worktree, in `path@agent-skills@content/skills/review/SKILL.md` |
| the writer | the code that writes to stdout and ends a run with exit 2 on a closed stdout: `path@check@src/commands/output.rs`, and its copies `path@query@src/output.rs` and `path@transcript@src/output.rs`, per `design@knowledge-architect@a-copy-of-the-writer-per-crate` |
| the scout | `agent@knowledge-architect-code-split-scout`, dispatched in the reply to round 3 |
| the probe | one agent dispatched in the reply to round 2 to try its tools in a probe slot under this repository's `.git/` |
| the search | the record search of the discussion, the saved workflow `knowledge-architect-record-search`, run on the draft in the reply to round 3, its verdicts answered in the reply to round 5 |
| P1 to P8 | the causes of the premortem, section Premortem |

## What the work is

**What exists today, at each site the work touches:**

- **The review invariant** gives every subagent that judges a commit and runs tests, a mutation,
  the checker or a built program its own worktree, made by the dispatcher as
  `git worktree add --detach <path> <commit>`, "at a path outside the project, or under a path its
  ignore rules cover", and removed with `git worktree remove <path>` once the subagent's findings
  have their outcomes; a scratch directory distinct for each subagent; and, in a Rust project,
  `CARGO_TARGET_DIR` set by the subagent to a directory inside its worktree that the project's
  ignore rules cover. No command makes either. Each such worktree builds from an empty target
  directory: one cold build per subagent per review.
- **Other installed texts that tell a session or an agent to use a worktree**, found with
  `grep -rn worktree crates/agent-skills/content`: the skills
  `path@agent-skills@content/skills/development/SKILL.md` (the adversarial reviewers' briefs, "its
  own worktree"), `path@agent-skills@content/skills/planning/SKILL.md` (the design-record auditor
  "a worktree of its own detached at it", in its section on cutting steps) and
  `path@agent-skills@content/skills/project-audit/SKILL.md` (the argument `worktrees` of each audit
  workflow, "the directory under which the run creates the worktrees", in its three argument
  tables, and the sentence that removes the run's worktrees once the pass's findings have their
  outcomes); the eight agents `adversarial-reviewer.md`, `code-claims-reviewer.md`,
  `routing-reviewer.md`, `standing-state-reviewer.md`, `spec-first-reviewer.md`,
  `design-record-auditor.md`, `tripwire-auditor.md` and `workflow-auditor.md` under
  `path@agent-skills@content/agents/`; and the three saved workflows `design-record-audit.js`,
  `tripwire-audit.js` and `agentic-workflow-audit.js` under `path@agent-skills@content/workflows/`,
  whose agents run `git worktree add --detach` under `args.worktrees`.
- **This repository's root CLAUDE.md**, `instructions@git-workflow` point 2: "To test a previous
  state of the project, create a worktree in a place where it pollutes nothing, such as the
  worktrees directory under .claude, which is ignored. Remove the worktree and its branch once
  done."
- **The `git` library**: `path@git@src/git.rs` is the crate's one module, 2148 lines (`wc -l`),
  past one read, per `issue@git@git-rs-is-past-one-read`. `Invocation` (the struct and its
  builder methods, `git`, `REPOSITORY_VARIABLES` and the private `run`) is where the environment of
  every invocation is set: the pin, and the removal of the repository variables. `Invocation::code`,
  `env`, `stdin` and `paths` are `pub(crate)`, so a tool outside the crate cannot read git's exit
  code as an answer. `main_worktree_path` asks `--git-common-dir`, and answers `None` where git
  cannot say. No function adds, detaches, cleans, locks, unlocks, removes or prunes a worktree.
  `index_differs_from_head` answers for the index, with `diff --cached --quiet`, not for the work
  tree. The library keeps `GIT_INDEX_FILE` for every invocation, per
  `design@git@index-file-variable-kept`; `init`, in `path@create@src/command.rs`, refuses to run
  with it set.
- **The binary**: `path@cli@src/cli/mod.rs` declares `transcript`'s arguments in the submodule
  `path@cli@src/cli/transcript.rs` (`mod transcript;`); `path@cli@src/main.rs` lists by hand every
  library the binary links, in three lists (the component directories, the `Library` entries and
  the package names), per `issue@cli@the-linked-libraries-are-listed-by-hand`;
  `path@cli@tests/public_paths.rs` holds every public path of the facade; the test
  `a_tree_holding_the_tool_at_another_path_than_the_binarys_is_refused` in
  `path@testing@tests/binary.rs` asserts the `cargo clean -p …` line that names every linked
  package.
- **The release**: `path@knowledge-architect@.github/workflows/release.yml` spells the published crates in two `for c in`
  lists, and `path@xtask@tests/workflows.rs` holds the same list in two places.
- **The task, as the closed issue recorded it**: about ten sessions made the worktrees and scratch
  directories of a review by hand or by shell loops, 2026-10-31 to 2026-11-25; reviewers built
  cold at 0.7 to 2.3 GB each; one batch of twelve reviewers under /tmp met a per-user quota; eleven
  reviewers building at once, each at cargo's default job count on a machine of 30 GB of memory and
  32 cores (`free -g`, `nproc`), ran it out of memory and it restarted, after which
  `CARGO_BUILD_JOBS=3` per reviewer let them finish; the builds left in one session's scratch
  directory came to 32 GB. The owner took the task in at an intake. This spec schedules it and
  closes `the-review-s-worktrees-and-scratch-directories-are-made-by-hand`
  in the commit that adds it.

**Outside the work:**

- The saved workflow that runs the review before a merge,
  `issue@agent-skills@a-saved-workflow-runs-the-review-before-a-merge`: the owner plans to design
  it, and it will call `take`, or take its output as `args`, per
  `thread@permanent-worktree-slots@dispatch-shape`.
- The harness's own `isolation: "worktree"`, which makes its worktrees itself under
  `path@elsewhere@.claude/worktrees/`: the harness, not this project, chooses that path.
- Durable branch work, where commits are made: a slot is detached and `take` resets it, per
  `thread@permanent-worktree-slots@slot-users`.
- A project that is not a Rust project: `goal@serves-one-kind-of-project` serves Rust projects, so
  `take` prints Cargo's variables, per `argument@permanent-worktree-slots@arg-38`.
- A split of `path@testing@tests/binary.rs`: one line of it changes, and a move beside it would
  hide that line; the weighing passes to the next work that changes the file, which step 4 records
  in `issue@testing@binary-rs-is-past-one-read`.
- A split of `path@agent-skills@content/skills/planning/SKILL.md`, past one read: this work edits
  one clause of it, and a move beside the clause would hide it;
  `issue@agent-skills@the-planning-skill-source-is-past-one-read` records it.
- Lead 4 of `issue@knowledge-architect@four-leads-for-new-decisions-from-the-principle-judges`,
  narrowing `design@knowledge-architect@checker-asks-git-through-the-crate` to the questions a
  verdict depends on: the pool asks git through the crate under either rule, so nothing in this
  work rests on it.
- Whom the `git` library serves beyond its callers, and that no tool needs a wrapper of git of its
  own: `issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head`. The
  pool adds a caller under `principle@an-operation-in-git-s-terms-is-the-library-s`, which admits a
  function by what it says of a repository, never by which tool calls it.

## What is already decided

**The decisions this work rests on and does not argue again:**

- `goal@tasks-a-tool-does-better-are-the-tool-s` and `goal@generic-tools-and-procedures-are-shipped`:
  the task follows from a commit and a list of agents with no judgement, and the owner took it in.
- `goal@serves-one-kind-of-project`: Rust projects alone, so Cargo's terms are in scope.
- `skill@knowledge-architect-review@review-invariants`: one detached worktree per subagent, never
  the live tree; distinct paths and scratch directories; build output inside the worktree.
- `design@knowledge-architect@a-build-is-tied-to-its-checkout`: a fixed slot path keeps the tie's
  value constant, so a reused slot builds incrementally.
- `design@agent-skills@a-scratch-directory-per-subagent`, `design@agent-skills@report-written-through-the-shell`,
  `design@agent-skills@agents-write-in-scratch`.
- `design@agent-skills@workflow-runs-the-worklist`: a saved workflow's script runs no command and
  touches no file; a step that runs one is an agent.
- `design@agent-skills@one-run-pass`: an audit run creates the worktrees of its agents itself, by a
  setup agent where the agents follow from the preflight.
- `principle@an-operation-in-git-s-terms-is-the-library-s`,
  `principle@a-tool-s-writes-lose-nothing-the-project-wrote`, `principle@exit-code-ladder`,
  `principle@printed-paths-with-slashes`.
- `design@git@per-user-ignore-file-pinned`, `design@git@repository-variables-dropped`,
  `design@git@failed-git-is-an-error`.
- `design@knowledge-architect@one-program-for-the-tools`, `design@knowledge-architect@cli-crate`,
  `design@cli@command-parsing-home`, `design@knowledge-architect@a-typed-command-prints-and-returns-its-code`,
  `design@knowledge-architect@api-facade`, `design@knowledge-architect@version-lockstep`.
- `design@knowledge-architect@no-operation-loses-content`, which binds a checkout that holds work.
- `rejected@mutate@worktree-holds-the-mutation`: its own text places a reviewer's worktree outside
  it, and this work proposes no mutation in a worktree.

**The decisions this work reverses or rewrites, with every text the change repairs.** The texts
are those `cargo klarch show` lists as referencing each decision, and those a grep of its wording
returns (`one module`, `three sites`, `copy of the writer`, `removed once the test`,
`temporary testing`, `scratch worktree`, `for the checker's tools`, `wraps git for`), run at the
commit this spec is written on.

| decision | change | texts repaired, and where |
| --- | --- | --- |
| `design@git@git-is-asked-through-one-module` | rewritten, its slug renamed: every git invocation goes through `Invocation`, the one owner of the process, in a module of its own; the operations sit in modules by domain (`thread@permanent-worktree-slots@git-rs-split`) | step 1: the module comment of `path@git@src/git.rs`, "Every git invocation of the library, in one module", moved with `Invocation`; the sentence of `path@git@CLAUDE.md` that names `Invocation` in that file; `issue@git@git-rs-is-past-one-read`, closed by step 1. Harvest: the head itself; `design@knowledge-architect@checker-asks-git-through-the-crate` (its body and its `**Relies on:**` item, argued again against the successor); `design@agent-skills@module-split-guidelines` in `path@agent-skills@docs/design/development.md` and the `%%` comment of `path@agent-skills@fragments/module-split.md`, which cite it as the shape of one module owning one external effect, true of the successor, re-pointed |
| `design@knowledge-architect@git-crate` | rewritten: the crate serves the checker's tools and `worktree-pool`; its own tests sit beside its modules, not "its one module" | harvest: the head; `principle@an-operation-in-git-s-terms-is-the-library-s` (cites it as its premise; read again, its argument unchanged); `issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head` and `issue@git@arguments-reach-git-unchecked` read again against the new list; the rows of the git crate in the root `README.md` and `CLAUDE.md` say "for the tools of knowledge-architect", true after the change |
| `design@knowledge-architect@checker-asks-git-through-the-crate` | a member added, which its argument covers as it covers `transcript`'s question that moves no verdict: `worktree-pool` asks git through the crate alone | harvest: the head; `path@git@CLAUDE.md` names the head and stays true |
| `design@knowledge-architect@scratch-worktree-outside-git-rules` | restated on the owner's ruling of round 6 (`thread@permanent-worktree-slots@slot-as-scratch-worktree`): a scratch worktree is "removed, or reset by the next `take`, once the test is done", so a slot is one; the scope stays the owner's | step 5: the root `CLAUDE.md` sentence of `instructions@git-workflow` that restates it, and its point 2 sentence on testing a previous state. Harvest: the head; `path@knowledge-architect@docs/design/reaching-main.md`, the two heads that cite it (a scratch worktree holds no work), read again and true; `issue@agent-skills@how-parallel-work-is-partitioned-among-agents` (a worktree holding durable work is no scratch worktree), read again and true |
| `design@knowledge-architect@a-copy-of-the-writer-per-crate` | rewritten on the owner's ruling of round 6 (`thread@permanent-worktree-slots@writer-copy-count`): `worktree-pool` holds a fourth copy, and the cost is one reason at four sites | step 3: the new copy's module comment cites the head. Harvest: the head; the agent-skills head `design@agent-skills@component-cut-grounds` in `path@agent-skills@docs/design/components.md`, which names the copy "in `check`, `query` and `transcript`", gains `worktree-pool`; the module comments of the three existing copies and `path@query@CLAUDE.md` and `path@transcript@CLAUDE.md` stay true |

**The heads this work or its harvest touches without reversing or rewriting them**, drawn from the
references `cargo klarch show` lists for each decision above and from a search of the design homes
for every head that enumerates the crates, the commands or the Components that this work adds to,
and for "`init` alone refuses":

- `design@knowledge-architect@api-facade`: names `query`, `transcript`, `create`, `git` and
  `cargo-reader` as crates no extension is written against; `worktree-pool` joins them.
- `design@check@checker-source-literals-are-data`: names the Components whose string literals the
  binary reads as data; `worktree-pool` joins them.
- `design@cli@the-commands-are-a-library-module`: lists the commands; `worktree` joins them.
- `design@knowledge-architect@a-typed-command-prints-and-returns-its-code`: names the crates
  `query`, `transcript` and `create`; `worktree-pool` joins them.
- `design@knowledge-architect@partial-publish-rerun`: the publish order; `git` before
  `worktree-pool`, and every crate before `cli`.
- `design@git@index-file-variable-kept`: "`init` alone refuses it"; the worktree functions of the
  library refuse it too, on the argument that already admits `init`: neither belongs to a commit.
- `principle@exit-code-ladder` and `principle@an-operation-in-git-s-terms-is-the-library-s`: each
  `**Constrains:**` list gains `worktree-pool`, a member each argument covers.

The design-record auditor judged each against the rules on design heads, as
`skill@knowledge-architect-planning@cutting-steps-and-slices` says; step 6 brings to the rules the
five it found non-conformant, and names the three it found conformant.

**The verdicts of the discussion's search whose outcome changed something.** The search graded the
entries of a selection of 281 of the record's 1388 entries, and gave 10 act verdicts; every other
verdict is in [the discussion's search](search/discussion-1.txt).

| entry | verdict | outcome |
| --- | --- | --- |
| `the-review-s-worktrees-and-scratch-directories-are-made-by-hand` | closes | closed by the commit that adds this spec; its closing shape, worktrees removed after each review, is a losing alternative, `thread@permanent-worktree-slots@slot-persistence` |
| `issue@git@git-rs-is-past-one-read` | trigger met | answered by `thread@permanent-worktree-slots@git-rs-split`: step 1 |
| `design@git@git-is-asked-through-one-module` | conflicts | rewritten at the harvest, above |
| `design@knowledge-architect@git-crate` | conflicts | rewritten at the harvest, above |
| `design@knowledge-architect@checker-asks-git-through-the-crate` | conflicts (widens) | a member its argument covers, recorded directly at the harvest |
| `design@knowledge-architect@scratch-worktree-outside-git-rules` | conflicts | opened `thread@permanent-worktree-slots@slot-as-scratch-worktree`, Q1, ruled (a) in round 6 |
| `design@knowledge-architect@a-copy-of-the-writer-per-crate` | conflicts | opened `thread@permanent-worktree-slots@writer-copy-count`, Q2, ruled in round 6 |
| `design@agent-skills@one-run-pass` | conflicts | `thread@permanent-worktree-slots@dispatch-shape` refined: in an audit workflow the run's own setup agent runs `take`, which keeps the head |
| `issue@knowledge-architect@four-leads-for-new-decisions-from-the-principle-judges` | trigger met | lead 4 stays open; nothing in this work rests on it |
| `issue@testing@binary-rs-is-past-one-read` | trigger met | no split, per "What the work is"; step 4 records the instance in the issue |
| `issue@agent-skills@a-review-run-by-a-workflow-keeps-no-report-in-the-transcript` | worsens | a material finding against `thread@permanent-worktree-slots@scratch-in-command`, reopened in the reply to round 5: one scratch directory per take, which `take` never empties |
| `design@git@index-file-variable-kept` | constrains, with a searcher's point | the worktree functions refuse `GIT_INDEX_FILE`, `argument@permanent-worktree-slots@arg-42` |
| `design@git@per-user-ignore-file-pinned` | constrains, with a searcher's point | the ignore rules that count for `take` are the project's and the clone's `.git/info/exclude`, `argument@permanent-worktree-slots@arg-43` |

## Criteria

### A tool does the task, which the owner took in `##tool-does-the-task`

Binding. Source: `goal@tasks-a-tool-does-better-are-the-tool-s`, and the owner's take-in recorded
in the closed issue. Satisfied by `thread@permanent-worktree-slots@dispatch-shape` and
`thread@permanent-worktree-slots@pool-component`.

### One detached worktree per subagent, never the live tree, distinct paths, build output inside the worktree `##review-invariant-kept`

Binding. Source: `skill@knowledge-architect-review@review-invariants`. Satisfied by
`thread@permanent-worktree-slots@slot-lease`, `thread@permanent-worktree-slots@take-resets-slot`
and `thread@permanent-worktree-slots@target-dir-sentence`.

### A tool's writes lose nothing the project wrote `##writes-lose-nothing`

Binding. Source: `principle@a-tool-s-writes-lose-nothing-the-project-wrote`. Satisfied by
`thread@permanent-worktree-slots@take-resets-slot`, which skips a slot with tracked changes;
`thread@permanent-worktree-slots@slot-as-scratch-worktree`; and
`thread@permanent-worktree-slots@scratch-in-command`, under which `take` deletes no scratch
directory.

### The build tie holds a constant value per slot `##build-tie-constant`

Binding. Source: `design@knowledge-architect@a-build-is-tied-to-its-checkout`. A cargo started in
the slot also reads the Cargo configuration files of its parent directories, the nearer file
winning for one key. Satisfied by the fixed slot paths of `thread@permanent-worktree-slots@pool-location`.

### It works on Linux, Windows and macOS `##three-systems`

Binding. Source: the CI that runs the gates on the three systems, per
`design@knowledge-architect@other-systems-on-each-pull-request`. Satisfied subject to P5: the
command's tests run in the gates on the three systems.

### Disk use stays bounded and visible `##disk-bounded-and-visible`

Weighed. Source: the closed issue's instances. Satisfied by
`thread@permanent-worktree-slots@slot-pruning` and P2's clause in
`thread@permanent-worktree-slots@slot-lease`.

## New names, in one place

The names of functions and types below are illustrations of the shape, which the implementer may
change; the paths on disk, the command's verbs and the package name are decided.

```text
# The pool, on disk
<common>/klarch/worktrees/<n>/            a slot, <n> = 1, 2, ...; git's record of it is <common>/worktrees/<id>/
<common>/worktrees/<id>/locked            the lease: git's own lock file, created exclusively
<common>/klarch/scratch/<take id>/<agent>/   one scratch directory per agent of a take
<slot>/target/                            the target directory `take` prints for CARGO_TARGET_DIR

# The command, declared in crates/cli/src/cli/worktree.rs (new)
klarch worktree take      at one commit, one slot per agent named, optional kind per agent, --json
klarch worktree release   one or more slots; --force frees a lease another session holds
klarch worktree list      each slot: lease holder and age, last take, last kind, target size
klarch worktree prune     --unused-for <days>: free slots and take directories older than that
WorktreeArgs, WorktreeVerb, WorktreeTakeArgs, WorktreeReleaseArgs, WorktreeListArgs,
WorktreePruneArgs        cli, crates/cli/src/cli/worktree.rs, re-exported from cli::

# The Component worktree-pool, crates/worktree-pool/ (new), package knowledge-architect-worktree-pool
take, release, list, prune     the typed functions of the commands, crates/worktree-pool/src/
output.rs                      the fourth copy of the writer
component_dir, CRATE_DIR, PACKAGE   as every linked library holds them (existing pattern: crates/git/src/lib.rs)

# The git library, after the split of crates/git/src/git.rs
src/invocation.rs   Invocation, git, REPOSITORY_VARIABLES, run, and the output decoders and path
                    spellings every invocation uses (moved, no change)
src/operations.rs   every existing operation of git.rs with its tests (moved, no change)
src/worktree.rs     the worktree operations (new):
  common_dir(root) -> io::Result<PathBuf>               fails loudly, unlike main_worktree_path
  add_detached_worktree(root, path, commit)
  detach_at(slot, commit)                               git checkout --detach <commit>
  tracked_differs_from_head(slot) -> io::Result<bool>   work tree and index against HEAD
  clean_untracked(slot)                                 git clean -fd under the pin
  ignored_by_project(slot, path) -> io::Result<bool>    the project's rules and info/exclude
  lock_worktree(common, id, holder) -> io::Result<bool> exclusive create of `locked`
  unlock_worktree(common, id)
  remove_worktree(root, path), prune_worktrees(root)

# Existing names the work uses
Invocation::code, main_worktree_path, index_differs_from_head, init_repository   crates/git/src/git.rs
```

## Decided design

Every condition below is decided; the shapes in fenced blocks are illustrations, not interfaces.

### Slots persist between takes

From `thread@permanent-worktree-slots@slot-persistence`. A slot is never removed at the end of a
review: `release` ends the lease and leaves the slot, its `target/` and its scratch directories.
Argument: the rival costs one cold build per agent per review, 0.7 to 2.3 GB each in the closed
issue's instances, and the disk a slot holds is spent during a review in any case, so persistence
adds no disk the rival does not use at the peak; it removes the build time.

- Slots persist between takes. Rival: a worktree made and removed at each review, the closed
  issue's shape. Defeating fact: the rival rebuilds cold every time, and spends the same disk at
  the peak of a review.

### The pool sits under git's common directory

From `thread@permanent-worktree-slots@pool-location`. Slots are `<common>/klarch/worktrees/<n>`,
and the scratch directories `<common>/klarch/scratch/`. `take` finds `<common>` from any worktree
of the clone with the `git` library's `common_dir`, which fails loudly where git cannot say, per
`design@git@failed-git-is-an-error`, since a slot made elsewhere is a write in the wrong place. No
ignore rule and no checker rule are needed: git walks no file of its common directory, so the
checker's walk never meets a slot. `cargo clean` does not reach the pool. Measured in the reply to
round 2: git treats such a slot as an ordinary worktree; `gc`, `worktree prune` and `fsck` leave
it; cargo builds in it; the main checkout's `git status` stays empty; a dispatched agent's Bash,
Edit and Read are allowed there. Windows and macOS were not measured: P5's tests settle them.

- Slots under `<common>/klarch/`. Rival: `.klarch/worktrees/` with an ignore rule and a checker
  rule requiring it. Defeating fact: git never walks its common directory, so the location needs
  neither rule.
- Rival: `target/klarch-worktrees/`. Defeating fact: `cargo clean` deletes it and leaves stale
  worktree records until `git worktree prune`.
- Rival: a user cache directory outside the project. Defeating fact: it is outside the harness's
  working directory, where the harness may ask for permission at each action of an agent.

### Slots are anonymous, and a kind is a preference

From `thread@permanent-worktree-slots@slot-naming`. Slots are numbered. An agent's entry of a
`take` may carry a kind word; `take` then prefers a free slot whose last take had that word, and
otherwise takes any free slot. The pool grows only when no slot is free, so its size is the peak
number of agents leased at once.

- Anonymous slots. Rival: slots named by axis, such as `adversarial-1`. Defeating fact: two
  sessions compete for one name, and every name ever used keeps a warm `target/` of its own.
- A kind is a preference. Rival: fixed classes of slot, such as whole and partial builds.
  Defeating fact: the class words are each project's own, so the installed text cannot name them,
  and a partition makes a cold slot while slots of the other class are free; cargo shares the
  dependencies' artifacts between a partial and a full build, so a slot used for both stays warm
  for both. Cost: a partial slot that ran one full build uses a full slot's disk.

### A lease is git's own lock file, created exclusively

From `thread@permanent-worktree-slots@slot-lease`. `take` leases a slot by creating
`<common>/worktrees/<id>/locked` with an exclusive create, holding the take id, the agent's name
and the time. git reads the file as the worktree's lock, so `git worktree remove` and `prune`
refuse a leased slot without `--force`. A lease left by a session that ended without its
`release` is never taken by a timeout: `take` skips it and makes or takes another slot, `list`
shows it with its holder and age, and `release --force` frees it. **`take` prints each lease older
than one day, with its holder** (P2's clause).

- The lease is an exclusive create of `locked`. Rival: `git worktree lock`. Defeating fact: it
  checks and then writes, so two sessions can both pass the check; measured in the reply to round
  1, a second `lock` on a locked worktree fails with exit 128, which tells nothing of the race.
- Two `take`s that create the same new slot number at once: the losing `worktree add` fails, and
  `take` moves to the next number (P3).

### `take` resets a slot: skip if it has tracked changes, detach, clean under the pin

From `thread@permanent-worktree-slots@take-resets-slot`, amended by
`thread@permanent-worktree-slots@clean-under-the-pin` and
`thread@permanent-worktree-slots@slot-as-scratch-worktree`. For each free slot it takes:

```text
# illustration of the order, not code
if the slot's tracked files differ from its HEAD:  skip the slot, report it, take or make another
git checkout --detach <commit>
git clean -fd          # untracked files that no ignore rule covers; every ignored file stays
```

All three run through the `git` library, so under the pin. Every ignored path stays, `target/`
among them, so `take` never needs to know the target directory's name, which `build.target-dir`
can change.

- Clean untracked and keep every ignored file. Rival: `git clean -fdx -e target`. Defeating fact:
  it wipes ignored build inputs, and must read Cargo's configuration for the target directory's
  name.

### The clean runs under the pin, and `take` refuses a slot whose target the project's rules do not ignore

From `thread@permanent-worktree-slots@clean-under-the-pin`. Under the pin, a `target/` that only
the user's global excludes file ignores counts as untracked and not ignored, so the clean would
delete it at every `take`. `take` therefore asks, through the library, whether `<slot>/target/` is
ignored by the rules that count under the pin, the project's ignore files and the clone's
`.git/info/exclude`; where it is not, `take` refuses, writes nothing, and names the rule to add.
The review invariant already asks for a target directory "that the project's ignore rules cover",
and `cargo new` writes `/target` into `.gitignore`.

- The clean under the pin, with the refusal. Rival: a clean past the library, which honours the
  global excludes file. Defeating fact: it is a new instance of
  `issue@git@tools-run-git-past-the-wrapper`.

### The installed text keeps the `CARGO_TARGET_DIR` sentence, and `take` prints the path

From `thread@permanent-worktree-slots@target-dir-sentence`. The review invariant's sentence that
has the subagent set `CARGO_TARGET_DIR` to a directory inside its worktree stays; `take` prints
that directory, `<slot>/target/`, so the brief tells the agent one `export` with nothing to decide.

- Kept. Rival: the sentence dropped. Defeating fact: a user-level `CARGO_TARGET_DIR` or
  `build.target-dir`, a setting Cargo documents, sends every slot's build to one directory, and in
  a project whose targets are not tied to their checkout the live checkout then runs a reviewer's
  build, a wrong verdict no check reports.

### One scratch directory per agent of a take, which `take` never deletes

From `thread@permanent-worktree-slots@scratch-in-command`, as reopened in the reply to round 5 and
refined in the reply to round 6. One `take` is one batch, such as one review. It creates
`<common>/klarch/scratch/<take id>/<agent>/` for each agent it names, empty, and prints it beside
the slot. It refuses an agent name given twice in one take. It deletes no scratch directory. The
scratch directories sit outside every slot, so `git clean -fd` in a slot never reaches them. `prune`
removes take directories older than its `--unused-for`, by the same age rule as for slots.

```sh
# illustration of a shape, not an interface
klarch worktree take --at <commit> --agent code-claims --agent adversarial-1=full --agent transcript
# slot 3  <common>/klarch/worktrees/3  target .../3/target  scratch <common>/klarch/scratch/<take id>/code-claims/
# slot 5  <common>/klarch/worktrees/5  target .../5/target  scratch <common>/klarch/scratch/<take id>/adversarial-1/
```

- Scratch named per agent within a take. Rival: slots named per reviewer, to know whose scratch a
  directory is. Defeating fact: naming the scratch gives that with anonymous slots, which keep the
  reuse; named slots keep their own costs, above.
- Nothing deleted at `take`. Rival: the slot's scratch emptied by its next `take`. Defeating fact:
  when a workflow runs the review, the scratch file is the reports' only copy,
  `issue@agent-skills@a-review-run-by-a-workflow-keeps-no-report-in-the-transcript`, and the next
  `take` can come from another session at any time after `release`.
- The scratch beside the slot, made by `take`. Rival: `take --scratch <root>`, a root the caller
  names. Defeating fact: the owner's shape of round 2, the scratch beside the slot, is found from
  the slot with no path to pass.

### Every agent that reads or writes in a worktree takes a slot; durable branch work does not

From `thread@permanent-worktree-slots@slot-users`, widened on the owner's word of round 6. Every
text of the installed workflow that tells a session or an agent to make or use a worktree names
`take` and `release`: the reviewers, the auditors and the adversarial reviewer, and throwaway work
such as a test of a previous state. In this repository the root CLAUDE.md sentence on testing a
previous state names it too. An agent that reads only and runs nothing gets no slot, as the review
invariant says today. Durable branch work, where commits are made, stays out: a slot is detached,
and `take` resets it.

- Every worktree an agent needs is a slot. Rival: slots for the subagents the review invariant
  names alone. Defeating fact: the owner's ruling of round 6 widens the use to every worktree,
  for the build time and for the actions and choices it saves the orchestrating session.

### `list` shows each slot, and `prune` removes free slots unused for a number of days

From `thread@permanent-worktree-slots@slot-pruning`. `klarch worktree list` shows each slot's
lease, holder and age, last take, last kind and the size of its `target/`. `klarch worktree prune
--unused-for <days>` removes the free slots, through the library, and the take directories, whose
last use is older. Nothing runs automatically: a stale slot costs disk only, which `list` shows.

- Pruning by command. Rival: an automatic task. Defeating fact: a stale slot costs disk alone, and
  the command needs no scheduler.

### `take` prints a build job count per slot

From `thread@permanent-worktree-slots@build-jobs-bound`. For a take of N agents, `take` prints
`CARGO_BUILD_JOBS` = the machine's available parallelism divided by N, at least 1, for each slot.
Persistence makes it less needed, not unneeded: a new slot's first build, or a change to a crate
every other crate depends on, rebuilds most of the project in all N slots at once.

- A printed job count. Rival: none printed, persistence alone. Defeating fact: the restart of the
  closed issue, eleven builds on 32 cores, and the two cases above that still rebuild in every
  slot.

### One command, then the briefs or a workflow's `args`; the dispatching session never enters a slot

From `thread@permanent-worktree-slots@dispatch-shape`. A dispatch runs one `take` for its batch,
copies each agent's slot, target, scratch and job count into its brief, and runs `release` once
every agent's findings have their outcomes. A saved workflow cannot run a command, per
`design@agent-skills@workflow-runs-the-worklist`, so a workflow takes `take`'s `--json` output as
its `args`, or runs `take` in an agent step; **in an audit workflow, the run's own setup agent or
its preflight runs `take`**, since only the run knows its group count, which keeps
`design@agent-skills@one-run-pass`. **The installed text tells the dispatching session never to
enter a slot**, by `cd` or by an edit there (P7): the harness, once a session's shell enters a
directory that holds the project's skills, lists every skill a second time, scoped to that
directory, for the rest of the session, as observed in the reply to round 2 and the reply to round
3. Reading the reports in a scratch directory, which sits outside every slot, does not.

- One command, then briefs or `args`. Rival: a workflow that makes the worktrees itself. Defeating
  fact: a workflow script has "No filesystem or Node.js API access", as
  `design@agent-skills@workflow-runs-the-worklist` quotes the authoring reference.

### The pool is a Component of its own, `worktree-pool`, on `git` alone; the command is `klarch worktree`

From `thread@permanent-worktree-slots@pool-component`. The pool's decisions, the slot layout, the
choice of a slot, the kind preference, the lease holder, the scratch, the job count, `list` and
`prune`, are the Component `worktree-pool`, a published crate, package
`knowledge-architect-worktree-pool`, in crates/worktree-pool, depending on `git` alone among the
workspace's crates, by path and by exact version. `cli` declares the command `klarch worktree
take|release|list|prune`, in a submodule like `path@cli@src/cli/transcript.rs`, and dispatches it.
Its purpose head, in the root's design home, reasons over the default criteria and the signals
against a split: the domain ground holds, since no existing Component's purpose covers the pool;
the reuse ground does not, since `cli` is its one user; the dependency ground holds, since it needs
nothing of the checks; no signal against a split holds. The crate name and the command name were
the owner's choice in round 5, over `worktrees` for both: the crate and the command then share no
one word, unlike `transcript`, and the crate's name separates the pool from the worktree
operations that stay in `git`.

- A Component of its own. Rival: one Component shared with the `rewrite` lead of
  `issue@knowledge-architect@no-published-command-rewrites-a-branch-s-history`. Defeating fact:
  "the git tasks a session runs" is a list of tasks, not one purpose, and a history edit and a pool
  share no type, no invariant and no failure mode.
- Rival: the pool's logic in `check`, `query`, `create` or `git`. Defeating fact: each one's
  purpose head covers another domain; `git` holds no function that chooses for a tool's matter,
  per `principle@an-operation-in-git-s-terms-is-the-library-s`.
- `worktree-pool` and `klarch worktree` over `worktrees` and `klarch worktrees`: the owner's
  choice of round 5 between two shapes that both meet every criterion, which no goal ranks.

### `git.rs` is split before the work, and `Invocation` stays the one owner of the process

From `thread@permanent-worktree-slots@git-rs-split`. In moves that hold the move alone, before any
new function: `Invocation`, `git`, `REPOSITORY_VARIABLES`, `run` and what every invocation uses go
to one module; the existing operations, with their tests, to another; the worktree operations,
added after, to a third. No function leaves `Invocation::run` as the one place that spawns git and
sets its environment. `design@git@git-is-asked-through-one-module` is rewritten to name the owner,
`Invocation`, not "the one module".

- The split, with one owner. Rival: no split, the decision of the three earlier works that weighed
  one. Defeating fact: those works mostly replaced one call per site, where a move hides the edits;
  this one adds a group of new write operations, which a new module holds without hiding an edit,
  and the file is already past one read, so "auditable in one read" holds of no module today.

### Locking a worktree is a function of the `git` library though it runs no git command

From `thread@permanent-worktree-slots@lease-file-owner`. The exclusive create of
`<common>/worktrees/<id>/locked`, and its removal, are functions of the `git` library: an
operation stated in git's terms, "lock this worktree", is one function of the library however
many git commands it takes, zero included, per
`principle@an-operation-in-git-s-terms-is-the-library-s`.

- In the library. Rival: `worktree-pool` writes into `<common>` itself. Defeating fact: it puts
  knowledge of git's administrative file layout outside the library that owns git.

### The worktree operations are the `git` library's, and refuse `GIT_INDEX_FILE`

From the search's points answered in the reply to round 5, under
`thread@permanent-worktree-slots@lease-file-owner` and
`thread@permanent-worktree-slots@take-resets-slot`. Each git operation the pool needs is a
function of the library, with its test over a scratch repository: add a detached worktree; detach
a worktree at a commit; clean untracked files under the pin; ask whether tracked files differ from
HEAD; ask whether a path is ignored; lock and unlock; remove and prune; read `<common>` with an
answer that fails. Each refuses to run while `GIT_INDEX_FILE` is set, as `init` does in
`path@create@src/command.rs`: under a commit hook the variable names another index, and `checkout`
and `clean` in a slot would run against it.

- A refusal. Rival: keep the variable, as every other function of the library does. Defeating
  fact: the variable is kept so that a hook judges the tree its commit records,
  `design@git@index-file-variable-kept`; a worktree operation belongs to no commit.

### A slot is a scratch worktree: removed, or reset by the next `take`, once the test is done

From `thread@permanent-worktree-slots@slot-as-scratch-worktree`, on the owner's ruling of round 6,
Q1 (a). `design@knowledge-architect@scratch-worktree-outside-git-rules` is restated: a worktree
made only for temporary testing holds a copy of work committed or kept elsewhere, records nothing
durable, and is removed, or reset by the next `take`, once the test is done. Each take-to-release
is one temporary test; between takes, the slot holds committed work and leftovers. So `take` cleans
a slot's untracked files, and the rules of `instructions@git-workflow` do not bind a slot. A file
an agent wrote into its slot by mistake is deleted at the next `take`; the invariants already
forbid that write, since an agent writes only in its scratch directory.

- A slot is a scratch worktree. Rival: Q1 (b), a persistent slot is no scratch worktree, so
  `design@knowledge-architect@no-operation-loses-content` binds it, and `take` refuses a slot with
  untracked files that no rule ignores. The scope of the exception is the owner's, and the owner
  ruled (a) in round 6, preferring one pool reused for every worktree an agent needs, scratch work
  included. Under (b), a slot a crashed agent left dirty stays unusable until a hand frees it; under
  (a), a file an agent wrote into its slot by mistake is deleted at the next `take`.

### `worktree-pool` holds a fourth copy of the writer

From `thread@permanent-worktree-slots@writer-copy-count`, on the owner's ruling of round 6, Q2.
The crate `worktree-pool`, `planned@knowledge-architect@crates/worktree-pool/`, cannot depend on `check`, so it holds its own copy
of the writer, with its own test, like the three others; the copies leave together when
`issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data` is fixed.

- A fourth copy. Rival: a crate of its own for the writer. Defeating fact, a fork: the rival holds
  one home at the fixed cost of a published crate (placeholder, changelog, lockstep version) and
  moves three copies; the owner chose the session's default, a fourth copy, which no goal ranks.

## Mapping tables

### The verbs and their effects

| verb | reads | writes | refuses, writing nothing |
| --- | --- | --- | --- |
| `take` | `<common>`, each slot's lease, its last kind and last take, its tracked changes, whether `<slot>/target/` is ignored | creates a slot where none is free, a lease per agent, the detached checkout and the clean, `<common>/klarch/scratch/<take id>/<agent>/` | `GIT_INDEX_FILE` set; an agent name given twice; `<slot>/target/` not ignored by the rules that count, naming the rule |
| `release` | the leases named | removes each lease file | a lease another take holds, unless `--force` |
| `list` | every slot and take directory | nothing | — |
| `prune` | every free slot's last use, every take directory's age | removes free slots unused for `--unused-for` days, through `git worktree remove`, and the take directories older than that | a leased slot is never removed |

### The installed texts and what each names

| text | today | after |
| --- | --- | --- |
| the review invariant | `git worktree add --detach <path> <commit>` and `git worktree remove`; a scratch directory per subagent named by the dispatcher | `klarch worktree take` for the batch and `release` once the findings have their outcomes; the paths, the target and the job count `take` prints, copied into each brief; the `CARGO_TARGET_DIR` sentence kept; the session never enters a slot |
| development skill, the adversarial reviewers' briefs | "its own worktree" | a slot of one `take` |
| planning skill, the design-record auditor's brief | "a worktree of its own detached at it" | a slot taken at that commit |
| project-audit skill, the three argument tables and the sentence that removes the run's worktrees | `worktrees`, "the directory under which the run creates the worktrees"; removed once the findings have their outcomes | the run's preflight or setup agent runs `take`; `release` once the findings have their outcomes |
| the three audit workflows | `at(args.worktrees, …)` and agents that run `git worktree add --detach` | the preflight or setup agent runs `take` and passes each agent its slot and scratch |
| the eight agents | "your worktree", "a worktree of your own" | the slot the brief names; a mention that is already true of a slot stays |
| this repository's root CLAUDE.md, point 2 | "create a worktree … under .claude … Remove the worktree and its branch once done" | `take` a slot, `release` it once done; the scratch-worktree sentence of `instructions@git-workflow` as the head is restated |

## Losing alternatives

| alternative | lost to | the fact that decided it |
| --- | --- | --- |
| worktrees made and removed at each review, the closed issue's shape | `thread@permanent-worktree-slots@slot-persistence` | one cold build per agent per review, for no less disk at the peak |
| `target/klarch-worktrees/<slot>` | `thread@permanent-worktree-slots@pool-location` | deleted by `cargo clean`, leaving stale worktree records |
| `.klarch/worktrees/` with a checker rule requiring its ignore rule | `thread@permanent-worktree-slots@pool-location` | the common directory needs neither rule |
| a user cache directory outside the project | `thread@permanent-worktree-slots@pool-location` | outside the harness's working directory |
| slots named by axis | `thread@permanent-worktree-slots@slot-naming` | names compete across sessions, and each keeps a warm `target/` |
| fixed build classes of slot | `thread@permanent-worktree-slots@slot-naming` | class words are each project's; a partition makes cold slots |
| `git worktree lock` for the lease | `thread@permanent-worktree-slots@slot-lease` | check then write, a race between sessions |
| a lease stolen after a timeout | `thread@permanent-worktree-slots@slot-lease` | a live lease would be taken from a slow agent; `release --force` is the owner's |
| `git clean -fdx -e target` | `thread@permanent-worktree-slots@take-resets-slot` | wipes ignored inputs; must read Cargo's configuration |
| dropping the `CARGO_TARGET_DIR` sentence | `thread@permanent-worktree-slots@target-dir-sentence` | a shared target directory gives a silent wrong verdict in an untied project |
| `take --scratch <root>` | `thread@permanent-worktree-slots@scratch-in-command` | superseded by the owner's shape of round 2, the scratch beside the slot |
| the scratch emptied by the slot's next take | `thread@permanent-worktree-slots@scratch-in-command` | deletes a workflow's only copy of its reports |
| slots named per reviewer, for the scratch | `thread@permanent-worktree-slots@scratch-in-command` | the scratch named per agent within a take gives the same |
| slots for the invariant's subagents alone | `thread@permanent-worktree-slots@slot-users` | the owner's widening of round 6 |
| one Component shared with the `rewrite` lead | `thread@permanent-worktree-slots@pool-component` | a list of tasks, not one purpose; no shared design |
| the pool's logic in `check`, `query`, `create` or `git` | `thread@permanent-worktree-slots@pool-component` | outside each one's purpose head |
| the names `worktrees` and `klarch worktrees` | `thread@permanent-worktree-slots@pool-component` | the owner's choice of round 5 |
| no split of `git.rs` | `thread@permanent-worktree-slots@git-rs-split` | this work adds a group of write operations, no edit at many sites |
| `worktree-pool` writing git's lock file itself | `thread@permanent-worktree-slots@lease-file-owner` | git's file layout outside the library |
| a clean past the library, honouring the global excludes | `thread@permanent-worktree-slots@clean-under-the-pin` | a new instance of `issue@git@tools-run-git-past-the-wrapper` |
| Q1 (b), a slot bound by the rule on losing content | `thread@permanent-worktree-slots@slot-as-scratch-worktree` | the owner's ruling of round 6 |
| a crate of its own for the writer | `thread@permanent-worktree-slots@writer-copy-count` | the owner's ruling of round 6, a fork |

## Readings

None: the work implements no external specification. The behaviour of git and of the harness it
relies on was measured, in the reply to round 1 and the reply to round 2, and is stated in the
decided design where it is used.

## Premortem

Assume the work shipped and failed. Run in the reply to round 6.

| cause | thread | verdict |
| --- | --- | --- |
| P1. Reused slots build as slowly as cold ones: the tie, the mtimes after `checkout --detach`, or sccache makes cargo rebuild everything | `thread@permanent-worktree-slots@slot-persistence` | becomes an acceptance criterion, `acceptance@permanent-worktree-slots@reused-slot-builds-incrementally` |
| P2. Sessions do not release, leases pile up, and the pool grows by one slot per orphan, unseen inside `.git/` | `thread@permanent-worktree-slots@slot-lease`, `thread@permanent-worktree-slots@pool-location` | converted into a clause of the design: `take` prints each lease older than one day, with its holder. No tripwire: the evidence is on disk alone, which condition 2 excludes |
| P3. Two sessions create the same new slot number at once | `thread@permanent-worktree-slots@slot-lease` | a claim of step 3, with a test of two racing takes |
| P4. A harness version or permission mode refuses writes under `.git/` | `thread@permanent-worktree-slots@pool-location` | named as a cause and dropped: the failure is visible, since the agent's tool is refused, which condition 1 excludes |
| P5. Windows or macOS refuse a worktree inside `.git`, or the paths get too long | `thread@permanent-worktree-slots@pool-location` | a claim of steps 2 and 3: their tests run in the gates on the three systems |
| P6. `take` wipes a warm `target/` that only a global excludes file ignores | `thread@permanent-worktree-slots@clean-under-the-pin` | survives into a named guard: `take` refuses an unignored target, a claim of step 3 |
| P7. The main session enters a slot, and its skill listing stays doubled for the rest of the session | `thread@permanent-worktree-slots@dispatch-shape` | converted into a clause of the design: the installed text says the dispatching session never enters a slot, step 5 |
| P8. A scratch report is lost before the record of the review is built | `thread@permanent-worktree-slots@scratch-in-command` | resolved by the decided shape: `take` deletes nothing, and `prune` goes by age alone |

## Acceptance criteria

### AC1: a slot taken again at a commit that changes one file of `check` recompiles no crate that does not depend on `check` `##reused-slot-builds-incrementally`

- Guards: `thread@permanent-worktree-slots@slot-persistence`, the decision that slots persist so
  that a reused slot builds incrementally.
- Judged by: step 7, on this repository.
- Observable: build the checker in a new slot, `release` it, `take` the same slot at a commit that
  changes one file of `path@knowledge-architect@crates/check/`, and build again with `cargo build -p knowledge-architect`
  and the `CARGO_TARGET_DIR` `take` printed. **It fires** if the second build prints a `Compiling`
  line for a crate that does not depend on `knowledge-architect-check`, as
  `cargo tree -i knowledge-architect-check` lists the crates that do. No timing is involved.
- Admitted under conditions 1, 3 and 4: no gate times a build, so the failure is silent; it names
  what the decision says must not happen; its observable is a list of lines, with no bound.

## Implementation sequence

Steps 1 to 4 and 7 follow the project's development procedure, `skill@klarch-development` with
`skill@knowledge-architect-development`, and pass the gates they owe. Step 5 edits the installed
text and the root CLAUDE.md: it follows `skill@knowledge-architect-agent-configuration`, and for
the installed text the section "Editing an installed skill or agent" of `path@agent-skills@CLAUDE.md`,
then `cargo klarch install-agent-skills`. Each step writes its changelog entries in the
`Next release` section of each crate whose consumers meet its change, per
`instructions@git-workflow` point 1.

1. **The split of `git.rs`, moves alone.** Builds: `planned@git@src/invocation.rs` and
   `planned@git@src/operations.rs` from `path@git@src/git.rs`, each function with its tests, and
   `path@git@src/lib.rs` re-exporting the same items; each moving commit builds and passes the
   gates before it is pushed, per `design@agent-skills@move-lands-in-move-only-commits`. Then the
   prose of the tree searched for `git.rs` and `path@git@src/git.rs` (`grep -rn "path@git@src/git.rs"` returns 27 lines at the commit this spec is written on, besides the other spellings of the file's name), matching across a line
   break, and each re-pointed in a commit of its own; `issue@git@git-rs-is-past-one-read` closed
   there, its argued decision being this split. Claims: the public items of the crate are the same
   set, shown by `path@cli@tests/public_paths.rs` and every caller building unchanged; every test
   of the crate passes unchanged, moved with its function; no module but `invocation` names
   `std::process::Command`, a grep over `path@git@src/` that a mutation spawning git in
   `operations` makes fail. Fails alone on: a public item lost, or a second spawn of git.
2. **The worktree operations of the `git` library.** Builds: `planned@git@src/worktree.rs`, the
   functions of "The worktree operations are the `git` library's, and refuse `GIT_INDEX_FILE`",
   re-exported, each with its doc comment and its errors, and the crate comment of
   `path@git@src/lib.rs` naming them. Claims, each with a test over a scratch repository: a
   detached worktree is added under `<common>/klarch/worktrees/` and the main checkout's
   `git status` stays empty; `common_dir` returns an `Err` carrying git's reason outside a
   repository, where `main_worktree_path` returns `None`; the exclusive lock returns "already
   locked" on a second create, and `git worktree remove` without `--force` refuses a locked
   worktree; the clean keeps an ignored `target/` and deletes an untracked unignored file, and
   deletes a `target/` that only a `core.excludesFile` set in the test's own configuration ignores
   (the pin's effect, which a mutation removing the pin turns into a keep); the tracked-changes
   test answers true for a modified tracked file and false for an untracked one; every function
   refuses with `GIT_INDEX_FILE` set, a test that a mutation deleting the refusal fails. P5: the
   tests run in the gates on Linux, Windows and macOS. Fails alone on: a git behaviour the
   design measured that differs on a system.
3. **The Component `worktree-pool`.** Builds: `planned@knowledge-architect@crates/worktree-pool/`
   with its `Cargo.toml` (package `knowledge-architect-worktree-pool`, the lockstep version,
   depending on `knowledge-architect-git` by path and exact version, the package's `include`
   list), `README.md`, `CLAUDE.md`, `CRATES-IO.md`, `CHANGELOG.md`, the licence files, the homes of
   its four component registers, and `src/` with `take`, `release`, `list`, `prune` and the fourth
   copy of the writer; the workspace's `members` in the root `Cargo.toml`, the `components` of
   `path@knowledge-architect@knowledge-architect.toml`, and the rows of the root `README.md` and
   `CLAUDE.md` tables of Components; the two package lists of `path@knowledge-architect@.github/workflows/release.yml`,
   with `git` before it, and the same lists in `path@xtask@tests/workflows.rs`. Claims, each with
   a test over a scratch repository: a take of N agents leases N distinct slots and N distinct
   scratch directories, and a second take while they are leased makes new slots; two racing takes
   never share a slot, and the loser of a slot number moves to the next (P3); a slot with a
   modified tracked file is skipped and reported; a take refuses an unignored `<slot>/target/`,
   names the rule and writes nothing (P6); a take refuses a repeated agent name; a take deletes no
   scratch directory of an earlier take; a kind preference picks the free slot of that last kind
   when one exists and any free slot otherwise; a lease older than one day is printed with its
   holder (P2); `release` without `--force` refuses another take's lease; `prune` removes a free
   slot past its age and never a leased one; a closed stdout ends a command with exit 2, the
   writer's test. Each test is shown to fail against a mutation of the clause it names, with
   `cargo x mutate`. Fails alone on: a slot or a scratch directory shared by two agents.
4. **The command in `cli`.** Builds: `planned@cli@src/cli/worktree.rs` with the declarations of
   `klarch worktree` and its verbs, the variant of `Command` and its dispatch in
   `path@cli@src/cli/mod.rs`, the dependency in `path@cli@Cargo.toml`, the three lists of
   `path@cli@src/main.rs`, the new public paths in `path@cli@tests/public_paths.rs`, the expected
   `cargo clean -p …` line of `a_tree_holding_the_tool_at_another_path_than_the_binarys_is_refused`
   in `path@testing@tests/binary.rs`, and the instance of this work in
   `issue@testing@binary-rs-is-past-one-read`. Claims: `klarch worktree --help` lists the four
   verbs; one undeclared argument of each verb is refused with exit 2 and writes nothing, per
   `design@cli@a-refusal-by-arguments-is-tested-by-one-undeclared-argument`; a take and a release
   through the binary over a scratch repository print the slot, the target, the scratch and the job
   count, with `--json` one object per slot; the foreign-build refusal names the new package.
   Fails alone on: the binary refusing or misparsing a verb its library accepts.
5. **The installed text and this repository's instructions.** Builds: every row of the mapping
   table "The installed texts and what each names", in their sources under
   `path@agent-skills@content/`, then `cargo klarch install-agent-skills` and the installed copies;
   the root `CLAUDE.md`, `instructions@git-workflow`: the scratch-worktree sentence and point 2's
   sentence on testing a previous state. The installed text names no path of this repository and
   cites no entry, per `design@agent-skills@shipped-text-cites-no-entry`. Claims, each by reading
   the corpus, since a phrase search misses a sentence split over a line break:
   `grep -rn "worktree add\|worktree remove" crates/agent-skills/content` returns nothing, then
   every text of the mapping table read whole names `take` and `release` where it made or removed a
   worktree; the review invariant keeps the `CARGO_TARGET_DIR` sentence; the text says the
   dispatching session never enters a slot (P7); the tests of `path@agent-skills@src/workflow_parse.rs`
   parse the three edited workflows. Fails alone on: a text that still makes a worktree by hand.
6. **The touched heads brought to the rules.** The design-record auditor judged the list of "What
   is already decided" at the commit this spec is written on, one draft per head; the session that
   assembled this spec verified each draft that proposes a change against the head's text. Builds,
   by the rules of `primer@design-heads` and
   `skill@knowledge-architect-decision-recording@head-shape`, read whole, before the harvest writes
   into each head:
   - `design@knowledge-architect@api-facade` holds two decisions: each crate's public surface is
     what its lib.rs re-exports, every other module private (rival
     `rejected@knowledge-architect@module-tree-as-public-api`); and `check` and `cli` group their
     facade in role modules, one per kind of use (rival: a flat facade at the crate root, which the
     head gives the other crates). Split, the second into a head of its own (the auditor proposed
     the slug `facade-role-modules-per-kind-of-use`, free), citing
     `design@check@the-facade-publishes-what-a-consumer-needs`. The second half states no fact
     that defeats its rival: the step takes it from the plan document that first wrote the head,
     in the history (`git log -G'##api-facade'`); where none is found there, the edit writes a new
     argument and goes to `skill@knowledge-architect-design` first.
   - `design@check@checker-source-literals-are-data` holds two decisions: which literals are data,
     and that the directories are compiled in, never declared (rival
     `rejected@check@exempt-directory-manifest-row`, defeated by its one `**Relies on:**` item,
     `design@check@the-regime-has-no-opt-out`). Split, the second into a head of its own (proposed
     slug `checker-directories-are-compiled-in`, free), taking that item.
   - `design@cli@the-commands-are-a-library-module` holds a second decision: `init` is handed to
     `cli::init` before a project is located, and `cli::run` refuses it inside a project (rival:
     `cli::run` dispatching `init` like any other command). Split (proposed slug
     `init-is-handed-over-before-a-project-is-located`, free).
   - `design@knowledge-architect@a-typed-command-prints-and-returns-its-code` cites an approval as
     a ground, "the owner approved it": rewritten in the weak form, as the session's ranking of the
     costs its record weighed, after reading its history with `git log -L`, as
     `primer@design-heads` says of a conversion of an older attribution.
   - `design@git@index-file-variable-kept`: its title, "the index every command reads", is narrowed
     by its body's exception, "`init` alone refuses it", so it misleads. Retitled to state the
     exception, its slug kept; the harvest then adds the worktree functions to the exception.

   Judged conformant, nothing to build: `design@knowledge-architect@partial-publish-rerun`,
   `principle@exit-code-ladder`, `principle@an-operation-in-git-s-terms-is-the-library-s`. Not
   taken: the auditor's draft that drops `design@check@model-then-checks` from the `**Relies on:**`
   list of `design@knowledge-architect@checker-asks-git-through-the-crate`, since its clause "never
   by a check" turns false if that head is reversed, so it reads as a premise; the harvest, which
   adds a member to that head, reads it again. Each split's new heads are judged alone by the
   auditor briefed to check, before the step's commit, as
   `skill@knowledge-architect-planning@cutting-steps-and-slices` says. A head the list missed is
   brought to the rules in the change that touches it, and named in its commit as missed. Claims:
   `cargo klarch check` passes; each new or edited head is read against the check's verdict. Fails
   alone on: a head that still fails the rule its draft named.
7. **AC1 and the harvest.** Builds: the measurement of
   `acceptance@permanent-worktree-slots@reused-slot-builds-incrementally`, reported in the landing
   commit; the rows of the section Harvest. Fails alone on: AC1 firing, which reopens
   `thread@permanent-worktree-slots@slot-persistence` under `skill@knowledge-architect-design`.

## Order rationale

- 1 before 2: the worktree operations go into the module the split makes, so the move is a commit
  of its own and no new code hides in it.
- 2 before 3: the pool composes the library's operations, which step 2 proves alone over scratch
  repositories.
- 3 before 4: the command declares and dispatches the functions step 3 proves, and the binary's
  lists name a crate that exists.
- 4 before 5: the installed text names a command that the binary offers.
- 5 before 6: the touched heads are brought to the rules once the code and the text they describe
  stand, before the harvest writes into them.
- 6 before 7: the harvest writes into heads that already conform, and AC1 measures the built
  command.

## Defaults awaiting the owner

None at the commit that adds this spec: the owner ruled Q1 and Q2 in round 6, and every thread
closed on the owner's word of round 7.

## Harvest

At step 7, under `skill@knowledge-architect-decision-recording` and
`skill@knowledge-architect-issue-tracking`. The recording tests decide whether each decision and
each alternative earns an entry; an item of this row they exclude is named in the harvest's
commit, with the test it fails. The new Component's homes are
`planned@knowledge-architect@crates/worktree-pool/docs/design.md` and
`planned@knowledge-architect@crates/worktree-pool/docs/rejected.md`, created at step 3.

| item | home, and the mapping to slugs |
| --- | --- |
| `thread@permanent-worktree-slots@pool-component` | a new head in `register@knowledge-architect@design`, `path@knowledge-architect@docs/design/components.md`, arguing the Component's existence over each default criterion and the signals against a split, beside `design@knowledge-architect@transcript-crate`; the rival shared with the `rewrite` lead to `register@knowledge-architect@rejected`; the names, in the weak form. `#pool-component → worktree-pool-crate` |
| `thread@permanent-worktree-slots@slot-persistence` | the worktree-pool design home; the per-review worktrees to its rejected home. `#slot-persistence → slot-persistence` |
| `thread@permanent-worktree-slots@pool-location` | the worktree-pool design home; the three locations to its rejected home. `#pool-location → pool-location` |
| `thread@permanent-worktree-slots@slot-naming` | the worktree-pool design home; slots named by axis and fixed classes to its rejected home. `#slot-naming → slot-naming` |
| `thread@permanent-worktree-slots@slot-lease` | the worktree-pool design home, P2's clause and the crash recovery in it; `git worktree lock` and the timeout to its rejected home. `#slot-lease → slot-lease` |
| `thread@permanent-worktree-slots@take-resets-slot` | the worktree-pool design home; `git clean -fdx -e target` to its rejected home. `#take-resets-slot → take-resets-slot` |
| `thread@permanent-worktree-slots@clean-under-the-pin` | the worktree-pool design home, the refusal of an unignored target and the rules that count; the clean past the library to its rejected home. `#clean-under-the-pin → clean-under-the-pin` |
| `thread@permanent-worktree-slots@scratch-in-command` | the worktree-pool design home; the scratch emptied at the next take and `--scratch <root>` to its rejected home. `#scratch-in-command → scratch-per-agent-of-a-take`, since the thread's name names the question, not the decision |
| `thread@permanent-worktree-slots@slot-pruning` | the worktree-pool design home. `#slot-pruning → slot-pruning` |
| `thread@permanent-worktree-slots@build-jobs-bound` | the worktree-pool design home. `#build-jobs-bound → build-jobs-bound` |
| `thread@permanent-worktree-slots@target-dir-sentence` | the reason at its one text, a `%%` comment beside the sentence in the source of the review skill, unless a second text states it; dropping the sentence to `register@agent-skills@rejected` if a recording test admits it. `#target-dir-sentence → target-dir-sentence` where a head is written |
| `thread@permanent-worktree-slots@slot-users` | `register@agent-skills@design`, `path@agent-skills@docs/design/reviews.md`: every text that tells an agent to use a worktree names the pool, durable branch work excluded, stated by several texts. `#slot-users → slot-users` |
| `thread@permanent-worktree-slots@dispatch-shape` | `register@agent-skills@design`, beside the head of `#slot-users`, or the same head where the two lose to one rival, as `skill@knowledge-architect-decision-recording@head-shape` decides: one `take`, the briefs or `args`, the setup agent in an audit run, the session never in a slot. `#dispatch-shape → dispatch-shape` |
| `thread@permanent-worktree-slots@git-rs-split` | `design@git@git-is-asked-through-one-module` rewritten, its slug renamed and every reference of the table in "What is already decided" repaired. `#git-rs-split → git-is-asked-through-invocation` |
| `thread@permanent-worktree-slots@lease-file-owner` | a new head in `register@git@design`, with the refusal of `GIT_INDEX_FILE` in `design@git@index-file-variable-kept`'s sentence "`init` alone refuses it"; the pool writing the lock file to `register@git@rejected` if a recording test admits it. `#lease-file-owner → worktree-lock-is-the-library-s` |
| `thread@permanent-worktree-slots@slot-as-scratch-worktree` | `design@knowledge-architect@scratch-worktree-outside-git-rules` restated in place, its slug kept; Q1 (b) to `register@knowledge-architect@rejected` if a recording test admits it. `#slot-as-scratch-worktree → scratch-worktree-outside-git-rules` |
| `thread@permanent-worktree-slots@writer-copy-count` | `design@knowledge-architect@a-copy-of-the-writer-per-crate` rewritten in place, its slug kept, the owner's choice in the weak form. `#writer-copy-count → a-copy-of-the-writer-per-crate` |
| `design@knowledge-architect@git-crate`, `design@knowledge-architect@checker-asks-git-through-the-crate` | rewritten, and a member added, per "What is already decided" |
| the touched heads of "What is already decided" | each gains `worktree-pool` or `worktree` as its member, after step 6 |
| P1 to P8 | P1 is AC1; P2 and P7 are clauses of the design; P3, P5 and P6 are claims; P4 is dropped by condition 1; P8 is resolved. None is written as a tripwire unless the harvest finds one admitted by the four conditions of `skill@knowledge-architect-decision-recording@ruled-tripwires` |
| AC1 | reported on at the landing; spent, or, if it recurs, judged as a cause by `skill@knowledge-architect-decision-recording@ruled-tripwires` |
| this spec | deleted in a commit of its own after the review before the merge, cited as `spec@plans@permanent-worktree-slots` |

## Later consequences

- The saved workflow of `issue@agent-skills@a-saved-workflow-runs-the-review-before-a-merge` calls
  `take`, or takes its `--json` output as `args`; its design starts from
  `thread@permanent-worktree-slots@dispatch-shape`.
- `rejected@mutate@worktree-holds-the-mutation` rests on the cold build of a new worktree, and
  says a shape that removes the cost reopens it; a permanent slot is such a shape. This work does
  not reopen it; a later proposal of a mutation run in a worktree can cite the pool.
- The merge of the branch adds a published crate, so the owner publishes its placeholder, as
  `skill@klarch-release@new-crate-placeholder` says.
- The split of `path@agent-skills@content/skills/planning/SKILL.md` waits for
  `issue@agent-skills@the-planning-skill-source-is-past-one-read`.
</content>
</invoke>
