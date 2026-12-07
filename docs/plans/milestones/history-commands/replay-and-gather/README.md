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
   `path@check@src/commands/history.rs`, which keeps the judging of commit messages; the commands
   that consume that snapshot and judge no message, `check_staged`, `index_staged` and
   `staged_generated`, go with it, since `staged_generated` runs the same steps over a commit's tree
   that the hook's function runs; and `generated_list` out of
   `path@check@src/commands/mod.rs`, with `EXTENSION_REPAIR` reached from where it stays, since
   other runs of that file use it too. Each moving commit builds and passes the gates before it is
   pushed, per `design@agent-skills@move-lands-in-move-only-commits`; the prose of the tree is then
   searched for the old paths of each moved item, matching across a line break, and each site
   re-pointed. The size signal holds over both files: a Read with no range is refused for each, and
   step 1's commit states the figures a Read takes again. `issue@check@commands-mod-rs-is-past-one-read`
   closes in that commit, by the split, or by its argued decision that a further split of
   `path@check@src/commands/mod.rs` does not pay, weighing the size signal and the parts that change
   apart, the refusal of a checker at another version and the runs, against the signals against a
   split.
2. **The heads the slice touches, brought to the rules on design heads**, per
   `skill@knowledge-architect-planning@cutting-steps-and-slices`, before the step that writes into
   each, every edit a relocation, a retitle or a correction a source answers, adding no argument:
   - `design@model@one-list-of-generated-files` retitled to the rule, every writer and the
     `generated` check taking the generated files from one list, and moved to
     `register@check@design`, subject "Generated files and fixes", since every reader of the list is
     `check`'s and `model`'s `file_register_indexes` is one part it composes, per point 4 of
     `skill@knowledge-architect-decision-recording@owning-component`;
   - `design@git@git-floor-for-commit-trees` corrected to git 2.38, the version whose release notes,
     `RelNotes/2.38.0.adoc` lines 48 and 49, say that `cat-file --batch` learned NUL-terminated
     input, the source cited in the head; every text that states the library's floor or the
     checker's as 2.36 is corrected in step 7, beside the 2.40 of the merge replay;
   - `design@check@an-extension-reads-a-snapshot` split, its paragraph on the batch reader a head
     of its own, and retitled to the rule over every tree read from git objects;
   - `design@git@a-rewritten-commit-drops-its-signature` split, the report of each dropped
     signature a head of its own;
   - `design@history@taken-in-history-tasks` split, the commands as generic tools that shape no
     branch a head of its own; its sentence that the command lines are adapted, never copied, which
     carries no argument, moved to a comment in `path@cli@src/cli/history.rs`; and the section
     "The commands" of `register@history@design` split by subject, the heads of every rewrite apart
     from those of one command;
   - `design@history@a-revision-is-resolved-once` citing `principle@exit-code-ladder` for its
     exit 2;
   - `design@check@phases-gate-the-report` split, "A writer refuses over an incomplete model" a head
     of its own, each site that cites the head for that rule re-pointed, per
     `issue@check@core-heads-bundle-decisions-with-many-citing-sites`, since the harvest names the
     hook among the writers that refuse.

   A created head whose rival no record argues, the head split out of
   `design@check@an-extension-reads-a-snapshot` and the one split out of
   `design@git@a-rewritten-commit-drops-its-signature`, is written with the argument its text
   holds, and an issue of kind `design` records the argument it lacks. Each head a split, a move or
   a retitle creates is judged alone by `agent@knowledge-architect-design-record-auditor`, briefed
   to check, before the step's commit.
3. **`merge_tree`, `replay` and `fold` in `git`'s module of the rewrites, `update_worktree` in its
   module of the worktree operations, and `version` and `worktree_clean` in its module of the
   questions about a repository**, each by its domain, per `design@git@operations-in-modules-by-domain`
   (`argument@history-commands@arg-80`), and per `thread@history-commands@git-write-side` and
   `thread@history-commands@replay-mechanism`:
   - `merge_tree`, `git merge-tree --write-tree --merge-base`, answering a tree or the conflicted
     paths, refusing below 2.40 with `MergeTreeError::GitTooOld`; the private `replay` of
     `path@git@src/rewrite.rs`, which `reword` uses, is renamed so that the public `replay` takes
     the name;
   - `replay` and `fold`, each one function answering the same step API
     (`argument@history-commands@arg-75`): per commit, the merged tree or the conflicted paths, the
     commit written with the tree its caller gives; `git` defines no callback type, per the
     milestone's decided design for the hook. Each target of `fold` takes the final message its
     caller gives with the fold, since the history crate chooses the messages;
   - `update_worktree`, `read-tree -u -m <old> <new>`, which brings the index and the working tree
     to the new tip once the branch has moved, in `path@git@src/worktree.rs` beside the worktree
     operations whose refusal of `GIT_INDEX_FILE` it shares, before it runs anything, per
     `design@git@index-file-variable-kept`; so no function of the write side reads or writes an
     index, and `design@git@trees-written-without-an-index` holds as it stands;
   - `worktree_clean`, `git --no-optional-locks status --porcelain -z`, untracked files included,
     which refuses `GIT_INDEX_FILE` as `tracked_differs_from_head` does, since it belongs to no
     commit, per `design@git@index-file-variable-kept`;
   - `version`, `git --version` parsed into a `GitVersion`, the parse a function of its own.
4. **The shared procedure of every rewrite, moved alone** out of `path@history@src/reword.rs` into
   a module of the history crate that `reword`, `move-commits` and `squash-scattered` share: the
   commits of the range read from their raw objects, the notes, the subject line, the refusal of a
   HEAD on no branch, and the report of the backup ref and the undo command, per
   `design@agent-skills@move-lands-in-move-only-commits`.
5. **The merge replay** in the history crate: the choice of the commits and their order, the
   refusal of a dirty tree, untracked files included, read by `worktree_clean`, naming each path,
   the refusal of `GIT_INDEX_FILE` set being slice 1's, at the entry every command shares; the
   decision of which conflicts the hook resolves, the verification, the report of `merge_tree`'s
   refusal below 2.40, exit 2, and the working tree brought to the new tip after the move, the loop
   of the milestone's decided design.
6. **The hook, `move-commits` and `squash-scattered`**:
   - the trait in the history crate, and the entry `run` taking it as a parameter; the function
     `check` publishes, the generated files of a commit's tree read from git objects, with the
     binary's extensions prepared with `Purpose::Index`, over the moved `generated_list` and tree
     assembly, refusing as every writer of the assembled changelog does, per
     `design@model@assembled-file-not-overwritten`, and over an incomplete model as every writer
     does; the adapter in `cli`, built at the dispatch where a manifest is found, per
     `thread@history-commands@generated-files-at-replay` and
     `thread@history-commands@tree-fixer-home`;
   - `move-commits`, with its mode that moves the whole range onto a new base, and
     `squash-scattered`, with `--fixups`, per `thread@history-commands@fold-shape`, their command
     lines as "The command lines" below states them.
7. **The installed text for the fold and the rebase**, per
   `thread@history-commands@installed-text-names-history`: `primer@branch-commits` in
   `path@agent-skills@content/PRIMER.md`, and this root's `instructions@git-workflow` point 2, its
   fold procedure, and point 3, whose rebase onto a moved main names the command and whose procedure
   for a conflict in a generated file stays for a hand rebase; the project-audit skill's two
   sentences that fold the repairs into the pass's commit, and the design skill's sentence that
   rebases a work's branch onto a plan document's, each judged. The text names each command, its
   plan run and its `--apply`, and acts on the exit code, never on a printed line, so the output
   stays internal, per `design@history@history-prints-text-alone`. The setup skill's ask of git in
   `path@agent-skills@content/skills/setup/SKILL.md` is raised to 2.40, with a Migration entry in
   the changelog of `knowledge-architect-agent-skills`, per
   `design@agent-skills@asks-stated-in-installed-text` and
   `design@knowledge-architect@ask-read-at-adoption-and-at-its-pin-move`, and the list of
   `principle@ask-by-reliance` that names the git ask brought to it. The opening of
   `path@cli@README.md`, which states "what the tool needs of git, 2.36 or newer", the requirement
   of `path@check@README.md`, "It needs `git` 2.36 or newer on the path", the line of
   `path@history@README.md` that asks "`git` 2.36 or newer", "What it needs and guarantees" of
   `path@git@README.md`, and the crate documentation of `path@git@src/lib.rs`, which states the
   floor of each function that needs more than git itself, each state 2.38 for the checker and the
   2.40 of the merge replay in the same step, as does every other text a search of "2.36" over the
   tree but the plans directory returns. Each is written under
   `skill@knowledge-architect-agent-configuration`, the installed source edited as
   `path@agent-skills@CLAUDE.md` says under "Editing an installed skill or agent"; then
   `cargo klarch install-agent-skills`.
8. **The harvest**, per the row below.

## Claims

Each with the test that could refute it; each test is shown to fail against a wrong implementation
by `cargo x mutate`, the mutation named in the commit.

- **C1. The split moves and changes nothing**: every test of `check` passes unchanged, and the
  public set of `check` is unchanged.
- **C2. `merge_tree` answers the tree `git merge-tree` writes, or the conflicted paths; below git
  2.40 it answers its typed refusal, and a command that runs it exits 2, naming the floor.** The
  machine runs one git, so the version reaches the tests two ways: a unit test of `parse_version`,
  which reads the line `git --version` prints, over a version below, at and above 2.40 and a line
  it cannot read; and a test of `move-commits --apply`, in a test binary of its own since it sets
  `PATH` for its process, with a `git` first on `PATH` that answers `git --version` with
  `git version 2.39.5` and runs the real git for every other call, as
  `path@history@tests/index_file.rs` puts a logging `git` first. Mutation: compare against 2.39 in
  `merge_tree`'s refusal; the observable: the command exits 0 and moves the ref.
- **C3. A run that meets a conflict on a path the hook does not regenerate moves no ref, writes
  nothing to the working tree, and names the commit and the paths**; exit 1 in the plan run.
- **C4 (P3). Each replayed commit's patch-id equals its original's where no conflict arose**,
  computed by `git patch-id --stable` over the diff of each commit restricted to the paths the hook
  does not regenerate, after the hook ran; a fold's targets are outside it, since their change grows
  by design, and C7 checks them. Mutation: replay a commit onto the wrong parent.
- **C5. A conflict confined to generated files is resolved by the regeneration**, and the run goes on.
- **C6. With no manifest, the replay runs with no hook**, and a conflict in what would be a
  generated file stops the run. It rests on the owner's reading of `goal@serves-one-kind-of-project`:
  outside a target project the behaviour is the same, with what needs a target project left out, and
  a behaviour of its own stays excluded.
- **C7. `squash-scattered --fixups` folds each `fixup!`, `amend!` and `squash!` commit of the range
  into its target**: the tree at HEAD is unchanged, the branch holds exactly the folded commits
  fewer, and every commit that is no target keeps its tree and message; each target takes the
  message the mapping table of `--fixups` gives, byte for byte, lines opening with `#` included.
  Each row of that table is a test case.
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
  plan run, and `--apply` then moves no ref; the refusal names each path `worktree_clean` reads,
  which runs under the per-user ignore file `cargo klarch worktree` pins, per
  `design@worktree-pool@clean-under-the-pin`, so a refusal names the untracked paths and the
  ignore rule that would cover them, as a take that refuses a dirty slot does.
- **C13. A plan run moves no ref**: every ref, read by `git for-each-ref` before and after, is
  unchanged; the objects it wrote are reached by no ref.
- **C14. A commit the rewrite would empty** is reported by the plan run, and `--apply` refuses,
  naming it: for `squash-scattered --fixups`, a target whose fixup undoes its change; for
  `move-commits` onto a new base, a commit whose change the new base already holds, which tcfd's
  replay stops on too.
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
- **C17. The verification before the move refuses a replay that departs from its plan**, exit 1,
  no ref moved, naming the check that failed: the tree at HEAD unchanged, but for `move-commits`
  onto a new base, which C8 checks instead; the count of commits as planned; each commit that is no
  fold target keeping its message and its author, name, email and date, byte for byte; and C4's
  patch-ids. Mutation: write one moved commit with its committer as author.
- **C18. The report of a tree-changing rewrite prints its undo as two commands**,
  `git update-ref <branch> <old> <new>`, `undo` of `path@history@src/backup.rs` as it stands, which
  moves the branch back only while it still holds the new tip, then `git read-tree -u -m <new> <old>`, which brings the index and the working tree back
  only while they hold the new tip's tree; running both after `--apply` restores the old tip, its
  index and its working tree, `git status --porcelain=v2` printing nothing. Mutation: drop the
  second command; the observable: `git status` lists the whole difference.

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

- **The installed text's fold sentences** still name the fold by hand until this slice's step 7.
  Guard: this slice's claim C10.
- **Slice 3's rewrites change trees**, so they run the hook this slice lands; a change of the hook's
  shape here is read again at slice 3's design audit.

## What the work is

**What exists today, at the sites only this slice touches:**

- **The generated files of a tree**: one list, `generated_list` in `path@check@src/commands/mod.rs`,
  private, per `design@model@one-list-of-generated-files`; the tree read from git objects is
  assembled by `read_tree` and `commit_tree` of `path@check@src/commands/history.rs`, both private.
  Each of the two files is past one Read, the size signal slice 2's step 1 weighs, with the
  measurement of each. A Read with no range takes the measurement again. Slice 2 splits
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

The fit lines of the slice's first design audit are
[its search](search/design-audit-1.txt). The milestone's "What is already decided" holds the decisions the work rests on. This slice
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
  (`argument@history-commands@arg-68`, `argument@history-commands@arg-72`); `worktree_clean`
  joins `tracked_differs_from_head` among the questions that refuse it, since it belongs to no
  commit.
- `design@check@phases-gate-the-report`: its paragraph "A writer refuses over an incomplete model",
  whose writers are `index`, `new-component`, an extension's writing command and `check --fix`,
  gains the hook; step 2 splits that paragraph into a head of its own first, per
  `issue@check@core-heads-bundle-decisions-with-many-citing-sites`.
- `design@worktree-pool@clean-under-the-pin`: `worktree_clean` runs under the per-user ignore file
  the pool pins, so a history command's refusal of a dirty tree reads untracked files as a take
  does.
- `principle@a-tool-s-writes-lose-nothing-the-project-wrote`: the replay overwrites the index and the working tree;
  the head of the merge replay argues the departure, citing the principle: every byte it overwrites
  is held by the old tip, which the backup ref reaches, and the clean tree it requires leaves
  nothing uncommitted.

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
  make the same refusal over the stored parents, through `reword_refusals` or a function step 3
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
| `design@knowledge-architect@git-crate` | its argument that "the environment and the version floor every question needs are decided once, not by each tool that asks git" gains the floor of `merge_tree`: `git` reads git's version and its `merge_tree` refuses below 2.40 with a typed error, while every other question keeps the floor of 2.38, which step 2 corrects from 2.36 (`argument@history-commands@arg-61`, slice 2) | Slice 2's harvest, owed: the floor of `merge_tree` in the head, and the floor of 2.40 in "What it needs and guarantees" of `path@git@README.md`, in the crate documentation of `path@git@src/lib.rs`, which states the floor of each function that needs more than git itself, and in the opening of `path@cli@README.md`, which states "what the tool needs of git, 2.36 or newer", each now stating 2.38, by step 7 |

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

### What the design audit settled

Each line a question the plan left open, its answer and its ground; the names are in the
milestone's "New names, in one place".

- **The version.** `GitVersion { major, minor, patch }`, deriving `Ord`, in `git`'s module of the
  questions about a repository; `parse_version(line: &str) -> Option<GitVersion>`, `pub(crate)`
  there, which `version(root)` calls; `merge_tree` calls `version` and refuses below 2.40 with
  `MergeTreeError::GitTooOld(GitVersion)`. The instrument at the command level is a `git` first on
  `PATH`, per C2, since `Invocation` runs `git` by name.
- **The fold's input.** `fold(root, onto, commits, folds: &[Fold])`, `Fold { target, fixups,
  message }`: `fixups` the folded commits in range order, `message` the target's final message,
  bytes, which the history crate computes by the mapping table of `--fixups`, per the milestone's
  decided design of the write side, "The history crate chooses which commits, in which order, with
  which messages". At the target's position, the target's change, then each fixup's change in
  order, each a `merge-tree` of its own; `Replay::write(tree)` keeps a tree alone. A gather without
  `--fixups` is a `fold` too, its anchor the target.
- **The function `check` publishes.** `generated_files_of_commit(root: &Path, commit: &ObjectId,
  extensions: &[Box<dyn Extension>]) -> Result<Vec<(PathBuf, Vec<u8>)>, String>`, beside
  `staged_generated` where step 1 moves it, over the moved `generated_list` and the tree assembly
  it shares. The history crate writes each merged tree as a provisional commit before it calls the
  hook, so the extensions read `Revision::Commit` as they do today and
  `design@check@an-extension-reads-a-snapshot` holds as it stands; no tree variant of `Source` is
  added.
- **How the hook reaches the history crate.** `run(top, command, configured_base, hook:
  Option<&dyn TreeFixer>)`: a parameter, since `run` is internal and its one caller is `cli`, which
  passes `None` where no manifest is found. It owes no changelog entry, the history crate being
  internal.
- **A manifest below the top level.** The hook speaks repository paths, from the top level, since
  the history crate reads trees from there; the adapter in `cli` holds the project's prefix, maps a
  path in and out, and answers `is_generated` false outside it.
- **The undo of a tree-changing rewrite.** Two commands, per C18: the compare-and-swap of the ref,
  `design@git@ref-writes-never-overwrite-another-writer`, then `git read-tree -u -m <new> <old>`,
  which refuses where the tree no longer holds the new tip's. tcfd prints `git reset --hard <old>`,
  which loses both guards. The milestone's illustration and its row of "Outcome to exit code" name
  the two lines.
- **The verification before the move**, per C17.
- **`squash-scattered` without `--fixups`**: `thread@history-commands@gather-placement-and-message`,
  below.
- **`--onto <rev>`** takes a revision of its own: the range stays `merge-base(base, HEAD)..HEAD`,
  each of its commits replayed onto `--onto`; it excludes named commits and `--after`. tcfd has no
  such option; the mode is the owner's confirmed one, `argument@history-commands@arg-81`.
- **The `--fixups` table** is made total by git's convention, measured on git 2.53 with
  `GIT_EDITOR=true` per C9, its rows in the mapping table.
- **C4** is taken after the hook, over the paths it does not regenerate, the fold's targets left to
  C7.
- **The blank line after `amend! <subject>`** is no part of the target's new message, as git drops
  it, measured per C9.
- **The git floor.** `design@git@git-floor-for-commit-trees` states 2.36, and the release notes of
  2.38.0, lines 48 and 49, say `cat-file --batch` learned NUL-terminated input, `-z`, in 2.38,
  which `path@git@src/snapshot.rs` runs; step 2 corrects the head, and step 7 every text that states
  2.36. That the fold argument "git before 2.44 folds nothing and exits 0 without `-i`" rests on the
  release notes of 2.44.0, line 16, read and not run, since the machine runs git 2.53; the claim
  that the editor's cleanup deletes the `#` lines holds for `squash!` and not for `amend!`, whose
  message git keeps whole, measured per C9: the fold still takes three of its four points whole,
  and the fourth for `squash!`.

### `squash-scattered` gathers at an anchor, its message the named messages oldest first

From `thread@history-commands@gather-placement-and-message`, D7. Conditions:

- `--anchor oldest|newest|<commit>`, `oldest` by default, the anchor one of the named commits: the
  gathered commit sits where the anchor sat, a `fold` whose target is the anchor.
- Its message: the named commits' messages, oldest first, joined by one blank line, byte for byte;
  `--message-file <file>` gives it instead; `--keep-anchor-message` keeps the anchor's, tcfd's
  `--fixup` renamed, since `--fixups` names the fold; no `-m`, as for `reword`.
- No trailer block: the messages are kept byte for byte, as every rewrite of the crate keeps them.
  tcfd's `--confined-to`, `--allow-detached-notes` and `--allow-other-refs` are dropped, as for
  `reword`, `issue@history@the-dropped-options-of-reword-wait-for-triage`.
- Nearest rival: `newest` by default; no goal ranks it, the session's ranking, approved.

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
| `amend! <subject of T>` | folds its tree change into T; T takes the message after its first line and the blank line that follows it, byte for byte, lines opening with `#` kept |
| `squash! <subject of T>` | folds its tree change into T; T's message, a blank line, then its message after its first line and the blank line that follows it, byte for byte; git's cleanup deletes the lines opening with `#`, which this command keeps |
| `fixup! fixup! <subject of T>`, any nesting of the three | as the outermost prefix, into T |
| `fixup! <id>`, a commit id or its prefix | into the commit it names, where the range holds it |
| a subject that matches no subject whole but is the prefix of one | into the first commit, in range order, whose subject it begins |
| a subject that matches several commits of the range | into the first of them in range order, before the fixup |
| any of the three whose only match comes after it in range order | refused in the plan, naming both commits; git leaves both unfolded |
| any of the three whose target matches no commit of the range | refused in the plan, naming the commit |
| any other subject | unchanged |

Each row but the refusals is git's autosquash convention, measured on git 2.53 per C9; the
refusals are this command's, where git leaves a commit unfolded without a word.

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
| the installed sentences on the fold and the rebase | `thread@history-commands@installed-text-names-history` | the installed text itself, by step 7 | none |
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
