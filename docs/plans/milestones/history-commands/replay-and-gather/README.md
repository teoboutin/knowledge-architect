# Slice 2: the merge replay, the hook, `move-commits` and `squash-scattered`

The spec of the second slice of `milestone@plans@history-commands`. Read the milestone's
`README.md` first: its names, its rules of "How the work is done" and its decided design bind this
slice. Its threads and their arguments are in the milestone's
`deliberation.md`, since the milestone document cites them, per
`skill@knowledge-architect-planning@spec-contents`.

## Builds

In this order, each step a commit or more of its own:

1. **The split of the part of `check` the hook writes into, moves alone**: the snapshot of a tree
   read from git objects, `read_tree`, `commit_tree` and what they share, out of
   `path@check@src/commands/history.rs`, which keeps the judging of commit messages; and
   `generated_list` with what only it uses out of `path@check@src/commands/mod.rs`, into modules of
   their own, per the two issues of `check` this step holds, below. Each moving commit builds and
   passes the gates before it is pushed, per `design@agent-skills@move-lands-in-move-only-commits`;
   the prose of the tree is then searched for the old paths of each moved item, matching across a
   line break, and each site re-pointed. The two issues of `check` that recorded these files'
   signals, `history-rs-is-past-one-read` and `commands-mod-rs-holds-two-parts-that-change-apart`,
   were closed into this step by the commit repairing the plan review; what they held:
   - `path@check@src/commands/history.rs`: a Read with no range returned lines 1 to 1320 of 1980,
     at 31860 tokens over the cap of 25000, measured on the branch that added the doc gate; its
     module documentation names two parts, the judging of commit messages over a range and the
     snapshot of a tree read from git objects, which `check --staged`, `index --staged` and
     `check --fix` read too; three earlier works weighed a split and made none: the first on the
     owner's word in that branch's plan, the two others each argued in its commit.
   - `path@check@src/commands/mod.rs`: at main 863ad964, the refusal of a checker at another
     version and the runs, `git log -L` over each range giving 9 and 14 commits, 4 of them both,
     read against `design@check@checked-sentinel-values` and `design@check@fix-scope`; the runs
     share `generated_list`, `check_destinations` and `print_report`, and the refusal calls none
     of them. A Read of the file with no range returned its lines 1 to 1317 of 1562, at 25194
     tokens over the cap of 25000, at the plan re-review.
   - Their closing condition: the split, or this slice's argued decision, in its commit, that a
     further split of either file does not pay, weighing the size signal and the parts that change
     apart against the signals against a split.
2. **`merge_tree`, `replay`, `fold` and `update_worktree` in `git`**, in
   `planned@git@src/rewrite.rs`, the module of the rewrites slice 1 creates, and `version` and
   `worktree_clean` in `path@git@src/repository.rs`, the module of the questions about a
   repository, each by its domain, per `design@git@operations-in-modules-by-domain`
   (`argument@history-commands@arg-80`), and per
   `thread@history-commands@git-write-side` and `thread@history-commands@replay-mechanism`:
   `git merge-tree --write-tree --merge-base`, answering a tree or the conflicted paths; the replay
   of a list of commits onto a parent, one `merge_tree` per commit, and the fold of fixup commits
   into their targets, each one function answering the same step API
   (`argument@history-commands@arg-75`); `worktree_clean`, `git status --porcelain -z` with
   `--no-optional-locks`, untracked files included, keeping `GIT_INDEX_FILE`; and `read-tree -u -m <old> <new>`, which brings the index
   and the working tree to the new tip once the branch has moved, and refuses to run while
   `GIT_INDEX_FILE` is set, before it runs anything, as each worktree operation of `git` does, per
   `design@git@index-file-variable-kept`. The replay is the step API of the
   milestone's New names, and the fold answers it too: it returns, per commit, the merged tree or
   the conflicted paths, and writes the commit with the tree its caller gives; `git` defines no
   callback type, per the
   milestone's decided design for the hook. `version` reads git's version, and `merge_tree`
   refuses below 2.40 with a typed error.
3. **The merge replay** in the history crate: the choice of the commits and their order, the
   refusal of a dirty tree, untracked files included, read by `worktree_clean`, the refusal of
   `GIT_INDEX_FILE` set being slice 1's, at the entry every command shares; the
   decision of which conflicts the hook resolves, the verification, the report of `merge_tree`'s
   refusal below 2.40, exit 2, and the working tree brought to the new tip after the move, the loop
   of the milestone's decided design.
4. **The hook**: the trait in the history crate; the function `check` publishes, the generated files
   of a tree read from git objects with the binary's extensions prepared with `Purpose::Index`,
   over the moved `generated_list` and tree assembly, refusing as every writer of the assembled
   changelog does, per `design@model@assembled-file-not-overwritten`; the adapter in `cli`, built at
   the dispatch where a manifest is found, per `thread@history-commands@generated-files-at-replay`
   and `thread@history-commands@tree-fixer-home`. `regenerate` takes a tree id, while `Source`
   names `Index` or `Commit` and no bare tree, and the fields `mode` and `oid` of `SnapshotEntry`
   are `pub(crate)`: the design audit picks whether `Source` gains a tree variant or the hook runs
   on the tree written as a commit first, and names it in the slice's commit. At `git`'s layer a
   tree id given as `Source::Commit` is read already, since `snapshot_entries` passes it to
   `git ls-tree -r -z <rev>` and `object_name` builds `<rev>:./<path>`, both of which git takes for
   any tree-ish, as a run on git 2.53.0 in a scratch repository showed; whether `check`'s layer
   assumes a commit beyond that, as `Revision` of `path@check@src/extension.rs` does, is the audit's
   to read.
5. **`move-commits`**, with its mode that moves the whole range onto a new base, and
   **`squash-scattered`**, with `--fixups`, per `thread@history-commands@fold-shape`. Their
   arguments follow tcfd's commands of the same names, adapted at the design audit and argued in the
   inventory. tcfd's `squash-scattered` already has a `--fixup` flag with another meaning, "Keep
   only the anchor's message, discarding the others"
   (`path@elsewhere@triocfd/tools/triocfd-cli/src/triocfd_cli/gather/squash/command.py` at the
   reference): the inventory judges that flag, and the audit judges whether `--fixups`, one letter
   away, keeps its name.
6. **The installed text for the fold and the rebase**, per
   `thread@history-commands@installed-text-names-history`: `primer@branch-commits` in
   `path@agent-skills@content/PRIMER.md`, and this root's `instructions@git-workflow` point 2, its
   fold procedure, and point 3, whose rebase onto a moved main names the command and whose procedure
   for a conflict in a generated file stays for a hand rebase; the project-audit skill's two
   sentences that fold the repairs into the pass's commit, and the design skill's sentence that
   rebases a work's branch onto a plan document's, each judged; and the setup skill's ask of git in
   `path@agent-skills@content/skills/setup/SKILL.md`, raised from 2.36 to 2.40, with a Migration
   entry in the changelog of `knowledge-architect-agent-skills`, per
   `design@agent-skills@asks-stated-in-installed-text` and
   `design@knowledge-architect@ask-read-at-adoption-and-at-its-pin-move`, and the list of
   `principle@ask-by-reliance` that names git 2.36 brought to it. The opening of
   `path@cli@README.md`, which states "what the tool needs of git, 2.36 or newer", and the crate
   documentation of `path@git@src/lib.rs`, which states the floor of each function that needs more
   than git itself, gain the 2.40 of the merge replay in the same step. Each is written under
   `skill@knowledge-architect-agent-configuration`, the installed source edited as
   `path@agent-skills@CLAUDE.md` says under "Editing an installed skill or agent"; then
   `cargo klarch install-agent-skills`.
7. **The harvest**, per the row below.

## Claims

Each with the test that could refute it; each test is shown to fail against a wrong implementation
by `cargo x mutate`, the mutation named in the commit.

- **C1. The split moves and changes nothing**: every test of `check` passes unchanged, and the
  public set of `check` is unchanged.
- **C2. `merge_tree` answers the tree `git merge-tree` writes, or the conflicted paths; below git
  2.40 it answers its typed refusal, and a command that runs it exits 2, naming the floor.** The
  version is given to the test through the function that parses `git --version`, since the machine
  runs one git.
- **C3. A run that meets a conflict on a path the hook does not regenerate moves no ref, writes
  nothing to the working tree, and names the commit and the paths**; exit 1 in the plan run.
- **C4 (P3). Each replayed commit's patch-id equals its original's where no conflict arose.**
  Mutation: replay a commit onto the wrong parent.
- **C5. A conflict confined to generated files is resolved by the regeneration**, and the run goes on.
- **C6. With no manifest, the replay runs with no hook**, and a conflict in what would be a
  generated file stops the run. It rests on the owner's reading of `goal@serves-one-kind-of-project`:
  outside a target project the behaviour is the same, with what needs a target project left out, and
  a behaviour of its own stays excluded.
- **C7. `squash-scattered --fixups` folds each `fixup!`, `amend!` and `squash!` commit of the range
  into its target**: the tree at HEAD is unchanged, the branch holds exactly the folded commits
  fewer, and every commit that is no target keeps its tree and message; an `amend!` message is
  taken byte for byte, lines opening with `#` included.
- **C8. `move-commits` onto a new base carries every commit of the range**: the branch's own delta,
  as `git range-diff` reads it, is unchanged, and the base of the new range is the new base.
- **C9 (P6). Each tcfd trap a decision of this slice leans on is measured again on the git of the
  machine the slice runs on, in the grounding file named after the tool, in the grounding directory
  of the Component the decision belongs to**, the two claims on git's fold of the decided design
  "The fold is `squash-scattered --fixups`" among them.
- **C10. The installed text and this root name the commands**: `cargo klarch check` passes, and a
  search of this root's `CLAUDE.md` and of every installed copy under `.claude` for the fold by
  `GIT_SEQUENCE_EDITOR` returns nothing; the setup skill's installed copy names git 2.40.
- **C11. After `move-commits --apply` onto a new base, `git status --porcelain=v2` prints nothing,
  and the index and the working tree hold the new tip's tree.** Mutation: drop the working-tree
  update.
- **C12. Every command of this slice refuses a dirty tree, untracked files included**, exit 1 in the
  plan run, and `--apply` then moves no ref.
- **C13. A plan run moves no ref**: every ref, read by `git for-each-ref` before and after, is
  unchanged; the objects it wrote are reached by no ref.
- **C14. A commit the rewrite would empty** is reported by the plan run, and `--apply` refuses,
  naming it: for `squash-scattered --fixups`, a target whose fixup undoes its change; for
  `move-commits` onto a new base, where the design audit finds that it can produce one.
- **C15. Every tree-changing rewrite refuses while `GIT_INDEX_FILE` is set**, exit 2, nothing
  written. Mutation: drop the refusal; the test then sees the repository's index at the old tip.
- **C16. The hook refuses a commit's tree whose crate changelog holds a line the parse cannot
  read**: the run stops, no ref moved, naming the commit and the file, exit 1 in the plan run; an
  extension that refuses a snapshot prepared with `Purpose::Index` stops the run the same way.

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
reverses no recorded decision; its harvest rewrites the floor of `merge_tree` into
`design@knowledge-architect@git-crate`, a row of the milestone's table. The heads the slice's work
or its harvest touches, each gaining a member that its argument covers or that the argument cited
beside it adds, drawn from `cargo klarch show` on `design@model@one-list-of-generated-files` and
`design@git@git-floor-for-commit-trees`, a grep of "generated" and "floor" over the design homes of
`check`, `model` and `git`, and the plan re-review:

- `design@model@one-list-of-generated-files`: its writers and gate gain the hook's caller.
- `design@git@git-floor-for-commit-trees`: the history commands' floor of 2.40 sits beside it, as a
  head of its own.
- `principle@ask-by-reliance`: its list names git 2.36 or newer as a means of the git ask; it
  gains the history commands' 2.40.
- `design@model@assembled-file-not-overwritten`: its writers, `index`, `index --staged` and
  `check --fix`, gain the hook, which refuses where they refuse (`argument@history-commands@arg-62`).
- `design@check@an-extension-reads-a-snapshot`: its list of the `Purpose` each command prepares
  an extension with gains the hook, with `Purpose::Index` (`argument@history-commands@arg-62`).
- `design@git@index-file-variable-kept`: its members, which name every history command from
  slice 1's harvest, gain `update_worktree` among the operations of `git` that refuse the variable,
  the index the working-tree update writes being another's; its ranking of refusing over dropping
  the variable, the session's, covers it as it covers the worktree operations
  (`argument@history-commands@arg-68`, `argument@history-commands@arg-72`).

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
  four. The owner confirmed the rebase mode at the transcript review, and expects it to be rarely
  useful (`argument@history-commands@arg-81`). Two of them are claims on git's behaviour the session read and did not run: that git before
  2.44 folds nothing and exits 0 without `-i`, which release notes 2.44.0 bear on, and that the
  cleanup deletes the `#` lines of an `amend!` message; each is measured again at this slice, per
  rule 5 of "How the work is done", before a decision leans on it.
- The fold is `git`'s `fold`, one function, per
  `principle@an-operation-in-git-s-terms-is-the-library-s`, answering the replay's step API, so the
  history crate decides each conflict and calls the hook before each write, as for every replay
  (`argument@history-commands@arg-75`); the selection of the commits by their subjects is the
  history crate's.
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
| the merge replay, the working tree brought to the new tip, the history commands' floor of 2.40 and the git ask raised to it | `thread@history-commands@replay-mechanism` | a head in the history crate's design home; heads on the replay, the working-tree update and the floor of `merge_tree` in `register@git@design`; the scripted `git rebase -i`, `git replay`, the history crate composing the replay from primitives and the ask kept at 2.36 judged for the rejected homes | `#replay-mechanism → <slugs>` |
| the hook, a trait of the history crate, the replay returning each commit's tree to it, and the regeneration of a conflict confined to generated files | `thread@history-commands@generated-files-at-replay` | a head in the history crate's design home, and the replay's step API in `register@git@design`; leaving it out, a `klarch index` from PATH, a separate fixing command, `--exec <command>` and a callback type of `git` judged for the rejected homes; the command that resolves a stopped `git rebase` or cherry-pick whose only conflicts are in generated files, which the owner declined in round 9, judged for a head of absence in the history crate's design home | `#generated-files-at-replay → <slug>` |
| `check` publishes the generated files of a tree, `cli` holds the adapter | `thread@history-commands@tree-fixer-home` | a head in `register@check@design`, and the adapter's place in `register@cli@design` or cited from it; `check` implementing the trait judged for `register@check@rejected` | `#tree-fixer-home → <slug>` |
| the fold and the rebase as modes, the fold a function of `git` | `thread@history-commands@fold-shape` | a head in the history crate's design home, and the fold's in `register@git@design`; a separate `fold` command judged for its rejected home | `#fold-shape → <slug>` |
| the installed sentences on the fold and the rebase | `thread@history-commands@installed-text-names-history` | the installed text itself, by step 6 | none |
| the hook among the writers that refuse, and its `Purpose` | `thread@history-commands@generated-files-at-replay` | `design@model@assembled-file-not-overwritten` and `design@check@an-extension-reads-a-snapshot`, each gaining the hook | unchanged slugs |
| `update_worktree` refusing `GIT_INDEX_FILE` | `thread@history-commands@replay-mechanism` | `design@git@index-file-variable-kept`, gaining `update_worktree` among the members of its rule, the history commands being named there by slice 1's harvest; the crate documentation of `path@git@src/lib.rs` and "What it needs and guarantees" of `path@git@README.md`, which name the worktree operations as those that refuse it, gaining `update_worktree` | unchanged slug |
| the floor of `merge_tree` decided in `git` | `thread@history-commands@replay-mechanism` | `design@knowledge-architect@git-crate`, per the milestone's table | unchanged slug |
| P3 and P6 for this slice | | claims C4 and C9, reported in the harvest commit | none |
| `acceptance@history-commands@loop-matches-rebase`, `acceptance@history-commands@reorder-passes-commits` | | reported in the harvest commit, fired or not, with the evidence | none |
| the inventory of tcfd, rule 3 | `thread@history-commands@port-reference` | the harvest commit's message | none |
