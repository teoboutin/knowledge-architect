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
  waits. The three defaults of the plan's first review round, D1 to D3 of "Defaults awaiting the
  owner", were put to the owner, who approved them, and they are written into the decided design.
  D4, of the third review round, was put to the owner, who approved it. D5 and D6, of slice 1's
  design audit, were put to the owner, who approved them as "Defaults awaiting the owner" states.
- It was assembled from the transcript of one session. The discussion begins at the owner's message
  that opens "hey, I want to start working on the implementation of the planned rewrite crate", and
  ends at the owner's word on the last checkpoint, "agreed they are rule just for this milestone".
  Find the session by that opening message. It holds eleven messages of the owner, the rounds
  below, each named by its opening words; "the reply to round n" is every message of the session
  between round n and round n+1. Rounds 2 to 4 drafted `goal@branch-work-shaped-for-review`, and
  rounds 6 to 8 reworded `goal@serves-one-kind-of-project`: both goals are written, in their own
  commits on this branch, and this plan records only their consequences on the design. The plan's
  first review round, after the discussion, is "the plan review"; the arguments it added and the
  owner's approval of its three defaults are attributed in the deliberation and in the message of
  the commit that repairs that round. Its second review round is "the plan re-review"; the
  arguments it added are attributed in the deliberation, and its record is in the message of the
  last commit that repairs it. After that round the branch was rebased onto the main branch, which
  had landed the worktree spec, the split of `git`'s source into modules among it; "the rebase
  revision" brought the plan to the record as it landed, its arguments attributed in the
  deliberation and its record in the message of the commit that made it. Its third review round,
  on the rebase revision, is "the third review"; its arguments are attributed in the deliberation,
  and its record is in the message of the commit that repairs it. After it, "the transcript review"
  read the plan against the transcript of the session; its arguments are attributed in the
  deliberation, and its record is in the message of the commit "[plans] Repair of the transcript
  review of the history milestone: D4 ruled everywhere, the rebase mode of `move-commits` confirmed
  by the owner, the fallback (a′) given a home after the milestone, and the reading of the scope
  goal named beside the replay with no hook". Slice 1's design audit is recorded in the message of
  the commit that applies it, whose subject names it. Slice 1's adversarial reviews are recorded in
  the messages of the commits that repair their findings: "the adversarial review of slice 1's
  steps 2 to 4", whose finding H7 this document cites, in the commit "[cli, history, agent-skills,
  testing, plans] A repository nested in a project is governed by no manifest for `history`, and
  the setup snippet's dispatch is run outside every project"; and "the adversarial review of step
  5", two reviews of slice 1's step 5, in the commit "[git, history, testing, cli, plans] `backups`
  and `reword` repaired after the adversarial reviews of step 5: no write through a symbolic ref, no
  backup ref of a symbolic ref or of a non-commit, a grafts file holding nothing, a HEAD on a tag
  refused". `git log --grep` on the words of a subject finds each commit.

| round | the owner's message opens with |
| --- | --- |
| 1 | "hey, I want to start working on the implementation of the planned rewrite crate" |
| 2 | "I agree we should draft this goal before the design" |
| 3 | "q1 agreed" |
| 4 | "q8 you can apply this change without a further goal review" |
| 5 | "taken-in-history-tasks yes, take the whole table in here" |
| 6 | "About the scope goal: I'd like to reword the goal" |
| 7 | "agreed the tool is not built to serve merge commits" |
| 8 | "q11 can apply with no further review needed" (typed while the session was mid-turn) |
| 9 | "Q1: I don't think there is a need to cover" |
| 10 | "One clause to add when grounding on triocfd" |
| 11 | "agreed they are rule just for this milestone" |

The threads and the arguments are in [deliberation](deliberation.md), those of the slices
included, since this document cites each thread a slice carries, per
`skill@knowledge-architect-planning@spec-contents`; no slice has a `deliberation.md`. The
generated lines of the discussion's record search are [the discussion's
search](search/discussion-1.txt), and the trimmed transcript is [the transcript](transcripts/1.txt).

## How the work is done

Read `skill@knowledge-architect-planning@working-a-slice` whole before each slice, and follow it.
This milestone adds the rules of `thread@history-commands@port-reference`, which bind this
milestone alone, on the owner's word in round 11:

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
   merge replay need git 2.40, the rest the checker's 2.36.
6. **A count of what a project's history holds, or of the git features a project uses, triocfd's or
   this repository's, is no ground for a decision here.** None tells what a target project will
   hold, since `goal@serves-one-kind-of-project` says "The kind is these conditions, not the
   projects that exist today". Where triocfd leaves a case unsupported on the ground of such a
   count, the slice states the case and its handling on its own merits: refused with a reason, or
   supported.
7. **A performance measurement is taken under plausible, non-adversarial circumstances**: a branch
   of the size a branch reaches. The owner reported, in round 10, that a branch is never 1000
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
| the dispatch sites | the three places that hand `init` to `cli::init`, then call `cli::locate_typed` and hand `history` to `cli::history` where it finds no manifest of the repository, as slice 1 built them under the decided design of the dispatch: `path@cli@src/main.rs`, `path@agent-skills@snippets/xtask-main.rs` and the crate documentation's example in `path@cli@src/lib.rs`, per `design@cli@init-is-handed-over-before-a-project-is-located` |
| the harvest commit | the commit of a slice that writes its harvest rows into the design homes |
| the scout | `agent@knowledge-architect-code-split-scout`, dispatched on the draft in the reply to round 6 |
| the search | the record search of the discussion, the saved workflow `knowledge-architect-record-search`, run on the draft in the reply to round 6, its verdicts answered in the reply to round 8 |
| the worktree spec | the spec of the permanent worktree slots, which landed on the main branch, its work, its harvest and its deletion, before this branch was rebased onto it, and split `git`'s source into modules by domain; it reads in the history as `path@elsewhere@docs/plans/specs/permanent-worktree-slots/` at the parent of the commit "[plans, agent-skills, testing, knowledge-architect] The spec of the permanent worktree slots leaves, its work landed", and its harvest is the commit "[worktree-pool, knowledge-architect, git, agent-skills, check, cli, mutate, plans] The harvest of the permanent worktree slots: the pool's heads, its Component and names, the git library's owner and its lock, the writer's fourth copy, and every touched head's new member" |
| the slot invariant | the rule of `skill@knowledge-architect-review@review-invariants` that every subagent that works in a worktree works in a slot of `cargo klarch worktree take`, in which no commit is made |
| the closed history issue | `no-published-command-rewrites-a-branch-s-history`, which the commit that adds this plan deletes, since the plan schedules its work; it reads in the history as `path@elsewhere@docs/open-issues/no-published-command-rewrites-a-branch-s-history.md` at that commit's parent, which `git log --diff-filter=D -- <that path>` finds |
| the closed conflict issue | `a-conflict-in-a-generated-file-is-resolved-by-hand`, a question the same commit deletes on the owner's answer in round 9; it reads in the history as `path@elsewhere@docs/open-issues/a-conflict-in-a-generated-file-is-resolved-by-hand.md` at that commit's parent |
| the narrowed xtask issue | `issue@xtask@the-merge-predicate-has-no-command`, which the commit that adds this plan narrows to the merge predicate and renames from `the-reword-the-fold-and-the-merge-predicate-have-no-command` |
| the closed failing-message issue | `a-failing-message-waits-for-a-history-edit-while-work-is-uncommitted`, an issue of `check` that the commit repairing the plan review deletes, its content moved into "What the work is"; it reads in the history as `path@elsewhere@crates/check/docs/open-issues/a-failing-message-waits-for-a-history-edit-while-work-is-uncommitted.md` at that commit's parent |
| P1 to P7 | the causes of the premortem, section Premortem |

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
  revision that is empty or starts with `-`. The floor is git 2.36, per
  `design@git@git-floor-for-commit-trees`. No test lists the public items of `git`: its re-exports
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
- **The manifest**: `Declared`, a private type of `path@model@src/manifest.rs`, holds `[project]`,
  the locations, the registers, `[walk]` and the built-in tables `[agents]`, `[commits]`,
  `[changelog]` and `[history]`, and flattens every other top-level table into `tables`, which phase
  1 refuses unless an extension claims it, per
  `design@model@an-extension-claims-its-manifest-tables`. `CommitsDecl` and `HistoryDecl` are
  `pub(crate)`; `[history] base` names the default base, read by `Manifest::history_base`, per
  `design@history@range-and-base`.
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
- **The tests of the binary**: `path@testing@tests/binary.rs` is past one read, per
  `issue@testing@binary-rs-is-past-one-read`; the dispatch tests of `transcript`, of `worktree` and
  of `history` are in files of their own, `path@testing@tests/transcript.rs`,
  `path@testing@tests/worktree.rs` and `path@testing@tests/history.rs`, with
  `path@testing@tests/history_reword.rs` and `path@testing@tests/history_index_file.rs` beside the
  last.
- **The history tasks today**: this repository's root `CLAUDE.md`, `instructions@git-workflow`
  point 2, runs the reword by `cargo klarch history reword`, admitted while uncommitted changes
  exist, and the fold by `GIT_SEQUENCE_EDITOR=true git rebase -i --autosquash --keep-base origin/main`,
  with hand checks, and bars every other history operation while uncommitted changes exist. The
  installed text asks for a history edit in these sentences of `path@agent-skills@content/`:
  - the review skill, `path@agent-skills@content/skills/review/SKILL.md`: a commit message carrying
    a mistake is repaired, once it is not the newest commit or the tree holds uncommitted work, by
    `{{command}} history reword`, which slice 1 wrote; and the record of a round that leaves no
    repair commit is written in "the message of the branch's last commit, reworded as the bullet
    above repairs a message";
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
- **tcfd**, the reference: the commands `reword`, `squash-scattered`, `move-commits`,
  `split-by-path` and `prune-dead-paths`, each reporting by default and rewriting only with
  `--apply`, and `list-large-paths`, which only reads. Two mechanisms, as the session checked in its
  source in the reply to round 1 (`argument@history-commands@arg-3`): a rewrite on the same trees is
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

**The task, as the closed history issue and the narrowed xtask issue recorded it**, its instances
moved here:

- The workflow asks three history tasks of a session: a conflict-free rebase onto a moved main
  branch with the check that every commit carried over, applying a message the session wrote to a
  commit that is not the newest, and folding a repair into the commit it repairs with the check that
  no content was lost. The owner counted the three as taken in before this discussion.
- In thaum, a project that installs the workflow, from the retrospective files received at the
  intakes of 2026-11-07 and 2026-11-14 and at the intake the closed history issue names "of twenty
  files": three sessions, 2026-11-01 and 2026-11-02, edited a branch's history with no recipe, the
  harness refusing `git rebase -i`; one replayed the branch by cherry-pick, and its first attempt
  amended the wrong commit. Two sessions, 2026-11-13, reworded earlier messages by a hand-written
  loop of `git commit-tree`. A session of 2026-11-14 repaired five earlier messages and one earlier
  tree, the harness refusing an interactive rebase and, in a subagent, `GIT_SEQUENCE_EDITOR` and
  compound git commands; three agents wrote three procedures, and one run lost five heading lines
  of a message to git's comment cleanup.
- In this repository, from the same intakes and a retrospective of 2026-10-31: the reword by hand in
  27 sessions, ten, twelve and five at the three intakes as the narrowed xtask issue counted them at
  the parent of the commit that adds this plan, beside the retrospective of 2026-10-31, each with a
  new script and the two checks of `instructions@git-workflow` point 2; in the narrowing of the
  goals, the count of changed commits read `git range-diff` with the wrong pattern and gave 0 where
  one commit had changed; two scripts left the branch as it was, one whose pattern missed a wrapped
  line and one whose assertion stopped `filter-branch`, each caught by the `range-diff` check alone.
  A fixup of an early commit conflicted, during the autosquash, with a later commit that edited the
  same lines, and the session aborted and appended the repair. A session of 2026-11-01 moved a
  commit to the branch's front when a stricter check landed mid-branch; its scripted sequence editor
  stopped twice on a generated index and left a later commit's index stale. One file of the intake
  of twenty files proposes that a command print what it checked, so that an interrupted run shows
  its state.

**The closed failing-message issue**, its content moved here:

- `primer@checker-model` has `commits` run after each commit, "where an amend still repairs a
  failing message". This repository's root bars `commit --amend` while the tree holds uncommitted
  changes, per `design@knowledge-architect@history-edited-only-with-a-clean-tree`, so a message that
  fails the check with other work in progress waited for a history edit of the whole branch once
  the tree was clean, until `reword`, admitted with a dirty tree, repaired it. `commits --help`
  takes a range and no message file.
- The instance: the session of quick fixes in this repository, 2026-11-08, C2 of its workflow file.
  Two of its messages failed the check after they were committed, one for a bare slug of an entry
  the parent tree holds, one for a path written where a register reference was due, with other work
  still uncommitted; each waited for a history edit of the whole branch.
- The premise it strains: `design@check@one-command-judges-messages-after-the-commit` says "a
  finding in the newest commit's message is repaired by `git commit --amend`", which does not hold
  in a project whose rules bar the amend while work is uncommitted, as this repository's do.
- The three shapes it listed, beside the one this plan takes,
  `thread@history-commands@reword-with-dirty-tree`: an amend of the message alone,
  `git commit --amend --only -F <file>`, admitted in the root's rule; a draft check, `commits`
  taking a message file judged against the staged tree, which brings back
  `rejected@check@commit-msg-hook` and must answer its reason; and no change, the message waiting
  for the clean tree. The tree half of the same question is
  `issue@check@no-head-argues-that-the-checker-runs-from-a-pre-commit-hook`.
- Its closing condition, a shape picked and built, is met by `reword`, which slice 1 built with a
  dirty tree admitted.

**Outside the work**, each with its owner:

- **Shaping a branch's work for review**, which `goal@branch-work-shaped-for-review` asks: the
  commands are generic tools an agent applies to reach the shapes some installed text will ask
  for, which needs judgement no command has, as the owner said in round 4;
  `issue@agent-skills@the-workflow-shapes-no-branch-s-work-for-review` holds that design, and the
  reopening of `design@agent-skills@review-repair-appended-or-folded` with it.
- **The merge predicate and the wait on CI**: `issue@xtask@the-merge-predicate-has-no-command`,
  narrowed by the commit that adds this plan to what this work leaves.
- **A command that resolves a stopped `git rebase` or cherry-pick whose only conflicts are in
  generated files**: not taken in, on the owner's word in round 9, "otherwise there would be no end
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
  owner's word in round 7; every rewrite refuses a range holding one.
- **Other commands made usable outside a target project**, such as `transcript`, which the owner
  called convenient in round 7: admitted by the reworded goal, not owed, and no part of this work.
- **The gates' own base**, `--require-rebased`: a later reader of the manifest's base key, named
  only, under "Later consequences".
- **Moving a commit to the branch's front with regeneration at each step**, the case the closed
  history issue named: covered by `move-commits` with the hook, with no command of its own.
- **The owner's Python tool `git-history-tools`**, which the closed history issue named as the
  port's source: the owner named tcfd's `tcfd history` as the reference in round 1, and this plan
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

**The decisions the work rewrites**, each with the texts its rewrite repairs. Each is a rewrite
that follows from a thread the discussion closed or from the reworded goal, none a reversal of a
decision's ground. The texts are those `cargo klarch show <head>` lists as referencing it whose
wording the rewrite makes partial or false, and those a grep of its changed wording returns
(`grep -rn "but \`init\`"`, `"the one exception"`, `"only with a clean tree"`,
`"Three other crates print"`, `"Its one exception"`, `"2.36 or newer"`, over the tree but the
plans directory); every other site `show` lists cites the head for what the
rewrite leaves true, and the harvest that rewrites the head reads each again. **Every repair the
table gives to slice 1's steps or to slice 1's harvest is done in the tree slice 1 leaves; the one
repair still owed is the half of the `design@knowledge-architect@git-crate` row that names slice
2's harvest**, marked "owed" in the row.

| decision | what changes, and from which thread | the texts repaired, and where |
| --- | --- | --- |
| `design@check@installed-binary-version-check` | "before it dispatches any command but `init`" gains `history` where no manifest is found; where one is found, the refusal applies to `history` like any command (`thread@history-commands@history-in-klarch`) | slice 1's dispatch step: the doc comment of `refuse_another_version` in `path@check@src/commands/mod.rs`, the crate documentation of `path@cli@src/lib.rs` ("before dispatching any command but `init`"), the comments of the match in `path@cli@src/main.rs`, and the setup skill's two sentences in `path@agent-skills@content/skills/setup/SKILL.md` ("Every command but `init`", "before it dispatches any command but `init`"), installed again. Slice 1's harvest: the head itself |
| `design@check@a-foreign-build-is-refused` | where no manifest is found, `history` is refused as `init` is, by `cli::history`, the build-origin comparison made over the top level of the git repository the working directory is in; "Every command is refused" holds where a manifest is found (`thread@history-commands@history-in-klarch`, `argument@history-commands@arg-54`, `argument@history-commands@arg-65`) | slice 1's harvest: the head itself |
| `design@cli@init-is-handed-over-before-a-project-is-located`, split on the main branch from `design@cli@the-commands-are-a-library-module` | the dispatch sites call `cli::locate_typed`, and hand `history` to `cli::history` where it finds no manifest, which makes the build-origin refusal and calls the history crate (`thread@history-commands@history-dispatch-without-manifest`, from slice 1): the head, which states how `init` is handed over before a project is located, gains `history`, on that thread's argument, since its own argument, that `init` creates the project, does not cover it; `design@cli@the-commands-are-a-library-module`, whose command list gains `history`, is a head slice 1 touches | slice 1's dispatch step: `path@cli@README.md` ("Every such binary hands `init` to `cli::init` before it locates a project") and its table of exit codes; the snippet and the example, with the comments of the match in `path@cli@src/main.rs` that cite the head. Slice 1's harvest: the head itself |
| `design@knowledge-architect@build-or-test-tools-outside-klarch` | the fact in its argument, "before it dispatches any command but `init`", is reworded; the argument still holds, since the gates must run where a manifest is broken, while `history` skips the version refusal only where no manifest exists | slice 1's harvest: the head itself, and `rejected@knowledge-architect@gates-command-of-the-checker` in `register@knowledge-architect@rejected`, whose reason restates the same fact |
| `design@agent-skills@pinned-binary-runs-inside-the-project` | a second exception, `klarch history` run from a user-scope install, covered by the head's argument: inside a project with a manifest, `history` still meets the version refusal, so no user-scope install overrides a pin. Recorded directly, with the owner's approval in round 7 in the harvest commit (`thread@history-commands@history-in-klarch`) | slice 1's harvest: the head itself ("`klarch init` is the one exception") |
| `design@knowledge-architect@git-crate` | `history` joins the dependents; the write side joins the operations a tool needs that the checker does not, beside the worktree operations; the history rewriter is no longer unbuilt, so its pointer to `milestone@plans@history-commands`, which replaced the closed history issue's, goes; its weighing of the signals against a split gains why its dependents are not "many new dependencies": a crate that asks git adds one dependency, where the rival, the checker's module made public, would give each such crate a dependency on `check` with the checker's own dependencies, as the design-record auditor drafted at the plan review; and its argument that "the environment and the version floor every question needs are decided once, not by each tool that asks git" gains the floor of `merge_tree`: `git` reads git's version and its `merge_tree` refuses below 2.40 with a typed error, while every other question keeps the floor of 2.36 (`argument@history-commands@arg-61`, slice 2) | slice 1's harvest, done: the head itself; `path@git@README.md`, whose "What it asks" names the writes of the index and of the worktrees, and the crate documentation of `path@git@src/lib.rs`, which names `init_repository` and the worktree operations: each gains the write side. Slice 2's harvest, owed: the floor of `merge_tree` in the head, and the floor of 2.40 in "What it needs and guarantees" of `path@git@README.md`, in the crate documentation of `path@git@src/lib.rs`, which states the floor of each function that needs more than git itself, and in the opening of `path@cli@README.md`, which states "what the tool needs of git, 2.36 or newer" |
| `design@knowledge-architect@a-printed-path-is-spelled-where-it-is-printed` | "Three other crates print a path" gains the history crate, a fourth, which prints each path relative to the repository's top level as git names it, from git's own output, which spells it with `/` on every system, so it needs no spelling function, and `named` of `path@git@src/invocation.rs` stays `pub(crate)`: a public function of `git` that spells a path for what is printed is `rejected@model@path-spelling-in-git`, lost to `principle@an-operation-in-git-s-terms-is-the-library-s` | slice 1's harvest: the head itself |
| `design@knowledge-architect@no-operation-loses-content` | the harvest splits the head: the rule that no operation loses content keeps the slug, and the rule that the branch's own history is edited only with a clean tree goes to a head of its own, `design@knowledge-architect@history-edited-only-with-a-clean-tree`, which gains its argument and the case of a rewrite that changes no tree (`thread@history-commands@reword-with-dirty-tree`, `argument@history-commands@arg-59`); the head's last sentence, that the rule binds a checkout that holds work and a scratch worktree is outside it, per `design@knowledge-architect@scratch-worktree-outside-git-rules`, bounds both rules, so both heads keep it | slice 1's harvest: the head itself, and the new head; this root's `instructions@git-workflow` point 2, its reword procedure rewritten by slice 1's step 6 under `thread@history-commands@installed-text-names-history`, and its citation re-pointed to both heads by slice 1's harvest commit, which creates the new one; `issue@knowledge-architect@a-session-cannot-discard-its-own-draft-by-a-restore`, whose "Its one exception is the finish of a stopped rebase" the new case makes false |

The heads the work or its harvest touches without reversing or rewriting them, such as
`design@knowledge-architect@one-program-for-the-tools` and `design@knowledge-architect@cli-crate`,
are listed in each slice's spec, since its design audit takes them as seeds.

**The search's verdicts whose outcome changed something**, as the reply to round 8 answered them,
and the verdicts the plan review found unanswered:

| entry | verdict | outcome |
| --- | --- | --- |
| `goal@serves-one-kind-of-project` | conflicts | reworded on the owner's word, in its own commit on this branch |
| `principle@ask-by-reliance` | conflicts | its restatement of the scope sentence brought to the reworded goal in the same commit, with that of `design@agent-skills@one-gates-command-ask`, which the search did not grade, and those of `design@agent-skills@maintenance-crate-ask`, `design@knowledge-architect@blocking-jobs` and `design@knowledge-architect@version-lockstep`, which the plan review found |
| `design@check@installed-binary-version-check`, `design@check@a-foreign-build-is-refused`, `design@cli@the-commands-are-a-library-module`, `design@knowledge-architect@build-or-test-tools-outside-klarch` | conflicts | rewritten, per the table above; the third's part on how `init` is handed over now `design@cli@init-is-handed-over-before-a-project-is-located`, split from it on the main branch |
| `git-is-asked-through-one-module`, `design@knowledge-architect@git-crate`, `design@knowledge-architect@checker-asks-git-through-the-crate`, `design@agent-skills@module-split-guidelines` | conflicts | the first rewritten on the main branch by the worktree spec's harvest as `design@git@git-is-asked-through-invocation`, beside `design@git@operations-in-modules-by-domain`, and the third and the fourth argued again or re-pointed there; `design@knowledge-architect@git-crate` rewritten, per the table above; the third gains the history crate at slice 1's harvest, a head slice 1 touches |
| `design@knowledge-architect@a-printed-path-is-spelled-where-it-is-printed` | conflicts | gains the history crate |
| `design@knowledge-architect@version-lockstep` | conflicts, with an owner question | the session argued that it stands (`argument@history-commands@arg-37`), so the owner question became none; its restatement of the goal and that reason are written in the commit that rewords the goal |
| `design@git@index-file-variable-kept`, `issue@check@no-head-argues-that-the-checker-runs-from-a-pre-commit-hook` | conflicts; depends-on | the second bears only on the fallback (a′) of `thread@history-commands@git-write-side`, the first on it and on every history command, which refuses the variable as a member of the head's rule; the shape taken, (b), rewrites neither |
| `history-rs-is-past-one-read`, `commands-mod-rs-holds-two-parts-that-change-apart`, two issues of `check` | trigger-met | slice 2 splits, move-only, the part of the two files `thread@history-commands@tree-fixer-home` writes into, before writing, and weighs a further split of each; the commit repairing the plan review closes both into slice 2's step 1, which holds their measurements and their closing conditions |
| `issue@testing@binary-rs-is-past-one-read` | trigger-met | slice 1 put the tests of `history`'s dispatch in files of their own, `path@testing@tests/history.rs` among them, as `transcript`'s were, and argued the rest in the commit of its step 3 |
| the closed failing-message issue | trigger-met | answered by `thread@history-commands@reword-with-dirty-tree`, a fourth shape beside the three it lists; the commit repairing the plan review closes it into "What the work is", since slice 1 schedules the shape |
| the closed history issue | closes | its last condition, that installed text names the commands, became `thread@history-commands@installed-text-names-history`; it closes in the commit that adds this plan, which schedules it, its leads moved here |
| `the-reword-the-fold-and-the-merge-predicate-have-no-command`, now `issue@xtask@the-merge-predicate-has-no-command` | touches (the draft wrongly said closes) | narrowed, in the commit that adds this plan, to the merge predicate, and renamed |
| the closed conflict issue | touches | the owner's answer in round 9 declines the task; it closes in the commit that adds this plan |
| `issue@knowledge-architect@four-leads-for-new-decisions-from-the-principle-judges` | trigger-met | leads 3 and 4 stay open: this work applies `design@knowledge-architect@one-program-for-the-tools` and `design@knowledge-architect@checker-asks-git-through-the-crate` as they stand and states no principle; turning either into a principle's rule is a decision about every tool |
| `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data` | worsens | respected: the history crate's typed commands print as the others do, one more site for that issue's later conversion |
| `issue@knowledge-architect@the-target-project-and-its-asks-are-stated-to-no-adopter` | worsens | respected: the history crate's README states the conditions under which it is guaranteed, as every published crate's README will, and that it also runs outside a target project with no guarantee |
| `principle@an-operation-in-git-s-terms-is-the-library-s` | constrains (respect), unanswered until the plan review | `git` gains the reword, the fold and the replay as one function each (`argument@history-commands@arg-50`) |
| `design@knowledge-architect@no-operation-loses-content`, against `backups` | constrains (respect), unanswered until the plan review | `backups` drops by age only a backup ref whose commits another ref holds (`argument@history-commands@arg-57`); the third review found the drop by name of a backup holding a commit no other ref holds still losing content, and `--drop` refuses it, the default D4 (`argument@history-commands@arg-74`) |
| `design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file`, against `prune-dead-paths` and `split-by-path` | constrains (respect), unanswered until the plan review | a commit the rewrite would empty is reported, and `--apply` refuses while one exists (`argument@history-commands@arg-55`) |

The other verdicts ask the design to respect an entry, and it does: [the discussion's
search](search/discussion-1.txt).

## Criteria

### A command ships only for a task the owner took in `##taken-in-only`

Binding. Source: `goal@tasks-a-tool-does-better-are-the-tool-s`. Satisfied by
`thread@history-commands@taken-in-history-tasks`, the owner's word in round 5.

### No run loses content: no commit is dropped that no other ref holds, and nothing the working tree or the index holds is lost `##no-content-lost`

Binding. Source: `design@knowledge-architect@no-operation-loses-content`,
`principle@a-tool-s-writes-lose-nothing-the-project-wrote`. Satisfied by
`thread@history-commands@old-head-kept`, whose `backups` drops, by age or by name, only a backup
ref whose commits another ref holds (D4), `thread@history-commands@report-before-apply`, the working tree brought
to the new tip after a tree-changing rewrite (`thread@history-commands@replay-mechanism`) and, for
`reword` with a dirty tree, P4's claim of slice 1.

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

Binding, from the owner's argument in round 5 (`argument@history-commands@arg-21`) and
`primer@branch-commits`. Satisfied by `thread@history-commands@generated-files-at-replay` and judged
by `acceptance@history-commands@reorder-passes-commits`.

### The output is concise, with no colour, and holds what an agent needs to judge its operation `##concise-output`

Weighed, from the owner's statement in round 5 (`argument@history-commands@arg-18`). Satisfied by
`thread@history-commands@report-before-apply`.

### Nothing is built only for a state outside the asks, beyond what the scope goal admits `##scope-goal`

Binding. Source: `goal@serves-one-kind-of-project`. Unmet by the owner's proposal of round 5 under
the goal as it stood; met under the goal as reworded in round 8, by
`thread@history-commands@history-in-klarch`.

### Convenient and safe for an agent `##convenient-and-safe`

Weighed, from the owner's statement of scope in round 1. Met: one call per task, the plan read
before the rewrite, the result verified before the branch moves, a backup ref and an undo command.

## New names, in one place

Illustrations of a shape, not authority: each name and signature may change at the slice that
builds it, and the slice's commit says why.

```text
# The crate (slice 1)
crates/history/                      package knowledge-architect-history, Component `history`
crates/history/src/lib.rs            typed API, no clap type: run(top, command, configured_base),
                                     the entry every command shares, handed the repository's top
                                     level, over Command, one variant per command, each with its
                                     arguments' type; refuse_index_file; it also publishes component_dir,
                                     CRATE_DIR and PACKAGE, as every crate the binary links does,
                                     for the hand lists of crates/cli/src/main.rs
crates/history/docs/design.md        the crate's design home (created)
crates/git/docs/grounding/git.md     readings of git's documentation and release notes that the
                                     write side's decisions lean on, rule 5; a measurement of git
                                     is in the head it serves
crates/cli/src/cli/history.rs        the declarations of `klarch history`, as cli/transcript.rs
Command::History                     the variant of cli::Command, in crates/cli/src/cli/mod.rs; it
                                     joins the dispatch match of cli::run, for the path where a
                                     manifest is found; the pre-check ends with `_ => {}` and needs
                                     no arm unless history's arguments hold a refused combination

# The commands (slice of each)
klarch history reword (--message-for <commit> <file>)... | <commit> --message-file <file>
                                 (1)  replace the message of commits of the range, each read byte
                                      for byte from its file; trees unchanged (D5)
klarch history backups [--older-than <n>d] [--drop <ref>...] [--apply]
                                 (1)  list every backup ref, by default; --older-than <n>d selects
                                      those older than n days whose commits another ref holds;
                                      --drop names refs one by one, and refuses one holding a
                                      commit no other ref holds (D4); either drops only with
                                      --apply; no --base
klarch history list-large-paths [--min-bytes <size>]
                                 (1)  read-only: blobs the range adds at or above the size, each
                                      with its paths and the commits that introduce them, alive or
                                      dead at HEAD; the size 512 KiB by default, with a K, M or G
                                      suffix (D6)
klarch history move-commits      (2)  move named commits after a destination; --onto <base>: the
                                      whole range onto a new base (the rebase onto a moved main)
klarch history squash-scattered  (2)  gather named commits into one; --fixups: each fixup!, amend!
                                      and squash! commit of the range into its target
klarch history split-by-path     (3)  split commits into one commit per path group
klarch history prune-dead-paths  (3)  remove from every commit paths the range adds and deletes
--apply                               every rewriting command, and backups: write; without it, the
                                      plan only
--base <rev>                          every command but backups: the base, over the manifest's key

# The dispatch (slice 1)
FindError { NotFound, Unreadable(String) }       crates/model/src/manifest.rs; Display gives the
                                                 text Manifest::find gives today; re-exported by
                                                 cli, and by check where its facade re-exports the
                                                 manifest's types, so a binary written against cli
                                                 alone matches NotFound
Manifest::find_typed(start) -> Result<Manifest, FindError>
                                                 beside Manifest::find, which keeps its signature
                                                 and maps the error to its text; its walk asks
                                                 each directory with a stat that tells absence
                                                 from an error, an error being Unreadable, where
                                                 Manifest::find's is_file() reads every stat
                                                 error as no manifest
cli::locate_typed() -> Result<Manifest, FindError>
                                                 beside cli::locate, which keeps its signature; a
                                                 working directory that cannot be read is
                                                 Unreadable, so refused
cli::history(args, libraries, packages) -> Result<ExitCode, String>
                                                 as cli::init is: called where
                                                 history_without_manifest answers true; refuses a
                                                 foreign build over the top level of the
                                                 repository the working directory is in, then runs
                                                 the history crate; with no repository, refused,
                                                 exit 2
cli::history_without_manifest(found: &Result<Manifest, FindError>) -> bool
                                                 the guard of each dispatch site's arm: true for
                                                 NotFound, for a manifest above the top level of
                                                 the git work tree or with no work tree, and while
                                                 GIT_INDEX_FILE is set, asking git nothing; false
                                                 for Unreadable and a manifest of the repository
git::top_level(dir) -> io::Result<Option<PathBuf>>   crates/git/src/repository.rs; rev-parse
                                                     --show-toplevel; Ok(None) outside a work
                                                     tree, a bare repository included, asked by
                                                     inside_work_tree first, since --show-toplevel
                                                     exits 128 in both

# The manifest (slice 1)
[history]                            a built-in table of Declared in crates/model/src/manifest.rs,
                                     refusing unknown keys as CommitsDecl does; an extension that
                                     registers a table named `history` gets "[history] is missing,
                                     and an extension this binary registers reads it" on every
                                     run, and a [history] holding its keys fails the parse, which a
                                     changelog entry states
base = "origin/main"                 the default base, a revision; read by cli, passed to the
                                     typed API
Manifest::history_base(&self) -> Option<&str>    its accessor

# The backup ref (slice 1)
refs/klarch-history/<command>/<branch>/<UTC time, YYYYMMDDTHHMMSSZ>
refs/klarch-history/<command>/<branch>/<UTC time>-<n>     where the name exists, n from 2

# The git write side and its reads, each an Invocation run by Invocation::run, every writing one
# with -c gc.auto=0, in modules by domain per `design@git@operations-in-modules-by-domain`: three
# new modules, and the reads in the existing module of their domain. The items not marked (2) are
# built by slice 1, and their lines below state the code as it stands; the code and its doc
# comments are the authority, these lines a summary
crates/git/src/objects.rs                        git objects read and written raw
  ObjectId                                       a full hex object id
  ObjectKind                                     the kind a tree entry's mode names
  TreeEntry { mode, kind, id: ObjectId, name }   one entry of a tree, a type of its own: EntryKind
                                                 of Entry has no tree kind and is matched
                                                 exhaustively by extensions, and SnapshotEntry
                                                 comes from ls-tree -r, which lists no tree
  CommitObject                                   a commit object's bytes as git stores them
    CommitObject::parse(raw) -> io::Result<CommitObject>
                                                 public: a caller holding an object's bytes from
                                                 elsewhere builds one with no git, as the unit
                                                 tests of reword_refusals and of the history
                                                 crate's plan do
    CommitObject::rewritten(&self, tree, parents, message) -> CommitObject
                                                 every other header kept byte for byte, the
                                                 signature headers gpgsig and gpgsig-sha256
                                                 dropped where anything changes
  read_commit_object(root, id) -> io::Result<CommitObject>
                                                 git --no-replace-objects cat-file commit, so a
                                                 replace ref hides no parent; the merge refusal
                                                 reads each commit's parents from it
  write_commit_object(root, &CommitObject) -> io::Result<ObjectId>
                                                 hash-object -w -t commit --stdin
  read_tree_entries(root, tree) -> io::Result<Vec<TreeEntry>>
                                                 git --no-replace-objects cat-file --batch
  make_tree(root, entries) -> io::Result<ObjectId>   mktree -z, one level
  TreeChange::Put { path, mode, id } | TreeChange::Remove { path }
  write_tree(root, base: Option<&ObjectId>, changes: &[TreeChange]) -> io::Result<ObjectId>
                                                 every level a change reaches written again by
                                                 make_tree, deepest first; a clash of paths
                                                 refused before any write
crates/git/src/refs.rs                           refs read, created, moved and deleted; every
                                                 function answers io::Result, a failed git an
                                                 Err with git's reason, per
                                                 `design@git@failed-git-is-an-error`
  move_ref(root, name, new, old)                 update-ref --no-deref <name> <new> <old>,
                                                 compare-and-swap
  create_ref(root, name, id)                     update-ref --no-deref <name> <id> "", must not
                                                 exist
  create_unique_ref(root, name, id) -> io::Result<String>
                                                 the first free name of <name>, <name>-2, ...,
                                                 by create_ref; the backup ref's suffix
  delete_ref(root, name, old)                    update-ref --no-deref -d <name> <old>; each write
                                                 writes the ref it names, never a symbolic ref's
                                                 target, which the adversarial review of step 5
                                                 saw `backups` delete through a symbolic ref
  list_refs(root, prefix) -> io::Result<Vec<ListedRef { name, id, object_type, symref }>>
                                                 for-each-ref
  current_branch(root) -> io::Result<Option<String>>   symbolic-ref -q HEAD; Ok(None) when git
                                                 exits 1, a detached HEAD, and where HEAD's
                                                 target lies outside refs/heads/; Err on any
                                                 other failure
  ref_last_moved(root, name) -> io::Result<Option<SystemTime>>   the date of its newest reflog
                                                 entry, read by `git reflog`, never through
                                                 git_path, which refuses GIT_INDEX_FILE; Ok(None)
                                                 where the reflog holds no entry
  full_ref_name(root, revision) -> io::Result<Option<String>>
                                                 rev-parse --verify --symbolic-full-name
                                                 --end-of-options; the history crate asks it of
                                                 HEAD alone
  noted_objects(root, notes_ref) -> io::Result<Vec<ObjectId>>   git notes --ref=<ref> list
crates/git/src/rewrite.rs                        the rewrites composed of objects and refs
  check_message(message) -> Result<(), MessageError>   pure: refuses a message holding a NUL byte;
                                                 reword_refusals calls it, so the plan run, which
                                                 writes nothing, and reword both refuse it
  reword_refusals(base, commits: &[(ObjectId, CommitObject)], messages) -> Vec<RewordError>
                                                 pure, every check a reword makes before it
                                                 replays, in the order found: an empty range;
                                                 each commit whose stored object does not name
                                                 exactly one parent, the commit before it or
                                                 base for the first; each message check_message
                                                 refuses; each named commit outside the range.
                                                 The history crate's plan run and reword both
                                                 call it over the same objects
  reword(root, base, commits, messages) -> Result<Rewritten, RewordError>
                                                 the same-tree replay of a message change: reads
                                                 each commit by read_commit_object, returns the
                                                 first refusal of reword_refusals before any
                                                 write, then writes each commit by rewritten
  RewordError::{EmptyRange, NotInRange, Message, NotLinear, Git}
  Rewritten { head: ObjectId, signatures_dropped: Vec<ObjectId> }
                                                 the new head, and each old commit whose rewrite
                                                 dropped its signature headers, which the run names
  fold(root, range, folds) -> Replay        (2)  each fixup into its target, as the same step API
                                                 as replay: one merge_tree per step, the caller
                                                 deciding which conflicts it accepts and calling
                                                 the hook before each write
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
  update_worktree(root, old, new)           (2)  read-tree -u -m <old> <new>, after the ref moves;
                                                 refuses while GIT_INDEX_FILE is set, as the
                                                 worktree operations do
crates/git/src/history.rs                        existing: the reads of history
  merge_base(root, a, b) -> io::Result<Option<ObjectId>>   merge-base; Ok(None) where git
                                                 exits 1, no merge base
  added_blobs(root, base, head) -> io::Result<Vec<AddedBlob { id, size, paths: Vec<AddedPath { path, commits }> }>>
                                                 the blobs of the base's tree, read by
                                                 git --no-replace-objects ls-tree -r -z
                                                 --full-tree <base>, excluded; the range read by
                                                 git --no-replace-objects -c
                                                 log.showSignature=false log --raw --no-renames
                                                 --no-abbrev -z --first-parent
                                                 --diff-merges=first-parent --no-relative
                                                 --reverse --format=%H <base>..<head> --; sizes
                                                 by git --no-replace-objects cat-file
                                                 --batch-check; rev-list --objects names a blob
                                                 once, under one path, with no introducing commit
  commits_with_parents(root, base, head) -> io::Result<Vec<(ObjectId, Vec<ObjectId>)>>
                                                 git --no-replace-objects rev-list --parents
                                                 --reverse --topo-order <base>..<head> --: the
                                                 commits of the range; a grafts file still hides
                                                 a merge from it, so the merge refusal reads
                                                 read_commit_object
  commits_only_reached_by(root, tip, excluded_prefix) -> io::Result<Vec<ObjectId>>
                                                 the commits of a backup ref no holder reaches,
                                                 the holder test of backups: git
                                                 --no-replace-objects rev-list --stdin, with
                                                 GIT_GRAFT_FILE=/dev/null, its stdin the tip and
                                                 one ^<id> line per holder, named explicitly
                                                 rather than by --all: every ref list_refs gives
                                                 under refs/ whose own name and, for a symbolic
                                                 ref, whose %(symref) lie outside the prefix; the
                                                 HEAD of each worktree from
                                                 git worktree list --porcelain -z that names a
                                                 commit and is detached or whose branch lies
                                                 outside the prefix; and for a bare main
                                                 worktree, main-worktree/HEAD
crates/git/src/repository.rs                     existing: the questions about a repository
  top_level(dir), in "The dispatch" above
  is_shallow(root) -> io::Result<bool>           rev-parse --is-shallow-repository
  resolve_revision(root, revision) -> io::Result<Resolved { commit: ObjectId, ref_name: Option<String> }>
                                                 one run of git rev-parse <revision>
                                                 --symbolic-full-name <revision> --, giving the
                                                 object and the full name of the ref the revision
                                                 names, then the object peeled to its commit; a
                                                 revision that is empty or starts with - refused
                                                 before git runs; the history crate resolves the
                                                 base by it, once
  worktree_clean(root) -> io::Result<bool>  (2)  git --no-optional-locks status --porcelain -z,
                                                 untracked files included; keeps GIT_INDEX_FILE;
                                                 the clean-tree check
  version(root) -> io::Result<GitVersion>   (2)  git --version, parsed: which git serves the
                                                 repository, beside top_level
crates/git/src/invocation.rs                     existing: Invocation
  Invocation::arguments(&self) -> &[OsString]    #[cfg(test)] pub(crate): the arguments an
                                                 Invocation carries, for slice 1's claim C5;
                                                 crate-visible and compiled in tests alone, so no
                                                 public item is made for a test, per
                                                 `path@git@CLAUDE.md`
crates/git/src/lib.rs                            re-exports each public item
The test access of slice 1's claim C5, `-c gc.auto=0` on every writing invocation slice 1 adds: each
writing function it adds builds its Invocation through a private function of its module that returns it unrun,
which a unit test of that module reads through Invocation::arguments

# The hook (slice 2), a trait of the history crate, called by the history crate
pub trait TreeFixer {
    fn is_generated(&self, path: &[u8]) -> bool;
    fn regenerate(&self, root: &Path, tree: ObjectId) -> io::Result<ObjectId>;
}
# check publishes the generated files of a tree read from git objects, its extensions prepared
# with Purpose::Index; how it reads a bare tree, a tree variant of Source or the tree written as a
# commit first, is slice 2's design audit's; cli holds the adapter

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
Declared (private), CommitsDecl (pub(crate)), Manifest::find    crates/model/src/manifest.rs
```

## Decided design

### Every command of the port ships, beside the backups command

From `thread@history-commands@taken-in-history-tasks`. The owner took in, in round 5, the whole
table the session showed: `reword`, the fold of `fixup!` commits, the rebase onto a moved main with
the check that every commit carried over, `move-commits`, `squash-scattered`, `split-by-path`,
`prune-dead-paths` and `list-large-paths`. `backups` serves `thread@history-commands@old-head-kept`.
The fold and the rebase are modes of other commands, per `thread@history-commands@fold-shape`.

- Every command, read against tcfd: nearest rival, the three tasks already taken in alone; defeating
  fact: the owner's word in round 5, which takes the tasks in.
- The commands are generic tools, each judged by what it does to a history: they shape nothing by
  themselves, since shaping a branch for review needs a judgement no command has, as the owner said
  in round 4.
- A rewrite that would leave a commit changing no file reports that commit in its plan, and
  `--apply` refuses while one exists, naming it: GitHub's rebase merge drops such a commit, and its
  message with it, per `design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file`.
  `prune-dead-paths` and `split-by-path` can produce one, and so can `squash-scattered --fixups`,
  for a fixup that undoes its target's change; slice 2's design audit judges whether
  `move-commits` onto a new base can, for a commit whose change the new base already holds
  (`argument@history-commands@arg-55`, `argument@history-commands@arg-69`). Rival: write the empty commit and let the merge drop it.
  Defeating fact: its message, which can carry a record, would not reach main, and no check of the
  branch says so.

### The crate is `knowledge-architect-history`, in crates/history, and the command `klarch history`

From `thread@history-commands@history-names`. The owner's name, in round 1, over the planned
`rewrite`.

- The name `history`. Rival: `rewrite`, the issue's planned lead. Defeating fact: the scope holds
  read-only queries, such as `list-large-paths`, which rewrite nothing.
- A crate of its own. Rival: the queries hosted in `query`. Defeating fact:
  `design@knowledge-architect@query-crate` covers "a project's record, or the changelogs of its
  dependencies"; the blobs of a branch are neither. The scout read every Component's purpose head
  and found none that covers the commands (`argument@history-commands@arg-33`).
- `git` is taken by the library. `check`'s private module `history`, `path@check@src/commands/history.rs`,
  is no collision, since no anchor or package takes its name.
- The crate depends on `git` alone among the crates of the workspace; a dependency from outside the
  workspace, such as a regular-expression engine for an option of tcfd's `reword` that takes one,
  is argued at the slice's design audit in the inventory of rule 3, or the option is adapted or
  dropped there, as `worktree-pool` depends on `serde_json` beside `git`; the time in a backup
  ref's name is read from the standard library's clock. It prints through a copy of the writer, a fifth copy beside
  those of `check`, `query`, `transcript` and `worktree-pool`, per
  `design@knowledge-architect@a-copy-of-the-writer-per-crate` (`argument@history-commands@arg-63`,
  `argument@history-commands@arg-73`).
  Rival: a dependency on `check`, for its writer. Defeating fact: the crate serves repositories with
  no manifest, and builds and runs without the model; a dependency on `check` brings the model's
  parse into its build, which `design@git@the-library-brings-no-parse-of-the-model-into-a-tool-s-build`
  keeps out of a tool's build for the same reason. The writer copy's argument, a copy for each crate
  that may depend on nothing of the checks, then covers the history crate, as it covers
  `worktree-pool`, whose head `design@worktree-pool@pool-depends-on-git-alone` argues the same ground;
  `design@knowledge-architect@a-copy-of-the-writer-per-crate` names the crate among its five sites,
  and `design@knowledge-architect@a-typed-command-prints-and-returns-its-code` among its crates, as
  slice 1's harvest wrote them.
- A failed git is exit 2 in the history crate, never read as an empty answer: an empty `list_refs`
  would read as no other holder of a backup ref's commits, against
  `criterion@history-commands@no-content-lost`, and code 2 is the run that could not answer, per
  `principle@exit-code-ladder`. The rule is `design@history@history-reads-a-failed-git-as-exit-2`,
  which slice 1's harvest wrote. The crate does not join `principle@failed-git-or-cargo-is-an-error`, whose rule and
  argument cover a verdict on a project's documents, under `goal@documentation-stays-consistent`.

### The commands are subcommands of `klarch`; `history` runs where no manifest is found, refused there as `init` is, and is refused like any command where one is

From `thread@history-commands@history-in-klarch`. Conditions:

- `klarch history` is a variant of `cli::Command`, `Command::History`, so every binary that
  flattens it offers it.
- Each dispatch site runs `cli::locate_typed` first, which tells "no manifest found" from "a
  manifest found but unreadable", by the typed error `FindError` of New names; a working directory
  that cannot be read is `Unreadable`, and refused. `Manifest::find` and `cli::locate` keep their
  signatures beside the typed forms, so no extension binary's build breaks
  (`argument@history-commands@arg-66`).
- Where no manifest is found, a binary hands `history` to `cli::history`, as it hands `init` to
  `cli::init`. So it does where the manifest found lies above the top level of the git work tree
  the working directory is in, or where the working directory lies in no work tree: a manifest
  counts for `history` only where its root lies in that work tree, at or below its top level, and
  one above it is another repository's, as a project's manifest is over a repository of its own,
  no submodule, nested in its directory. Ground: `[history] base` names a ref of the manifest's own
  repository, and the pin guards the outer project's records, none of which the inner repository
  holds; a run there governed by the outer manifest read the outer base and met the outer pin's
  refusal, finding H7 of the adversarial review of slice 1's steps 2 to 4.
  `cli::history` makes the build-origin refusal, which compares where the binary and
  its libraries were compiled, per `design@check@a-foreign-build-is-refused`, over the top level
  of the git repository the working directory is in, read by `git::top_level`; with no
  repository, the history command is refused anyway, exit 2. Then it calls the history crate, with
  no version refusal, since no pin exists to read. The hook is then absent
  (`thread@history-commands@generated-files-at-replay`), and the base comes from the argument
  alone (`argument@history-commands@arg-54`, `argument@history-commands@arg-65`). A binary links
  the history crate through `cli` alone, so the setup snippet gains no dependency.
- Where a manifest at or below the top level is found, `history` is refused like every other
  command: a build from another checkout, and a version other than the pin, each exit 2. A manifest found but unreadable is
  refused like any command, exit 2.
- Either way, `cli` hands the history crate the top level of the repository the working directory
  is in, read by `git::top_level`, never the manifest's root, and the crate prints each path as git
  names it, relative to that top level, from git's own output, which spells it with `/` on every
  system, so no spelling function is needed. Rival: the manifest's root where a
  manifest is found. Defeating fact: the range, the refs and the paths of the commits are the
  repository's, and git names each path from the top level; where the manifest sits below the top
  level, a commit of the range can change a path outside the project's directory, which has no
  spelling relative to the project's root.
- `Manifest::find_typed`, `FindError` and `cli::locate_typed` are additions defined in `model`,
  which is internal, and reached at `knowledge_architect::…`: `cli` re-exports `FindError`, so that
  a binary written against `cli` alone, as the setup snippet's is, matches `NotFound` through it,
  and `check` re-exports it where its facade re-exports the manifest's types. The consumer meets
  them through `cli`, whose changelog gets a New features entry, class minor, per
  `design@knowledge-architect@changelog-entries` and
  `design@knowledge-architect@entry-owning-component`; `klarch history` is a New features entry of
  `cli`, and `[history] base` one of `cli` too, the manifest being the tool's interface.
- The arguments:
  - `goal@serves-one-kind-of-project`, as reworded on the owner's word in rounds 6 and 8, admits
    "What knowledge-architect provides for a target project may also be made usable outside a
    target project or where a project does not follow an ask, doing there what it does for a target
    project", and "a use that follows what knowledge-architect asks comes first wherever the two
    compete": the version refusal stays in a project that has a manifest.
  - The owner's case, in round 6: `klarch` is installed at user scope on the owner's machines,
    since that is how `klarch init` starts a new project, and the owner wants the history part
    usable elsewhere through the same command.
  - The commands are subcommands of `klarch` per `design@knowledge-architect@one-program-for-the-tools`.
    Rival: a separate program, or a library the maintenance crate calls. Defeating fact:
    `rejected@knowledge-architect@one-program-per-tool`, a command of `klarch` reaches every
    project by its pin move alone. The owner's doubt, in the history issue, that the commands are
    off the subject of a documentation binary, is a cost of `--help`'s readability that no goal
    ranks against reach.
  - The build-origin refusal where no manifest is found. Rival: no refusal, on the ground that no
    tree exists to compare against. Defeating fact: the refusal compares over PATH for `init`
    already, where no manifest exists either, per `design@check@a-foreign-build-is-refused`, and a
    binary built from another checkout runs that checkout's code wherever it runs. `history` takes
    no directory argument; the repository whose history it rewrites is the tree it compares over.
- A user-scope `klarch history` is a second exception of
  `design@agent-skills@pinned-binary-runs-inside-the-project`, which the head's argument covers:
  inside a project with a manifest, `history` still meets the version refusal, so no user-scope
  install overrides a pin. The owner approved it in round 7.
- The history tools are not built for merge commits, on the owner's word in round 7: a failure on a
  repository with merge commits stays no defect.
- The version refusal for `history` in a project of the owner's that pins another version stays,
  a case the goal's boundary named in the reply to round 7.

### `git` gains a raw commit-object reader and writer, trees by `cat-file --batch` and `mktree`, ref moves by compare-and-swap, the reword, the fold and the replay as one function each, and `gc.auto=0` on every writing invocation

From `thread@history-commands@git-write-side`, shape (b), reopened by the plan review and closed
again argued (`argument@history-commands@arg-50`, `argument@history-commands@arg-51`). Conditions:

- A commit object is read raw and written back with only `tree` and `parent` changed, and, for
  `reword`, the message replaced; its signature headers, `gpgsig` and `gpgsig-sha256`, are dropped,
  since a signature over changed bytes certifies nothing, and the run prints a warning naming each
  commit whose signature it dropped; every other header, and the message but for `reword`, is kept
  byte for byte. `reword` and the replay's finish answer, beside the new head, each old commit
  whose signature was dropped, `Rewritten` of New names, which the history crate prints. A commit
  whose tree, parents and message do not change is not rewritten, and keeps its id and its
  signature. tcfd's design rejects `commit-tree` because it drops every other header,
  and drops the signature headers for the same reason as here.
- A message holding a NUL byte is refused before any object is written, with a message naming the
  commit, whatever git's version: since git 2.40 `hash-object` checks a commit with its fsck code,
  per lines 226-227 of the release notes of 2.40.0, and tcfd measured on 2.43 that it refuses such
  a message, while below 2.40 the writer would write it; so `git` checks the message itself
  (`argument@history-commands@arg-70`), in a pure function, `check_message`, that
  `reword_refusals` calls, so `reword` refuses the message before any write, and the plan run of
  the history crate, which writes nothing, refuses it too.
- A tree is read with `cat-file --batch` and written with `git mktree`, one level per changed
  directory, by `git`'s `write_tree`; building a tree touches no index, so
  `design@git@index-file-variable-kept` stays as it is for it. The working-tree update of slice 2
  writes the index `GIT_INDEX_FILE` names, which the decided design of the replay answers.
- A ref moves by compare-and-swap, `update-ref <ref> <new> <old>`; a lost swap is reported, never
  forced. The backup ref is created with `update-ref <ref> <id> ""`, which fails where it exists,
  and a name that exists takes the suffix `-<n>`, n from 2.
- Rewording the messages of a range, folding fixup commits into their targets, and replaying a list
  of commits onto a parent are each one function of `git`, per
  `principle@an-operation-in-git-s-terms-is-the-library-s`. The history crate chooses which commits,
  in which order, with which messages, and what the check after the rewrite must find. The replay
  and the fold each return, per commit, the merged tree or the conflicted paths to their caller,
  through the one step API of New names, `fold` being one function of `git` that answers that
  API; the history crate decides which conflicts are acceptable, and calls the hook,
  since the principle gives the tool "what a check of the result must find"
  (`argument@history-commands@arg-60`). `git` defines no callback type and depends on no crate of
  the workspace, and `cli` implements the hook over `check`, with no edge from `git` to `check`.
- A revision the caller gives is resolved once, per `design@history@a-revision-is-resolved-once`.
  The base is resolved by `resolve_revision` of `path@git@src/repository.rs`: one run of
  `git rev-parse <base> --symbolic-full-name <base> --` gives its object and the full name of the
  ref it names, `Resolved`, the object then peeled to its commit; a base that is empty or starts
  with `-` is refused before git runs, since its first mention stands before any option, and a ref
  whose short name starts with `-` is named by its full name. The plan's line on the base,
  `base_line` of `path@history@src/range.rs`, takes the resolved full name and reads that ref's
  reflog, never handing git the base again. Rival: the base resolved by `commit_of`, then its ref
  by `full_ref_name`, two runs. Defeating fact: a ref moved between the two gives a plan the commit
  of one state and the ref name of another. Each commit named, to `reword` and to the commands of
  slice 2, is resolved by the existing `commit_of` of the same module, which resolves it bare, then
  peels the full object name to a commit, with `--end-of-options`. Each answers every failure as an
  `Err` carrying git's reason, per `design@git@failed-git-is-an-error`; a revision that names
  nothing is then the refusal of an argument, exit 2. `rev_parse` answers `None` for every failure
  of git, per `issue@git@rev-parse-answers-none-for-every-git-failure`, so no history command uses
  it. Rival: a new `rev-parse --verify --quiet <rev>^{commit}`. Defeating fact: the peel joins a
  `:/<text>` revision's search text, so such a revision would name nothing, and it passes no
  `--end-of-options`. Every later invocation takes the resolved hex ids or the resolved full name,
  and a name given to `--drop` is matched against `list_refs` first, so no caller's word reaches
  git as an argument after its resolution: the history commands' answer to
  `issue@git@arguments-reach-git-unchecked`.
  `current_branch` answers a failed git as an error, distinct from a detached HEAD, so a failure is
  exit 2 and a detached HEAD the refusal of exit 1.
- The merge refusal reads each commit's parents from its raw object, by `read_commit_object`,
  which asks with `--no-replace-objects`, and `reword_refusals` of `git`, pure, which the plan run
  and `git`'s `reword` both call over the same objects, refuses each commit whose stored object
  does not name exactly one parent, the commit before it or the base for the first, so `reword`
  writes nothing otherwise, as tcfd's replay does.
  Measured on git 2.53.0: a `.git/info/grafts` line hides a merge from `rev-list --parents` even
  with `--no-replace-objects`, while `cat-file commit` shows both parents; and a
  `git replace --graft` hides the parents from `cat-file commit` unless `--no-replace-objects` is
  passed.
- A shallow clone is supported where the merge base of the base and HEAD exists, and refused where
  it does not, exit 2, per `issue@git@a-shallow-clone-shortens-the-range-commits-judges` and rule 6
  of "How the work is done". Measured on git 2.53.0, a branch of three commits cloned with `--depth 2` and with `--depth 3`: `merge-base origin/main HEAD` exits 1, so the range
  `merge-base(<base>, HEAD)..HEAD` is complete or absent, never short, on a linear range, the one
  every rewrite admits. The refusal names both causes, histories with no common commit and a
  shallow clone, told apart by `rev-parse --is-shallow-repository`, and for the second the repair
  `git fetch --unshallow`. Rival: every shallow clone refused. Defeating fact: it refuses a range
  the measurement shows complete.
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
- Shape (b), no index. Rival (a): an invocation that names its own temporary index, as tcfd does.
  Defeating fact: (a) strains `design@git@index-file-variable-kept`, which (b) leaves untouched, at
  the cost of the code that writes nested levels in one function.
- The named fallback (a′), the owner's shape in round 5: an option of each index-reading operation,
  set by its caller, the checker keeping the variable. Taken only if the implementation shows that
  (b) costs more than one function, and then through
  `skill@knowledge-architect-decision-recording@reversal-check` on
  `design@git@index-file-variable-kept`, with
  `issue@check@no-head-argues-that-the-checker-runs-from-a-pre-commit-hook` read with it.
- The replay in `git`. Rival: the history crate composing the replay, the reword and the fold from
  the primitives. Defeating fact: the principle names rewording a message and folding a fixup as
  one function of the library each, and a replay onto a new parent is an operation in git's terms
  as they are.
- Dropping the signature headers. Rival: keeping every header. Defeating fact: a signature kept over
  changed bytes fails verification on every rewritten signed commit.

### A commit moved onto another parent is replayed by `git merge-tree --write-tree --merge-base`, once per commit, the working tree brought to the new tip once the branch moves, and the history commands need git 2.40

From `thread@history-commands@replay-mechanism`, reopened by the plan review and closed again
(`argument@history-commands@arg-52`, `argument@history-commands@arg-56`). The loop, an illustration:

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
  one. So every history command refuses while the variable is set, exit 2, nothing written, before
  it runs anything, as `init` and the worktree operations do. The refusal is the history crate's,
  at the entry every command shares, as `init`'s is `create`'s, and slice 1 built it: the head's
  rule, that an operation that belongs to no commit refuses the variable, covers `reword`, `backups`
  and `list-large-paths` as it covers the tree-changing rewrites, since none of them judges a
  commit's tree, and the head names the history commands with their reason, as slice 1's harvest
  wrote it
  (`argument@history-commands@arg-68`, `argument@history-commands@arg-72`). The clean-tree check, `git`'s `worktree_clean` of
  slice 2, reads `git status` with `--no-optional-locks`, which tcfd's guards pass since a plain
  `git status` rewrites `.git/index` when its cached stat data is stale, and keeps the variable,
  unlike `tracked_differs_from_head`, which refuses it and lists no untracked file. No command of
  slice 1 reads `git status`: `reword` admits a dirty tree, and `backups` and `list-large-paths`
  need no clean tree; the test of slice 1's claim C8 reads status the same way.
- The floor: `git merge-tree --merge-base` appeared in git 2.40, per the release notes of 2.40.0,
  line 6 of `/usr/share/doc/git/RelNotes/2.40.0.adoc` on the machine of the discussion: "merge-tree"
  learns a new `--merge-base` option, read in the reply to round 5. The loop passes three commits,
  so 2.40 is enough; git 2.45 also takes bare trees, which the loop does not need. `git` reads
  git's version, and its `merge_tree` refuses below 2.40 with a typed error, which the history
  crate reports, exit 2, so a second caller of `merge_tree` meets the same refusal: per
  `design@knowledge-architect@git-crate`, "the environment and the version floor every question
  needs are decided once, not by each tool that asks git" (`argument@history-commands@arg-61`).
  The checker's floor stays 2.36: the commands that run the merge replay need git 2.40, the rest
  the checker's 2.36.
- The ask: slice 2 raises the setup skill's ask from git 2.36 to git 2.40, and writes a Migration
  entry in the changelog of the crate that ships the installed text, per
  `design@agent-skills@asks-stated-in-installed-text` and
  `design@knowledge-architect@ask-read-at-adoption-and-at-its-pin-move`, since the installed text
  slice 2 writes names the commands for the fold and the rebase, and a project on git 2.36 to 2.39
  could not follow it. Raising the ask over keeping 2.36 with the hand procedure beside the
  commands: the session ranked an upgrade of git for projects on a git older than 2.40 below one
  procedure in the installed text, which no goal ranks; the owner approved it, D2, at the plan
  review.
- The merge loop. Rival: tcfd's `git rebase -i` with a todo the tool writes. Defeating facts: it
  runs hooks, needs a sequence editor that is a shell command, and leaves a stopped rebase where a
  run is killed, since tcfd's driver aborts it on every other exit path; tcfd's guarded commands do
  not resume after a stop either, so nothing is lost.
- Rival: `git replay`. Defeating fact: it needs git 2.44 and its own usage line on git 2.53.0 marks
  it "EXPERIMENTAL!", a weaker base for a published tool.
- Its premise is judged by `acceptance@history-commands@loop-matches-rebase`.

### Every rewrite keeps the old head in a backup ref, and `backups` prints them and drops, with `--apply`, only those whose commits another ref holds

From `thread@history-commands@old-head-kept`, reopened by the plan review and closed again
(`argument@history-commands@arg-57`), and reopened by the third review on the drop by name, its
shape the session's default D4, which the owner approved (`argument@history-commands@arg-74`).
Conditions:

- The ref is `refs/klarch-history/<command>/<branch>/<UTC time>`, created before the branch moves,
  and a rewrite prints its name with the undo command.
- `klarch history backups [--older-than <n>d] [--drop <ref>...] [--apply]`
  (`argument@history-commands@arg-67`). By default it lists every backup ref of every branch, each
  marked where it holds a commit no other ref holds. `--older-than <n>d` selects the backup refs
  older than n days, the age read from the time in the ref's name, whose commits another ref holds.
  `--drop` names backup refs one by one, by their full names, and selects each whose commits
  another ref holds, whatever its age. Without `--apply`, it prints what it selected and would
  drop; with `--apply`, it drops them. A name given to `--drop` that is no backup ref is refused by
  arguments. It takes no `--base`, and has no tcfd command to follow: tcfd has none of the name.
- "Another ref holds its commits" means that every commit the backup ref reaches is reached by the
  refs that are not backup refs, taken together, the question `git`'s `commits_only_reached_by`
  asks, per `principle@an-operation-in-git-s-terms-is-the-library-s`: `git rev-list --stdin`,
  handed on its stdin the backup ref's commit and one `^<id>` line per holder, so that no commit
  it prints remains held. `unreached_commit_since` of `path@git@src/worktree.rs` does not serve,
  since it asks of HEAD and reads `--glob=refs/*`. The holders are named explicitly, never by
  `--all`: every ref outside `refs/klarch-history/` whose `%(symref)`, for a symbolic ref, lies
  outside it too, a branch, a tag, a remote-tracking ref, a note or the stash alike, and the HEAD
  of every worktree, from `git worktree list --porcelain -z`, that is detached or on a branch
  outside the prefix, a bare main worktree's `main-worktree/HEAD` included. A symbolic ref or a
  HEAD whose chain ends under the prefix holds nothing, since deleting the backup ref leaves it
  dangling; `--all` listed such a symbolic ref under its own name, which the prefix's exclusion
  did not match, finding 1 of the adversarial-repairs axis of the review before slice 1's merge,
  recorded in the commit "[git, history, testing] `commits_only_reached_by` counts no symbolic ref
  and no HEAD whose chain ends under the excluded prefix as a holder". The reflog holds nothing for
  this test, nor a grafts file, since the run sets `GIT_GRAFT_FILE` to `/dev/null` and reads each
  commit's stored parents with `--no-replace-objects`: the adversarial review of step 5 dropped a
  backup ref whose commit a grafts line alone made reachable. Rival:
  another backup ref counted as a holder. Defeating fact: two backup refs holding the same commits,
  which no other ref holds, would each count as the other's holder, and one run would drop both,
  losing the commits.
- `--drop` naming a backup ref that holds a commit no other ref holds is refused, exit 1, nothing
  dropped, with or without `--apply`, naming the ref and each such commit, and saying that a drop
  would lose them (D4). A ref under `refs/klarch-history/` that is a symbolic ref, or whose object
  is no commit, is no backup ref: listed apart, never selected, and refused by `--drop`, exit 2,
  nothing dropped. The adversarial review of step 5 found the holder test unable to judge them: a
  symbolic ref lists its target's commit, which that target holds, so the drop deleted the target;
  a blob reaches no commit and an annotated tag is peeled, so either read as held and was dropped.
  So no command of the crate loses content, per
  `design@knowledge-architect@no-operation-loses-content`; deleting such a ref stays an operation
  by hand, which `goal@the-owner-decides` reserves to the owner as an action that cannot be undone.
  No command drops a backup ref by itself.
- The backup ref. Rival: rely on the remote as the safety net, as tcfd does beside its own backup
  ref, warning where the branch has no upstream copy. Defeating fact: a branch not pushed yet has no
  copy on origin, and the reflog, the only other holder, counts as a loss under
  `design@knowledge-architect@no-operation-loses-content`; the owner reported in round 3 that agents
  kept losing commits in history edits and that recovering from the reflog was painful.
- The drop by age limited to backups another ref holds. Rival: drop every backup ref older than the
  age. Defeating fact: for a branch never pushed, or after `prune-dead-paths` or `split-by-path`,
  no other ref holds the old head, so the drop would lose content. The session's default, D1, which
  the owner approved at the plan review.
- The drop by name refused for a backup holding a commit no other ref holds, the session's default
  D4. Rival: the drop by name admitted, as D1's command line had it, a declared exception to
  `design@knowledge-architect@no-operation-loses-content`, which is a reversal of that head's rule
  and goes through `skill@knowledge-architect-design` and
  `skill@knowledge-architect-decision-recording@reversal-check`. Defeating fact: the head admits one
  exception, the finish of a stopped rebase, and the plan's own criterion
  `criterion@history-commands@no-content-lost` holds that no run drops a commit no other ref holds;
  the refusal meets both, at the cost of one hand command for the owner.

### Every command reports its plan by default, and writes only with `--apply`; a plan run writes objects and no ref; the output is concise text with no colour

From `thread@history-commands@report-before-apply`, which absorbed
`thread@history-commands@history-output-shape`, reopened by the plan review and closed again
(`argument@history-commands@arg-53`). Conditions:

- Without `--apply`, a command prints its plan and whether `--apply` would succeed, and moves no
  ref. A plan run of a tree-changing command writes objects, since `git merge-tree --write-tree`
  and `mktree` write the trees they compute, as tcfd's design states of the dry run of
  `split-by-path`, the one of its commands that builds what it reports; here every plan run of a
  tree-changing command does. The objects no ref reaches are left to git's gc. A refusal by
  arguments comes before any object is written, so
  `principle@a-refusal-by-arguments-writes-nothing` holds.
- The plan run exits 0 when `--apply` would succeed, and 1 when it would refuse, a negative answer
  about its subject per `principle@exit-code-ladder`; a refusal by arguments is exit 2 and writes
  nothing. Every outcome is in the mapping table "Outcome to exit code".
- With `--apply`, the run verifies before it moves anything, then creates the backup ref, then moves
  the branch by compare-and-swap, then brings the working tree to the new tip for a tree-changing
  rewrite, and prints the checks that passed, the backup ref and the undo command.
- A failure after the backup ref is created exits 1, never 2: per the record's reading of
  `principle@exit-code-ladder` in `design@check@fix-exit-code-after-a-write`, "A failed write
  exits 2 with nothing written, and 1 after any write", since code 2 promises an untouched tree.
  Code 2 is kept for a failure before any ref is created or moved (`argument@history-commands@arg-64`).
- The output carries what an agent needs to judge the result, and no styling and no prose: tcfd's
  output is more verbose than the owner wants (round 5), and its colour served human users. An
  illustration of the shape the reply to round 5 showed:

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
```

- Plan by default. Rival: apply by default, with `--dry-run`. Defeating fact: it saves one call and
  loses the moment where the agent reads the plan before acting, which the owner argued for in
  round 5 "to avoid mistakes".
- Text. Rival: a JSON format. Defeating fact: it adds an interface others consume with no reader
  asking for it; the owner agreed in round 5 that only a text output is needed.

### The base is the command's argument, or the manifest's `[history] base`, and with neither the run is refused

From `thread@history-commands@range-and-base`. Conditions:

- The range is `merge-base(<base>, HEAD)..HEAD`. With no merge base, the run is refused, exit 2,
  naming histories with no common commit and a shallow clone, as the decided design of `git`'s
  write side says.
- `--base <rev>` overrides the key. With no `--base` and no key, the run is refused, exit 2, and the
  refusal names both repairs; with no manifest, the key cannot exist, so `--base` is needed there.
- The key is a built-in table of `Declared`, as `[agents]`, `[commits]` and `[changelog]` are, so
  phase 1 reports it under no extension's claim, per
  `design@model@an-extension-claims-its-manifest-tables`. An extension that registers a table named
  `history` no longer receives it: it gets "[history] is missing, and an extension this binary
  registers reads it" on every run, from `contribute` of `path@model@src/contribution.rs`, and a
  `[history]` holding its keys fails the parse, since the built-in table refuses unknown keys as
  `CommitsDecl` does. A changelog entry states both, in `cli`, the crate whose interface a consumer meets them
  through, per `design@knowledge-architect@entry-owning-component`.
- `cli` reads the key and passes the base to the typed API; the history crate reads no manifest.
- The plan prints the base and, where it is a remote-tracking ref, when that ref last moved, read
  from its reflog, or that the reflog holds no entry (P5). tcfd prints the same date, for its
  defaulted base alone.
- The key, on the owner's proposal in round 5. Rival: the base always required, as `commits` takes
  its range. Defeating fact: the key meets every criterion the required base meets, at no cost, and
  `principle@nothing-of-a-project-is-compiled-in` has a project's own files declare what a tool
  reads. Rival: `origin/HEAD` as the default. Defeating fact: it is a guess the project cannot
  correct.
- The key is an interface others consume, so it earns a head at slice 1's harvest.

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
  (the owner, round 9).
- Regeneration is safe: `principle@generated-files-are-pure` makes a generated file a function of
  the walked tree, so taking either side of a conflict in one, then regenerating, loses nothing.
- Built, over left out, the session's earlier default: the owner argued in round 5 that in an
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

### `reword` admits uncommitted changes in the working tree and the index; every history edit that checks out trees needs a clean tree

From `thread@history-commands@reword-with-dirty-tree`, reopened by the plan review on the argument
of the clean-tree rule and closed again (`argument@history-commands@arg-59`). Conditions:

- `reword` changes no tree: every new commit keeps its old tree, and only the branch ref moves, so
  the index and the working tree are as valid after it as before. It checks that the tree at HEAD
  is unchanged.
- Every other rewriting command refuses a dirty tree, untracked files included.
- `design@knowledge-architect@no-operation-loses-content` is split, as slice 1's harvest wrote it:
  the rule that no operation loses content keeps the slug, and the rule that the branch's own
  history is edited only with a clean tree is
  `design@knowledge-architect@history-edited-only-with-a-clean-tree`, which states its argument and
  the case of a history edit that changes no tree, run with uncommitted changes. Its rule covers
  every other rewriting command, which checks trees out; slice 2's harvest names the tree-changing
  commands there.
- The argument of the clean-tree rule, the session's default, D3, which the owner approved at the
  plan review: a history edit that checks out trees writes over working-tree content no commit holds,
  and with a clean tree `git diff <old-head> HEAD` verifies that a rewrite lost nothing. Rival: a
  dirty tree admitted for every history edit. Defeating fact: the first of the two; the second is
  what this repository's `instructions@git-workflow` point 2 checks after each history edit. A
  rewrite that changes no tree checks out none, so neither reason reaches `reword`.
- It answers the closed failing-message issue, whose content "What the work is" holds.
- Reword with a dirty tree over the clean-tree rule for every command: both meet every binding
  criterion; the first costs one more case in the head, the second has each failing message wait
  for a clean tree; the session ranked the immediate repair of a failing message above one rule with
  no exception, which no goal ranks, and the owner approved it in round 11, adding that "This
  command has no reason to lose a dirty tree if done right".

### The installed text, and this repository's root, name the commands where they ask for a history edit today

From `thread@history-commands@installed-text-names-history`. Conditions:

- Slice 1 changed, for the reword: the review skill's sentence that asks a repair of an older
  message "by a history edit of the branch", whose clause "only with no uncommitted work in the
  tree" also yields to `thread@history-commands@reword-with-dirty-tree`; the same skill's sentence
  that rewords "the message of the branch's last commit ... with no uncommitted work in the tree",
  judged there; and this root's `instructions@git-workflow` point 2, whose reword procedure is
  replaced by the command.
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

### The triocfd version is the reference each slice ports from, under seven rules that bind this milestone

From `thread@history-commands@port-reference`. The rules are "How the work is done", rules 1 to 7.

- The port, on the owner's proposal in round 9. Rival: a blind reimplementation from the decided
  design alone. Defeating fact: a port starts from settled answers, among them measured traps such
  as a rebase that exits 0 and changes the tree, and `filter-repo` repacking and clobbering a backup
  ref, which a reimplementation would meet only by failing on each; the reference holds a test
  suite worked over by adversarial reviewers, as the owner reported in round 9.
- The checkout's place in `path@knowledge-architect@CLAUDE.local.md`: a fact of the machine, the
  home the knowledge table gives it, and the file is ignored, so the path reaches no clone.
- The rules bind this milestone alone, on the owner's word in round 11; no issue is opened for
  future ports.

## Mapping tables

**Outcome to exit code.** Total over the outcomes of every history command, per
`principle@exit-code-ladder` as `design@check@fix-exit-code-after-a-write` reads it, code 2 only
where nothing was written; each slice adds its commands' rows to the table "Exit codes" of
`path@cli@README.md`. "Nothing written" means that no ref, no index and no file of the working tree
changed: objects that no ref reaches may have been written, as a plan run writes them, since they
leave the tree as it was, which is what code 2 promises in that head's reading, "since code 2 of
`principle@exit-code-ladder`, the command could not run, promises an untouched tree". A refusal by
arguments writes no object either, per `principle@a-refusal-by-arguments-writes-nothing`.

| command | outcome | code |
| --- | --- | --- |
| every command | an argument refused, a revision that names no commit among them; for every command but `backups`, no `--base` and no `[history] base`; no git repository at or above the working directory; git cannot answer; a git below 2.40 for a command that runs `merge_tree`; `GIT_INDEX_FILE` set; a binary from another checkout; where a manifest is found, a version other than its pin, or a manifest that cannot be read; a working directory that cannot be read | 2, nothing written |
| every command but `backups` | no merge base of the base and HEAD: the refusal names histories with no common commit and a shallow clone, told apart by `rev-parse --is-shallow-repository`, and for a shallow clone `git fetch --unshallow` | 2, nothing written |
| a rewriting command, without `--apply` | `--apply` would succeed | 0 |
| a rewriting command, without `--apply` | `--apply` would refuse: a merge commit in the range, its parents read from its raw object; a detached HEAD, or a HEAD that is a symbolic ref to a ref outside `refs/heads/`, such as a tag or a remote-tracking ref, named in the refusal, which the adversarial review of step 5 saw `reword --apply` move as a branch; a dirty tree, for every command but `reword`; a conflict on a path the hook does not regenerate; a commit's tree the hook refuses, per `design@model@assembled-file-not-overwritten`; a commit the rewrite would empty; a fixup whose target is not in the range; a commit named that is not in the range; a message holding a NUL byte | 1, no ref moved |
| `reword`, without `--apply` | `--apply` would refuse: a named commit whose new message equals its message | 1, no ref moved |
| `reword`, without `--apply` | `--apply` would refuse: an empty new message | 1, no ref moved |
| `reword`, without `--apply` | `--apply` would refuse: a target whose `encoding` header is not UTF-8 | 1, no ref moved |
| a rewriting command, with `--apply` | applied: the backup ref created, the branch moved, the working tree brought to the new tip | 0 |
| a rewriting command, with `--apply` | any refusal of the plan run, or a verification that fails before the move | 1, no ref moved |
| a rewriting command, with `--apply` | git fails to write an object or to create the backup ref | 2, with git's reason, no ref created or moved; the objects written before are reached by no ref, as a plan run's are |
| a rewriting command, with `--apply` | the compare-and-swap lost, the branch having moved meanwhile | 1, the backup ref left and named, the branch as the other writer left it |
| a rewriting command, with `--apply` | git fails to move the branch ref after the backup ref was created | 1, with git's reason, the backup ref left and named |
| a rewriting command, with `--apply` | git fails to update the working tree after the ref moved | 1, with git's reason, naming the backup ref and the undo command |
| `backups`, without `--apply` | listed, with or without a backup ref, and what `--older-than` or `--drop` selects; a ref under `refs/klarch-history/` that is a symbolic ref or whose object is no commit listed as no backup ref, never selected | 0 |
| `backups`, with or without `--apply` | `--drop` names a ref under `refs/klarch-history/` that is a symbolic ref or whose object is no commit, which is no backup ref, per the adversarial review of step 5 | 2, nothing dropped, naming why |
| `backups`, with or without `--apply` | `--drop` names a backup ref holding a commit no other ref holds (D4) | 1, nothing dropped, naming the ref and each such commit |
| `backups`, with `--apply` | every selected ref dropped, or none selected | 0 |
| `backups`, with `--apply` | a drop failed after another ref was dropped | 1, naming the ref |
| `backups`, with `--apply` | the first drop failed | 2, nothing dropped |
| `list-large-paths` | at least one blob at or above the size listed | 0 |
| `list-large-paths` | no blob at or above the size | 1 |

`list-large-paths` answers as `issues` does, 0 with at least one row and 1 with none, as
`path@cli@README.md` lists it.

## Losing alternatives

- `rewrite` as the crate's name; the queries hosted in `query`: lost to
  `thread@history-commands@history-names`, for the reasons in its decided design.
- A separate program, or a library the maintenance crate calls: lost to
  `thread@history-commands@history-in-klarch`, `rejected@knowledge-architect@one-program-per-tool`.
- Keeping the manifest refusal for `history` too, the session's default (a) of the reply to round
  5; a fact making the exemption serve a target project, option (c): withdrawn when the owner
  reworded the goal, option (b), in rounds 6 and 8.
- No build-origin refusal where no manifest is found: lost to
  `thread@history-commands@history-in-klarch` at the plan review.
- `Manifest::find` and `cli::locate` changed to answer `FindError`: lost to the typed forms added
  beside them, at the plan re-review, since the change would break every extension binary's
  build for no gain (`argument@history-commands@arg-66`).
- The hook as a callback type of `git`, called by `git`'s replay: lost to
  `principle@an-operation-in-git-s-terms-is-the-library-s` at the plan re-review, since deciding
  which conflicts are acceptable is what a check of the result must find, the tool's.
- The version check of `merge_tree` in the history crate: lost to
  `design@knowledge-architect@git-crate` at the plan re-review, since a second caller of
  `merge_tree` would meet no refusal.
- A dependency of the history crate on `check`, for its writer: lost to the writer's copy, at the
  plan re-review, since it brings the model's parse into a crate that runs with no manifest.
- A spelling function of `git` published for the paths the history crate prints: lost at slice 1's
  design audit to `principle@an-operation-in-git-s-terms-is-the-library-s`, as
  `rejected@model@path-spelling-in-git` records, since git's own output spells each path.
- A temporary index for building trees, (a), and the caller-controlled index option, (a′): lost to
  (b) in `thread@history-commands@git-write-side`; (a′) is its named fallback.
- The replay, the reword and the fold composed in the history crate from git primitives; every
  header kept, signatures included: lost to `thread@history-commands@git-write-side` at the plan
  review.
- A backup ref refused where its name exists: lost to the suffix, in
  `thread@history-commands@git-write-side`, since two rewrites in one second need not fail.
- `git rebase -i` with a scripted todo, and `git replay`: lost to
  `thread@history-commands@replay-mechanism`.
- Keeping the ask at git 2.36, the hand procedure staying beside the commands: lost to
  `thread@history-commands@replay-mechanism` at the plan review.
- `git filter-repo`, `fast-export`/`fast-import` and `commit-tree`: tcfd's design records why each
  lost there; this plan takes none, and a slice that leans on any of those reasons measures it again
  first, per rule 5 of "How the work is done".
- Relying on the remote as the backup; dropping every backup ref older than an age: lost to
  `thread@history-commands@old-head-kept`.
- Apply by default with `--dry-run`; JSON output; coloured output: lost to
  `thread@history-commands@report-before-apply`.
- An always-required base; `origin/HEAD` as default: lost to
  `thread@history-commands@range-and-base`.
- Leaving the regeneration out; calling a `klarch index` from PATH; a separate command applying the
  fixes across the branch; `--exec <command>` per replayed commit: lost to
  `thread@history-commands@generated-files-at-replay`.
- `check` implementing the hook: lost to `thread@history-commands@tree-fixer-home`.
- Widening the hook to a stopped `git rebase` or cherry-pick: declined by the owner in round 9.
- The clean-tree rule for `reword` too; a dirty tree admitted for every history edit: lost to
  `thread@history-commands@reword-with-dirty-tree`.
- An empty commit written and left to the merge to drop: lost to
  `thread@history-commands@taken-in-history-tasks` at the plan review.
- A new branch-work skill now: lost to `thread@history-commands@installed-text-names-history`.
- A blind reimplementation: lost to `thread@history-commands@port-reference`.
- The output thread, `thread@history-commands@history-output-shape`: superseded, absorbed by
  `thread@history-commands@report-before-apply`.

## Readings

None: the work implements no external specification. What it reads in git's documentation, source
or release notes is grounding on a tool, and what it measures of git's behaviour goes with the head
it serves, per rule 5 of "How the work is done".

## Premortem

Suppose the milestone shipped and failed. The causes the reply to round 9 named, each with the
thread it stresses and its verdict:

| # | cause | thread | verdict |
| --- | --- | --- | --- |
| P1 | The merge-tree loop conflicts on a reorder that `git rebase` with the same todo resolves cleanly, so agents fall back to hand rebases | `thread@history-commands@replay-mechanism` | becomes an acceptance criterion, `acceptance@history-commands@loop-matches-rebase` |
| P2 | The hook regenerates from a tree object differently from a working tree, so a rewritten branch fails the per-commit gate | `thread@history-commands@generated-files-at-replay`, `thread@history-commands@tree-fixer-home` | becomes an acceptance criterion, `acceptance@history-commands@reorder-passes-commits` |
| P3 | A moved commit's diff changes silently while the final tree stays equal, a check tcfd's positional check does not make | `thread@history-commands@replay-mechanism` | a claim of slice 2: each replayed commit's patch-id equals its original's where no conflict arose |
| P4 | `reword` with a dirty tree loses staged content or changes what `git status` shows | `thread@history-commands@reword-with-dirty-tree` | a claim of slice 1: with staged and unstaged changes, the index, the working tree and `git status` are byte-identical before and after |
| P5 | The default base names a stale `origin/main`, so the range holds commits already on main | `thread@history-commands@range-and-base` | a claim of slice 1: the plan output prints when the base's remote-tracking ref last moved, read from its reflog, as tcfd does for its defaulted base |
| P6 | A triocfd trap no longer holds, or holds differently, on git 2.40 to 2.53 | `thread@history-commands@port-reference` | a claim of each slice: each trap a decision leans on is measured again, the measurement with the head it serves, per rule 5 |
| P7 | The dispatch with no manifest skips the version refusal inside an adopted project | `thread@history-commands@history-in-klarch` | a claim of slice 1: in a project with a manifest pinning another version, `klarch history` exits 2 |

P3 to P7 fail a test or show in a check, so none is silent and none is a tripwire. P1 and P2 would
show a decision wrong, and only the built code can judge them.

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

None awaiting. The plan review put three defaults to the owner, the third review a fourth, and
slice 1's design audit two more; each is ruled and written into the decided design or the slice's
spec, which cites it by its label:

- **D5**, ruled: approved for slice 1, on `thread@history-commands@taken-in-history-tasks`.
  `reword`'s sources are `--message-for <commit> <file>`, repeatable, and `--message-file <file>`
  with one named commit, each message read byte for byte from its file; tcfd's `-m`, `--subject`,
  `--append`, `--replace`, `--all` and `--replace-re` are dropped, and `--filter` with them, which
  runs a command the caller names, outside the work. The rival: the literal edits kept, for a tag
  fixed across a range in one call, at the cost of an order-preserving parse and about twenty
  tests. The dropped options are recorded for later triage in a `todo` issue,
  `issue@history@the-dropped-options-of-reword-wait-for-triage`: the owner holds that at least `--filter` and
  `--replace` would be useful to agents, since tcfd's shape was designed for agents.
- **D6**, ruled: approved, `--min-bytes` alone in slice 1, on
  `thread@history-commands@taken-in-history-tasks`. `list-large-paths` takes `--min-bytes <size>`,
  default 512 KiB, tcfd's value, with a K, M or G suffix; tcfd's `--min-lines` and its section of
  Git LFS pointers are dropped. The rival: either kept. The owner would keep the support of Git LFS
  pointers, and proposed that the default size be configurable in the project's manifest; the
  session judged both too much for slice 1, and both are recorded in a `todo` issue,
  `issue@history@list-large-paths-lacks-lfs-pointers-and-a-manifest-default`.

- **D1**, ruled: approved. `backups` drops by age only what another ref holds
  (`thread@history-commands@old-head-kept`). Its command line, given within it at the plan
  re-review, let `--drop` select a backup holding a commit no other ref holds; D4 changes that
  part.
- **D2**, ruled: approved. The git ask raised to 2.40 at slice 2, with a Migration entry
  (`thread@history-commands@replay-mechanism`).
- **D3**, ruled: approved. The argument of the clean-tree rule, with the split of its head
  (`thread@history-commands@reword-with-dirty-tree`).
- **D4**, ruled: approved. `backups --drop` refuses a backup ref holding a commit no other ref
  holds, exit 1, naming the ref and those commits, so that no command of the crate loses content;
  deleting such a ref stays an operation by hand, `git update-ref -d <ref>`, which
  `goal@the-owner-decides` reserves to the owner (`thread@history-commands@old-head-kept`,
  `argument@history-commands@arg-74`). The rival: the drop by name admitted as D1's command line
  had it, a declared exception to `design@knowledge-architect@no-operation-loses-content`, which is
  a reversal of that head's rule and goes through `skill@knowledge-architect-design` before the
  plan states it. Slice 1 built it.

## Harvest

- **This document's own row**, at the commit that deletes it after slice 3's harvest: each later
  consequence below is in the issue entry or the plan document of the later work it names; P1 and
  P2 are reported on once more and judged by the standard of
  `skill@knowledge-architect-planning@acceptance-criteria`; the rules of "How the work is done"
  leave with it, since they bind this milestone alone.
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
