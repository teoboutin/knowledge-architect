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
  waits. No word of the owner is awaited when this document is written.
- It was assembled from the transcript of one session. The discussion begins at the owner's message
  that opens "hey, I want to start working on the implementation of the planned rewrite crate", and
  ends at the owner's word on the last checkpoint, "agreed they are rule just for this milestone".
  Find the session by that opening message. It holds eleven messages of the owner, the rounds
  below, each named by its opening words; "the reply to round n" is every message of the session
  between round n and round n+1. Rounds 2 to 4 drafted `goal@branch-work-shaped-for-review`, and
  rounds 6 to 8 reworded `goal@serves-one-kind-of-project`: both goals are written, in their own
  commits on this branch, and this plan records only their consequences on the design.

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

The threads and the arguments are in [deliberation](deliberation.md), but those only one slice
uses, which are in that slice's `deliberation.md`. The generated lines of the discussion's record
search are [the discussion's search](search/discussion-1.txt), and the trimmed transcript is
[the transcript](transcripts/1.txt).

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
3. **The commit that lands each slice carries an argued inventory**: each mechanism and each test
   of the triocfd commands the slice builds, kept, adapted or dropped, each with its reason.
4. **No copy of the Python code enters this repository**: it would be a second text of the design,
   read by no gate, which drifts.
5. **A finding about git or another tool that a decision here leans on goes to the history crate's
   grounding directory**, `planned@knowledge-architect@crates/history/docs/grounding/`, per the
   knowledge table of `path@knowledge-architect@CLAUDE.md`, and is measured again here before a
   decision leans on it. The subject of such a finding is the tool, and triocfd is only where it was
   first read: the findings on `git filter-repo` are grounding on `git filter-repo` itself, in a
   grounding file named after it. A triocfd measurement was taken on another git version: this
   work's floor is git 2.40, and this machine runs git 2.53.0 (`git --version`).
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

## Names

| name | what it is |
| --- | --- |
| tcfd | the triocfd project's Python development tool, `path@elsewhere@triocfd/tools/triocfd-cli/` in the triocfd repository; `tcfd history` is its subcommand this work ports |
| the reference | tcfd at revision 40a08434ea9a5ebc1af93627f734e6ff3dce1d34, per "How the work is done"; a file of it is written `path@elsewhere@triocfd/<path>`, `<path>` its path in the triocfd repository |
| the history crate | the crate this work creates, package `knowledge-architect-history`, in `planned@knowledge-architect@crates/history/` |
| a rewrite | a run of a history command with `--apply` that moves the current branch to new commits |
| the range | the commits of the current branch that a command works on: `merge-base(<base>, HEAD)..HEAD` |
| the base | the revision whose merge base with HEAD starts the range: the command's argument, or the manifest's key, per `thread@history-commands@range-and-base` |
| the same-tree replay | a rewrite that writes each new commit with the tree it computes for it from the old commit alone, by the raw commit object writer: `reword`, `split-by-path`, `prune-dead-paths` |
| the merge replay | a rewrite that moves commits onto another parent, one `git merge-tree` per commit, per `thread@history-commands@replay-mechanism`: `move-commits`, `squash-scattered` |
| the backup ref | the ref a rewrite creates for the old head before it moves the branch, per `thread@history-commands@old-head-kept` |
| the hook | the trait the history crate defines for regenerating generated files in a replayed tree, `TreeFixer`, per `thread@history-commands@generated-files-at-replay` |
| the dispatch sites | the three places that hand `init` to `cli::init` before `cli::locate`: `path@cli@src/main.rs`, `path@agent-skills@snippets/xtask-main.rs` and the crate documentation's example in `path@cli@src/lib.rs`, per `design@cli@the-commands-are-a-library-module` |
| the scout | `agent@knowledge-architect-code-split-scout`, dispatched on the draft in the reply to round 6 |
| the search | the record search of the discussion, the saved workflow `knowledge-architect-record-search`, run on the draft in the reply to round 6, its verdicts answered in the reply to round 8 |
| the worktree spec | the spec of the permanent worktree slots, a plan document that also splits `git.rs` |
| the closed history issue | `no-published-command-rewrites-a-branch-s-history`, which the commit that adds this plan deletes, since the plan schedules its work; it reads in the history as `path@elsewhere@docs/open-issues/no-published-command-rewrites-a-branch-s-history.md` at that commit's parent, which `git log --diff-filter=D -- <that path>` finds |
| the closed conflict issue | `a-conflict-in-a-generated-file-is-resolved-by-hand`, a question the same commit deletes on the owner's answer in round 9; it reads in the history as `path@elsewhere@docs/open-issues/a-conflict-in-a-generated-file-is-resolved-by-hand.md` at that commit's parent |
| P1 to P7 | the causes of the premortem, section Premortem |

## What the work is

**What exists today, at each site the work touches:**

- **The `git` library**, `git.rs`, the crate's one module, 2300 lines (`wc -l`), past
  one read: a Read of it with no range is refused at 38262 tokens, the size signal of
  `design@agent-skills@module-split-guidelines`. It reads: listings, ignore rules, last-change dates,
  `rev-list`, `rev-parse`, a commit's files, blobs and message, and the snapshot of a tree read from
  git objects, whose `Source` names `Index` or `Commit` and no bare tree. It writes in two places:
  `stage_generated` writes blobs with `hash-object -w` and the index with
  `update-index -z --index-info`, and `init_repository` runs `git init`. No function moves a ref,
  writes a commit object or a tree, or runs `merge-tree`, `mktree` or `commit-tree`; no invocation
  sets `gc.auto`. Every invocation is an `Invocation` run by its private `run`, which sets the
  environment, per `git-is-asked-through-one-module`, and keeps the caller's
  `GIT_INDEX_FILE`, per `design@git@index-file-variable-kept`. The floor is git 2.36, per
  `design@git@git-floor-for-commit-trees`. The worktree spec plans the split of the file, in its
  step 1.
- **The binary**: `path@cli@src/main.rs` matches `Command::Init` and hands it to `cli::init`; every
  other command goes through `cli::locate`, then `cli::refuse_a_foreign_build`, then
  `cli::refuse_another_version`, then `cli::run`. The same match is at the two other dispatch sites.
  `path@cli@src/cli/mod.rs`, 1157 lines, declares the commands; `transcript`'s arguments are in
  `path@cli@src/cli/transcript.rs`, a submodule. `path@cli@src/main.rs` lists by hand every library
  the binary links, per `issue@cli@the-linked-libraries-are-listed-by-hand`.
- **The manifest**: `Declared` in `path@model@src/manifest.rs` holds the built-in tables `[commits]`
  and `[changelog]`, and flattens every other top-level table into `tables`, which phase 1 refuses
  unless an extension claims it, per `design@model@an-extension-claims-its-manifest-tables`. No key
  names a branch's base.
- **The generated files of a tree**: one list, `generated_list` in `path@check@src/commands/mod.rs`,
  private, per `design@model@one-list-of-generated-files`; the tree read from git objects is
  assembled by `read_tree` and `commit_tree` of `path@check@src/commands/history.rs`, both private.
  The two files are past one read, 1561 and 2029 lines, per
  `issue@check@commands-mod-rs-holds-two-parts-that-change-apart` and
  `issue@check@history-rs-is-past-one-read`.
- **The tests of the binary**: `path@testing@tests/binary.rs`, 7057 lines, past one read, per
  `issue@testing@binary-rs-is-past-one-read`.
- **The history tasks today**: this repository's root `CLAUDE.md`, `instructions@git-workflow`
  point 2, runs the reword by `git filter-branch --msg-filter` and the fold by
  `GIT_SEQUENCE_EDITOR=true git rebase -i --autosquash --keep-base origin/main`, each with hand
  checks, and bars every history operation while uncommitted changes exist. The installed review
  skill asks a repair of an older message "by a history edit of the branch", with no uncommitted
  work in the tree, and `primer@branch-commits` asks a repair folded "by a history edit with no
  uncommitted work in the tree". No published crate offers a history command.
- **tcfd**, the reference: the commands `reword`, `squash-scattered`, `move-commits`,
  `split-by-path`, `prune-dead-paths` and `list-large-paths`, each reporting by default and
  rewriting only with `--apply`. Two mechanisms, as the session checked in its source in the reply
  to round 1 (`argument@history-commands@arg-3`): a rewrite on the same trees is a replay over git
  plumbing; a rewrite onto other trees drives `git rebase` with a scripted todo. Its commit writer
  rewrites the raw commit object; it sets `gc.auto=0` on every git command that writes an object or
  moves a ref. It has no command that folds `fixup!` commits, and no machine-readable output. Its
  history fixtures `scattered`, `contested`, `reverted`, `crossed` and `authored` are in
  `path@elsewhere@triocfd/tools/triocfd-cli/tests/gather/conftest.py` at the reference.

**The task, as the closed history issue and the narrowed xtask issue recorded it**, its instances
moved here:

- The workflow asks three history tasks of a session: a conflict-free rebase onto a moved main
  branch with the check that every commit carried over, applying a message the session wrote to a
  commit that is not the newest, and folding a repair into the commit it repairs with the check that
  no content was lost. The owner counted the three as taken in before this discussion.
- In thaum, a project that installs the workflow, from the retrospective files received at the
  intakes of 2026-11-07 and 2026-11-14 and at the intake of twenty files: three sessions, 2026-11-01 and 2026-11-02, edited a branch's
  history with no recipe, the harness refusing `git rebase -i`; one replayed the branch by
  cherry-pick, and its first attempt amended the wrong commit. Two sessions, 2026-11-13, reworded
  earlier messages by a hand-written loop of `git commit-tree`. A session of 2026-11-14 repaired
  five earlier messages and one earlier tree, the harness refusing an interactive rebase and, in a
  subagent, `GIT_SEQUENCE_EDITOR` and compound git commands; three agents wrote three procedures,
  and one run lost five heading lines of a message to git's comment cleanup.
- In this repository, from the same intakes and a retrospective of 2026-10-31: the reword by hand in more than
  twenty sessions, each with a new script and the two checks of `instructions@git-workflow` point 2;
  in the narrowing of the goals, the count of changed commits read `git range-diff` with the wrong
  pattern and gave 0 where one commit had changed; two scripts left the branch as it was, one whose
  pattern missed a wrapped line and one whose assertion stopped `filter-branch`, each caught by the
  `range-diff` check alone. A fixup of an early commit conflicted, during the autosquash, with a
  later commit that edited the same lines, and the session aborted and appended the repair. A
  session of 2026-11-01 moved a commit to the branch's front when a stricter check landed mid-branch;
  its scripted sequence editor stopped twice on a generated index and left a later commit's index
  stale. One file of the intake of twenty files proposes that a command print what it checked, so
  that an interrupted run shows its state.

**Outside the work**, each with its owner:

- **Shaping a branch's work for review**, which `goal@branch-work-shaped-for-review` asks: the
  commands are generic tools an agent applies to reach the shapes some installed text will ask
  for, which needs judgement no command has, as the owner said in round 4;
  `issue@agent-skills@the-workflow-shapes-no-branch-s-work-for-review` holds that design, and the
  reopening of `design@agent-skills@review-repair-appended-or-folded` with it.
- **The merge predicate and the wait on CI**: `issue@xtask@the-merge-predicate-has-no-command`, narrowed by the commit that adds this
  plan to what this work leaves.
- **A command that resolves a stopped `git rebase` or cherry-pick whose only conflicts are in
  generated files**: not taken in, on the owner's word in round 9, "otherwise there would be no end
  to the amount of cases we'd need to handle". This repository's root `CLAUDE.md` point 3 keeps its
  own procedure for such a conflict.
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

## What is already decided

**The decisions the design rests on and does not argue again:**

- `goal@tasks-a-tool-does-better-are-the-tool-s`, under which the owner took the tasks in;
  `goal@serves-one-kind-of-project`, as reworded on this branch, which admits making what
  knowledge-architect provides usable outside a target project, doing there what it does for one;
  `goal@branch-work-shaped-for-review`, which the commands serve as means.
- `principle@an-operation-in-git-s-terms-is-the-library-s`: writing an object, moving a ref and a
  merge of trees are functions of `git`; choosing the commits and what the check after a rewrite
  must find is the history crate's.
- `principle@a-tool-s-writes-lose-nothing-the-project-wrote`, `principle@exit-code-ladder`,
  `principle@a-refusal-by-arguments-writes-nothing`, `principle@one-question-one-command`,
  `principle@nothing-of-a-project-is-compiled-in`, `principle@generated-files-are-pure`,
  `principle@printed-paths-with-slashes`, `principle@failed-git-or-cargo-is-an-error`,
  `principle@branch-spans-one-session`.
- `design@knowledge-architect@one-program-for-the-tools` and
  `rejected@knowledge-architect@one-program-per-tool`; `design@knowledge-architect@platforms-served`;
  `design@knowledge-architect@a-stopped-rebase-keeps-its-message`;
  `design@knowledge-architect@a-typed-command-prints-and-returns-its-code`;
  `design@knowledge-architect@a-copy-of-the-writer-per-crate`;
  `design@knowledge-architect@new-crate-placeholder`.
- `design@git@index-file-variable-kept`, left as it stands by the shape of
  `thread@history-commands@git-write-side`; `design@git@repository-variables-dropped`,
  `design@git@a-path-is-bytes`, `design@git@failed-git-is-an-error`,
  `design@git@git-floor-for-commit-trees`, `design@git@paths-to-git-with-slashes`,
  `design@git@per-user-ignore-file-pinned`,
  `design@git@the-library-brings-no-parse-of-the-model-into-a-tool-s-build`.
- `design@model@one-list-of-generated-files`, `design@model@an-extension-claims-its-manifest-tables`.
- `design@cli@command-parsing-home`, `design@agent-skills@move-lands-in-move-only-commits`,
  `design@agent-skills@module-split-guidelines`.
- The worktree spec's `git.rs` split, its #git-rs-split: this work adopts it, per
  `spec@history-commands@write-side-and-reword`.

**The decisions the work rewrites**, each with the texts its rewrite repairs. Each is a rewrite
that follows from a thread the discussion closed or from the reworded goal, none a reversal of a
decision's ground. The texts are those `cargo klarch show <head>` lists as referencing it whose
wording the rewrite makes partial or false, and those a grep of its changed wording returns
(`grep -rn "but \`init\`"`, `"the one exception"`, `"one module of the"`, `"auditable in one read"`,
`"only with a clean tree"`, `"Two other crates print"`, over the tree but the plans directory); every
other site `show` lists cites the head for what the rewrite leaves true, and the harvest that
rewrites the head reads each again.

| decision | what changes, and from which thread | the texts repaired, and where |
| --- | --- | --- |
| `design@check@installed-binary-version-check` | "before it dispatches any command but `init`" gains `history` where no manifest is found; where one is found, the refusal applies to `history` like any command (`thread@history-commands@history-in-klarch`) | slice 1's dispatch step: the doc comment of `refuse_another_version` in `path@check@src/commands/mod.rs`, the crate documentation of `path@cli@src/lib.rs` ("before dispatching any command but `init`"), the comments of the match in `path@cli@src/main.rs`, and the setup skill's two sentences in `path@agent-skills@content/skills/setup/SKILL.md` ("Every command but `init`", "before it dispatches any command but `init`"), installed again. Slice 1's harvest: the head itself |
| `design@check@a-foreign-build-is-refused` | with no manifest there is no tree to compare against, so `history` runs unrefused there; "Every command is refused" holds where a manifest is found (`thread@history-commands@history-in-klarch`) | slice 1's harvest: the head itself |
| `design@cli@the-commands-are-a-library-module` | the command list gains `history`; the dispatch sites hand `history` to the history crate before `locate` where no manifest is found (`thread@history-commands@history-dispatch-without-manifest`, from slice 1) | slice 1's dispatch step: `path@cli@README.md` ("Every such binary hands `init` to `cli::init` before it locates a project") and its table of exit codes; the snippet and the example. Slice 1's harvest: the head itself |
| `design@knowledge-architect@build-or-test-tools-outside-klarch` | the fact in its argument, "before it dispatches any command but `init`", is reworded; the argument still holds, since the gates must run where a manifest is broken, while `history` skips the refusal only where none exists | slice 1's harvest: the head itself, and `rejected@knowledge-architect@gates-command-of-the-checker` in `register@knowledge-architect@rejected`, whose reason restates the same fact |
| `design@agent-skills@pinned-binary-runs-inside-the-project` | a second exception, `klarch history` run from a user-scope install, on the owner's word in round 7, with the argument of `thread@history-commands@history-in-klarch` behind it | slice 1's harvest: the head itself ("`klarch init` is the one exception") |
| `git-is-asked-through-one-module` | "the one module" and "auditable in one read" give way to `Invocation` as the one owner of the process, the operations in modules by domain, the write side among them (`thread@history-commands@git-module-split`) | as the worktree spec's table plans it for the same head, by whichever of the two works lands the split first: the module comment of `git.rs`, `path@git@CLAUDE.md` ("one more method chain on `Invocation` in `git.rs`"), `issue@git@the-git-library-s-failure-contracts-on-one-branch` ("one module of the `git` crate"), and every spelling of the file's path, in slice 1's split step; the head itself at slice 1's harvest, unless the worktree spec's harvest has rewritten it, in which case slice 1's harvest adds the write side to the rewritten head |
| `design@knowledge-architect@git-crate` | `history` joins the dependents; the write side and the split; the history rewriter is no longer unbuilt, so its pointer to `milestone@plans@history-commands`, which replaced the closed history issue's, goes; "its one module" goes | slice 1's harvest: the head itself; `path@git@README.md` and the crate documentation of `path@git@src/lib.rs`, which list reads only |
| `design@knowledge-architect@checker-asks-git-through-the-crate` | its premise "auditable in one read per `git-is-asked-through-one-module`" is argued again against the rewritten head | slice 1's harvest: the head itself |
| `design@agent-skills@module-split-guidelines` | its example of one owner per external effect names `git-is-asked-through-one-module`; re-pointed if that head's slug is renamed | slice 1's harvest, or the worktree spec's: the head and the `%%` comment of `path@agent-skills@fragments/module-split.md` |
| `design@knowledge-architect@a-printed-path-is-spelled-where-it-is-printed` | "Two other crates print a path" gains the history crate, which prints project-relative paths through `git`'s spelling function | slice 1's harvest: the head itself |
| `design@knowledge-architect@version-lockstep` | it reopened on the reworded goal and stands: one sentence on why (`argument@history-commands@arg-37`) | slice 1's harvest: the head itself |
| `design@knowledge-architect@no-operation-loses-content` | "the branch's own history is edited only with a clean tree" gains the case of a rewrite that changes no tree (`thread@history-commands@reword-with-dirty-tree`) | slice 1's harvest: the head itself, its heading included; this root's `instructions@git-workflow` point 2, rewritten by slice 1 under `thread@history-commands@installed-text-names-history` |
| `design@knowledge-architect@one-program-for-the-tools` (touched) | "The refusals a binary owes before any command" are made where a manifest is found | slice 1's harvest |
| `design@knowledge-architect@cli-crate` (touched) | `history` joins the crates that contribute a command | slice 1's harvest |

**The heads the work or its harvest touches without reversing or rewriting them** are listed in
each slice's spec, since its design audit takes them as seeds.

**The search's verdicts whose outcome changed something**, as the reply to round 8 answered them:

| entry | verdict | outcome |
| --- | --- | --- |
| `goal@serves-one-kind-of-project` | conflicts | reworded on the owner's word, in its own commit on this branch |
| `principle@ask-by-reliance` | conflicts | its restatement of the scope sentence brought to the reworded goal in the same commit, with that of `design@agent-skills@one-gates-command-ask`, which the goal's reviewer found and the search did not grade |
| `design@check@installed-binary-version-check`, `design@check@a-foreign-build-is-refused`, `design@cli@the-commands-are-a-library-module`, `design@knowledge-architect@build-or-test-tools-outside-klarch` | conflicts | rewritten, per the table above |
| `git-is-asked-through-one-module`, `design@knowledge-architect@git-crate`, `design@knowledge-architect@checker-asks-git-through-the-crate`, `design@agent-skills@module-split-guidelines` | conflicts | rewritten under `thread@history-commands@git-module-split` |
| `design@knowledge-architect@a-printed-path-is-spelled-where-it-is-printed` | conflicts | gains the history crate |
| `design@knowledge-architect@version-lockstep` | conflicts, with an owner question | the session argued that it stands (`argument@history-commands@arg-37`), so the owner question became none; one sentence added at slice 1's harvest |
| `design@git@index-file-variable-kept`, `issue@check@no-head-argues-that-the-checker-runs-from-a-pre-commit-hook` | conflicts; depends-on | bear only on the fallback (a′) of `thread@history-commands@git-write-side`; the shape taken, (b), leaves both as they are |
| `issue@check@history-rs-is-past-one-read`, `issue@check@commands-mod-rs-holds-two-parts-that-change-apart` | trigger-met | slice 2 splits, move-only, the part of the two files `thread@history-commands@tree-fixer-home` writes into, before writing; each issue closes with the split or with slice 2's argued decision that a further split does not pay |
| `issue@testing@binary-rs-is-past-one-read` | trigger-met | slice 1 puts the tests of `history`'s dispatch in a file of their own, as `transcript`'s were, and argues the rest in its commit |
| `issue@check@a-failing-message-waits-for-a-history-edit-while-work-is-uncommitted` | trigger-met | answered by `thread@history-commands@reword-with-dirty-tree`, a fourth shape beside the three it lists; it closes when slice 1 lands the shape |
| the closed history issue | closes | its last condition, that installed text names the commands, became `thread@history-commands@installed-text-names-history`; it closes in the commit that adds this plan, which schedules it, its leads moved here |
| `the-reword-the-fold-and-the-merge-predicate-have-no-command`, now `issue@xtask@the-merge-predicate-has-no-command` | touches (the draft wrongly said closes) | narrowed, in the commit that adds this plan, to the merge predicate, and renamed |
| the closed conflict issue | touches | the owner's answer in round 9 declines the task; it closes in the commit that adds this plan |
| `issue@knowledge-architect@four-leads-for-new-decisions-from-the-principle-judges` | trigger-met | leads 3 and 4 stay open: this work applies `design@knowledge-architect@one-program-for-the-tools` and `design@knowledge-architect@checker-asks-git-through-the-crate` as they stand and states no principle; turning either into a principle's rule is a decision about every tool |
| `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data` | worsens | respected: the history crate's typed commands print as the others do, one more site for that issue's later conversion |
| `issue@knowledge-architect@the-target-project-and-its-asks-are-stated-to-no-adopter` | worsens | respected: the history crate's README states the conditions under which it is guaranteed, as every published crate's README will, and that it also runs outside a target project with no guarantee |

The other verdicts ask the design to respect an entry, and it does: [the discussion's
search](search/discussion-1.txt).

## Criteria

### A command ships only for a task the owner took in `##taken-in-only`

Binding. Source: `goal@tasks-a-tool-does-better-are-the-tool-s`. Satisfied by
`thread@history-commands@taken-in-history-tasks`, the owner's word in round 5.

### No run loses content: no commit is dropped that no other ref holds, and nothing the working tree or the index holds is lost `##no-content-lost`

Binding. Source: `design@knowledge-architect@no-operation-loses-content`,
`principle@a-tool-s-writes-lose-nothing-the-project-wrote`. Satisfied by
`thread@history-commands@old-head-kept`, `thread@history-commands@report-before-apply` and, for
`reword` with a dirty tree, P4's claim of slice 1.

### An operation stated in git's terms is a function of `git`; the step that chooses is the history crate's `##git-terms-in-the-library`

Binding. Source: `principle@an-operation-in-git-s-terms-is-the-library-s`. Satisfied by
`thread@history-commands@git-write-side` and `thread@history-commands@replay-mechanism`.

### The exit codes follow the ladder, and a refusal by arguments writes nothing `##exit-ladder`

Binding. Source: `principle@exit-code-ladder`, `principle@a-refusal-by-arguments-writes-nothing`.
Satisfied by `thread@history-commands@report-before-apply`.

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
crates/history/src/lib.rs            typed API, one function per command, no clap type
crates/history/docs/design.md        the crate's design home (created)
crates/history/docs/grounding/       findings on git and other tools, rule 5 of "How the work is done"
crates/cli/src/cli/history.rs        the declarations of `klarch history`, as cli/transcript.rs

# The commands (slice of each)
klarch history reword            (1)  replace the message of commits of the range; trees unchanged
klarch history backups           (1)  list the backup refs; drop those older than an age given
klarch history list-large-paths  (1)  read-only: blobs the range adds above a size, alive or dead at HEAD
klarch history move-commits      (2)  move named commits after a destination; --onto <base>: the
                                      whole range onto a new base (the rebase onto a moved main)
klarch history squash-scattered  (2)  gather named commits into one; --fixups: each fixup!, amend!
                                      and squash! commit of the range into its target
klarch history split-by-path     (3)  split commits into one commit per path group
klarch history prune-dead-paths  (3)  remove from every commit paths the range adds and deletes
--apply                               every rewriting command: rewrite; without it, the plan only
--base <rev>                          every command: the base, over the manifest's key

# The manifest (slice 1)
[history]                            a built-in table of Declared in crates/model/src/manifest.rs
base = "origin/main"                 the default base; read by cli, passed to the typed API

# The backup ref (slice 1)
refs/klarch-history/<command>/<branch>/<UTC time, YYYYMMDDTHHMMSSZ>

# The git write side (slice 1; merge_tree in slice 2), in crates/git
read_commit_object(root, id) -> raw bytes, headers and message kept
write_commit_object(root, raw) -> id            hash-object -w -t commit
read_tree_entries(root, tree) -> entries         cat-file --batch
make_tree(root, entries) -> id                   mktree, one level at a time
move_ref(root, name, new, old)                   update-ref <name> <new> <old>, compare-and-swap
create_ref(root, name, id)                       update-ref <name> <id> "", must not exist
merge_tree(root, base, ours, theirs) -> tree or conflicted paths     git 2.40
every writing invocation                          -c gc.auto=0

# The hook (slice 2), in crates/history
pub trait TreeFixer {
    fn is_generated(&self, path: &[u8]) -> bool;
    fn regenerate(&self, root: &Path, tree: TreeId) -> io::Result<TreeId>;
}
# check publishes the generated files of a tree read from git objects; cli holds the adapter

# Existing names the work uses
Invocation, Invocation::run, stage_generated, Source, init_repository    crates/git/src/git.rs
generated_list                                     crates/check/src/commands/mod.rs (private)
read_tree, commit_tree                             crates/check/src/commands/history.rs (private)
cli::init, cli::locate, cli::refuse_a_foreign_build, cli::refuse_another_version, cli::run
Declared, CommitsDecl                              crates/model/src/manifest.rs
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

### The commands are subcommands of `klarch`; `history` runs where no manifest is found, and is refused like any command where one is

From `thread@history-commands@history-in-klarch`. Conditions:

- `klarch history` is a variant of `cli::Command`, so every binary that flattens it offers it.
- Where `cli::locate` finds no manifest, a binary hands `history` to the history crate with no
  refusal: the build-origin refusal has no tree to compare against, and the version refusal no pin
  to read. The hook is then absent (`thread@history-commands@generated-files-at-replay`), and the
  base comes from the argument alone.
- Where a manifest is found, `history` is refused like every other command: a build from another
  checkout, and a version other than the pin, each exit 2. A manifest found but unreadable refuses
  as today.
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
- A user-scope `klarch history` is a second exception of
  `design@agent-skills@pinned-binary-runs-inside-the-project`, on the owner's word in round 7.
- The history tools are not built for merge commits, on the owner's word in round 7: a failure on a
  repository with merge commits stays no defect.
- The version refusal for `history` in a project of the owner's that pins another version stays,
  a case the goal's boundary named in the reply to round 7.

### `git` gains a raw commit-object reader and writer, trees built by `cat-file --batch` and `mktree`, a compare-and-swap ref move, a must-not-exist ref create, and `gc.auto=0` on every writing invocation

From `thread@history-commands@git-write-side`, shape (b). Conditions:

- A commit object is read raw and written back with only `tree` and `parent` changed, every other
  header and the message kept byte for byte, so a commit whose tree and parents do not change keeps
  its id. tcfd's design rejects `commit-tree` because it drops every other header.
- A tree is read with `cat-file --batch` and written with `git mktree`, one level per changed
  directory; no index is touched, so `design@git@index-file-variable-kept` stays as it is.
- A ref moves by compare-and-swap, `update-ref <ref> <new> <old>`; a lost swap is reported, never
  forced. The backup ref is created with `update-ref <ref> <id> ""`, which fails where it exists.
- Every invocation that writes an object or moves a ref runs with `gc.auto=0`, tcfd's reason: "a
  rewriter may write objects and may not reorganise the caller's repository".
- Every one of these is an `Invocation` run by `Invocation::run`.
- Shape (b), no index. Rival (a): an invocation that names its own temporary index, as tcfd does.
  Defeating fact: (a) strains `design@git@index-file-variable-kept`, which (b) leaves untouched, at
  the cost of the code that writes nested levels in one function.
- The named fallback (a′), the owner's shape in round 5: an option of each index-reading operation,
  set by its caller, the checker keeping the variable. Taken only if the implementation shows that
  (b) costs more than one function, and then through
  `skill@knowledge-architect-decision-recording@reversal-check` on
  `design@git@index-file-variable-kept`, with
  `issue@check@no-head-argues-that-the-checker-runs-from-a-pre-commit-hook` read with it.

### A commit moved onto another parent is replayed by `git merge-tree --write-tree --merge-base`, once per commit, and the history commands need git 2.40

From `thread@history-commands@replay-mechanism`. The loop, an illustration:

```text
for each commit C in the new order:
    tree = merge-tree(base = parent(C), ours = new_parent, theirs = C)
    conflict, on a path the hook does not regenerate? → stop: no ref moved, nothing written
            to the working tree; report the commit and the conflicting paths
    new_C = write commit object(C, tree, parent = new_parent)
all done → verify → backup ref → swap the branch ref
```

- Conditions: no stopped rebase is left, no checkout of the working tree, no hook of the project
  run, no `sh` or `cp` as a sequence editor. The rebase onto a moved main is the same loop onto the
  new base. A conflict on a path the hook does not regenerate stops the run with nothing moved; the
  agent falls back to a hand rebase.
- The floor: `git merge-tree --merge-base` appeared in git 2.40, per the release notes of 2.40.0,
  line 6 of `/usr/share/doc/git/RelNotes/2.40.0.adoc` on this machine: "merge-tree" learns a new
  `--merge-base` option, read in the reply to round 5. The loop passes three commits, so 2.40 is enough; git 2.45 also
  takes bare trees, which the loop does not need. The floor holds for the history commands only; the
  checker's stays 2.36.
- The merge loop. Rival: tcfd's `git rebase -i` with a todo the tool writes. Defeating facts: it
  can leave a stopped rebase, runs hooks, and needs a sequence editor that is a shell command;
  tcfd's guarded commands do not resume after a stop either, so nothing is lost.
- Rival: `git replay`. Defeating fact: it needs git 2.44 and its own usage line on git 2.53.0 marks
  it "EXPERIMENTAL!", a weaker base for a published tool.
- Its premise is judged by `acceptance@history-commands@loop-matches-rebase`.

### Every rewrite keeps the old head in a backup ref, and `backups` lists and drops them

From `thread@history-commands@old-head-kept`. Conditions:

- The ref is `refs/klarch-history/<command>/<branch>/<UTC time>`, created before the branch moves,
  and a rewrite prints its name with the undo command.
- `klarch history backups` lists the backup refs, and drops those older than an age its caller
  gives, only on that explicit call; no command drops one by itself.
- The backup ref. Rival: rely on origin holding a pushed branch, as tcfd's upstream warning does.
  Defeating fact: a branch not pushed yet has no copy on origin, and the reflog, the only other
  holder, counts as a loss under `design@knowledge-architect@no-operation-loses-content`; the owner
  reported in round 3 that agents kept losing commits in history edits and that recovering from the
  reflog was painful.

### Every command reports its plan by default, and rewrites only with `--apply`; the output is concise text with no colour

From `thread@history-commands@report-before-apply`, which absorbed
`thread@history-commands@history-output-shape`. Conditions:

- Without `--apply`, a command prints its plan and whether `--apply` would succeed, and writes
  nothing: no object, no ref.
- The plan run exits 0 when `--apply` would succeed, and 1 when it would refuse, a negative answer
  about its subject per `principle@exit-code-ladder`; a refusal by arguments is exit 2 and writes
  nothing.
- With `--apply`, the run verifies before it moves anything, then creates the backup ref, then moves
  the branch by compare-and-swap, and prints the checks that passed, the backup ref and the undo
  command.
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

- The range is `merge-base(<base>, HEAD)..HEAD`.
- `--base <rev>` overrides the key. With no argument and no key, or no manifest, the run is refused,
  exit 2, and the refusal names both repairs.
- The key is a built-in table of `Declared`, as `[commits]` and `[changelog]` are, so phase 1 reports
  it under no extension's claim, per `design@model@an-extension-claims-its-manifest-tables`.
- `cli` reads the key and passes the base to the typed API; the history crate reads no manifest.
- The plan prints the base and the date the base's remote-tracking ref was last fetched, where it is
  one (P5).
- The key, on the owner's proposal in round 5. Rival: the base always required, as `commits` takes
  its range. Defeating fact: the key meets every criterion the required base meets, at no cost, and
  `principle@nothing-of-a-project-is-compiled-in` has a project's own files declare what a tool
  reads. Rival: `origin/HEAD` as the default. Defeating fact: it is a guess the project cannot
  correct.
- The key is an interface others consume, so it earns a head at slice 1's harvest.

### Each tree-changing rewrite regenerates the generated files of each new commit through a hook, which `cli` implements over `check`; a conflict confined to generated files is resolved by the regeneration

From `thread@history-commands@generated-files-at-replay` and
`thread@history-commands@tree-fixer-home`. Conditions:

- The history crate defines the hook, illustrated in "New names, in one place", and depends on `git`
  alone; it runs with no hook outside a project that has a manifest.
- In the merge replay, where every conflicted path is one the hook regenerates, the run keeps the
  merged tree and regenerates; any other conflict stops the run.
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
- The adapter in `cli`. Rival: `check` implementing the trait, a new edge from `check` to the history
  crate. Defeating fact: the hook's substance is `check`'s one list and tree assembly, which `check`
  publishes either way; with the adapter in `cli`, the history crate stays a dependency of `cli`
  alone. The scout established that the model alone does not compute a tree's generated files
  (`argument@history-commands@arg-33`).
- Its premise is judged by `acceptance@history-commands@reorder-passes-commits`.

### `reword` admits uncommitted changes in the working tree and the index

From `thread@history-commands@reword-with-dirty-tree`. Conditions:

- `reword` changes no tree: every new commit keeps its old tree, and only the branch ref moves, so
  the index and the working tree are as valid after it as before. It checks that the tree at HEAD
  is unchanged.
- Every other rewriting command refuses a dirty tree, untracked files included.
- `design@knowledge-architect@no-operation-loses-content` gains the case, at slice 1's harvest: a
  history edit that changes no tree runs with uncommitted changes.
- It answers `issue@check@a-failing-message-waits-for-a-history-edit-while-work-is-uncommitted`.
- Reword with a dirty tree, on the owner's word in round 11, "This command has no reason to lose a
  dirty tree if done right". Rival: the clean-tree rule for every command. The fork: both meet
  every binding criterion; the first costs one more case in the head, the second has each failing
  message wait for a clean tree; the owner ranked the immediate repair of a failing message above
  one rule with no exception, which no goal ranks.

### The installed text, and this repository's root, name the commands where they ask for a history edit today

From `thread@history-commands@installed-text-names-history`. Conditions:

- Slice 1 changes, for the reword: the review skill's sentence that asks a repair of an older
  message "by a history edit of the branch", whose clause "only with no uncommitted work in the
  tree" also yields to `thread@history-commands@reword-with-dirty-tree`; and this root's
  `instructions@git-workflow` point 2, whose reword procedure is replaced by the command.
- Slice 2 changes, for the fold and the rebase: `primer@branch-commits`, "by a history edit with no
  uncommitted work in the tree", and this root's point 2 fold procedure, and the rebase of point 3,
  whose procedure for a conflict in a generated file stays for a hand rebase.
- No new skill; each text is written under `skill@knowledge-architect-agent-configuration` when it
  lands, and the installed text names the command as `{{command}} history <subcommand>`.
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

Empty at the milestone's level: the mapping tables of the commands are in the slice specs.

## Losing alternatives

- `rewrite` as the crate's name; the queries hosted in `query`: lost to
  `thread@history-commands@history-names`, for the reasons in its decided design.
- A separate program, or a library the maintenance crate calls: lost to
  `thread@history-commands@history-in-klarch`, `rejected@knowledge-architect@one-program-per-tool`.
- Keeping the manifest refusal for `history` too, the session's default (a) of the reply to round
  5; a fact making the exemption serve a target project, option (c): withdrawn when the owner
  reworded the goal, option (b), in rounds 6 and 8.
- A temporary index for building trees, (a), and the caller-controlled index option, (a′): lost to
  (b) in `thread@history-commands@git-write-side`; (a′) is its named fallback.
- `git rebase -i` with a scripted todo, and `git replay`: lost to
  `thread@history-commands@replay-mechanism`.
- `git filter-repo`, `fast-export`/`fast-import` and `commit-tree`: tcfd's design records why each
  lost there; this plan takes none, and a slice that leans on any of those reasons measures it again
  first, per rule 5 of "How the work is done".
- Relying on origin as the backup: lost to `thread@history-commands@old-head-kept`.
- Apply by default with `--dry-run`; JSON output; coloured output: lost to
  `thread@history-commands@report-before-apply`.
- An always-required base; `origin/HEAD` as default: lost to
  `thread@history-commands@range-and-base`.
- Leaving the regeneration out; calling a `klarch index` from PATH; a separate command applying the
  fixes across the branch: lost to `thread@history-commands@generated-files-at-replay`.
- `check` implementing the hook: lost to `thread@history-commands@tree-fixer-home`.
- Widening the hook to a stopped `git rebase` or cherry-pick: declined by the owner in round 9.
- The clean-tree rule for `reword` too: lost to `thread@history-commands@reword-with-dirty-tree`.
- A new branch-work skill now: lost to `thread@history-commands@installed-text-names-history`.
- A blind reimplementation: lost to `thread@history-commands@port-reference`.
- The output thread, `thread@history-commands@history-output-shape`: superseded, absorbed by
  `thread@history-commands@report-before-apply`.

## Readings

None: the work implements no external specification. What it reads of git's behaviour is grounding
on a tool, per rule 5 of "How the work is done".

## Premortem

Suppose the milestone shipped and failed. The causes the reply to round 9 named, each with the
thread it stresses and its verdict:

| # | cause | thread | verdict |
| --- | --- | --- | --- |
| P1 | The merge-tree loop conflicts on a reorder that `git rebase` with the same todo resolves cleanly, so agents fall back to hand rebases | `thread@history-commands@replay-mechanism` | becomes an acceptance criterion, `acceptance@history-commands@loop-matches-rebase` |
| P2 | The hook regenerates from a tree object differently from a working tree, so a rewritten branch fails the per-commit gate | `thread@history-commands@generated-files-at-replay`, `thread@history-commands@tree-fixer-home` | becomes an acceptance criterion, `acceptance@history-commands@reorder-passes-commits` |
| P3 | A moved commit's diff changes silently while the final tree stays equal, a check tcfd's positional check does not make | `thread@history-commands@replay-mechanism` | a claim of slice 2: each replayed commit's patch-id equals its original's where no conflict arose |
| P4 | `reword` with a dirty tree loses staged content or changes what `git status` shows | `thread@history-commands@reword-with-dirty-tree` | a claim of slice 1: with staged and unstaged changes, the index, the working tree and `git status` are byte-identical before and after |
| P5 | The default base names a stale `origin/main`, so the range holds commits already on main | `thread@history-commands@range-and-base` | a claim of slice 1: the plan output prints the base's last fetch date, as tcfd does |
| P6 | A triocfd trap no longer holds, or holds differently, on git 2.40 to 2.53 | `thread@history-commands@port-reference` | a claim of each slice: each trap a decision leans on is measured again, in its grounding file |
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

1. [Slice 1: the write side of `git`, the history crate, and `reword`](write-side-and-reword/README.md):
   the split of `git.rs`, move-only, unless the worktree spec has landed it; the
   write side; the crate, its dispatch with no manifest at the three sites, the base key, `reword`
   with a dirty tree admitted, `backups`, `list-large-paths`, and the installed text for the
   reword. Fails alone on: a rewrite of the same trees, or the dispatch.
2. [Slice 2: the merge replay, the hook, `move-commits` and `squash-scattered`](replay-and-gather/README.md):
   the split of the part of `check` the hook writes into, move-only; the merge-tree replay, floor
   2.40; the hook, `check` publishing the function and `cli` the adapter; `move-commits` with its
   mode onto a new base; `squash-scattered` with `--fixups`; the installed text for the fold and the
   rebase. Fails alone on: a merge of trees, or a regenerated file.
3. [Slice 3: `split-by-path` and `prune-dead-paths`](path-rewrites/README.md). Fails alone on: the
   groups of paths a commit is split by, or the paths a prune removes.

## Order rationale

- Slice 1 before slice 2: slice 2's rewrites write commits and move refs through the write side,
  the backup ref, the plan and `--apply` that slice 1 lands and proves on `reword`, the rewrite
  that changes no tree.
- Slice 2 before slice 3: slice 3's rewrites change trees, so they run the hook that slice 2 lands
  and proves.

## Defaults awaiting the owner

None: every thread was closed in the discussion, and no default of a review is pending.

## Harvest

- **This document's own row**, at the commit that deletes it after slice 3's harvest: each later
  consequence below is in the issue entry or the plan document of the later work it names; P1 and
  P2 are reported on once more and judged by the standard of
  `skill@knowledge-architect-planning@acceptance-criteria`; the rules of "How the work is done"
  leave with it, since they bind this milestone alone.
- Each slice's row is in its spec.

## Later consequences

- **The shaping of a branch for review**, `issue@agent-skills@the-workflow-shapes-no-branch-s-work-for-review`,
  whose re-entry point is the landing of these commands: its design names the shapes an installed
  text asks for and the commands that reach them, and reopens
  `design@agent-skills@review-repair-appended-or-folded`, whose premise the owner reported, in
  round 3, no longer holds once worked methods and tools ship.
- **The merge predicate**: `issue@xtask@the-merge-predicate-has-no-command`; where the maintenance tool keeps a reword or a fold of its own, it calls the
  published command and keeps only this repository's part.
- **The gates' base**: `--require-rebased` could read the manifest's `[history] base`; a later
  decision of the gates.
- **Another command used outside a target project**, such as `transcript`: admitted by the reworded
  goal, owed by none; a work of its own.
- **The fallback (a′)** of `thread@history-commands@git-write-side`, if a later command needs an
  index of its own.
