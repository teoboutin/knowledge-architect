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
     at 31860 tokens over the cap of 25000, over the file as the main branch held it at the commit
     "[knowledge-architect] Each file the documentation pass wrote into past one read gets a split
     issue of kind `design`", which took the measurement on the branch that added the doc gate; the
     file has grown since, and a Read with no range takes the measurement again. Its module
     documentation names two parts, the judging of commit messages over a range and the snapshot of
     a tree read from git objects, which `check --staged`, `index --staged` and `check --fix` read
     too; three earlier works weighed a split and made none: the first on the owner's word in the
     plan of the branch that added the doc gate, the two others each argued in its commit.
   - `path@check@src/commands/mod.rs`: at main 863ad964, the refusal of a checker at another
     version and the runs, `git log -L` over each range giving 9 and 14 commits, 4 of them both,
     read against `design@check@checked-sentinel-values` and `design@check@fix-scope`; the runs
     share `generated_list`, `check_destinations` and `print_report`, and the refusal calls none
     of them. A Read of the file with no range returned its lines 1 to 1317 of 1562, at 25194
     tokens over the cap of 25000, at the plan re-review, over the file as the main branch held it
     at 35aa4282, the commit that repairs that review.
   - Their closing condition: the split, or this slice's argued decision, in its commit, that a
     further split of either file does not pay, weighing the size signal and the parts that change
     apart against the signals against a split.
2. **`merge_tree`, `replay`, `fold` and `update_worktree` in `git`**, in
   `path@git@src/rewrite.rs`, the module of the rewrites slice 1 creates, and `version` and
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
  machine the slice runs on, the measurement with the design head it serves, with the command
  that takes it again, per rule 5 of "How the work is done"**, the two claims on git's fold of the
  decided design "The fold is `squash-scattered --fixups`" among them.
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
  written. Three refusals stand between the variable and a write, and each half of the claim names
  the one it tests, so that no other masks its mutation:
  - **the history crate's entry**: `refuse_index_file`, which `run` of `path@history@src/lib.rs`
    calls before any git runs, built by slice 1 and tested there by
    `run_refuses_git_index_file_before_any_git_runs` of `path@history@tests/index_file.rs`, which
    calls `run` directly, so `cli`'s own calls of `refuse_index_file` before it mask nothing. That
    test gains `move-commits` and `squash-scattered`, each with `--apply`. Mutation: in `run`,
    `refuse_index_file()?;` made to skip one of the two commands, as slice 1's mutation skipped
    `reword`; the observable: the `git` first on `PATH` that logs each call is called;
  - **`git`'s `update_worktree`**, which refuses before it runs `read-tree`, for a caller of `git`
    other than the history crate: a test of `git`, in a test binary of its own since it sets the
    variable for its process, calls `update_worktree` with the variable naming a file that does not
    exist, and sees an `Err` naming the variable, that file still absent, and the repository's own
    index unchanged. Mutation: drop the refusal in `update_worktree`; the observable: `read-tree`
    writes the file the variable names, the new tip's index, while the repository's own index stays
    at the old tip.

  `cli`'s two calls, in `cli::history` and in the `history` arm of `cli::run`, are slice 1's, and
  `path@testing@tests/history_index_file.rs` tests them.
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

### Questions this slice's design audit settles

The plan leaves each of these open, as the cold-implementer axis of the review before slice 1's
merge found them; none is decided here. The audit sorts each as a gap, as
`skill@knowledge-architect-planning@working-a-slice` point 2 says, and writes its answer in place.

1. **`GitVersion`.** New names gives `version(root) -> io::Result<GitVersion>`, and defines
   `GitVersion` nowhere: no file, no field, no ordering; no `.rs` file of the tree names it. The
   audit gives its fields, its module and the comparison `merge_tree`'s refusal below 2.40 makes.
2. **C2's parse function.** C2 gives the version to its test "through the function that parses
   `git --version`"; New names lists only `version(root)`, which runs git. The audit names the
   parse function, its signature, its module and whether it is public.
3. **C2's instrument at the command level.** C2 also says "a command that runs it exits 2, naming
   the floor", while the machine runs one git. A pure parse lets a unit test feed a version string,
   but a test through `move-commits` sees `merge_tree` refuse only where `merge_tree` takes the
   version as an argument, reads it through something a test replaces, or meets a `git` first on
   `PATH` that answers `git --version` with a version below 2.40, as slice 1's tests of
   `GIT_INDEX_FILE` put a logging `git` first on `PATH`. The plan names none of the three.
4. **`folds`, and how the fold's message reaches `git`.** New names gives
   `fold(root, range, folds) -> Replay`, and neither the type nor the content of `folds` is given:
   pairs of a fixup and its target, with or without a message. The step API is
   `Replay::write(&mut self, tree) -> io::Result<Written>`, which takes a tree alone, while the
   mapping table has a target take "the message after its first line, byte for byte" of an
   `amend!` commit and gain that of a `squash!` commit, and the milestone's decided design of the
   write side says "The history crate chooses which commits, in which order, with which messages".
   Neither document says whether a message reaches `git`'s `fold` through `folds`, through `write`
   or otherwise, and no mapping table maps a commit's fold kind to the message the step API writes.
5. **The function `check` publishes.** The milestone's decided design of the hook says "`check`
   publishes one function: the generated files of a tree read from git objects", and step 4 the
   same; New names gives it no name, no signature and no module. The audit names them, with how it
   reads a bare tree, a tree variant of `Source` or the tree written as a commit first, which step
   4 already leaves to it.
6. **How the hook reaches the history crate.** The built entry is
   `run(top: &Path, command: &Command, configured_base: Option<&str>) -> Result<ExitCode, String>`
   of `path@history@src/lib.rs`, with no hook parameter. Step 4 builds the adapter "at the dispatch
   where a manifest is found", and slice 1's spec says `cli` "builds the hook's adapter, from slice
   2, from it". Neither says how `run`, a public function of the internal history crate, gains the hook: a
   parameter, an entry beside it, or a field of a command's arguments. Under
   `design@knowledge-architect@changelog-entries`, `design@knowledge-architect@entry-owning-component`
   and `design@knowledge-architect@versioning-policy`, that change owes no entry, since no consumer
   meets an item of the history crate. This slice names no changelog entry but the Migration entry
   of `knowledge-architect-agent-skills`; the new commands owe one in `cli`, and a new public item of
   `git`, of `check` or of `cli` owes one only where a consumer meets it: in `cli` where it is
   reachable at `knowledge_architect::…`, in `testing` where `check`'s module `run` gains it.
7. **A manifest below the repository's top level.** `cli` hands the history crate the work tree's
   top level, `work_tree_top` of `path@cli@src/cli/mod.rs`, and a manifest counts for `history`
   where its root lies at or below that top level, `history_without_manifest` of the same file. The
   hook is `regenerate(&self, root: &Path, tree: ObjectId)` and `is_generated(path)`, over the
   repository's whole tree, while `check`'s generated files are named from the project's root.
   Neither document says what `root` is, the top level or the manifest's root, nor how the paths,
   and the subtree at the project's directory, map between the two where the project sits below
   the top level.
8. **The undo of a tree-changing rewrite.** `undo` of `path@history@src/backup.rs` prints
   `git update-ref <branch> <old> <new>`, each word quoted for a POSIX shell, and
   `design@history@reword-admitted-with-a-dirty-tree` argues that shape for `reword` alone, "never
   `git reset --hard`, which would destroy the dirty tree it admits". After `move-commits` or
   `squash-scattered`, `update_worktree` leaves the index and the working tree at the new tip, so
   moving the ref back alone leaves them there, and `git status` shows the whole difference. The
   milestone's illustration still prints `undo: git update-ref refs/heads/feature <old> <new>` for
   `move-commits`, and its row of "Outcome to exit code" for a failed working-tree update promises
   "naming the backup ref and the undo command". Neither document decides that command for a
   rewrite that changes trees.
9. **The check of a plain reorder or gather.** The decided design gives the fold's check, C7, and
   the check of the mode onto a new base, C8. For `move-commits` of named commits after a
   destination, and for `squash-scattered` without `--fixups`, the one statement is the
   illustration's "tree at HEAD unchanged; messages and authors kept", and C4, the patch-id, the
   one claim on a reorder. No decided condition says what the verification before the move must
   find.
10. **`squash-scattered` without `--fixups`.** New names gives it one line, "gather named commits
    into one", and step 5 leaves its arguments to the audit; where the gathered commit sits and how
    its message is composed are unstated. The audit may put them to the owner, as D5 and D6 were.
11. **`--onto <base>` against the base.** Names define the base as "the revision whose merge base
    with HEAD starts the range: the command's argument, or the manifest's key"; New names gives
    "`--onto <base>`: the whole range onto a new base"; C8 says "the base of the new range is the
    new base". It reads two ways: `--onto` takes a revision of its own, distinct from `--base`, or
    it re-uses the base.
12. **The totality of the `--fixups` table.** The table is said total over the subjects of the
    range's commits, and holds no row for a subject that matches several commits of the range, a
    target that comes after its fixup, or a target named by its id, `fixup! <id>`. The sentence that
    git's convention, read at the audit, wins does not make the table total: those rows are owed.
13. **C4 against the hook and the fold's targets.** C4 says "Each replayed commit's patch-id equals
    its original's where no conflict arose". Every tree-changing rewrite runs the hook on each new
    commit's tree, and a regeneration can change a generated file of a commit whose merge had no
    conflict, which changes its patch-id; and a folded target's patch-id changes by design. Neither
    says whether C4 compares before or after the hook, nor whether it covers a fold's targets.
14. **The blank line of an `amend!` message.** The mapping row says "T takes the message after its
    first line, byte for byte", and C7 says "an `amend!` message is taken byte for byte, lines
    opening with `#` included". Neither says whether the blank line that follows the
    `amend! <subject>` line is part of "after its first line".

## Fails alone on

- A merge-tree conflict, or a tree, that a scripted rebase of the same todo does not give.
- A rewritten branch whose generated files fail `klarch commits`.

## Premises that expire

- **The installed text's fold sentences** still name the fold by hand until this slice's step 6.
  Guard: this slice's claim C10.
- **Slice 3's rewrites change trees**, so they run the hook this slice lands; a change of the hook's
  shape here is read again at slice 3's design audit.

## What the work is

**What exists today, at the sites only this slice touches:**

- **The generated files of a tree**: one list, `generated_list` in `path@check@src/commands/mod.rs`,
  private, per `design@model@one-list-of-generated-files`; the tree read from git objects is
  assembled by `read_tree` and `commit_tree` of `path@check@src/commands/history.rs`, both private.
  Each of the two files is past one Read, the size signal slice 2's step 1 weighs: a Read of
  `path@check@src/commands/mod.rs` with no range returned its lines 1 to 1317 of 1562, at 25194
  tokens over the cap of 25000, taken at the plan re-review over the file as the main branch held
  it at 35aa4282, the commit that repairs that review; step 1 holds the same kind of measurement of
  `path@check@src/commands/history.rs`, from the two issues of `check` that the commit repairing
  the plan review closed into it. A Read with no range takes the measurement again. Slice 2 splits
  the part of the two files the hook writes into, as its step 1 says.
- **The history tasks today**: this repository's root `CLAUDE.md`, `instructions@git-workflow`
  point 2, runs the reword by `cargo klarch history reword`, admitted while uncommitted changes
  exist, and the fold by `GIT_SEQUENCE_EDITOR=true git rebase -i --autosquash --keep-base origin/main`,
  with hand checks, and bars every other history operation while uncommitted changes exist. The
  installed text asks for a history edit in these sentences of `path@agent-skills@content/`:
  - the primer, `primer@branch-commits`: a repair folded "by a history edit with no uncommitted
    work in the tree";
  - the project-audit skill, `path@agent-skills@content/skills/project-audit/SKILL.md`, twice: the
    session "folds the repairs into the pass's commit, with no uncommitted work in the tree";
  - the design skill, `path@agent-skills@content/skills/design/SKILL.md`: the work's branch is
    "rebased onto" a plan document's branch.

  The setup skill, `path@agent-skills@content/skills/setup/SKILL.md`, lists among the asks that a
  project's machines run `git` 2.36 or newer, "a means of this ask, which a version of
  knowledge-architect may raise, its changelog saying so". No command of the history crate folds,
  moves or gathers commits, or changes a tree.

## What is already decided

The milestone's "What is already decided" holds the decisions the work rests on. This slice
reverses no recorded decision; its harvest rewrites the floor of `merge_tree` into
`design@knowledge-architect@git-crate`, the row of the table below. The heads the slice's work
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

The heads slice 1's harvest wrote whose members are slice 1's commands or `git`'s `reword` alone,
which this slice's commands or `git`'s `replay` and `fold` join, each gaining a member its argument
covers, found by a reading of `register@history@design`, `register@git@design` and the head split
out at slice 1's harvest:

- `design@git@commits-rewritten-from-the-raw-object`: it names a reword's message as the one change
  beside `tree` and `parent`; the replay writes each commit through `CommitObject::rewritten` with
  a new parent and a new tree, and the fold gives a target the message an `amend!` or a `squash!`
  commit gives it.
- `design@git@a-rewritten-commit-drops-its-signature`: `reword` is the one rewrite it names that
  answers `Rewritten`; `Replay::finish` answers it too, for the replay and the fold.
- `design@git@stored-objects-read-whatever-replace-refs-and-grafts-say`: `reword` is the rewrite it
  names that checks again that each commit it replays has the previous one as its one stored
  parent; the replay and the fold read each commit's stored parents the same way.
- `design@git@writes-turn-automatic-gc-off`: the invocations it measures are `hash-object`,
  `mktree` and `update-ref`; `merge-tree --write-tree`, which writes trees, and `read-tree -u -m`,
  which updates the index and the working tree, join the writing invocations, as the milestone's
  decided design of the write side names the working-tree update among them, and its measurement
  is taken again for the two.
- `design@history@taken-in-history-tasks`: it names the commands built, `reword`,
  `list-large-paths` and `backups`; it gains `move-commits` and `squash-scattered`.
- `design@history@a-rewrite-refuses-a-merge-read-from-the-stored-parents`: its check is
  `reword_refusals` of `git`, which the plan run and `git`'s `reword` make; the replay and the fold
  make the same refusal over the stored parents, through `reword_refusals` or a function step 2
  names beside it.
- `design@history@a-revision-is-resolved-once`: the commits it has `commit_of` resolve are those
  named to `reword`; it gains those named to `move-commits` and `squash-scattered`.
- `design@history@report-before-apply`: it states that a plan run of `reword` writes no object; a
  plan run of a tree-changing command writes the objects `merge-tree` and `mktree` compute, which
  no ref reaches, as the milestone's decided design of the plan says, a statement the head does not
  hold while no tree-changing command is built.
- `design@knowledge-architect@history-edited-only-with-a-clean-tree`: its rule covers every history
  edit that checks out trees; every rewriting command but `reword` checks trees out and refuses a
  dirty tree, untracked files included, as the milestone's decided design of the clean tree says,
  a statement no head holds while no tree-changing command is built, since
  `design@history@reword-admitted-with-a-dirty-tree` states `reword`'s case alone.

**The decisions the work rewrites**, each with the texts its rewrite repairs. Each is a rewrite
that follows from a thread the discussion closed or from the reworded goal, none a reversal of a
decision's ground. The texts are those `cargo klarch show <head>` lists as referencing it whose
wording the rewrite makes partial or false, and those a grep of its changed wording returns
(`grep -rn "but \`init\`"`, `"the one exception"`, `"only with a clean tree"`,
`"Three other crates print"`, `"Its one exception"`, `"2.36 or newer"`, over the tree but the
plans directory); every other site `show` lists cites the head for what the
rewrite leaves true, and the harvest that rewrites the head reads each again.

| decision | what changes, and from which thread | the texts repaired, and where |
| --- | --- | --- |
| `design@knowledge-architect@git-crate` | `history` joins the dependents; the write side joins the operations a tool needs that the checker does not, beside the worktree operations; the history rewriter is no longer unbuilt, so its pointer to `milestone@plans@history-commands`, which replaced the closed history issue's, goes; its weighing of the signals against a split gains why its dependents are not "many new dependencies": a crate that asks git adds one dependency, where the rival, the checker's module made public, would give each such crate a dependency on `check` with the checker's own dependencies, as the design-record auditor drafted at the plan review; and its argument that "the environment and the version floor every question needs are decided once, not by each tool that asks git" gains the floor of `merge_tree`: `git` reads git's version and its `merge_tree` refuses below 2.40 with a typed error, while every other question keeps the floor of 2.36 (`argument@history-commands@arg-61`, slice 2) | Slice 2's harvest, owed: the floor of `merge_tree` in the head, and the floor of 2.40 in "What it needs and guarantees" of `path@git@README.md`, in the crate documentation of `path@git@src/lib.rs`, which states the floor of each function that needs more than git itself, and in the opening of `path@cli@README.md`, which states "what the tool needs of git, 2.36 or newer" |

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
  `GIT_SEQUENCE_EDITOR=true git rebase -i --autosquash --keep-base origin/main` lacks four things the reply to transcript 1, L556 showed: the harness
  refuses it in places; it checks nothing, and git before 2.44 folds nothing and exits 0 without
  `-i`; a conflict leaves a stopped rebase, with hooks run; an `amend!` or `squash!` message passes
  the editor's cleanup, which deletes lines opening with `#`. The owner took it in transcript 1, L600 on those
  four. The owner confirmed the rebase mode at the transcript review, recorded in the commit "[plans]
  Repair of the transcript review of the history milestone: D4 ruled everywhere, the rebase mode of
  `move-commits` confirmed by the owner, the fallback (a′) given a home after the milestone, and
  the reading of the scope goal named beside the replay with no hook", and expects it to be rarely useful (`argument@history-commands@arg-81`). Two
  of them are claims on git's behaviour the session read and did not run: that git before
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

### The installed text, and this repository's root, name the commands where they ask for a history edit today

From `thread@history-commands@installed-text-names-history`. Conditions:

- Slice 2 changes, for the fold and the rebase: `primer@branch-commits`, "by a history edit with no
  uncommitted work in the tree"; the project-audit skill's two sentences that fold the repairs into
  the pass's commit, and the design skill's sentence that rebases a work's branch onto a plan
  document's, each judged there; this root's point 2 fold procedure, and the rebase of point 3,
  whose procedure for a conflict in a generated file stays for a hand rebase; and the setup skill's
  ask of git, raised to 2.40, with its Migration entry.
- No new skill; each text is written under `skill@knowledge-architect-agent-configuration` when it
  lands, edited in its source as `path@agent-skills@CLAUDE.md` says under "Editing an installed
  skill or agent", and the installed text names the command as `{{command}} history <subcommand>`.
- The changed sentences, over a new branch-work skill. Defeating fact: that skill does not exist
  (`issue@knowledge-architect@the-workflow-has-no-skill-for-branch-work-or-releasing`), and the
  sentences that ask for a history edit today are where a session meets the task.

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
- A new branch-work skill now: lost to `thread@history-commands@installed-text-names-history`.

## Acceptance criteria

`acceptance@history-commands@loop-matches-rebase` and
`acceptance@history-commands@reorder-passes-commits` are judged at this slice; they live in the
milestone's `README.md`, since its premortem cites them.

## Harvest

At the slice's landing, under `skill@knowledge-architect-decision-recording`:

| what | thread | home | mapping |
| --- | --- | --- | --- |
| the merge replay, the working tree brought to the new tip, the history commands' floor of 2.40 and the git ask raised to it | `thread@history-commands@replay-mechanism` | a head in the history crate's design home; heads on the replay, the working-tree update and the floor of `merge_tree` in `register@git@design`; the scripted `git rebase -i`, `git replay`, the history crate composing the replay from primitives and the ask kept at 2.36 judged for the rejected homes | `#replay-mechanism → <slugs>` |
| the hook, a trait of the history crate, the replay returning each commit's tree to it, and the regeneration of a conflict confined to generated files | `thread@history-commands@generated-files-at-replay` | a head in the history crate's design home, and the replay's step API in `register@git@design`; leaving it out, a `klarch index` from PATH, a separate fixing command, `--exec <command>` and a callback type of `git` judged for the rejected homes; the command that resolves a stopped `git rebase` or cherry-pick whose only conflicts are in generated files, which the owner declined in transcript 1, L993, judged for a head of absence in the history crate's design home | `#generated-files-at-replay → <slug>` |
| `check` publishes the generated files of a tree, `cli` holds the adapter | `thread@history-commands@tree-fixer-home` | a head in `register@check@design`, and the adapter's place in `register@cli@design` or cited from it; `check` implementing the trait judged for `register@check@rejected` | `#tree-fixer-home → <slug>` |
| the fold and the rebase as modes, the fold a function of `git` | `thread@history-commands@fold-shape` | a head in the history crate's design home, and the fold's in `register@git@design`; a separate `fold` command judged for its rejected home | `#fold-shape → <slug>` |
| the installed sentences on the fold and the rebase | `thread@history-commands@installed-text-names-history` | the installed text itself, by step 6 | none |
| the hook among the writers that refuse, and its `Purpose` | `thread@history-commands@generated-files-at-replay` | `design@model@assembled-file-not-overwritten` and `design@check@an-extension-reads-a-snapshot`, each gaining the hook | unchanged slugs |
| `update_worktree` refusing `GIT_INDEX_FILE` | `thread@history-commands@replay-mechanism` | `design@git@index-file-variable-kept`, gaining `update_worktree` among the members of its rule, the history commands being named there by slice 1's harvest; the crate documentation of `path@git@src/lib.rs` and "What it needs and guarantees" of `path@git@README.md`, which name the worktree operations as those that refuse it, gaining `update_worktree` | unchanged slug |
| the floor of `merge_tree` decided in `git` | `thread@history-commands@replay-mechanism` | `design@knowledge-architect@git-crate`, per the table of "What is already decided" | unchanged slug |
| the replay and the fold written from the raw object, answering `Rewritten`, reading the stored parents, their writing invocations with automatic gc off | `thread@history-commands@git-write-side`, `thread@history-commands@replay-mechanism` | `design@git@commits-rewritten-from-the-raw-object`, `design@git@a-rewritten-commit-drops-its-signature` and `design@git@stored-objects-read-whatever-replace-refs-and-grafts-say`, each gaining `replay` and `fold`; `design@git@writes-turn-automatic-gc-off`, gaining `merge-tree --write-tree` and `read-tree -u -m` among its writing invocations, with its measurement taken again for them | unchanged slugs |
| `move-commits` and `squash-scattered` among the commands, refusing a merge read from the stored parents, the commits they name resolved by `commit_of` | `thread@history-commands@taken-in-history-tasks` | `design@history@taken-in-history-tasks`, `design@history@a-rewrite-refuses-a-merge-read-from-the-stored-parents` and `design@history@a-revision-is-resolved-once`, each gaining the two commands; their outcomes in the table "Exit codes" of `path@cli@README.md` | unchanged slugs |
| a plan run of a tree-changing command writes the objects `merge-tree` and `mktree` compute, which no ref reaches | `thread@history-commands@report-before-apply` | `design@history@report-before-apply` | unchanged slug |
| every rewriting command but `reword` checks trees out and refuses a dirty tree, untracked files included, read by `worktree_clean` | `thread@history-commands@reword-with-dirty-tree` | `design@knowledge-architect@history-edited-only-with-a-clean-tree`, naming `move-commits` and `squash-scattered` among the history edits that check out trees; the check by `worktree_clean`, with `--no-optional-locks`, in the history crate's head on the merge replay | unchanged slug |
| a commit the rewrite would empty, reported by the plan run, `--apply` refusing while one exists, C14 | `thread@history-commands@taken-in-history-tasks`, `argument@history-commands@arg-55`, `argument@history-commands@arg-69` | a head in the history crate's design home, citing `design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file`, since `squash-scattered --fixups` is the first command that can produce one; writing the empty commit and leaving it to the merge to drop judged for `register@history@rejected`; slice 3's `prune-dead-paths` and `split-by-path` join the head at its harvest | `#taken-in-history-tasks → <slug>` |
| P3 and P6 for this slice | | claims C4 and C9, reported in the harvest commit | none |
| `acceptance@history-commands@loop-matches-rebase`, `acceptance@history-commands@reorder-passes-commits` | | reported in the harvest commit, fired or not, with the evidence | none |
| the inventory of tcfd, rule 3 | `thread@history-commands@port-reference` | the harvest commit's message | none |
