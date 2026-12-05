# Slice 2: the merge replay, the hook, `move-commits` and `squash-scattered`

The spec of the second slice of `milestone@plans@history-commands`. Read the milestone's
`README.md` first: its names, its rules of "How the work is done" and its decided design bind this
slice. The threads only this slice uses are in [deliberation](deliberation.md).

## Builds

In this order, each step a commit or more of its own:

1. **The split of the part of `check` the hook writes into, moves alone**: the snapshot of a tree
   read from git objects, `read_tree`, `commit_tree` and what they share, out of
   `path@check@src/commands/history.rs`, which keeps the judging of commit messages; and
   `generated_list` with what only it uses out of `path@check@src/commands/mod.rs`, into modules of
   their own, per `issue@check@history-rs-is-past-one-read` and
   `issue@check@commands-mod-rs-holds-two-parts-that-change-apart`. Each moving commit builds and
   passes the gates before it is pushed, per `design@agent-skills@move-lands-in-move-only-commits`;
   the prose of the tree is then searched for the old paths of each moved item, matching across a
   line break, and each site re-pointed. Each issue closes with the split, or with this slice's
   argued decision that a further split does not pay.
2. **`merge_tree` in `git`**, in the write side's module, `git merge-tree --write-tree --merge-base`,
   answering a tree or the conflicted paths; the history commands' git floor of 2.40 stated where
   the history crate checks git's version, per `thread@history-commands@replay-mechanism`.
3. **The merge replay** in the history crate, the loop of the milestone's decided design.
4. **The hook**: the trait in the history crate; the function `check` publishes, the generated files
   of a tree read from git objects with the binary's extensions, over the moved `generated_list` and
   tree assembly; the adapter in `cli`, built at the dispatch where a manifest is found, per
   `thread@history-commands@generated-files-at-replay` and `thread@history-commands@tree-fixer-home`.
5. **`move-commits`**, with its mode that moves the whole range onto a new base, and
   **`squash-scattered`**, with `--fixups`, per `thread@history-commands@fold-shape`. Their
   arguments follow tcfd's commands of the same names, adapted at the design audit and argued in the
   inventory.
6. **The installed text for the fold and the rebase**, per
   `thread@history-commands@installed-text-names-history`: `primer@branch-commits` in
   `path@agent-skills@content/PRIMER.md`, and this root's `instructions@git-workflow` point 2, its
   fold procedure, and point 3, whose rebase onto a moved main names the command and whose procedure
   for a conflict in a generated file stays for a hand rebase; each written under
   `skill@knowledge-architect-agent-configuration`; then `cargo klarch install-agent-skills`.
7. **The harvest**, per the row below.

## Claims

Each with the test that could refute it; each test is shown to fail against a wrong implementation
by `cargo x mutate`, the mutation named in the commit.

- **C1. The split moves and changes nothing**: every test of `check` passes unchanged, and the
  public set of `check` is unchanged.
- **C2. `merge_tree` answers the tree `git merge-tree` writes, or the conflicted paths, and fails
  with git's reason on a git below 2.40.**
- **C3. A run that meets a conflict on a path the hook does not regenerate moves no ref, writes
  nothing to the working tree, and names the commit and the paths**; exit 1 in the plan run.
- **C4 (P3). Each replayed commit's patch-id equals its original's where no conflict arose.**
  Mutation: replay a commit onto the wrong parent.
- **C5. A conflict confined to generated files is resolved by the regeneration**, and the run goes on.
- **C6. With no manifest, the replay runs with no hook**, and a conflict in what would be a
  generated file stops the run.
- **C7. `squash-scattered --fixups` folds each `fixup!`, `amend!` and `squash!` commit of the range
  into its target**: the tree at HEAD is unchanged, the branch holds exactly the folded commits
  fewer, and every commit that is no target keeps its tree and message; an `amend!` message is
  taken byte for byte, lines opening with `#` included.
- **C8. `move-commits` onto a new base carries every commit of the range**: the branch's own delta,
  as `git range-diff` reads it, is unchanged, and the base of the new range is the new base.
- **C9 (P6). Each tcfd trap a decision of this slice leans on is measured again on this machine's
  git, in a grounding file of the history crate.**
- **C10. The installed text names the commands**: `cargo klarch check` passes, and a search of the
  installed copies for the fold by `GIT_SEQUENCE_EDITOR` returns nothing.

## Fixtures

Scratch repositories built by each test; the history shapes of tcfd's fixtures `scattered`,
`contested`, `crossed` and `reverted`, rebuilt in the history crate's tests from their description
in the reference, never copied; a mock project whose commits each regenerate an `index.md`, in
`path@testing@tests/`, in the vocabulary the testing crate has.

## Audit subjects

- tcfd at the reference: `path@elsewhere@triocfd/tools/triocfd-cli/src/triocfd_cli/gather/` (`move/`, `squash/`, `plan.py`, `interference.py`,
  `select.py`, `report.py`), `path@elsewhere@triocfd/tools/triocfd-cli/src/triocfd_cli/common/rebase.py`, `path@elsewhere@triocfd/tools/triocfd-cli/tests/gather/` with
  `conftest.py`, and `path@elsewhere@triocfd/tools/triocfd-cli/docs/design/history.md`.
- `path@check@src/commands/history.rs`, `path@check@src/commands/mod.rs`, `register@check@design`,
  `design@model@one-list-of-generated-files`, `principle@generated-files-are-pure`.
- The write side slice 1 landed, and its heads.

## Fails alone on

- A merge-tree conflict, or a tree, that a scripted rebase of the same todo does not give.
- A rewritten branch whose generated files fail `klarch commits`.

## Premises that expire

- **The installed text's fold sentences** still name the fold by hand until this slice's step 6.
- **Slice 3's rewrites change trees**, so they run the hook this slice lands; a change of the hook's
  shape here is read again at slice 3's design audit.

## What is already decided

The milestone's "What is already decided" holds the decisions the work rests on. This slice
reverses or rewrites no recorded decision. The heads the slice's work or its harvest touches without
reversing or rewriting them, drawn from `cargo klarch show` on `design@model@one-list-of-generated-files`
and `design@git@git-floor-for-commit-trees` and a grep of "generated" and "floor" over the design
homes of `check`, `model` and `git`:

- `design@model@one-list-of-generated-files`: its writers and gate gain the hook's caller.
- `design@git@git-floor-for-commit-trees`: the history commands' floor of 2.40 sits beside it, as a
  head of its own.

## Decided design

### The fold is `squash-scattered --fixups`, and the rebase onto a moved main is a mode of `move-commits`

From `thread@history-commands@fold-shape`. Conditions:

- `--fixups` selects each `fixup!`, `amend!` and `squash!` commit of the range and its target, by
  git's autosquash convention, and folds each into its target through the same loop, check and
  backup ref as every gathering.
- The check after a fold: the tree at HEAD unchanged; the branch exactly the folded commits fewer;
  every commit that is no target keeping its tree and message.
- The mode of `move-commits` moves every commit of the range onto a new base, with the check that
  every commit carried over and a backup ref, and leaves no stopped rebase.
- Taken, over dropping the task: the one-liner
  `GIT_SEQUENCE_EDITOR=true git rebase -i --autosquash --keep-base origin/main` lacks four things the reply to round 5 showed: the harness
  refuses it in places; it checks nothing, and git before 2.44 folds nothing and exits 0 without
  `-i`; a conflict leaves a stopped rebase, with hooks run; an `amend!` or `squash!` message passes
  the editor's cleanup, which deletes lines opening with `#`. The owner took it in round 6 on those
  four.
- A mode, over a separate `fold` command: a separate command duplicates `squash-scattered`.

### The merge replay and the hook, as the slice builds them

From `thread@history-commands@replay-mechanism`, `thread@history-commands@generated-files-at-replay`
and `thread@history-commands@tree-fixer-home`, whose decided design is in the milestone's `README.md`
and holds whole here. The slice adds no condition to them.

## Mapping tables

The selection of `--fixups`, total over the subjects of the range's commits:

| a commit's subject | what `--fixups` does |
| --- | --- |
| `fixup! <subject of T>` | folds its tree change into T; T keeps its message |
| `amend! <subject of T>` | folds its tree change into T; T takes the message after its first line, byte for byte |
| `squash! <subject of T>` | folds its tree change into T; T's message gains its message after its first line |
| any of the three whose target subject matches no commit of the range | refused in the plan, naming the commit |
| any other subject | unchanged |

Where git's autosquash convention, read at the design audit in git's documentation, differs from
this table, the convention wins and the table is corrected in place.

## Losing alternatives

- Dropping the fold, the session's earlier question to the owner: lost to
  `thread@history-commands@fold-shape`, on the four points.
- A separate `fold` command: lost to the selection mode.
- Plain `git rebase` for the rebase onto a moved main: lost to the mode of `move-commits`, which adds
  no stop state, the check that every commit carried over, and the backup ref.

## Acceptance criteria

`acceptance@history-commands@loop-matches-rebase` and
`acceptance@history-commands@reorder-passes-commits` are judged at this slice; they live in the
milestone's `README.md`, since its premortem cites them.

## Harvest

At the slice's landing, under `skill@knowledge-architect-decision-recording`:

| what | thread | home | mapping |
| --- | --- | --- | --- |
| the merge replay, and the history commands' floor of 2.40 | `thread@history-commands@replay-mechanism` | a head in the history crate's design home; a head on the floor of `merge_tree` in `register@git@design`; the scripted `git rebase -i` and `git replay` judged for the history crate's rejected home | `#replay-mechanism → <slugs>` |
| the hook, and the regeneration of a conflict confined to generated files | `thread@history-commands@generated-files-at-replay` | a head in the history crate's design home; leaving it out, a `klarch index` from PATH and a separate fixing command judged for its rejected home | `#generated-files-at-replay → <slug>` |
| `check` publishes the generated files of a tree, `cli` holds the adapter | `thread@history-commands@tree-fixer-home` | a head in `register@check@design`, and the adapter's place in `register@cli@design` or cited from it; `check` implementing the trait judged for `register@check@rejected` | `#tree-fixer-home → <slug>` |
| the fold and the rebase as modes | `thread@history-commands@fold-shape` | a head in the history crate's design home; a separate `fold` command judged for its rejected home | `#fold-shape → <slug>` |
| the installed sentences on the fold and the rebase | `thread@history-commands@installed-text-names-history` | the installed text itself, by step 6 | none |
| P3 and P6 for this slice | | claims C4 and C9, reported in the landing commit | none |
| `acceptance@history-commands@loop-matches-rebase`, `acceptance@history-commands@reorder-passes-commits` | | reported in the landing commit, fired or not, with the evidence | none |
| the inventory of tcfd, rule 3 | `thread@history-commands@port-reference` | the landing commit's message | none |
