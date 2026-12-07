# The history commands: `klarch history` rewrites a branch's history and answers queries over it, in a crate of its own, from a port of the `tcfd history` subcommand

## Status and audience

This milestone document is the plan of the work that adds the crate `knowledge-architect-history`
and its commands, `klarch history <subcommand>`: history rewrites that are convenient and safe for
an agent, and queries over a branch's history, ported from the `tcfd history` subcommand of the
owner's Python development tool of the triocfd project. It leaves the repository in a commit of its
own once its last slice has landed and every default it lists is ruled, cited as
`milestone@plans@history-commands`.

- It is written for a session that did not witness the design discussion that produced it.
- Where it, or one of its slice specs, and a design home disagree on a point its section "What is
  already decided" does not list as reversed or rewritten, the design home wins, and the
  disagreement is a defect of the plan.
- Every name it uses is defined in it, under Names or New names, in one place, or exists in the
  tree.
- Where the owner's word is awaited, `skill@knowledge-architect-planning@working-a-slice` says what
  waits.
- The discussion begins, in its one session, at the owner's message that opens "hey, I want to start
  working on the implementation of the planned rewrite crate".

The threads and the arguments are in [deliberation](deliberation.md), those of the slices
included, since this document cites each thread a slice carries, per
`skill@knowledge-architect-planning@spec-contents`; no slice has a `deliberation.md`. The
generated lines of the discussion's record search are [the discussion's
search](search/discussion-1.txt), and the trimmed transcript of the session, transcript 1, is [the
transcript](transcripts/1.txt): a message of the owner is cited by the line number printed before
it there, as "transcript 1, L7".

## How the work is done

Read `skill@knowledge-architect-planning@working-a-slice` whole before each slice, and follow it.
This milestone adds the rules of `thread@history-commands@port-reference`, which bind this
milestone alone, on the owner's word in transcript 1, L1021:

1. **The reference.** The port's reference is the `tcfd history` subcommand of the triocfd
   development tool, at revision 40a08434ea9a5ebc1af93627f734e6ff3dce1d34 of the triocfd
   repository, in its directory `path@elsewhere@triocfd/tools/triocfd-cli/`. Where the checkout
   is on the machine is a fact of the machine, in `path@knowledge-architect@CLAUDE.local.md`; on a
   machine whose file names none, the slice asks the owner for it. Read the reference at that
   revision, as
   `git show 40a08434ea9a5ebc1af93627f734e6ff3dce1d34:<path>` in the checkout, since its working
   tree may have moved on.
2. **At the design audit of each slice**, read the triocfd code and tests of the commands the slice
   builds, with the triocfd design note of the subcommand,
   `path@elsewhere@triocfd/tools/triocfd-cli/docs/design/history.md`.
3. **The harvest commit of each slice carries an argued inventory**: each mechanism and each test
   of the triocfd commands the slice builds, kept, adapted or dropped, each with its reason.
4. **No copy of the Python code enters this repository**: it would be a second text of the design,
   read by no gate, which drifts.
5. **A finding about git or another tool that a decision here leans on goes where the knowledge
   table of `path@knowledge-architect@CLAUDE.md` and `primer@where-knowledge-goes` route it**:
   - a reading of the tool's documentation, its source or its release notes goes to the grounding
     directory of the Component the decision belongs to, `docs/grounding/<subject>.md` in that
     Component, such as `path@git@docs/grounding/` for a decision of `git`;
   - a measurement of the tool's behaviour goes into the design head it serves, with the command
     that takes it again, as `design@history@a-shallow-clone-runs-where-the-merge-base-exists`
     holds its measurement of a shallow clone, or into the message of the commit that took it where
     no head serves it.

   A triocfd finding is measured again here before a decision leans on it. The subject of a
   grounding file, and its name, is the tool, and triocfd is only where a reading was first made:
   the readings of `git filter-repo` are grounding on `git filter-repo` itself, in a file named
   after it. A triocfd measurement was taken on another git version, and the commands that run the
   merge replay need git 2.40, the rest the checker's 2.38.
6. **A count of what a project's history holds, or of the git features a project uses, triocfd's or
   this repository's, is no ground for a decision here.** None tells what a target project will
   hold, since `goal@serves-one-kind-of-project` says "The kind is these conditions, not the
   projects that exist today". Where triocfd leaves a case unsupported on the ground of such a
   count, the slice states the case and its handling on its own merits: refused with a reason, or
   supported.
7. **A performance measurement is taken under plausible, non-adversarial circumstances**: a branch
   of the size a branch reaches. The owner reported, in transcript 1, L1014, that a branch is never 1000
   commits over main; `principle@branch-spans-one-session` bounds a branch to one session, or a few
   within a day or two. A triocfd timing is taken again on such a branch before a decision leans on
   it.

A subagent a slice dispatches to judge a commit, a reviewer, an auditor or the scout, works in a
slot of the project's pool, per the slot invariant. A slot holds no commit and its HEAD is
detached, which every rewrite refuses, so a run of a history command that a test or a reviewer
makes by hand is made in a scratch repository under its scratch directory, never in a slot or in
the live tree.

## Names

| name | what it is |
| --- | --- |
| tcfd | the triocfd project's Python development tool, `path@elsewhere@triocfd/tools/triocfd-cli/` in the triocfd repository; `tcfd history` is its subcommand this work ports |
| the reference | tcfd at revision 40a08434ea9a5ebc1af93627f734e6ff3dce1d34, per "How the work is done"; a file of it is written `path@elsewhere@triocfd/<path>`, `<path>` its path in the triocfd repository |
| the history crate | the crate this work creates, package `knowledge-architect-history`, in `path@knowledge-architect@crates/history/` |
| a rewrite | a run of a history command with `--apply` that moves the current branch to new commits |
| a tree-changing rewrite | a rewrite that gives at least one new commit a tree its old commit did not have: every rewrite but `reword` |
| the range | the commits of the current branch that a command works on: `merge-base(<base>, HEAD)..HEAD` |
| the base | the revision whose merge base with HEAD starts the range: the command's argument, or the manifest's key, per `thread@history-commands@range-and-base` |
| the same-tree replay | a rewrite that writes each new commit with the tree it computes for it from the old commit alone, through `git`'s raw commit-object writer: `reword`, `split-by-path`, `prune-dead-paths` |
| the merge replay | a rewrite that moves commits onto another parent, one `git merge-tree` per commit, by `git`'s replay function, per `thread@history-commands@replay-mechanism`: `move-commits`, `squash-scattered` |
| the backup ref | the ref a rewrite creates for the old head before it moves the branch, per `thread@history-commands@old-head-kept` |
| the hook | the trait that regenerates the generated files of a replayed tree, `TreeFixer`, a trait of the history crate, per `thread@history-commands@generated-files-at-replay`: `git`'s replay returns each commit's merged tree or its conflicted paths to the history crate, which decides which conflicts the hook resolves and calls it; `cli` implements it over `check` |
| the dispatch sites | the three places that hand `init` to `cli::init`, then call `cli::locate_typed` and hand `history` to `cli::history` where it finds no manifest of the repository, as slice 1 built them: `path@cli@src/main.rs`, `path@agent-skills@snippets/xtask-main.rs` and the crate documentation's example in `path@cli@src/lib.rs`, per `design@cli@init-is-handed-over-before-a-project-is-located` |
| the harvest commit | the commit of a slice that writes its harvest rows into the design homes |
| the plan review, the plan re-review | the first and the second review of this document after the discussion, each named by the commit that records it in the opening of [deliberation](deliberation.md) |
| the scout | `agent@knowledge-architect-code-split-scout`, dispatched on the draft in the reply to transcript 1, L600 |
| the search | the record search of the discussion, the saved workflow `knowledge-architect-record-search`, run on the draft in the reply to transcript 1, L600, its verdicts answered in the reply to transcript 1, L898 |
| the closed failing-message issue | `a-failing-message-waits-for-a-history-edit-while-work-is-uncommitted`, an issue of `check` that the commit "[plans, check] Repair of the first review of the history milestone: the reword, the fold and the replay in `git`, the dispatch after `locate`, `backups` that loses nothing, and the git ask at 2.40" deletes; it reads in the history as `path@elsewhere@crates/check/docs/open-issues/a-failing-message-waits-for-a-history-edit-while-work-is-uncommitted.md` at that commit's parent |
| the worktree spec | the spec of the permanent worktree slots, which landed on the main branch, its work, its harvest and its deletion, before this branch was rebased onto it, and split `git`'s source into modules by domain; it reads in the history as `path@elsewhere@docs/plans/specs/permanent-worktree-slots/` at the parent of the commit "[plans, agent-skills, testing, knowledge-architect] The spec of the permanent worktree slots leaves, its work landed", and its harvest is the commit "[worktree-pool, knowledge-architect, git, agent-skills, check, cli, mutate, plans] The harvest of the permanent worktree slots: the pool's heads, its Component and names, the git library's owner and its lock, the writer's fourth copy, and every touched head's new member" |
| the slot invariant | the rule of `skill@knowledge-architect-review@review-invariants` that every subagent that works in a worktree works in a slot of `cargo klarch worktree take`, in which no commit is made |
| the closed history issue | `no-published-command-rewrites-a-branch-s-history`, which the commit "[plans, knowledge-architect, agent-skills, xtask] The milestone of the history commands: `klarch history` ports the history subcommand of the triocfd tool in three slices" deletes, since this plan schedules its work; it reads in the history as `path@elsewhere@docs/open-issues/no-published-command-rewrites-a-branch-s-history.md` at that commit's parent |
| P1, P2, P3, P6 | the causes of the premortem, section Premortem |

## What the work is

**What exists today, at each site the work touches:**

- **The `git` library**, in a module of `Invocation` and modules by domain, per
  `design@git@git-is-asked-through-invocation` and `design@git@operations-in-modules-by-domain`,
  as the tree slice 1 leaves holds it:
  - `path@git@src/invocation.rs` holds `Invocation`, `git`, `REPOSITORY_VARIABLES`, `run` and the
    decoders and path spellings the operations share; `named`, which spells a path as git does, is
    `pub(crate)`, per `design@git@paths-to-git-with-slashes`, and `Invocation::arguments`, a
    `#[cfg(test)] pub(crate)` reader, gives the unit tests of a writing module the arguments of an
    invocation built unrun;
  - `path@git@src/repository.rs` the questions about a repository: `init_repository`,
    `inside_work_tree`, `top_level`, `is_shallow`, `main_worktree_path`, `worktree_prefix`,
    `rev_parse`, `commit_of`, and `resolve_revision` with `Resolved`;
  - `path@git@src/listing.rs` the listings and the ignore questions;
  - `path@git@src/history.rs` the reads of history: `rev_list`, `commit_message`, `last_changed`,
    `paths_changed_since`, `merge_base`, `added_blobs`, `commits_with_parents` and
    `commits_only_reached_by`;
  - `path@git@src/snapshot.rs` the snapshot of a tree read from git objects, whose `Source` names
    `Index` or `Commit` and no bare tree, listed with `ls-tree -r -z <rev>`, or for the index with
    `diff --cached --raw`, its blobs read with `cat-file --batch -z`, and `stage_generated`;
  - `path@git@src/worktree.rs` the worktree operations the pool composes;
  - the write side, in three modules: `path@git@src/objects.rs`, the objects read and written raw,
    `ObjectId`, `CommitObject`, whose public `parse` builds one from its bytes with no git and whose
    `rewritten` gives it with another tree, other parents and another message, `TreeEntry`,
    `TreeChange`, `read_commit_object`, `write_commit_object`, `read_tree_entries`, `make_tree` and
    `write_tree`; `path@git@src/refs.rs`, the refs, `move_ref`, `create_ref`, `create_unique_ref`,
    `delete_ref`, `list_refs`, `current_branch`, `ref_last_moved`, `full_ref_name` and
    `noted_objects`; `path@git@src/rewrite.rs`, the rewrites composed of both, `check_message`,
    `reword_refusals`, `reword` and `Rewritten`.

  What it writes: `stage_generated` writes blobs with `hash-object -w` and the index with
  `update-index -z --index-info`, then marks again with `update-index --skip-worktree -z --stdin`
  the paths whose entries carried skip-worktree before the write; `init_repository` runs
  `git init`; the worktree operations add, detach, clean, remove and prune linked worktrees through
  git, and lock and unlock one by writing and removing its lock file, a file operation, git only
  naming the file's path; and the write side writes commit objects with `hash-object -w -t commit`
  and trees with `mktree -z`, and creates, moves and deletes refs with `update-ref --no-deref`,
  each of these invocations with `-c gc.auto=0`, per `design@git@writes-turn-automatic-gc-off`,
  while `stage_generated`'s `hash-object -w` carries none. No function runs `merge-tree` or
  `read-tree`, updates the working tree, or reads git's version.

  Every invocation is an `Invocation` run by `Invocation::run`, which sets the environment, and no
  module but `invocation` names `std::process`, the search
  `design@git@git-is-asked-through-invocation` gives. Every invocation keeps the caller's
  `GIT_INDEX_FILE`, and the worktree operations refuse to run while it is set, per
  `design@git@index-file-variable-kept`; every reader of `path@git@src/worktree.rs`,
  `tracked_differs_from_head`, `common_dir`, `git_path` and `worktree_lock_holder` among them,
  refuses it too, so no history command builds on them. `read_commit_object`,
  `read_tree_entries`, `added_blobs`, `commits_with_parents` and `commits_only_reached_by` ask with
  `--no-replace-objects`, and `commits_only_reached_by` sets `GIT_GRAFT_FILE` to `/dev/null`, per
  `design@git@stored-objects-read-whatever-replace-refs-and-grafts-say`. No invocation of the
  library passes `--no-optional-locks`; `tracked_differs_from_head` runs
  `git status --porcelain -z --untracked-files=no`. `rev_parse` answers `None` for every failure
  of git, per `issue@git@rev-parse-answers-none-for-every-git-failure`, so no history command
  resolves a revision through it; `commit_of` resolves a revision bare, then peels the full object
  name to a commit, each with `rev-parse --verify --end-of-options`, and answers every failure as
  an `Err` carrying git's reason; `resolve_revision` gives, from one run of
  `git rev-parse <revision> --symbolic-full-name <revision> --`, the object and the full name of
  the ref the revision names, then peels the object to its commit, refusing before git runs a
  revision that is empty or starts with `-`. The floor is git 2.38, per
  `design@git@git-floor-for-commit-trees`, which slice 2's step 2 corrects from 2.36, since
  `cat-file --batch` learned `-z` in 2.38, per the release notes of 2.38.0, lines 48 and 49. No test lists the public items of `git`: its re-exports
  are the `pub use` lines of `path@git@src/lib.rs`.
- **The history crate**, `path@knowledge-architect@crates/history/`, which slice 1 built, and
  which depends on `git` alone among the crates of the workspace, per
  `design@history@history-depends-on-git-alone`: its entry `run(top, command, configured_base)`
  of `path@history@src/lib.rs`, which every command shares, refuses while `GIT_INDEX_FILE` is set,
  by `refuse_index_file`, then runs `Command::ListLargePaths`, `Command::Reword` or
  `Command::Backups`; it takes no hook. The range and the base are `path@history@src/range.rs`, the
  backup ref and the printed undo command `path@history@src/backup.rs`, `reword`'s plan, apply and
  verification `path@history@src/reword.rs`, `backups` `path@history@src/backups.rs`,
  `list-large-paths` `path@history@src/large_paths.rs`, and its copy of the writer
  `path@history@src/output.rs`. Its design home, `register@history@design`, holds the heads slice
  1's harvest wrote: `design@history@taken-in-history-tasks` names the commands built,
  `reword`, `list-large-paths` and `backups`.
- **The binary**: at each of the three dispatch sites, `Command::Init` goes to `cli::init`; every
  other command goes through `cli::locate_typed`, and `Command::History` goes to `cli::history`
  where `cli::history_without_manifest` answers `true` for what it found, per
  `design@cli@init-is-handed-over-before-a-project-is-located`; every other case goes through
  `cli::refuse_a_foreign_build`, then `cli::refuse_another_version`, then `cli::run`, whose arm for
  `Command::History` reads `[history] base` by `Manifest::history_base` and calls the history
  crate's `run`. The example in `path@cli@src/lib.rs` is a `no_run` doctest, compiled and never
  run. `cli::locate` returns `Result<Manifest, String>` over `Manifest::find` of
  `path@model@src/manifest.rs`, beside `cli::locate_typed` and `Manifest::find_typed`, which answer
  the typed `FindError`; every extension binary writes `cli::locate().and_then(|manifest| ...)`. The
  build-origin refusal `init` gets is made inside `init` of `path@create@src/command.rs`, over
  `init`'s PATH argument, where that directory exists, and the one `history` gets where no manifest
  is found by `cli::history`, over the work tree's top level. `cli::run` matches every variant of
  `Command` in its dispatch; a pre-check before it names `Check`, `Worklist`, `Changelog`,
  `Worktree` and `Transcript`, and ends with `_ => {}`. `path@cli@src/cli/mod.rs` declares the
  commands; the arguments of `transcript`, `worktree` and `history` are in its submodules
  `path@cli@src/cli/transcript.rs`, `path@cli@src/cli/worktree.rs` and
  `path@cli@src/cli/history.rs`. `path@cli@src/main.rs` lists by hand every library the binary
  links, the history crate among them, per `issue@cli@the-linked-libraries-are-listed-by-hand`.
  `path@cli@README.md` lists, in its table "Exit codes", which outcome of each command maps to which
  code, per `principle@exit-code-ladder`, the outcomes of slice 1's three commands among them.
- **The tests of the binary**: `path@testing@tests/binary.rs` is past one read, per
  `issue@testing@binary-rs-is-past-one-read`; the dispatch tests of `transcript`, of `worktree` and
  of `history` are in files of their own, `path@testing@tests/transcript.rs`,
  `path@testing@tests/worktree.rs` and `path@testing@tests/history.rs`, with
  `path@testing@tests/history_reword.rs` and `path@testing@tests/history_index_file.rs` beside the
  last.
- **tcfd**, the reference: the commands `reword`, `squash-scattered`, `move-commits`,
  `split-by-path` and `prune-dead-paths`, each reporting by default and rewriting only with
  `--apply`, and `list-large-paths`, which only reads. Two mechanisms, as the session checked in its
  source in the reply to transcript 1, L7 (`argument@history-commands@arg-3`): a rewrite on the same trees is
  a replay over git plumbing, building trees through a temporary index; a rewrite onto other trees
  drives `git rebase` with a scripted todo, aborts a rebase in progress and checks the branch out
  again with `git checkout --force` on every exit path but a killed run. Its commit writer rewrites
  the raw commit object and drops its signature headers; it sets `gc.auto=0` on every git command
  that writes an object or moves a ref; the dry run of `split-by-path` writes objects and no ref,
  since it builds what it reports (its design, §3.5.6), while the dry runs of `reword` and
  `squash-scattered` do not replay. Its guards run `git status` with `--no-optional-locks`, since
  `git status --porcelain` rewrites `.git/index` when its cached stat data is stale (§2.3). Its
  merge refusal asks git with `--no-replace-objects`, since `git replace --graft` makes a merge
  look single-parent (§2.6). It measured on git 2.43 that `git hash-object -t commit -w` refuses a
  message holding a NUL byte, `nulInCommit` (§3.6.10). Before every rewrite
  it writes a backup ref, `refs/git-history-backup/<command>/<branch>/<UTC time>`, and warns where
  the branch has no upstream copy. With no `--start`, it prints when its default base,
  `origin/next`, last moved, read from that ref's reflog. It has no command that folds `fixup!`
  commits; its reports are text, and only `split-by-path --plan` writes and reads a machine-readable
  plan, in TOML. Its history fixtures `scattered`, `contested`, `reverted`, `crossed` and `authored`
  are in `path@elsewhere@triocfd/tools/triocfd-cli/tests/gather/conftest.py` at the reference.

**Outside the work**, each with its owner:

- **Shaping a branch's work for review**, which `goal@branch-work-shaped-for-review` asks: the
  commands are generic tools an agent applies to reach the shapes some installed text will ask
  for, which needs judgement no command has, as the owner said in transcript 1, L441;
  `issue@agent-skills@the-workflow-shapes-no-branch-s-work-for-review` holds that design, and the
  reopening of `design@agent-skills@review-repair-appended-or-folded` with it.
- **The merge predicate and the wait on CI**: `issue@xtask@the-merge-predicate-has-no-command`,
  narrowed by the commit that adds this plan to what this work leaves.
- **A command that resolves a stopped `git rebase` or cherry-pick whose only conflicts are in
  generated files**: not taken in, on the owner's word in transcript 1, L993, "otherwise there would be no end
  to the amount of cases we'd need to handle". This repository's root `CLAUDE.md` point 3 keeps its
  own procedure for such a conflict.
- **Running a project's gates, or any command the caller names, from a history command**: the
  owner would not want the history tool to run a project's gates, and holds that such a feature
  would be a tool of its own, as the closed history issue recorded; the regeneration this work
  builds runs in-process, per `thread@history-commands@generated-files-at-replay`.
- **A new branch-work skill** of the installed text:
  `issue@knowledge-architect@the-workflow-has-no-skill-for-branch-work-or-releasing`. This work
  changes only the sentences that ask for a history edit today, per
  `thread@history-commands@installed-text-names-history`.
- **Support for merge commits**: not built, per `goal@serves-one-kind-of-project` as reworded, on the
  owner's word in transcript 1, L836; every rewrite refuses a range holding one.
- **Other commands made usable outside a target project**, such as `transcript`, which the owner
  called convenient in transcript 1, L836: admitted by the reworded goal, not owed, and no part of this work.
- **The gates' own base**, `--require-rebased`: a later reader of the manifest's base key, named
  only, under "Later consequences".
- **Moving a commit to the branch's front with regeneration at each step**, the case the closed
  history issue named: covered by `move-commits` with the hook, with no command of its own.
- **The owner's Python tool `git-history-tools`**, which the closed history issue named as the
  port's source: the owner named tcfd's `tcfd history` as the reference in transcript 1, L7, and this plan
  ports that.

## What is already decided

**The decisions the design rests on and does not argue again:**

- `goal@tasks-a-tool-does-better-are-the-tool-s`, under which the owner took the tasks in;
  `goal@serves-one-kind-of-project`, as reworded on this branch, which admits making what
  knowledge-architect provides usable outside a target project, doing there what it does for one;
  `goal@branch-work-shaped-for-review`, which the commands serve as means; `goal@the-owner-decides`,
  which reserves to the owner every action that cannot be undone.
- `principle@an-operation-in-git-s-terms-is-the-library-s`: writing an object, moving a ref and a
  merge of trees are functions of `git`, and so are rewording a commit's message and folding a
  fixup commit into the commit it fixes, each one function however many git commands it takes;
  choosing the commits and what the check after a rewrite must find is the history crate's.
- `principle@a-tool-s-writes-lose-nothing-the-project-wrote`, `principle@exit-code-ladder`,
  `principle@a-refusal-by-arguments-writes-nothing`, `principle@one-question-one-command`,
  `principle@nothing-of-a-project-is-compiled-in`, `principle@generated-files-are-pure`,
  `principle@printed-paths-with-slashes`, `principle@failed-git-or-cargo-is-an-error`,
  `principle@branch-spans-one-session`, `principle@ask-by-reliance`.
- `design@knowledge-architect@one-program-for-the-tools` and
  `rejected@knowledge-architect@one-program-per-tool`; `design@knowledge-architect@platforms-served`;
  `design@knowledge-architect@a-stopped-rebase-keeps-its-message`;
  `design@knowledge-architect@a-typed-command-prints-and-returns-its-code` and
  `design@knowledge-architect@a-copy-of-the-writer-per-crate`, whose lists of crates name the
  history crate, as slice 1's harvest wrote them, the second on an argument its spec lists
  (`argument@history-commands@arg-63`), its copy the fifth, a member of the head's rule
  (`argument@history-commands@arg-73`);
  `design@knowledge-architect@new-crate-placeholder`;
  `design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file`;
  `design@knowledge-architect@ask-read-at-adoption-and-at-its-pin-move`;
  `design@knowledge-architect@entry-owning-component`;
  `design@knowledge-architect@version-lockstep`, which the commit that rewords the scope goal brought
  to the reworded goal, with the reason it stands against the reopening it names
  (`argument@history-commands@arg-37`).
- `design@git@index-file-variable-kept`, which the shape of `thread@history-commands@git-write-side`
  leaves as it stands for building trees. Its rule, that an operation that belongs to no commit
  refuses the variable, covers every history command: none judges a commit's tree, and the
  working-tree update of slice 2 writes the index the variable names. So every history command
  refuses the variable, a member the head's rule already admits, beside `init` and the worktree
  operations, which the head names with its reason, as slice 1's harvest wrote it
  (`argument@history-commands@arg-68`, `argument@history-commands@arg-72`);
  `design@git@git-is-asked-through-invocation` and `design@git@operations-in-modules-by-domain`,
  which the worktree spec landed with the split of `git`'s source: every function of the write
  side is an `Invocation` run by `Invocation::run`, and sits in a module by domain, the domains it
  adds named by slice 1 (`thread@history-commands@git-module-split`,
  `argument@history-commands@arg-71`);
  `design@git@repository-variables-dropped`,
  `design@git@a-path-is-bytes`, `design@git@failed-git-is-an-error`,
  `design@git@git-floor-for-commit-trees`, `design@git@paths-to-git-with-slashes`,
  `design@git@per-user-ignore-file-pinned`,
  `design@git@the-library-brings-no-parse-of-the-model-into-a-tool-s-build`.
- `design@model@one-list-of-generated-files`, `design@model@an-extension-claims-its-manifest-tables`.
- `design@cli@command-parsing-home`, `design@agent-skills@move-lands-in-move-only-commits`,
  `design@agent-skills@module-split-guidelines`, `design@agent-skills@asks-stated-in-installed-text`.
- `design@knowledge-architect@scratch-worktree-outside-git-rules`, under which a slot is outside
  every rule of `instructions@git-workflow`, and the slot invariant.

The heads the work or its harvest touches without reversing or rewriting them, such as
`design@knowledge-architect@one-program-for-the-tools` and `design@knowledge-architect@cli-crate`,
are listed in each slice's spec, since its design audit takes them as seeds.

The outcome of each verdict of the discussion's record search is an argument in
[deliberation](deliberation.md); the generated lines are [the discussion's
search](search/discussion-1.txt).

## Criteria

### A command ships only for a task the owner took in `##taken-in-only`

Binding. Source: `goal@tasks-a-tool-does-better-are-the-tool-s`. Satisfied by
`thread@history-commands@taken-in-history-tasks`, the owner's word in transcript 1, L556.

### No run loses content: no commit is dropped that no other ref holds, and nothing the working tree or the index holds is lost `##no-content-lost`

Binding. Source: `design@knowledge-architect@no-operation-loses-content`,
`principle@a-tool-s-writes-lose-nothing-the-project-wrote`. Satisfied by
`thread@history-commands@old-head-kept`, whose `backups` drops, by age or by name, only a backup
ref whose commits another ref holds (D4), `thread@history-commands@report-before-apply`, the working tree brought
to the new tip after a tree-changing rewrite (`thread@history-commands@replay-mechanism`) and, for
`reword` with a dirty tree, `design@history@reword-admitted-with-a-dirty-tree`.

### An operation stated in git's terms is a function of `git`; the step that chooses is the history crate's `##git-terms-in-the-library`

Binding. Source: `principle@an-operation-in-git-s-terms-is-the-library-s`. Satisfied by
`thread@history-commands@git-write-side` and `thread@history-commands@replay-mechanism`: the reword,
the fold and the replay are functions of `git`.

### The exit codes follow the ladder, and a refusal by arguments writes nothing `##exit-ladder`

Binding. Source: `principle@exit-code-ladder`, `principle@a-refusal-by-arguments-writes-nothing`.
Satisfied by `thread@history-commands@report-before-apply` and the mapping table "Outcome to exit
code".

### It works on Linux, Windows and macOS `##three-systems`

Binding. Source: `design@knowledge-architect@platforms-served`. Satisfied by
`thread@history-commands@replay-mechanism`: no `sh` and no `cp` as a sequence editor.

### It runs with no editor and no interactive prompt `##no-editor`

Binding. Source: the fact the closed history issue recorded, that the harness refuses
`git rebase -i`, and in a subagent `GIT_SEQUENCE_EDITOR` and compound git commands. Satisfied by
`thread@history-commands@replay-mechanism`.

### A rewritten branch passes the per-commit gate of a project that has adopted knowledge-architect `##passes-the-per-commit-gate`

Binding, from the owner's argument in transcript 1, L556 (`argument@history-commands@arg-21`) and
`primer@branch-commits`. Satisfied by `thread@history-commands@generated-files-at-replay` and judged
by `acceptance@history-commands@reorder-passes-commits`.

### The output is concise, with no colour, and holds what an agent needs to judge its operation `##concise-output`

Weighed, from the owner's statement in transcript 1, L556 (`argument@history-commands@arg-18`). Satisfied by
`thread@history-commands@report-before-apply`.

### Nothing is built only for a state outside the asks, beyond what the scope goal admits `##scope-goal`

Binding. Source: `goal@serves-one-kind-of-project`. Unmet by the owner's proposal of transcript 1, L556 under
the goal as it stood; met under the goal as reworded in transcript 1, L898, by
`thread@history-commands@history-in-klarch`.

### Convenient and safe for an agent `##convenient-and-safe`

Weighed, from the owner's statement of scope in transcript 1, L7. Met: one call per task, the plan read
before the rewrite, the result verified before the branch moves, a backup ref and an undo command.

## New names, in one place

Illustrations of a shape, not authority: each name and signature may change at the slice that
builds it, and the slice's commit says why.

```text
# The commands (slice of each)
klarch history move-commits      (2)  move named commits after a destination; --onto <base>: the
                                      whole range onto a new base (the rebase onto a moved main)
klarch history squash-scattered  (2)  gather named commits into one; --fixups: each fixup!, amend!
                                      and squash! commit of the range into its target
klarch history split-by-path     (3)  split commits into one commit per path group
klarch history prune-dead-paths  (3)  remove from every commit paths the range adds and deletes
--apply                               every rewriting command, and backups: write; without it, the
                                      plan only
--base <rev>                          every command but backups: the base, over the manifest's key

# The git write side slice 2 adds, each an Invocation run by Invocation::run, every writing one
# with -c gc.auto=0, in the module of its domain per `design@git@operations-in-modules-by-domain`
crates/git/src/rewrite.rs                        the rewrites composed of objects and refs
  fold(root, onto, commits, folds: &[Fold]) -> Replay
                                            (2)  each fixup into its target, as the same step API
                                                 as replay: one merge_tree per step, the caller
                                                 deciding which conflicts it accepts and calling
                                                 the hook before each write
    Fold { target: ObjectId, fixups: Vec<ObjectId>, message: Vec<u8> }
                                                 fixups in range order; message the target's final
                                                 message, which the history crate computes
  replay(root, commits, onto) -> Replay     (2)  a step API, one merge_tree per commit:
    Replay::step(&mut self) -> Option<io::Result<Step>>
    Step::Merged { commit, tree } | Step::Conflicted { commit, tree, paths }
    Replay::write(&mut self, tree) -> io::Result<Written>   the new commit, the caller's tree
    Replay::finish(self) -> Rewritten            the new head and the signatures dropped
    Written { id: ObjectId, signature_dropped: bool }
                                                 the caller decides which conflicts it accepts;
                                                 no callback type in git
  merge_tree(root, base, ours, theirs) -> Result<tree or conflicted paths, MergeTreeError>
                                            (2)  MergeTreeError::GitTooOld(found) below 2.40,
                                                 read by version; MergeTreeError::Git(io::Error)
crates/git/src/worktree.rs                       existing: the worktree operations
  update_worktree(root, old, new)           (2)  read-tree -u -m <old> <new>, after the ref moves;
                                                 refuses while GIT_INDEX_FILE is set, as the
                                                 worktree operations do, through their
                                                 refuse_index_file
crates/git/src/repository.rs                     existing: the questions about a repository
  worktree_clean(root) -> io::Result<Vec<Vec<u8>>>
                                            (2)  git --no-optional-locks status --porcelain -z,
                                                 untracked files included: the paths that are not
                                                 clean, none for a clean tree; refuses
                                                 GIT_INDEX_FILE
  version(root) -> io::Result<GitVersion>   (2)  git --version, parsed: which git serves the
                                                 repository, beside top_level
  GitVersion { major, minor, patch }        (2)  u32 each, derives Ord
  parse_version(line) -> Option<GitVersion> (2)  pub(crate): the line git --version prints

# The hook (slice 2), a trait of the history crate, called by the history crate
pub trait TreeFixer {
    fn is_generated(&self, path: &[u8]) -> bool;
    fn regenerate(&self, root: &Path, tree: ObjectId) -> io::Result<ObjectId>;
}
# root is the repository's top level and every path is the repository's; the history crate
# writes each merged tree as a provisional commit before it calls regenerate

# The entry gains the hook (slice 2): None where no manifest is found
crates/history/src/lib.rs
  run(top, command, configured_base, hook: Option<&dyn TreeFixer>) -> Result<ExitCode, String>

# check publishes the generated files of a commit's tree read from git objects, its extensions
# prepared with Purpose::Index, beside staged_generated where slice 2's step 1 moves it
generated_files_of_commit(root: &Path, commit: &ObjectId, extensions: &[Box<dyn Extension>])
    -> Result<Vec<(PathBuf, Vec<u8>)>, String>
# cli holds the adapter, which maps a repository path to the project's and back where the
# manifest lies below the top level, and answers is_generated false outside the project

# Existing names the work uses
Invocation, Invocation::run, named                 crates/git/src/invocation.rs
stage_generated, Source, SnapshotEntry             crates/git/src/snapshot.rs
init_repository, main_worktree_path, commit_of, inside_work_tree
                                                   crates/git/src/repository.rs
Entry                                              crates/git/src/listing.rs
generated_list                                     crates/check/src/commands/mod.rs (private)
read_tree, commit_tree                             crates/check/src/commands/history.rs (private)
cli::init, cli::locate, cli::refuse_a_foreign_build, cli::refuse_another_version, cli::run
Purpose::Index                                     crates/check/src/extension.rs
ObjectId, CommitObject::rewritten, write_tree (objects.rs); reword_refusals, Rewritten (rewrite.rs); top_level (repository.rs); run, refuse_index_file (crates/history/src/lib.rs): existing, built by slice 1
```

## Decided design

### Every command of the port ships

From `thread@history-commands@taken-in-history-tasks`. The owner took in, in transcript 1, L556, the whole
table the session showed: `reword`, the fold of `fixup!` commits, the rebase onto a moved main with
the check that every commit carried over, `move-commits`, `squash-scattered`, `split-by-path`,
`prune-dead-paths` and `list-large-paths`. `backups` serves `thread@history-commands@old-head-kept`.
The fold and the rebase are modes of other commands, per `thread@history-commands@fold-shape`.

- The commands built join `design@history@taken-in-history-tasks`, which holds the rival and the
  commands' character as generic tools.
- A rewrite that would leave a commit changing no file reports that commit in its plan, and
  `--apply` refuses while one exists, naming it: GitHub's rebase merge drops such a commit, and its
  message with it, per `design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file`.
  `prune-dead-paths` and `split-by-path` can produce one, and so can `squash-scattered --fixups`,
  for a fixup that undoes its target's change; slice 2's design audit judges whether
  `move-commits` onto a new base can, for a commit whose change the new base already holds
  (`argument@history-commands@arg-55`, `argument@history-commands@arg-69`). Rival: write the empty commit and let the merge drop it.
  Defeating fact: its message, which can carry a record, would not reach main, and no check of the
  branch says so.

### `git` gains the fold and the replay as one function each, and `gc.auto=0` on every writing invocation

From `thread@history-commands@git-write-side`, shape (b) (`argument@history-commands@arg-50`,
`argument@history-commands@arg-51`). Conditions:

- Folding fixup commits into their targets and replaying a list of commits onto a parent are each
  one function of `git`, as rewording the messages of a range is, per
  `principle@an-operation-in-git-s-terms-is-the-library-s`. The history crate chooses which commits,
  in which order, with which messages, and what the check after the rewrite must find. The replay
  and the fold each return, per commit, the merged tree or the conflicted paths to their caller,
  through the one step API of New names, `fold` being one function of `git` that answers that
  API; the history crate decides which conflicts are acceptable, and calls the hook,
  since the principle gives the tool "what a check of the result must find"
  (`argument@history-commands@arg-60`). `git` defines no callback type and depends on no crate of
  the workspace, and `cli` implements the hook over `check`, with no edge from `git` to `check`.
- The tests' scratch repositories set their identity, `commit.gpgsign false`, `core.hooksPath` and
  `core.autocrlf` through the public `git(...).args(...)`, as `worktree-pool`'s test support does,
  and write a commit with fixed dates, a raw header or a chosen message through
  `git hash-object -t commit -w <file>`, by arguments alone: so `Invocation::env`, `stdin` and
  `code`, which are `pub(crate)`, per `issue@git@tools-run-git-past-the-wrapper`, are not needed,
  no new site of that issue is made, and the tests have the isolation
  `issue@check@the-tests-read-the-machine-s-git-configuration` asks of new tests.
- Every invocation the write side adds that writes an object, moves, creates or deletes a ref, or
  updates the working tree runs with `gc.auto=0`, tcfd's reason: "a rewriter may write objects and
  may not reorganise the caller's repository". `stage_generated`'s `hash-object -w` is no function
  of the write side, and stays as it is.
- Every one of these is an `Invocation` run by `Invocation::run`, per
  `design@git@git-is-asked-through-invocation`, and sits in the module of its domain, per
  `design@git@operations-in-modules-by-domain`: the objects, the refs and the rewrites each in a
  new module, the reads in the existing modules of their domains, as New names places them
  (`argument@history-commands@arg-71`).
- The replay in `git`. Rival: the history crate composing the replay, the reword and the fold from
  the primitives. Defeating fact: the principle names rewording a message and folding a fixup as
  one function of the library each, and a replay onto a new parent is an operation in git's terms
  as they are.

### A commit moved onto another parent is replayed by `git merge-tree --write-tree --merge-base`, once per commit, the working tree brought to the new tip once the branch moves, and the history commands need git 2.40

From `thread@history-commands@replay-mechanism` (`argument@history-commands@arg-52`,
`argument@history-commands@arg-56`). The loop, an illustration:

```text
for each commit C in the new order:
    tree = merge-tree(base = parent(C), ours = new_parent, theirs = C)
    conflict, on a path the hook does not regenerate? → stop: no ref moved, the working tree
            untouched; report the commit and the conflicting paths
    new_C = write commit object(C, tree, parent = new_parent)
all done → verify → backup ref → swap the branch ref → bring the index and the working tree
        from the old tip's tree to the new tip's
```

- Conditions: no stopped rebase is left, no checkout during the replay, no hook of the project run,
  no `sh` or `cp` as a sequence editor. The rebase onto a moved main is the same loop onto the new
  base. A conflict on a path the hook does not regenerate stops the run with nothing moved; the
  agent falls back to a hand rebase.
- A tree-changing rewrite needs a clean tree, untracked files included. Once the branch ref has
  moved, the index and the working tree are brought to the new tip by `git`'s `update_worktree`,
  `read-tree -u -m <old> <new>`, as tcfd's `git checkout --force <branch>` does, so `git status`
  is clean after the run. `reword` changes no tree and touches neither. `read-tree` writes the
  index `GIT_INDEX_FILE` names, since every invocation keeps it, per
  `design@git@index-file-variable-kept`; set, it would name an index other than the repository's,
  which the update would bring to the new tip while the repository's own index stays at the old
  one. So `update_worktree` refuses while the variable is set, before it runs anything, as the
  worktree operations do, beside the refusal at the history crate's entry,
  `design@history@every-command-refuses-the-index-file-variable-at-the-entry`
  (`argument@history-commands@arg-68`, `argument@history-commands@arg-72`). The clean-tree check,
  `git`'s `worktree_clean` of slice 2, reads `git status` with `--no-optional-locks`, which tcfd's
  guards pass since a plain `git status` rewrites `.git/index` when its cached stat data is stale,
  and refuses the variable as `tracked_differs_from_head` does, since it belongs to no commit, per
  `design@git@index-file-variable-kept`; unlike it, it lists untracked files.
- The floor: `git merge-tree --merge-base` appeared in git 2.40, per the release notes of 2.40.0,
  line 6 of `/usr/share/doc/git/RelNotes/2.40.0.adoc` on the machine of the discussion: "merge-tree"
  learns a new `--merge-base` option, read in the reply to transcript 1, L556. The loop passes three commits,
  so 2.40 is enough; git 2.45 also takes bare trees, which the loop does not need. `git` reads
  git's version, and its `merge_tree` refuses below 2.40 with a typed error, which the history
  crate reports, exit 2, so a second caller of `merge_tree` meets the same refusal: per
  `design@knowledge-architect@git-crate`, "the environment and the version floor every question
  needs are decided once, not by each tool that asks git" (`argument@history-commands@arg-61`).
  The checker's floor stays 2.38: the commands that run the merge replay need git 2.40, the rest
  the checker's 2.38.
- The ask: slice 2 raises the setup skill's ask from git 2.36 to git 2.40, and writes a Migration
  entry in the changelog of the crate that ships the installed text, per
  `design@agent-skills@asks-stated-in-installed-text` and
  `design@knowledge-architect@ask-read-at-adoption-and-at-its-pin-move`, since the installed text
  slice 2 writes names the commands for the fold and the rebase, and a project on git 2.36 to 2.39
  could not follow it. Raising the ask over keeping 2.36 with the hand procedure beside the
  commands: the session ranked an upgrade of git for projects on a git older than 2.40 below one
  procedure in the installed text, which no goal ranks; the owner approved it, D2.
- The merge loop. Rival: tcfd's `git rebase -i` with a todo the tool writes. Defeating facts: it
  runs hooks, needs a sequence editor that is a shell command, and leaves a stopped rebase where a
  run is killed, since tcfd's driver aborts it on every other exit path; tcfd's guarded commands do
  not resume after a stop either, so nothing is lost.
- Rival: `git replay`. Defeating fact: it needs git 2.44 and its own usage line on git 2.53.0 marks
  it "EXPERIMENTAL!", a weaker base for a published tool.
- Its premise is judged by `acceptance@history-commands@loop-matches-rebase`.

### A plan run of a tree-changing command writes objects and no ref

From `thread@history-commands@report-before-apply` (`argument@history-commands@arg-53`), whose
plan and `--apply` are `design@history@report-before-apply` and whose output is
`design@history@history-output-shape`. Conditions:

- A plan run of a tree-changing command writes objects, since `git merge-tree --write-tree`
  and `mktree` write the trees they compute, as tcfd's design states of the dry run of
  `split-by-path`, the one of its commands that builds what it reports; here every plan run of a
  tree-changing command does. The objects no ref reaches are left to git's gc. A refusal by
  arguments comes before any object is written, so
  `principle@a-refusal-by-arguments-writes-nothing` holds.
- With `--apply`, a tree-changing rewrite brings the working tree to the new tip once the branch
  has moved, as the merge replay's decided design says.
- An illustration of the output of `move-commits`, the shape the reply to transcript 1, L556
  showed:

```text
$ klarch history move-commits 3f2a1c9 --after b81e004
plan: move 1 commit, rewrite 4, base 7c0d2e1 (origin/main)
  b81e004 Add the parser
→ 3f2a1c9 Fix the parser's error type        (moved here)
  91aa0b3 Add the CLI flag
--apply would succeed

$ klarch history move-commits 3f2a1c9 --after b81e004 --apply
applied: 4 commits rewritten; tree at HEAD unchanged; messages and authors kept
backup: refs/klarch-history/move-commits/feature/20261205T143002Z
undo:   git update-ref refs/heads/feature <old> <new>
        git read-tree -u -m <new> <old>
```

### Each tree-changing rewrite regenerates the generated files of each new commit through a hook, which `cli` implements over `check`; a conflict confined to generated files is resolved by the regeneration

From `thread@history-commands@generated-files-at-replay` and
`thread@history-commands@tree-fixer-home`. Conditions:

- The hook, illustrated in "New names, in one place", is a trait of the history crate. `git`'s
  replay returns each commit's merged tree or its conflicted paths, and the history crate decides
  which conflicts are acceptable and calls the hook, per
  `principle@an-operation-in-git-s-terms-is-the-library-s`, which gives the tool "what a check of
  the result must find" (`argument@history-commands@arg-60`). The history crate depends on `git`
  alone; it runs with no hook outside a project that has a manifest, on the owner's reading of
  `goal@serves-one-kind-of-project`: outside a target project the behaviour is the same, with what
  needs a target project left out, and a behaviour of its own stays excluded.
- In the merge replay, where every conflicted path is one the hook regenerates, the run keeps the
  merged tree and regenerates; any other conflict stops the run.
- The hook is a writer of generated files, so it refuses a commit's tree as every writer of the
  assembled changelog does, per `design@model@assembled-file-not-overwritten`: where a crate's
  changelog in that tree holds a line the parse cannot read, among the other cases that head lists,
  the run stops with no ref moved, naming the commit and the file. It hands the binary's extensions
  a snapshot prepared with `Purpose::Index`, as `index --staged` does, per
  `design@check@an-extension-reads-a-snapshot`, so an extension that refuses a snapshot there stops
  the run (`argument@history-commands@arg-62`). How `check` reads a bare tree, through a tree
  variant of `Source` or through the tree written as a commit first, is slice 2's design audit's.
- Every tree-changing rewrite runs the hook on each new commit's tree. `reword` changes no tree and
  runs none.
- `check` publishes one function: the generated files of a tree read from git objects, with the
  binary's extensions, over `generated_list` and the tree assembly of
  `path@check@src/commands/history.rs`, so the regeneration takes the one list
  `design@model@one-list-of-generated-files` requires. `cli` holds only the adapter that implements
  the hook with that function, so `check` does not depend on the history crate.
- The hook covers the replays the history commands drive, and no stopped `git rebase` or cherry-pick
  (the owner, transcript 1, L993).
- Regeneration is safe: `principle@generated-files-are-pure` makes a generated file a function of
  the walked tree, so taking either side of a conflict in one, then regenerating, loses nothing.
- Built, over left out, the session's earlier default: the owner argued in transcript 1, L556 that in an
  adopted project a rewritten branch without it fails the per-commit gate, and no command repairs
  it; and reported that conflicts were rare in triocfd and are more likely here because of the
  generated indexes.
- The in-process call. Rival: running a `klarch index` found on PATH. Defeating fact: `history` is
  a command of `klarch`, so the call is in-process, with no PATH and no version to match. Rival: a
  separate command that applies the checker's fixes across the branch. Defeating fact: it cannot
  resolve a conflict met during a reorder, the advantage the owner named for the index call.
  Rival: `--exec <command>`, a command the caller names run after each replayed commit, shape (a) of
  `argument@history-commands@arg-14`. Defeating fact: it runs after the commit is written, so it
  cannot resolve a conflict met during the merge either; and a command the caller names can be a
  project's gates, which the owner holds is a tool of its own (`argument@history-commands@arg-58`).
- The adapter in `cli`. Rival: `check` implementing the trait, a new edge from `check` to the history
  crate. Defeating fact: the hook's substance is `check`'s one list and tree assembly, which `check`
  publishes either way; with the adapter in `cli`, the history crate stays a dependency of `cli`
  alone. The scout established that the model alone does not compute a tree's generated files
  (`argument@history-commands@arg-33`).
- Its premise is judged by `acceptance@history-commands@reorder-passes-commits`.

### Every history edit that checks out trees needs a clean tree

From `thread@history-commands@reword-with-dirty-tree` (`argument@history-commands@arg-59`).
Conditions:

- Every other rewriting command refuses a dirty tree, untracked files included.
- `design@knowledge-architect@history-edited-only-with-a-clean-tree` covers every other rewriting
  command, which checks trees out; slice 2's harvest names the tree-changing commands there.

### The triocfd version is the reference each slice ports from, under seven rules that bind this milestone

From `thread@history-commands@port-reference`. The rules are "How the work is done", rules 1 to 7.

- The port, on the owner's proposal in transcript 1, L993. Rival: a blind reimplementation from the decided
  design alone. Defeating fact: a port starts from settled answers, among them measured traps such
  as a rebase that exits 0 and changes the tree, and `filter-repo` repacking and clobbering a backup
  ref, which a reimplementation would meet only by failing on each; the reference holds a test
  suite worked over by adversarial reviewers, as the owner reported in transcript 1, L993.
- The checkout's place in `path@knowledge-architect@CLAUDE.local.md`: a fact of the machine, the
  home the knowledge table gives it, and the file is ignored, so the path reaches no clone.
- The rules bind this milestone alone, on the owner's word in transcript 1, L1021; no issue is opened for
  future ports.

## Mapping tables

**Outcome to exit code.** Total over the outcomes of every history command, per
`principle@exit-code-ladder` as `design@check@fix-exit-code-after-a-write` reads it, code 2 only
where nothing was written; each slice adds its commands' outcomes to the table "Exit codes" of
`path@cli@README.md`, one row per code, in the cells where slice 1 wrote those of `reword`, `backups`
and `list-large-paths`.
"Nothing written" means that no ref, no index and no file of the working tree
changed: objects that no ref reaches may have been written, as a plan run writes them, since they
leave the tree as it was, which is what code 2 promises in that head's reading, "since code 2 of
`principle@exit-code-ladder`, the command could not run, promises an untouched tree". A refusal by
arguments writes no object either, per `principle@a-refusal-by-arguments-writes-nothing`.

| command | outcome | code |
| --- | --- | --- |
| every command | an argument refused, a revision that names no commit among them; for every command but `backups`, no `--base` and no `[history] base`; no git repository at or above the working directory; git cannot answer; a git below 2.40 for a command that runs `merge_tree`; `GIT_INDEX_FILE` set; a binary from another checkout; where a manifest is found, a version other than its pin, or a manifest that cannot be read; a working directory that cannot be read | 2, nothing written |
| every command but `backups` | no merge base of the base and HEAD: the refusal names histories with no common commit and a shallow clone, told apart by `rev-parse --is-shallow-repository`, and for a shallow clone `git fetch --unshallow` | 2, nothing written |
| a rewriting command, without `--apply` | `--apply` would succeed | 0 |
| a rewriting command, without `--apply` | `--apply` would refuse: a merge commit in the range, its parents read from its raw object; a detached HEAD, or a HEAD that is a symbolic ref to a ref outside `refs/heads/`, such as a tag or a remote-tracking ref, named in the refusal; a dirty tree, for every command but `reword`; a conflict on a path the hook does not regenerate; a commit's tree the hook refuses, per `design@model@assembled-file-not-overwritten`; a commit the rewrite would empty; a fixup whose target is not in the range; a commit named that is not in the range; a message holding a NUL byte | 1, no ref moved |
| a rewriting command, with `--apply` | applied: the backup ref created, the branch moved, the working tree brought to the new tip, except by `reword`, which leaves it untouched | 0 |
| a rewriting command, with `--apply` | any refusal of the plan run, or a verification that fails before the move | 1, no ref moved |
| a rewriting command, with `--apply` | git fails to write an object or to create the backup ref | 2, with git's reason, no ref created or moved; the objects written before are reached by no ref, as a plan run's are |
| a rewriting command, with `--apply` | the compare-and-swap lost, the branch having moved meanwhile | 1, the backup ref left and named, the branch as the other writer left it |
| a rewriting command, with `--apply` | git fails to move the branch ref after the backup ref was created | 1, with git's reason, the backup ref left and named |
| a rewriting command but `reword`, with `--apply` | git fails to update the working tree after the ref moved | 1, with git's reason, naming the backup ref and the undo command |

## Losing alternatives

- The hook as a callback type of `git`, called by `git`'s replay: lost to
  `principle@an-operation-in-git-s-terms-is-the-library-s`, since deciding
  which conflicts are acceptable is what a check of the result must find, the tool's.
- The version check of `merge_tree` in the history crate: lost to
  `design@knowledge-architect@git-crate`, since a second caller of
  `merge_tree` would meet no refusal.
- The replay, the reword and the fold composed in the history crate from git primitives; every
  header kept, signatures included: lost to `thread@history-commands@git-write-side`.
- `git rebase -i` with a scripted todo, and `git replay`: lost to
  `thread@history-commands@replay-mechanism`.
- Keeping the ask at git 2.36, the hand procedure staying beside the commands: lost to
  `thread@history-commands@replay-mechanism`.
- `git filter-repo`, `fast-export`/`fast-import` and `commit-tree`: tcfd's design records why each
  lost there; this plan takes none, and a slice that leans on any of those reasons measures it again
  first, per rule 5 of "How the work is done".
- Leaving the regeneration out; calling a `klarch index` from PATH; a separate command applying the
  fixes across the branch; `--exec <command>` per replayed commit: lost to
  `thread@history-commands@generated-files-at-replay`.
- `check` implementing the hook: lost to `thread@history-commands@tree-fixer-home`.
- Widening the hook to a stopped `git rebase` or cherry-pick: declined by the owner in transcript 1, L993.
- An empty commit written and left to the merge to drop: lost to
  `thread@history-commands@taken-in-history-tasks`.
- A blind reimplementation: lost to `thread@history-commands@port-reference`.

## Readings

None: the work implements no external specification. What it reads in git's documentation, source
or release notes is grounding on a tool, and what it measures of git's behaviour goes with the head
it serves, per rule 5 of "How the work is done".

## Premortem

Suppose the milestone shipped and failed. The causes the reply to transcript 1, L993 named, each with the
thread it stresses and its verdict:

| # | cause | thread | verdict |
| --- | --- | --- | --- |
| P1 | The merge-tree loop conflicts on a reorder that `git rebase` with the same todo resolves cleanly, so agents fall back to hand rebases | `thread@history-commands@replay-mechanism` | becomes an acceptance criterion, `acceptance@history-commands@loop-matches-rebase` |
| P2 | The hook regenerates from a tree object differently from a working tree, so a rewritten branch fails the per-commit gate | `thread@history-commands@generated-files-at-replay`, `thread@history-commands@tree-fixer-home` | becomes an acceptance criterion, `acceptance@history-commands@reorder-passes-commits` |
| P3 | A moved commit's diff changes silently while the final tree stays equal, a check tcfd's positional check does not make | `thread@history-commands@replay-mechanism` | a claim of slice 2: each replayed commit's patch-id equals its original's where no conflict arose |
| P6 | A triocfd trap no longer holds, or holds differently, on git 2.40 to 2.53 | `thread@history-commands@port-reference` | a claim of each slice: each trap a decision leans on is measured again, the measurement with the head it serves, per rule 5 |

P3 and P6 fail a test or show in a check, so neither is silent and neither is a tripwire. P1 and P2
would show a decision wrong, and only the built code can judge them.

## Acceptance criteria

### On tcfd's history fixtures, the merge loop and a scripted rebase give the same trees, or the loop's conflict is one the rebase also stops on `##loop-matches-rebase`

Guards `thread@history-commands@replay-mechanism`, the decision that the merge-tree loop replaces a
scripted `git rebase`. Judged at slice 2, `spec@history-commands@replay-and-gather`. The observable
that fires it: on one of the fixtures `scattered`, `contested`, `crossed` and `reverted` of the
reference, rebuilt in the history crate's tests, a reorder for which the loop reports a conflict
and a scripted `git rebase` with the same todo completes, or for which the two give different
trees. Firing reopens `thread@history-commands@replay-mechanism`, with `git replay` as the rival.

### A reorder in a mock project whose commits each regenerate an `index.md` passes `klarch commits` over the whole branch `##reorder-passes-commits`

Guards `thread@history-commands@tree-fixer-home`, the decision that `check` publishes the
generated files of a tree read from git objects and `cli` implements the hook with it. Judged at
slice 2. The observable that fires it: after `move-commits --apply` over such a mock project,
`klarch commits <base>..HEAD` reports a finding on a generated file of a rewritten commit. Firing
reopens `thread@history-commands@tree-fixer-home`.

## Implementation sequence

Each slice is one branch and one pull request, merged before the next begins.

1. [Slice 1: the write side of `git`, the history crate, and `reword`](harvested/write-side-and-reword/README.md):
   the write side, in modules by domain beside those the worktree spec landed, the reword among
   it; the crate, its dispatch where no manifest is found at the three
   sites, the base key, `reword` with a dirty tree admitted, `backups`, `list-large-paths`, and the
   installed text for the reword. Fails alone on: a commit written by `reword`, or the dispatch.
2. [Slice 2: the merge replay, the hook, `move-commits` and `squash-scattered`](replay-and-gather/README.md):
   the split of the part of `check` the hook writes into, move-only; the replay and the fold in
   `git`, floor 2.40, and the working tree brought to the new tip; the hook, `check` publishing the
   function and `cli` the adapter; `move-commits` with its mode onto a new base; `squash-scattered`
   with `--fixups`; the installed text for the fold and the rebase, and the git ask raised to 2.40.
   Fails alone on: a merge of trees, or a regenerated file.
3. [Slice 3: `split-by-path` and `prune-dead-paths`](path-rewrites/README.md). Fails alone on: the
   groups of paths a commit is split by, or the paths a prune removes.

## Order rationale

- Slice 1 before slice 2: slice 2's rewrites write commits and move refs through the write side,
  the backup ref, the plan and `--apply` that slice 1 landed and proved on `reword`, the rewrite
  that changes no tree.
- Slice 2 before slice 3: slice 3's rewrites change trees, so they run the hook and the working-tree
  update that slice 2 lands and proves.

## Defaults awaiting the owner

- **D7. Where `squash-scattered` without `--fixups` places the gathered commit, and its message.**
  Slice 2's design audit met it: no thread decided it, and tcfd's choice is one of several shapes
  that each meet every binding constraint; which serves better weighs the reader of the gathered
  commit against the length of its command line, which no goal ranks. The default, built by
  slice 2, follows tcfd's `squash` at the reference, its option names adapted:
  - `--anchor oldest|newest|<commit>`, `oldest` by default: the gathered commit sits where the
    anchor sat, and the anchor is one of the named commits;
  - its message: the named commits' messages, oldest first, joined by one blank line, byte for
    byte; `--message-file <file>` gives it instead, and `--keep-anchor-message` keeps the anchor's,
    tcfd's `--fixup` renamed, since `--fixups` names the fold; no `-m`, as for `reword`;
  - tcfd's deduplicated trailer block, and its `--no-trailer-block`, dropped: the messages are kept
    byte for byte, as every rewrite of the crate keeps them;
  - tcfd's `--confined-to`, `--allow-detached-notes` and `--allow-other-refs` dropped, as for
    `reword`, `issue@history@the-dropped-options-of-reword-wait-for-triage`.

  The rivals: `newest` by default, which keeps the gathered commit where the last change landed;
  tcfd's trailer block, which merges the trailers of every message into one. Each would change only
  the default of an option and one function of the history crate. The slice merges once the owner
  has ruled, per `primer@question-authority`.

## Harvest

- **This document's own row**, at the commit that deletes it after slice 3's harvest: each later
  consequence below is in the issue entry or the plan document of the later work it names; P1 and
  P2 are reported on once more and judged by the standard of
  `skill@knowledge-architect-planning@acceptance-criteria`; the rules of "How the work is done"
  leave with it, since they bind this milestone alone; and, on the owner's word, once that commit
  has merged into the main branch, the section on the triocfd clones leaves
  `path@knowledge-architect@CLAUDE.local.md` on each machine whose file holds one.
- Each slice's row is in its spec.

## Later consequences

- **The shaping of a branch for review**, `issue@agent-skills@the-workflow-shapes-no-branch-s-work-for-review`:
  its design names the shapes an installed text asks for and the commands that reach them, and
  reopens `design@agent-skills@review-repair-appended-or-folded`, whose premise, as the head states
  the owner's report, no longer holds once worked methods and tools such as these commands ship.
- **The merge predicate**: `issue@xtask@the-merge-predicate-has-no-command`; where the maintenance
  tool keeps a reword or a fold of its own, it calls the published command and keeps only this
  repository's part.
- **The gates' base**: `--require-rebased` could read the manifest's `[history] base`; a later
  decision of the gates.
- **Another command used outside a target project**, such as `transcript`: admitted by the reworded
  goal, owed by none; a work of its own.
- **The fallback (a′)** of `thread@history-commands@git-write-side`, if a later command needs an
  index of its own.
