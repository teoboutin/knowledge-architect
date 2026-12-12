# Slice 3: `split-by-path` and `prune-dead-paths`

The spec of the third slice of `milestone@plans@history-commands`. Read the milestone's `README.md`
first: its names, its rules of "How the work is done" and its decided design bind this slice. The
slice has no thread of its own.

## Builds

1. **`split-by-path`**: split commits of the range into one commit per group of paths, by the
   same-tree replay, whose writes are `design@git@commits-rewritten-from-the-raw-object` and
   `design@git@trees-written-without-an-index`, the hook run on each new commit's tree.
2. **`prune-dead-paths`**: remove from every commit of the range the paths the range adds and
   deletes, by the same-tree replay, the hook run on each new commit's tree.
3. Their arguments, their plan and their checks follow tcfd's commands of the same names, adapted at
   the design audit and argued in the inventory, rule 3 of "How the work is done". Where tcfd leaves
   a case unsupported on the ground of a count over a history, the slice states the case and its
   handling on its own merits, per rule 6.
   A commit either command would empty is reported by the plan run, and `--apply` refuses while
   one exists, naming it, per the milestone's decided design "Every command of the port ships".
   Each refuses a dirty tree, and brings the working tree to the new tip after the move, by the
   functions slice 2 lands.
4. **The harvest**, per the row below, and the milestone's own row once this slice has landed.

## Claims

Each with the test that could refute it; each test is shown to fail against a wrong implementation
by `cargo x mutate`, the mutation named in the commit.

- **C1. `split-by-path` loses no change**: the tree at HEAD is unchanged, the concatenation of the
  new commits' diffs equals each split commit's diff, and every new commit carries the author and
  date of the commit it comes from.
- **C2. `prune-dead-paths` changes no path but those it names**: each pruned path is absent from
  every new commit, every other path of every commit keeps its blob, and the tree at HEAD is
  unchanged where no pruned path is alive at HEAD.
- **C3. A split or a prune of a commit whose generated files the new trees make stale regenerates
  them**, in a project with a manifest, and the rewritten branch passes `klarch commits`.
- **C4. Without `--apply`, neither command moves a ref**: every ref, read by `git for-each-ref`
  before and after, is unchanged; the objects a plan run writes are reached by no ref, left to
  git's gc.
- **C5 (P6). Each tcfd trap a decision of this slice leans on is measured again on the git of the
  machine the slice runs on, the measurement with the design head it serves, with the command
  that takes it again, per rule 5 of "How the work is done"**, the findings on `git filter-repo`
  among them where a decision leans on one, a reading of its documentation going to a grounding
  file named after it.
- **C6. A commit that a prune or a split would leave changing no file is named by the plan run, and
  `--apply` refuses while one exists.** Fixture: a commit whose only change adds a path the range
  later deletes. Mutation: write the empty commit.

## Fixtures

Scratch repositories built by each test; a mock project with a manifest, in `path@testing@tests/`,
in the vocabulary the testing crate has.

## Audit subjects

- tcfd at the reference: `path@elsewhere@triocfd/tools/triocfd-cli/src/triocfd_cli/split_by_path/`, `path@elsewhere@triocfd/tools/triocfd-cli/src/triocfd_cli/prune_dead_paths/`, their
  tests under `path@elsewhere@triocfd/tools/triocfd-cli/tests/split_by_path/` and `path@elsewhere@triocfd/tools/triocfd-cli/tests/prune_dead_paths/`, and `path@elsewhere@triocfd/tools/triocfd-cli/docs/design/history.md`.
- The history crate's design home as slices 1 and 2 left it, and the hook.

### Questions this slice's design audit settles

The plan leaves this open, as the review before slice 1's merge found it; nothing is decided here.
The audit sorts it as a gap, as `skill@knowledge-architect-plan-execution@working-a-slice` point 2 says,
and writes its answer in place.

1. **The head a commit this slice would empty joins.** Slice 2's harvest row on a commit a rewrite
   would empty, in `spec@history-commands@replay-and-gather`, writes a head in the history
   crate's design home and says that this slice's `prune-dead-paths` and `split-by-path` join it at
   their harvest. This slice's row on the same refusal, claim C6, sends it to "the history crate's
   head on the command set, extended", and no row of the Harvest table below joins the two commands
   to the head slice 2 writes. The audit names that head by the slug slice 2's harvest gave it, and
   rewrites the row.

## Fails alone on

- A path group, or a pruned path, that differs from what the plan printed.
- A changed blob outside the paths a command names.

## Premises that expire

None: this slice is the milestone's last.

## What is already decided

The slice rests on `design@git@commits-rewritten-from-the-raw-object` and
`design@git@trees-written-without-an-index`, the writes of the same-tree replay. Its harvest touches
`design@history@taken-in-history-tasks`, the history crate's head on the command set, which it
extends with the refusal of a commit a rewrite would empty.
It builds on the heads slice 2's harvest wrote on every tree-changing rewrite:
`design@history@generated-files-regenerated-through-a-hook`,
`design@history@a-tree-changing-rewrite-needs-a-clean-tree-and-brings-it-to-the-new-tip`,
`design@history@a-replay-is-undone-by-a-compare-and-swap-and-a-tree-update`,
`design@history@a-rewrite-refuses-a-commit-it-empties` and
`design@git@worktree-brought-to-the-new-tip-after-the-branch-moves`.

## Harvest

At the slice's landing, under `skill@knowledge-architect-decision-recording`:

| what | thread | home | mapping |
| --- | --- | --- | --- |
| how `split-by-path` groups the paths of a commit, and where its plan lives, as the slice settles them | `thread@history-commands@taken-in-history-tasks` | a head in the history crate's design home where a test of `skill@knowledge-architect-decision-recording@what-earns-a-head` admits one; otherwise comments and the commit message | none |
| how `prune-dead-paths` selects a path | `thread@history-commands@taken-in-history-tasks` | as above | none |
| P6 for this slice | | claim C5, reported in the harvest commit | none |
| the inventory of tcfd, rule 3 | `thread@history-commands@port-reference` | the harvest commit's message | none |
| the refusal of a commit a rewrite would empty | `thread@history-commands@taken-in-history-tasks` | the history crate's head on the command set, extended | none |
| the milestone's own row | | the milestone's `README.md`, "Harvest" | none |
