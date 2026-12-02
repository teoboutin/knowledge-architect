# CI runs on a pull request opened when the work is ready; Linux alone blocks a merge, and a release waits for the three systems

## Status and audience

This spec is the plan of the work that changes how CI runs on this repository's branches and
releases:

- no draft pull request: a branch is pushed from its first commit, and its pull request is opened
  once the work is ready; CI runs on every push to an open pull request and holds no condition on
  the draft flag;
- each pull request runs the gates on Linux, Windows and macOS, and Linux alone blocks its merge;
  the two other systems run in a workflow of their own, which the session reads after the merge;
- a release waits for the gates on the three systems, run on the commit its tag names, before the
  owner is asked to approve the publish;
- a session waits for CI by watching the run of the branch's head commit, never the latest run;
- the CI workflow the setup skill shows a project takes the same trigger, and `--ci`, on Linux
  alone.

**The spec is carried by the branch that builds its work**, that of pull
request 97, whose first commit adds it; it is not merged alone. It leaves the repository when its
work lands, deleted by that branch, after the harvest and the review before the merge.

- **This branch's own pull request follows today's `instructions@git-workflow` until it merges**:
  it was opened as a draft at the branch's first push, and is marked ready once, with `gh pr ready`,
  after its review, as today's point 4 says. The procedure step 6 writes applies from the merge.
- **The opt-level branch merges first**, and this branch is rebased onto it before its work
  starts: both edit `skill@klarch-release`, `path@agent-skills@content/skills/setup/SKILL.md` and the
  changelogs.
- Where this spec and a design home disagree on a point that "What is already decided" does not
  list as reversed or rewritten, the design home wins, and the disagreement is a defect of this spec.
- Every name it uses is defined in it, under Names or New names, or exists in the tree.
- Where the owner's word is awaited, `skill@knowledge-architect-planning@working-a-slice` says what
  waits.

**Written for a session that did not witness the design discussion.** The discussion is one session.
It begins at the owner's message whose opening words are "Recently in thaum (you'll find a checkout
at ../games/thaum, don't touch it, read only), I changed the default build/test procedure", and
ends at the owner's word on the last checkpoint table, the message "Q1: default / Agreed on the full
table / Anything else that needs my word ?". Its trimmed transcript is
[the discussion's transcript](transcripts/1.txt). The rounds are numbered by the owner's messages,
in order:

| round | the owner's message opens with |
| --- | --- |
| 1 | "Recently in thaum" |
| 2 | "As a side note, I think github is having a shortage of macos runners" |
| 3 | "About platform-check-scope: the only target project using main" |
| 4 | "agreed on all new points here" |
| 5 | "for the optim dev mode, in the recommendation" |
| 6 | "agreed on this small change to the recommendation" |
| 7 | "actually, there is one small problem still" |
| 8 | "For the opt level branch, agreed to keep it with the in-change path" (typed while the session was mid-turn) |
| 9 | "Agreed on the "bumping the pin" trigger for that measurement" |
| 10 | "Q1: default" |

The owner ruled on D1 and D2 after round 10, during the plan reviews of this spec: those rulings are
in no transcript, and their attribution under "Defaults awaiting the owner" is their whole record.

**The discussion covered two pieces of work, and this spec carries one.** The first, the dev
profile's opt-level, is outside it: see "What the work is". The owner's messages of rounds 5 to 8
bear on that piece alone, but for one point of round 8, on the design skill's paths, and round 9
bears on both; the session's reply to round 6 carries the second record search's findings on this
work.

**The spec was written on the full path.** The session argued, in its reply to round 6,
`argument@ci-on-ready-pull-requests@arg-36`, that `design@agent-skills@in-change-path` sends this
work to a plan document, since it was not under way when the discussion opened. The owner agreed in
round 9 to one spec for this branch, while holding, in round 8, that the trigger conditions and the
name of the two paths are not very right, in the owner's view, and that the choice is more about the size and the scope of a
change; that view is recorded in
`issue@agent-skills@sessions-misread-which-course-a-design-discussion-takes`.

## How the work is done

Under `skill@knowledge-architect-planning`, the work of a spec, `skill@knowledge-architect-planning@working-a-slice`.

## Names

| name | what it names |
| --- | --- |
| the gates, the gates step | `cargo x gates`, the tool whose list is `path@xtask@src/gates.rs`, per `design@xtask@gates-list-primary-home`; in CI, the step that runs `cargo --locked x gates --locked --fail-fast --require-rebased --full --ci` |
| the three systems | the runner labels `ubuntu-latest`, `windows-latest` and `macos-latest`, the systems of `design@knowledge-architect@platforms-served` |
| the required context | the status check named `check` that the ruleset on main requires, per `design@knowledge-architect@main-is-guarded-by-a-ruleset` and `design@knowledge-architect@one-required-context`; GitHub matches it by name alone |
| the merge predicate | the commands of `instructions@git-workflow` point 5 that a session runs before `gh pr merge` |
| the watch | the command a session runs to wait for the CI run of a push and read its verdict |
| the release gate | the job `gates` that `release.yml` gains, a call of `gates.yml` on the three systems, which `publish` needs; no gate of the list of `path@xtask@src/gates.rs` |
| cross clippy | the gate that runs clippy for the target `x86_64-pc-windows-gnu` on Linux, per `design@gates@cross-clippy-gate` |
| N, T, W, K | the shapes of `thread@ci-on-ready-pull-requests@ci-trigger-shape`: N, no pull request before the work is ready and no draft condition; T, `types: [ready_for_review]` alone; W, a run when marked ready plus runs started by hand through `workflow_dispatch`; K, today's shape |
| M, P, today's shape | the shapes of `thread@ci-on-ready-pull-requests@platform-check-scope`: M, each pull request runs the three systems and Linux alone blocks the merge; P, Linux alone on each pull request, the three systems weekly on main, near a release, and by hand on a branch judged sensitive to the platform; today's shape, the three systems each blocking |
| R1, R2 | the shapes of `thread@ci-on-ready-pull-requests@release-platform-check`: R1, the release workflow runs the gates on the three systems at the tag; R2, a step of `skill@klarch-release` that looks for a successful run before tagging |
| Q1 | the question put to the owner in the session's reply to round 9, on the CI workflow the setup skill shows, ruled in round 10 |
| the opt-level branch | the branch `deps-at-opt-level-1`, pull request 96, built and merging before this branch; its first commit is, on 2026-12-02, "[agent-skills, cli, create, knowledge-architect] The dev profile builds the dependencies at opt-level 1, here and in the workspace the setup skill shows", a subject that the harvest re-checks on main |
| the history | the runs of `path@knowledge-architect@.github/workflows/ci.yml` that GitHub lists for this repository on 2026-12-02, 883 runs from 2026-10-15 to 2026-12-01, of which 18 ran the three systems, from 2026-11-25 to 2026-12-01. The script that re-takes its counts and its medians is in the message of the commit that adds this spec, "[plans, knowledge-architect, agent-skills, xtask] A spec: CI runs on a pull request opened when the work is ready, Linux alone blocks a merge, and a release waits for the three systems" |

## What the work is

**Today, at each site the work touches:**

- `path@knowledge-architect@.github/workflows/ci.yml` triggers on `pull_request` with the types
  `opened`, `synchronize`, `reopened` and `ready_for_review`. Its job `gates` runs the gates in a
  matrix over the three systems, skipped on a draft by `if: ${{ !github.event.pull_request.draft }}`.
  Its job `check` needs `gates`, runs on `!github.event.pull_request.draft && always()`, and passes
  when `needs.gates.result` is `success`. Its concurrency group is
  `ci-<pull request number>-<draft flag>`. Its comments cite `design@xtask@gates-list-primary-home`,
  `design@xtask@ci-differs-by-flags`, `design@gates@annotations-under-actions`,
  `design@knowledge-architect@platforms-served`, `design@knowledge-architect@blocking-jobs`,
  `rejected@knowledge-architect@ci-skips-a-draft` (its successor `design@knowledge-architect@ci-trigger-shape`),
  `design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head`,
  `design@knowledge-architect@one-required-context` and
  `design@xtask@ci-passes-locked-ahead-of-the-alias`.
- `path@knowledge-architect@.github/workflows/release.yml` triggers on a pushed tag `v*`, and its
  comment argues for a tag push over a manual dispatch. Its job `verify` checks that the tag names a
  commit on main and the version of every published crate; its job `publish` needs `verify` alone,
  runs in the environment `release`, whose approval is the owner's word, and publishes. Its comments
  cite `design@knowledge-architect@publish-after-merge`,
  `design@knowledge-architect@owner-word-mechanism`, `design@knowledge-architect@publish-credential`,
  `design@knowledge-architect@partial-publish-rerun` and `skill@klarch-release`.
- No other workflow exists under `path@knowledge-architect@.github/workflows/`.
- `path@xtask@src/gates.rs` holds the gate list and, in its test module, five tests:
  `this_repository_runs_the_recommended_list_over_its_own_checker_and_the_cross_gate`,
  `the_toolchain_file_declares_the_cross_gate_s_target`,
  `ci_runs_the_gates_on_three_systems_behind_one_gathering_job`, which compares the whole of
  `ci.yml`, comments and blank lines excepted, through the helper `lines`, with an expected text,
  `the_x_alias_runs_the_maintenance_crate_in_release` and
  `the_parse_test_reads_the_library_s_ci_variable`. The doc comment of `gates()` names CI's
  command.
- The root `CLAUDE.md`, `instructions@git-workflow`: point 1 opens a draft pull request at the
  first push, `gh pr create --draft`; point 4 marks it ready, `gh pr ready`, after checking that
  `gh pr view <branch> --json headRefOid` equals `git rev-parse HEAD`; point 5's merge predicate reads
  `isDraft` and asks `gh run list --commit $(git rev-parse HEAD)` for any run whose conclusion is
  `success`. `instructions@verify-mechanically` says "CI runs the same tool on every ready pull
  request".
- `skill@klarch-release`: step 3 says "push the branch and open a draft pull request, per
  `instructions@git-workflow`, point 1"; step 12 says the `publish` job waits for the approval once
  `verify` has checked the tag; `skill@klarch-release@failed-publish` names a failure of `verify`
  among the failures it handles.
- The shipped CI workflow, `path@agent-skills@snippets/ci.yml`, which
  `skill@knowledge-architect-setup@rust-project` inlines: one job `check` on `ubuntu-latest`, the
  same types and draft condition as this repository's, and the gates command without `--ci`. The
  paragraph below it in `path@agent-skills@content/skills/setup/SKILL.md` says CI runs "on every pull
  request that is ready" and that whoever merges reads the draft flag. The test
  `the_ci_workflow_runs_flags_the_gates_library_declares` of `path@testing@tests/scaffold.rs`
  requires exactly one `run:` line holding ` x gates` in the snippet and parses its flags with the
  gates library.

**Outside the work:**

- **The dev profile's opt-level**, the threads #dev-deps-opt-level, #dev-profile-opt-level,
  #ci-opt-level, #shipped-dev-profile and #workspace-opt-recheck of the same discussion. It is built
  on the opt-level branch, on the in-change path, its deliberation in that branch's commit message:
  the session's default, with its argument, `argument@ci-on-ready-pull-requests@arg-36`, which the
  owner agreed to keep in round 8. This spec carries none of its design.
- **The time of the Windows job.** Most of its test run is spent in `scaffold.rs` and `binary.rs`
  of `path@knowledge-architect@crates/testing/`. `scaffold.rs` builds in release in a target
  directory of its own, out of the dev profile's reach; `binary.rs` is reached by the profile,
  through the nested build of `klarch`, and spends its time on Windows in process starts. This work
  stops the merge waiting for the job, and leaves its length as it is; the work that would shorten
  it is `issue@knowledge-architect@the-windows-ci-job-is-spent-in-two-test-binaries-that-start-processes`,
  opened by the commit that adds this spec.
- **A run on main that fills the build caches**, which
  `issue@knowledge-architect@a-pull-request-s-first-ci-run-starts-with-no-cache` asks for. This work
  only corrects that entry's wording.
- **A command of a knowledge-architect tool that waits for the head's run, and the release gate or
  the watch in the shipped text**: ruled out of this work by the owner, D1 and D2.
- **The trigger of the design skill's two paths**: see "Status and audience".

## What is already decided

**The decisions the design rests on and does not argue again:**

- `goal@every-target-project-can-adopt-it`: a target project adopts a published version, "moves to
  a new version of knowledge-architect when it chooses". The reading is the session's, against the
  rival reading that a target project takes main, `argument@ci-on-ready-pull-requests@arg-37`.
- `goal@serves-one-kind-of-project` and `design@knowledge-architect@platforms-served`: the gates run
  on the three systems.
- `design@knowledge-architect@main-is-guarded-by-a-ruleset`: the ruleset requires the context
  `check` on a branch up to date with main.
- `design@xtask@gates-list-primary-home` and `design@xtask@ci-differs-by-flags`: one gate list, one
  command, CI's differences carried by flags.
- `design@knowledge-architect@owner-word-mechanism` and
  `design@knowledge-architect@owner-pushes-the-release-tag`: the owner's word to publish is the
  approval of the `release` environment, which admits only runs of a tag `v*`, and the release tag
  is the owner's to push.
- `design@agent-skills@release-maintenance-build`: no gate replaces the `x` binary that runs it.
- `design@gates@ci-flag-for-ci-only-requirements`: `--ci`.
- `goal@generic-tools-and-procedures-are-shipped`: a generic part ships once the owner takes it in.
- `design@agent-skills@installed-text-requires-no-ci-and-no-pull-request`: the installed text
  requires no CI and no pull request.
- `design@agent-skills@existing-heads-on-touch`: a head the work's change touches is brought to the
  rules on design heads by a step before the harvest; this work applies it to
  `design@knowledge-architect@git-flow` under D3.

**The decisions the work reverses or rewrites**, with every text each repair touches, found by
`cargo klarch show` on each and by a grep of the tree for "draft pull", "ready pull request",
"marked ready", "gh pr ready", "--draft", "ready_for_review", "blocks a merge", "each system",
"matrix" and "gathering", and of `path@knowledge-architect@.github/workflows/` for the heads' slugs,
since no check reads a YAML comment, per `issue@model@references-are-read-in-markdown-and-rust-only`.
The step or the harvest that updates each is named.

| decision | what changes | the texts the repair touches, and who updates them |
| --- | --- | --- |
| `design@knowledge-architect@blocking-jobs` | **reversed**: the system the project is developed on, Linux, alone blocks a merge. Its premise, "a state of main that fails on one system is one a target project on that system cannot take", is false here, by `goal@every-target-project-can-adopt-it` and the owner's report of round 3, hedged "as of now". The head cites `design@knowledge-architect@publish-after-merge` as its premise that no published version carries a failure | the head, at the harvest; the comment of `ci.yml` that cites it, step 4; `design@knowledge-architect@platforms-served`, which restates it, at the harvest |
| `design@knowledge-architect@platforms-served` | **rewritten**: its first sentence, "CI blocks a merge on each", and its rival paragraph, which the release gate answers instead | the head, at the harvest; it is cited by 18 sites the checker reads, each read for a statement that CI blocks a merge on each system: none but the heads of this table states it |
| `design@knowledge-architect@one-required-context` | **rewritten**: `ci.yml` has one job, `check`, on Linux, which runs the gates step itself, since GitHub reports a job that calls a reusable workflow as `<job name> / <reusable job name>`; no gathering job and no `always()`; the systems that do not block run in `platforms.yml`, which the ruleset does not require, and no other workflow names a job `check`. Its sentence that names `path@xtask@src/gates.rs` as the test's place | the sentence naming the test's place, re-pointed at step 1; the head, at the harvest; the comment of `ci.yml`, step 4 |
| `rejected@knowledge-architect@ci-skips-a-draft` (its successor `design@knowledge-architect@ci-trigger-shape`) | **rewritten under a new slug**, #ci-trigger-shape by default, its availability re-checked with `cargo klarch id` at the harvest, since the old slug would name what the head denies: CI does not check a branch before its pull request, which is opened when the work is ready; its argument, a run judging a state in the middle of the work, stays | its sentence that cited `a-ci-run-skipped-on-a-draft-reads-as-passing`, which the commit that adds this spec closes, ended at "A skipped run reads as passing."; the head, at the harvest; every citation of the old slug, re-pointed at the harvest, the old slug carried beside the new reference where `primer@where-knowledge-goes` asks; the comments of `ci.yml`, step 2; `instructions@git-workflow` point 1, step 6 |
| `design@knowledge-architect@git-flow` | **rewritten**: its first bullet's draft pull request at the first commit; and, under D3, the whole head brought to the rules on design heads | step 8 under D3; that issue closed by step 8, D3 being ruled at its default; `instructions@git-workflow` point 1, step 6 |
| `design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head` | **rewritten**: the merge no longer reads the draft flag, and asks for the latest run of `ci.yml` on the head and its conclusion `success`, the run a watch keyed on the head follows | the head, at the harvest; the comment of `ci.yml`, step 2; `instructions@git-workflow` points 4 and 5, step 6; `issue@xtask@the-reword-the-fold-and-the-merge-predicate-have-no-command`, whose text on the predicate reads `isDraft` and `gh pr ready`, at the harvest |
| `design@knowledge-architect@main-is-guarded-by-a-ruleset` | **rewritten**: its gap, "a job skipped while the pull request was a draft counts as passing", is gone | the head, at the harvest |
| `design@knowledge-architect@publish-after-merge` | **rewritten**, the one home of the release gate: "after review and CI have judged exactly what it publishes" now holds at the release: the release workflow runs the gates on the three systems at the tagged commit before the approval | the head, at the harvest; the comment of `release.yml`, step 5; `skill@klarch-release` step 12 and `skill@klarch-release@failed-publish`, step 6 |
| `design@xtask@gates-list-primary-home` | **rewritten**: the gates step runs in the job `check` of `ci.yml` and in the reusable `gates.yml`, called by `platforms.yml` and `release.yml`; its "on every push to a ready pull request" becomes every push to an open pull request and the release tag | the head, at the harvest; the doc comment of `gates()` in `path@xtask@src/gates.rs`, which names CI's command, reworded where false at step 5 |
| `design@xtask@ci-differs-by-flags` | **a member added**, which its argument covers: CI's command at a tag passes no `--require-rebased`, since a tag is judged, not a branch | the head, at the harvest |
| `design@gates@rebase-checks-behind-a-flag` | **rewritten**: its "CI passes the flag" holds of CI on a branch, and the release gate's run at a tag passes none, the member above; found by the spec's design audit | the head, at the harvest |

**The issues the work closes, opens or touches:**

- `a-ci-run-skipped-on-a-draft-reads-as-passing`, a `todo`, is closed by the commit that adds this
  spec, which schedules its work, per `skill@knowledge-architect-planning@spec-or-milestone`. Its
  reading that a run started by `workflow_dispatch` does not satisfy a required check of a ruleset
  was right: see "Readings".
- `issue@knowledge-architect@the-windows-ci-job-is-spent-in-two-test-binaries-that-start-processes`
  is opened by the commit that adds this spec, with the figures of the two measuring runs; it cites
  this spec, and that citation is repaired at the harvest.
- `the-ci-workflow-a-project-is-shown-runs-on-linux-and-without-ci`, a
  `question`, answered by the owner's ruling on Q1 in round 10, is closed by the commit that adds
  this spec, which schedules its work, per `skill@knowledge-architect-planning@spec-or-milestone`;
  step 7 does what it names.
- `the-git-flow-head-bundles-unargued-statements`: closed by step 8, D3
  being ruled at its default.
- `issue@knowledge-architect@a-pull-request-s-first-ci-run-starts-with-no-cache`: its "With the
  matrix of three systems, three caches are missing in place of one" becomes false at step 4, and is
  reworded at the harvest.
- `issue@knowledge-architect@nothing-compares-the-pins-of-the-checker-and-its-two-libraries`: its
  sentence that the snippet's command "passes `--locked --fail-fast --require-rebased --full` and no
  `--ci`, so it parses under both versions" becomes false at step 7, under which the shipped command
  needs the gates library at 0.10.0 or later; step 7 rewords it.
- `issue@agent-skills@installed-text-assumes-pull-requests-and-ci` quotes the setup skill's "on every
  pull request that is ready", which step 7 rewrites: the quotation is brought to the new text at
  step 7.
- `issue@agent-skills@no-head-argues-an-outside-instruction-s-precedence-or-the-reliance-on-the-harness`
  and `issue@agent-skills@the-agent-configuration-skill-names-no-place-for-a-local-uncommitted-instruction`
  each say a session skipped "the draft pull request" the root `CLAUDE.md` asks for: once step 6
  lands, the root `CLAUDE.md` asks for none, and each sentence is put in the past at the harvest.
- `issue@agent-skills@sessions-misread-which-course-a-design-discussion-takes`: the commit that adds
  this spec adds its instance 7, which cites this spec; that citation is repaired at the harvest.
- `issue@xtask@the-reword-the-fold-and-the-merge-predicate-have-no-command`: the commit that adds
  this spec adds the lead of D2, which cites this spec; that citation, and its text on the predicate,
  are repaired at the harvest.

**The heads the harvest touches without reversing or rewriting them: none.** The search: the heads
that `cargo klarch show` lists as citing each decision above, and those a grep of the design homes of
every Component returns for the words listed above; of these, the heads not in the table above were
read, `design@knowledge-architect@platform-skips`, `design@knowledge-architect@toolchain-is-pinned`,
`design@knowledge-architect@printed-paths-with-slashes`,
`design@knowledge-architect@owner-pushes-the-release-tag`,
`design@knowledge-architect@placeholder-at-the-merge-of-its-crate`,
`design@xtask@ci-builds-the-tip-alone` and the head of `register@gates@design` that names this
repository's list, and each stays true as written. `design@knowledge-architect@git-flow` is brought
to the rules by step 8, under D3.

**The verdicts of the discussion's two record searches whose outcome changed something.** Every
other verdict is in [the discussion's searches](search/discussion-1.txt); the first search's lines
also cover the threads of the opt-level branch.

- `design@xtask@gates-list-primary-home`, `design@knowledge-architect@git-flow`,
  `design@knowledge-architect@main-is-guarded-by-a-ruleset`,
  `design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head` and
  `rejected@knowledge-architect@ci-skips-a-draft` (its successor `design@knowledge-architect@ci-trigger-shape`), `conflicts` with
  `thread@ci-on-ready-pull-requests@ci-trigger-shape` (first search): listed in the table above.
  Searchers also judged the thread a fork among N, T and K, and asked, in the field
  `owner-question` of their reports, whether the owner uses the draft pull requests; the owner's
  report of round 2 answered it.
- `a-ci-run-skipped-on-a-draft-reads-as-passing`, `closes`, and
  `the-git-flow-head-bundles-unargued-statements`, `trigger-met` (first
  search): listed above. The latter's re-entry point, "the next change that edits the head", is this
  work: D3.
- `issue@agent-skills@a-one-time-technical-setup-has-no-place-a-project-gets-it-from`, `trigger-met`
  (first search), against `thread@ci-on-ready-pull-requests@shipped-ci-trigger` as well as the
  opt-level branch's thread: answered for this thread. The work changes a file the setup skill
  already shows, `path@agent-skills@snippets/ci.yml`, and adds no one-time practice, so the entry's
  question does not arise here.
- `design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head`, `conflicts` with
  `thread@ci-on-ready-pull-requests@platform-check-scope` and
  `thread@ci-on-ready-pull-requests@watch-the-head-run` (second search): a run's conclusion covers
  every job, so with one workflow the merge would still wait for the three systems. This opened
  `thread@ci-on-ready-pull-requests@ci-workflow-split`.
- `design@knowledge-architect@one-required-context`, `design@knowledge-architect@blocking-jobs`,
  `design@knowledge-architect@platforms-served` and `design@knowledge-architect@publish-after-merge`,
  `conflicts` (second search): the last two were not in the session's draft; all four are in the table
  above.
- `design@knowledge-architect@git-flow`, `conflicts` with
  `thread@ci-on-ready-pull-requests@post-merge-platform-read`, and
  `the-git-flow-head-bundles-unargued-statements`, `worsens` (second
  search): the read after the merge, written in `instructions@git-workflow` point 5, would widen
  `design@knowledge-architect@git-flow` by an unargued statement, so it gets a home of its own: see
  the Harvest.
- `design@agent-skills@title-states-the-rule` and `design@agent-skills@one-decision-per-head`,
  `constrains` (second search): the reversed `design@knowledge-architect@blocking-jobs` is titled by
  what blocks a merge alone, the release gate's home is `design@knowledge-architect@publish-after-merge`
  alone, and the read after the merge has a head of its own.
- `design@xtask@ci-differs-by-flags`, `constrains` (second search): the release gate's flags are a
  member of that head, added at the harvest.
- `goal@generic-tools-and-procedures-are-shipped` and `goal@tasks-a-tool-does-better-are-the-tool-s`,
  `constrains, respect` (second search), each report asking in its field `owner-question` whether the
  owner takes in the release gate and the watch for the shipped text, and a tool for the watch: not
  put to the owner during the discussion; ruled by the owner afterwards, D1 and D2.
- `issue@model@references-are-read-in-markdown-and-rust-only`, `touches` (both searches): the
  comments of the workflow files cite heads, and no check reads them, so the table above lists them.

## Criteria

### The merge waits for a successful CI run on the head `##merge-waits-for-ci-on-the-head`

Binding, derived from `design@knowledge-architect@main-is-guarded-by-a-ruleset` and
`design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head`; named in the
session's reply to round 1. Met by `thread@ci-on-ready-pull-requests@ci-workflow-split`, under which
a successful run of `ci.yml` is the Linux verdict alone, and by
`thread@ci-on-ready-pull-requests@watch-the-head-run`.

### No published version fails on a system the project serves `##no-published-version-fails-on-a-served-system`

Binding, derived from `goal@every-target-project-can-adopt-it` and
`design@knowledge-architect@platforms-served`; named at the checkpoint of the session's reply to
round 9. Met by `thread@ci-on-ready-pull-requests@release-platform-check`.

### No gate replaces the `x` binary that runs it `##no-gate-replaces-the-x-binary`

Binding, derived from `design@agent-skills@release-maintenance-build`; named in the session's reply
to round 1 for the opt-level threads, and kept at the checkpoint. Met: this work changes no profile
and no alias.

### Each system runs the full gates and blocks the merge `##each-system-blocks-the-merge`

Binding, derived from `design@knowledge-architect@blocking-jobs` and
`design@knowledge-architect@platforms-served`; named in the session's reply to round 1. A criterion
derived from a decision binds until that decision is reversed, and
`thread@ci-on-ready-pull-requests@platform-check-scope` reverses `design@knowledge-architect@blocking-jobs`.
Its first half, each system runs the full gates, stays met, by
`thread@ci-on-ready-pull-requests@ci-workflow-split` and
`thread@ci-on-ready-pull-requests@release-platform-check`; its second half falls with the reversal.
The checkpoint of the session's reply to round 9 no longer lists it.

### Merge time `##merge-time`

Weighed; the owner reported in round 2 that the length of the Windows job and the wait for a macOS
runner slow the merges "a little bit". Met: Linux alone blocks, so a merge waits a median of 4.0
minutes, against 11.3 with the three systems, over the history, as the script named in Names
re-takes them (see `thread@ci-on-ready-pull-requests@platform-check-scope`).

### CI wall time, Windows first `##ci-wall-time`

Weighed; named in the session's reply to round 1, for the opt-level threads, from the owner's round 1.
For this work it is read as the merge's wait, met as "Merge time" says; the time of the Windows job
itself is unchanged, and is
`issue@knowledge-architect@the-windows-ci-job-is-spent-in-two-test-binaries-that-start-processes`.

## New names, in one place

```text
.github/workflows/gates.yml        new: the reusable workflow, `on: workflow_call`, holding the
                                   job `gates` that runs the gates step on each system it is
                                   given. Inputs, each of type string:
                                     systems  a JSON list of runner labels, read with fromJSON
                                              into the matrix
                                     ref      the commit to check out
                                     flags    the flags of the gates command beyond those every
                                              caller passes; `--require-rebased` for a pull request
.github/workflows/platforms.yml    new: on `pull_request`, one job `gates` calling gates.yml with
                                   systems ["windows-latest", "macos-latest"], ref the pull
                                   request's head SHA, flags `--require-rebased`; its concurrency
                                   group `platforms-<pull request number>`; not required
tools/xtask/tests/workflows.rs     new: the tests that read the workflow files, moved from the
                                   test module of tools/xtask/src/gates.rs, with its helper `lines`:
                                     ci_runs_the_gates_on_linux_in_the_one_required_job
                                     gates_yml_runs_the_gates_step_on_each_system_it_is_given
                                     platforms_runs_the_gates_on_windows_and_macos
                                     release_publishes_only_after_the_gates_on_the_three_systems
                                     no_workflow_but_ci_names_a_job_check
.github/workflows/ci.yml           existing: one job, `check`, on ubuntu-latest
.github/workflows/release.yml      existing: gains a job `gates`, a call of gates.yml with the
                                   three systems; `publish` needs `verify` and `gates`
```

The new files are `path@knowledge-architect@.github/workflows/gates.yml`,
`path@knowledge-architect@.github/workflows/platforms.yml` and
`path@xtask@tests/workflows.rs`. The test `ci_runs_the_gates_on_three_systems_behind_one_gathering_job`
keeps its name at step 1 and becomes `ci_runs_the_gates_on_linux_in_the_one_required_job` at step 4.

## Decided design

Each subsection states a decided thread's shape and every condition of its closure. The argument is
in [the deliberation](deliberation.md).

### No draft pull request: CI runs on a pull request opened when the work is ready

`thread@ci-on-ready-pull-requests@ci-trigger-shape`, shape N.

- A branch is pushed from its first commit, as today, and has no pull request until its work is
  ready: once its review's repairs are pushed and it is rebased, its pull request is opened, not as
  a draft, `gh pr create`.
- `ci.yml` keeps the default activity types of `pull_request`, `opened`, `synchronize` and
  `reopened`, and holds no condition on the draft flag. A pull request opened as a draft by mistake
  is checked like any other.
- The concurrency group loses the draft flag: `ci-<pull request number>`.
- The merge predicate no longer reads the draft flag. It still checks that GitHub's head of the pull
  request is `git rev-parse HEAD`, and asks for the latest run of `ci.yml` on that head, whose
  conclusion must be `success`, per "Two workflows".
- The draft bullet of `design@knowledge-architect@git-flow` becomes a pointer to the head that holds
  N's argument, with the rest of that head brought to the rules under D3.
- The nearest rival, T, and the others: "Losing alternatives".

### Each pull request runs the three systems, and Linux alone blocks its merge

`thread@ci-on-ready-pull-requests@platform-check-scope`, shape M.

- Every pull request runs the gates on the three systems, on the same events.
- The merge waits for Linux alone. A failure on Windows or macOS does not block it.
- `design@knowledge-architect@blocking-jobs` is reversed on its premise. A target project takes a
  published version, by `goal@every-target-project-can-adopt-it`, "moves to a new version of
  knowledge-architect when it chooses", and the owner reported in round 3 that the only project that
  uses main is knowledge-architect itself, developed on Linux alone, which the owner can guarantee as
  its owner and its only contributor as of now. The rewritten head records that report as a premise,
  bounded in time by that hedge, and open to challenge.
- No published version carries a failure of another system, by "A release waits for the gates on
  the three systems", which the head cites as its premise rather than states.
- A failure on Windows or macOS shows on the pull request that caused it, and is read after the
  merge, by "The session reads the two other systems after the merge".

### Two workflows: `ci.yml`, required, Linux alone; `platforms.yml`, not required

`thread@ci-on-ready-pull-requests@ci-workflow-split`.

- `ci.yml` has one job, named `check`, on `ubuntu-latest`. That job is the required context. The
  job that gathered the systems, its `always()` and the matrix leave `ci.yml`.
- **The context must still be reported as `check`.** GitHub reports a job that calls a reusable
  workflow as `<job name> / <reusable job name>`, and the ruleset waits for `check`, so a job `check`
  calling `gates.yml` would leave every pull request pending. So the job `check` runs the gates step
  itself, its steps written in `ci.yml`, and does not call `gates.yml`. Its settings are those of
  today's job `gates` on one system: `runs-on: ubuntu-latest`, a time limit of 30 minutes,
  `shell: bash`, a checkout of `github.event.pull_request.head.sha` at full depth, the step
  `toolchains`, the pinned `Swatinem/rust-cache`, the gates step, and the artifact
  `gate-logs-ubuntu-latest` uploaded on a failure. The fallback, `check` calling `gates.yml`, needs
  the owner to change the ruleset to the composed name, on the owner's word;
  `design@knowledge-architect@one-required-context` argues the cost of a changed required context:
  the pull request that changes it reports none of the contexts the old setting requires.
- **No other workflow names a job `check`.** GitHub matches a required check by name alone,
  "Required status checks do not take workflow, matrix, or event trigger types into account", so a
  job `check` in another workflow on `pull_request` would report the required context.
- `platforms.yml` runs on the same `pull_request` events, with one job `gates` that calls
  `gates.yml` with `systems` `["windows-latest", "macos-latest"]`, `ref` the pull request's head
  SHA and `flags` `--require-rebased`, and is not required by the ruleset. Its concurrency group is
  `platforms-<pull request number>`: GitHub scopes a concurrency group to the repository, so a
  group shared with `ci.yml` would cancel one workflow's run with the other's.
- `gates.yml` holds the job `gates` that runs the gates step on each system of its input `systems`,
  read with `fromJSON`, with today's settings: `fail-fast: false`, a time limit of 30 minutes,
  `shell: bash`, a checkout of its input `ref` at full depth, the step `toolchains`, the pinned
  `Swatinem/rust-cache`, and the artifact `gate-logs-<system>` uploaded on a failure.
- **The gates command is one command in two files.** `ci.yml`'s gates command equals `gates.yml`'s
  with `platforms.yml`'s `flags` substituted for `${{ inputs.flags }}`; the test of
  `path@xtask@tests/workflows.rs` checks that equality.
- The merge predicate asks for the latest run of `ci.yml` on the head,
  `gh run list --workflow ci.yml --commit <head> -L 1`, and its conclusion `success`: GitHub's
  required checks evaluate the latest check suite of each workflow, and a successful run of
  `platforms.yml` on the same head is no merge verdict. The watch follows the run of `ci.yml`, and
  `gh run watch <id> --exit-status` then means the Linux verdict exactly.

### A release waits for the gates on the three systems, on the commit its tag names

`thread@ci-on-ready-pull-requests@release-platform-check`, shape R1. Its one home is the rewritten
`design@knowledge-architect@publish-after-merge`.

- `release.yml` gains a job `gates`, a call of `gates.yml` with the three systems, its `ref` the
  commit the tag names (`github.sha` on a tag push), and no `--require-rebased`, which judges a branch,
  not a tag. `release.yml` gains no trigger: a tag push stays its one trigger, and the owner's.
- `publish` needs `verify` and `gates`. GitHub asks the owner to approve the `release` environment
  only once both have passed, so a tag whose tree fails on one system never reaches the approval.
- The run checks the commit that is published. A rebase merge gives main new SHAs, so no pull
  request's run ever checked the commit main holds.
- What `cargo x gates` does on a commit of main, where `commits` judges an empty range
  `origin/main..HEAD` and `--require-rebased` is not passed, is checked by step 5's scratch run
  before the release relies on it; if the gates fail there, the step stops and reports.
- The cost: one run on the three systems per release before the approval, estimated by the session
  at about 10 to 15 minutes from the history's Windows jobs, longer while no macOS runner is free.

### The session reads the two other systems after the merge

`thread@ci-on-ready-pull-requests@post-merge-platform-read`.

- `instructions@git-workflow` point 5 gains one step after `gh pr merge`: once the run of
  `platforms.yml` on the pull request's last head finishes, the session reads its conclusion; a
  failure gets a fix branch or an issue entry. No workflow runs on main, so that run is the only one
  of those systems before the release.
- The decided shape is a fix branch or an issue entry, with no wait on the next merge.
- Its home is a head of its own, never `design@knowledge-architect@git-flow`, whose bullets the root
  `CLAUDE.md` takes as the home of its points and which holds no argument for it: see the Harvest.
- The release gate is the backstop: a failure nobody read delays a release, and no version carries
  it.

### A session waits for CI by watching the run of the head commit

`thread@ci-on-ready-pull-requests@watch-the-head-run`.

- `instructions@git-workflow` names the watch: wait until a run of `ci.yml` exists whose commit is
  `git rev-parse HEAD`, then follow the latest such run, `gh run watch <id> --exit-status`. Never a
  watch of the latest run of the branch, which right after a push is the previous head's, and never
  `gh run watch` with no run id, which a non-interactive shell refuses.
- The harness this repository runs in refuses a foreground `sleep`, so the session runs the watch as
  a background command, which re-invokes it when the command exits.
- An illustration of the shape, from the discussion, not tested: `gh -q '.[0].databaseId'` on an
  empty list prints nothing, so the loop waits.

  ```sh
  until id=$(gh run list --workflow ci.yml --commit "$(git rev-parse HEAD)" --json databaseId -q '.[0].databaseId') && [ -n "$id" ]; do sleep 10; done
  gh run watch "$id" --exit-status
  ```

### The CI workflow the setup skill shows takes N and `--ci`, on Linux alone

`thread@ci-on-ready-pull-requests@shipped-ci-trigger`, Q1, ruled by the owner in round 10: the
session's default.

- `path@agent-skills@snippets/ci.yml` keeps the default types of `pull_request` and holds no draft
  condition; its gates command gains `--ci`; it stays one job on `ubuntu-latest`.
- The paragraph of `skill@knowledge-architect-setup@rust-project` below it says CI runs on every pull
  request, drops what it says of the draft flag, and gains one sentence: a project that opens draft
  pull requests gets CI on each push to them.
- The reason the snippet stays on Linux alone is kept in a `%%` comment beside the skill's block,
  as the issue's closing condition asks: which systems a project serves, and how it releases, are
  the project's own; this repository's M rests on the owner's report that only this project uses
  main, which says nothing of a target project.
- With `--ci`, the shipped command needs the gates library at 0.10.0 or later.
- The test of `path@testing@tests/scaffold.rs` that parses the snippet's gates command passes on
  the new command, `--ci` included.
- Closes `the-ci-workflow-a-project-is-shown-runs-on-linux-and-without-ci`.

### The tests that read the workflow files have a module of their own

`thread@ci-on-ready-pull-requests@workflow-test-home`.

- The test that reads `ci.yml` and its helper `lines` move out of `path@xtask@src/gates.rs` into
  `path@xtask@tests/workflows.rs`, which covers `ci.yml`, `gates.yml`, `platforms.yml`, and the
  condition of `release.yml` that `publish` needs the gates on the three systems.
- `path@xtask@src/gates.rs` keeps the gate list and its four other tests.
- The move lands in a commit that holds the move alone, per
  `skill@knowledge-architect-planning@cutting-steps-and-slices`, with the conversion of the
  `planned` references to the new file, which `skill@knowledge-architect-planning@spec-contents`
  asks of the commit that creates it: a pointer, not a change of content.

## Mapping tables

None: the work needs no total function over a domain.

## Losing alternatives

- **T**, `types: [ready_for_review]` alone, lost to N in
  `thread@ci-on-ready-pull-requests@ci-trigger-shape`: it starts no run on a push to a ready pull
  request, so, if the ruleset holds a context that no run reports as pending, the merge stays blocked
  until a toggle, `gh pr ready --undo && gh pr ready`, after every push. Its one gain, the draft pull
  request as a view of the work under way, the owner reported in round 2 not using.
- **W**, a run when marked ready plus runs started by hand by `workflow_dispatch`, the owner's
  proposal of round 2, lost to N: it exists to avoid starting an expensive run on every push, and
  under M the required run is Linux alone, about 4 minutes by the history's median. GitHub's
  documentation also says that the checks of a run started by `workflow_dispatch` "do not satisfy a
  required status check in a branch ruleset", so W could not merge at all; the discussion relied on
  an agent's reading that found the documentation silent, `argument@ci-on-ready-pull-requests@arg-16`.
- **K**, today's shape, lost to N: it keeps the skipped runs, 776 of the 883 runs of the history,
  which `gh pr checks` and a watch without `--exit-status` take for a pass.
- **Today's shape for the systems**, the three blocking, lost to M in
  `thread@ci-on-ready-pull-requests@platform-check-scope`: its premise fell on the owner's report of
  round 3, and it makes a merge wait a median of 11.3 minutes against 4.0.
- **P**, the owner's proposal of round 2, lost to M: a defect only Windows or macOS shows would be
  found a week later, traced back among a week of merges after the work's context is gone, where M
  shows it on the pull request that caused it; and M needs no schedule and no judgement of when to
  dispatch a run.
- **One workflow, the merge predicate and the watch reading the job `check`**, lost to
  `thread@ci-on-ready-pull-requests@ci-workflow-split`: every place that reads CI would need a query
  per job, and `gh run watch --exit-status` could not be used as it is.
- **R2**, a step of `skill@klarch-release` that looks for a successful three-system run before
  tagging, lost to R1 in `thread@ci-on-ready-pull-requests@release-platform-check`: a session can skip
  it, and no run exists on the commit main holds, whose SHA the rebase merge gives, unless the step
  starts one, which is R1's run made by hand.
- **The shipped snippet takes M**, a required Linux workflow, `platforms.yml` and a release gate, lost
  to Q1's default in `thread@ci-on-ready-pull-requests@shipped-ci-trigger`: the snippet would assume a
  release workflow the project may not have.
- **The tests stay in `path@xtask@src/gates.rs`**, lost to
  `thread@ci-on-ready-pull-requests@workflow-test-home`: the module would hold subjects that change
  apart, and the work rewrites the test anyway.

## Readings

The work reads no external specification the project implements. It reads GitHub's behaviour in its
documentation: during the discussion, through two agents, the second of which reported quotations
cut to about 125 characters, a limit of the tool it read with; and, at the plan review, from the
documentation's source repository, `github/docs`, whose pages the code-claims reviewer read whole.
Each reading says where the harvest records it.

- `on.pull_request` has no filter on the draft state; its filters are `types`, `branches`,
  `branches-ignore`, `paths` and `paths-ignore`, and no workflow-level `if:` is documented. Recorded
  in the rewritten head of `thread@ci-on-ready-pull-requests@ci-trigger-shape`.
- "A job that is skipped will report its status as 'Success'. It will not prevent a pull request
  from merging, even if it is a required check." And a workflow skipped by branch filtering, path
  filtering or a commit message leaves its checks "in a 'Pending' state", which blocks the merge: a
  sentence that names no activity-type filter, so that T's blocking rests on a ruleset holding a
  context no run reports, which only a run on GitHub settles. Recorded in the rewritten
  `design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head`, and the second
  sentence with T's `rejected` entry, if the harvest writes one, else in the harvest's commit message.
- Required status checks "only evaluate the latest check suite for each workflow". Recorded in the
  rewritten `design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head`.
- The checks of a run started by `workflow_dispatch` on a pull request's head branch "do not satisfy
  a required status check in a branch ruleset", even where they pass on the head commit. The closed
  issue `a-ci-run-skipped-on-a-draft-reads-as-passing` said so; the discussion's agent reported the
  documentation silent. Recorded with W's `rejected` entry, if the harvest writes one, else in the
  harvest's commit message.
- Scheduled workflows "will only run on the default branch", on its latest commit, and are disabled
  after 60 days with no activity in a public repository. Recorded with P's `rejected` entry, if the
  harvest writes one, else in the harvest's commit message.
- A job that calls a reusable workflow is reported as `<job name> / <reusable job name>`, and
  "Required status checks do not take workflow, matrix, or event trigger types into account".
  Recorded in the rewritten `design@knowledge-architect@one-required-context`, as the reason the job
  `check` runs the gates step itself and no other workflow names a job `check`.
- A concurrency group is shared by "another job or workflow using the same concurrency group in the
  repository". Recorded at the code, in the comment of `platforms.yml`'s concurrency group.

## Premortem

From the session's reply to round 9, assuming the CI branch shipped and failed:

| cause | thread it stresses | verdict |
| --- | --- | --- |
| The required context changes its name: `ci.yml`'s job `check` calling `gates.yml` is reported under a composed name, and every pull request stays pending | `thread@ci-on-ready-pull-requests@ci-workflow-split` | not silent, no merge passes: a clause of the decided design, "The context must still be reported as `check`", which GitHub's documentation confirmed at the plan review, and a claim of step 4 |
| A defect only Windows shows merges, nobody reads the `platforms` run, and the next release is blocked | `thread@ci-on-ready-pull-requests@platform-check-scope`, `thread@ci-on-ready-pull-requests@post-merge-platform-read` | not silent, the release gate fails: no tripwire; a session's missed read is a slip, which the release gate catches |
| No macOS runner is free, and a release waits | `thread@ci-on-ready-pull-requests@release-platform-check` | not silent, the owner sees the wait: a cost accepted |
| `gates.yml` on a tag checks out the wrong commit, or runs `--require-rebased` and fails | `thread@ci-on-ready-pull-requests@release-platform-check` | a claim of step 5, with its test |
| The test that reads `ci.yml` still expects `always()` and the gathering matrix | `thread@ci-on-ready-pull-requests@ci-workflow-split` | a test fails, not silent: a claim of step 4 |
| A pull request is opened before the work is ready, and CI runs on a state in the middle of the work | `thread@ci-on-ready-pull-requests@ci-trigger-shape` | a slip, which the review of that work reports: no tripwire |
| The owner's premise fails: a contributor on Windows, or a project that takes main | `thread@ci-on-ready-pull-requests@platform-check-scope` | dropped on the doubt rule of `skill@knowledge-architect-decision-recording@ruled-tripwires`: the owner, the only contributor, would see the event, a new contributor or an issue a consumer opens; the rewritten head records the premise as the owner's report, hedged "as of now", open to challenge |

No tripwire comes out of it.

## Acceptance criteria

None: the premortem produced no acceptance criterion. Each cause fails a test, a gate or a release,
or is a claim of a step.

## Implementation sequence

The branch is rebased onto the opt-level branch once that branch merges, before step 1. Steps 1 to
5 change the Rust tests of `xtask` and the workflow files: the development procedure,
`skill@knowledge-architect-development` with `skill@klarch-development`, applies to the tests, and
each step passes the gates it owes. Step 6 edits agent-facing text under
`skill@knowledge-architect-agent-configuration`; step 7 edits the installed text's source as
`path@agent-skills@CLAUDE.md` says, "Editing an installed skill or agent", read whole. Step 8 is
D3's. This branch's own pull request, a draft under today's rules, is the instrument of steps 2 to
4: from step 2 on, every push to it starts a run of the new workflow.

1. **The workflow test moves, unchanged.** `ci_runs_the_gates_on_three_systems_behind_one_gathering_job`
   and `lines` move from `path@xtask@src/gates.rs` to `path@xtask@tests/workflows.rs`. The same
   commit converts this spec's `path@xtask@tests/workflows.rs` references to `path` references and
   re-points the sentence of `design@knowledge-architect@one-required-context` that names the test's
   place: pointers, which the move-alone rule admits, not a change of the head. The new file reads
   `KNOWLEDGE_ARCHITECT_CHECKOUT` with `option_env!`, as every target of `xtask`, a package with no
   library, must, per `design@knowledge-architect@a-build-is-tied-to-its-checkout`.
   Claims: the moved test passes, and still fails under each mutation its doc comment lists, shown
   with `cargo x mutate`; `path@xtask@src/gates.rs` keeps its four other tests, which pass;
   `cargo klarch check` passes. Fails alone on: the test target not built or not run by
   `cargo test --workspace`.
2. **The trigger, N, in `ci.yml`.** The types line and both draft conditions removed; the
   concurrency group without the draft flag; the comments that cite
   `rejected@knowledge-architect@ci-skips-a-draft` (its successor `design@knowledge-architect@ci-trigger-shape`) and
   `design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head` reworded to the new
   shape. The test brought to it.
   Claims: the test fails when a draft condition is put back on either job, and when the types line
   is put back, shown with `cargo x mutate`; a push to this branch's draft pull request starts a run
   of `ci.yml` that runs its jobs, observed with `gh run list --workflow ci.yml --commit <head>`, its
   conclusion `success`, not `skipped`. Fails alone on: a run on the draft pull request that skips.
3. **`gates.yml` and `platforms.yml`, the mechanism, not required.** `gates.yml` with its inputs
   `systems`, `ref` and `flags`, each a string; `platforms.yml` as New names gives it. `ci.yml` is
   unchanged, so nothing that blocks a merge changes. The same commit converts this spec's `planned`
   references to the two files to `path` references. The tests
   `gates_yml_runs_the_gates_step_on_each_system_it_is_given`,
   `platforms_runs_the_gates_on_windows_and_macos` and `no_workflow_but_ci_names_a_job_check`.
   Claims: the tests fail under the mutations of today's workflow test applied to `gates.yml`, when a
   system is removed from `platforms.yml`, and when a job of `platforms.yml` is renamed `check`, shown
   with `cargo x mutate`; on this branch's pull request a run of `platforms.yml` runs one job per
   system, each passing, while the run of `ci.yml` reports `check` as before. Fails alone on: a run
   of `platforms.yml` that does not start, or whose jobs fail where `ci.yml`'s same systems pass.
4. **The split, M.** `ci.yml` becomes one job, `check`, with the settings of "Two workflows", running
   the gates step itself; its matrix, its gathering job and `always()` removed; its comments citing
   `design@knowledge-architect@blocking-jobs` and `design@knowledge-architect@one-required-context`
   reworded. The test, renamed `ci_runs_the_gates_on_linux_in_the_one_required_job`, reads `ci.yml`,
   and checks that its gates command equals `gates.yml`'s with `platforms.yml`'s `flags` substituted.
   Claims: on this branch's pull request, the status check named exactly `check` is reported by the
   run of `ci.yml` and passes, read with `gh pr view <branch> --json statusCheckRollup`; the test
   fails when a second system is added to `ci.yml`, when `ci.yml`'s command differs by one flag from
   `gates.yml`'s with `platforms.yml`'s `flags` substituted, and when `continue-on-error` is added to
   its job, shown with `cargo x mutate`. Fails alone on: a run of `ci.yml` whose context is not
   `check`, which leaves the pull request pending.
5. **The release gate, R1.** `release.yml` gains the job `gates`, a call of `gates.yml` with the
   three systems, `ref` the tagged commit, no `--require-rebased`; `publish` needs `verify` and
   `gates`; its header comment reworded; no new trigger. The doc comment of `gates()` in
   `path@xtask@src/gates.rs` reworded where false, since CI now runs a second command. The test
   `release_publishes_only_after_the_gates_on_the_three_systems`.
   Claims: the test fails when `gates` is removed from `publish`'s `needs`, when a system is removed
   from the call, and when `--require-rebased` is passed, shown with `cargo x mutate`. One run of
   `gates.yml` with the release's inputs passes on the three systems on a commit of main: a scratch
   workflow on a scratch branch calls `gates.yml` with a commit of main as `ref` and the release's
   flags. The branch follows the rules of `instructions@git-workflow` that a branch that never merges
   can follow: its commit passes `cargo klarch commits` before its push, it opens no pull request,
   and it is deleted afterwards. That run also shows what `cargo x gates` does with an
   empty `commits` range; if it fails, the step stops and reports. A tag push stays the owner's.
   Fails alone on: the wrong commit checked out, or the gates failing on a commit of main for a
   reason no branch shows.
6. **The procedures.** The root `CLAUDE.md`: `instructions@git-workflow` point 1, no draft pull
   request, the branch pushed with no pull request; point 4, `gh pr create` once the branch is rebased
   and its repairs are pushed, and the watch of "A session waits for CI by watching the run of the
   head commit"; point 5, the merge predicate without `isDraft`, asking for the latest run of `ci.yml`
   on the head and its conclusion `success`, its bullet on the draft flag rewritten, and the read of
   `platforms.yml`'s run of the pull request's last head after the merge, with no citation of a head
   until the harvest writes the read's head and adds it; `instructions@verify-mechanically`, "on every
   ready pull request" reworded. `skill@klarch-release`: step 3's draft pull request; step 12, where
   `publish` waits for `gates` as well as `verify`; and `skill@klarch-release@failed-publish`, which
   gains a failure of the job `gates` at the tag.
   Claims: a grep of the tree, outside the record of deliberations and the frozen files, finds no
   instruction to open a draft pull request, to run `gh pr ready` or to read `isDraft`; the watch, run
   on this branch as a background command after a push, returns the run of the new head and not the
   previous one; the merge predicate's command prints the latest run's conclusion. Fails alone on: a
   session following point 4 that watches a run of another commit.
7. **The shipped workflow, Q1.** `path@agent-skills@snippets/ci.yml` and its paragraph in
   `path@agent-skills@content/skills/setup/SKILL.md`, with the sentence on draft pull requests and the
   `%%` comment that keeps the reason for Linux alone, citing `design@knowledge-architect@blocking-jobs`
   for this repository's premise rather than restating it, per
   `issue@agent-skills@a-comment-line-may-copy-the-argument-of-the-head-it-cites`; `cargo klarch install-agent-skills`; the
   quotation in `issue@agent-skills@installed-text-assumes-pull-requests-and-ci` brought to the new
   text; the sentence of
   `issue@knowledge-architect@nothing-compares-the-pins-of-the-checker-and-its-two-libraries` on the
   snippet's flags reworded, the shipped command needing the gates library at 0.10.0 or later; the
   changelog entry of `agent-skills`, under `design@knowledge-architect@changelog-entries`,
   `design@knowledge-architect@entry-owning-component` and
   `design@knowledge-architect@versioning-policy`, each read whole; then `cargo klarch index`. Closes
   `the-ci-workflow-a-project-is-shown-runs-on-linux-and-without-ci`.
   Claims: `the_ci_workflow_runs_flags_the_gates_library_declares` passes on the new snippet, and
   fails when `--ci` is misspelled, shown with `cargo x mutate`; the snippet holds no `draft`; the
   installed copy matches its source, which `cargo klarch check` judges. Fails alone on: the scaffold
   test failing on the snippet's command.
8. **`design@knowledge-architect@git-flow` brought to the rules, D3.** Each statement the head
   bundles is given its argument and, where it passes an entry test, a head of its own, or is
   recorded as no decision, and the title is brought to what remains, under
   `skill@knowledge-architect-decision-recording`, from the arguments the record already holds:
   `design@knowledge-architect@main-is-guarded-by-a-ruleset`,
   `design@knowledge-architect@rebase-merge-alone`,
   `design@check@every-commit-judged-by-the-tip-checker` and
   `design@agent-skills@review-repair-appended-or-folded`; the draft bullet becomes a pointer to the
   head the harvest rewrites under #ci-trigger-shape, which holds N's argument. A
   statement with no argument anywhere goes to `skill@knowledge-architect-design`, and the step
   waits for it, as the conforming step of `skill@knowledge-architect-planning@cutting-steps-and-slices`
   says. Each head the step creates
   or retitles is judged by `agent@knowledge-architect-design-record-auditor` briefed to check, as
   `skill@knowledge-architect-planning@cutting-steps-and-slices` says, before the step's commit.
   Closes `the-git-flow-head-bundles-unargued-statements`.
   Claims: every statement of the head as it stands at step 8 has a home in the step's result, a
   head, an argued statement of the remaining head, or a statement recorded as no decision;
   `cargo klarch check` passes. Fails alone on: a statement of the old head with no home.
9. **The harvest**, as the section "Harvest" says, then the review before the merge, and the
   deletion of this spec.
   Claims: every decision of "What is already decided" reads as the decided design states it;
   `cargo klarch check` passes; a grep of the workflow files' comments for each renamed slug finds
   none left. Fails alone on: a head that still states the draft skip or the blocking of every
   system.

## Order rationale

- 1 before 2: the move is checked unchanged before any change of what the test asserts.
- 2 before 3: from step 2, every push to this branch's draft pull request runs CI, which steps 3 and
  4 observe.
- 3 before 4: `gates.yml` and `platforms.yml` are proved while `ci.yml` still blocks on the three
  systems, so step 4 changes only what blocks.
- 4 before 5: `release.yml` calls a `gates.yml` already run by `platforms.yml`.
- 5 before 6: the procedures name the workflows and the release gate as built.
- 6 before 7: the shipped text follows this repository's built shape.
- 7 before 8: step 8 reshapes a head whose draft bullet the built procedure of step 6 settles.
- 8 before 9: the harvest writes into a `design@knowledge-architect@git-flow` that already conforms.

## Defaults awaiting the owner

Q1 was ruled in round 10: the session's default. D1 and D2 come from the second record search,
whose reports asked them in their field `owner-question`, which the discussion did not put to the
owner; the owner ruled both after round 10, during the plan reviews. D3 comes from the plan reviews;
the owner ruled it after the plan reviews, during the implementation of this spec.

- **D1, ruled: the default.** On `thread@ci-on-ready-pull-requests@release-platform-check` and
  `thread@ci-on-ready-pull-requests@watch-the-head-run`: `goal@generic-tools-and-procedures-are-shipped`
  reserves to the owner taking in a generic part. The release gate and the watch are not taken in
  for the shipped text, and stay in this repository's `release.yml` and root `CLAUDE.md`. The
  installed text ships no release procedure and no branch procedure today, per
  `design@agent-skills@installed-text-requires-no-ci-and-no-pull-request`.
- **D2, ruled: the default.** On `thread@ci-on-ready-pull-requests@watch-the-head-run`:
  `goal@tasks-a-tool-does-better-are-the-tool-s` reserves to the owner taking in a recurring task for
  a tool. No tool now; the watch is the command sequence of `instructions@git-workflow`. The owner
  asked that a shape that keeps the watch from ending on the wrong run be recorded in
  `issue@xtask@the-reword-the-fold-and-the-merge-predicate-have-no-command`, not built in this work;
  the commit that adds this spec adds that lead there.
- **D3, ruled: the default.** On `design@knowledge-architect@git-flow`:
  `design@agent-skills@existing-heads-on-touch` and the re-entry point of
  `the-git-flow-head-bundles-unargued-statements`, "the next change that
  edits the head", owe that this work, which edits the head, brings it to the rules. Default: step 8
  does it, from the arguments the record already holds; a statement with no argument anywhere goes
  to `skill@knowledge-architect-design`, as step 8 says. Rival: defer again, recorded as the owner's ruling for this change; an earlier
  deferral by the owner, given in another branch, is recorded in
  `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`. The
  owner ruled the default after the plan reviews, during the implementation: step 8 brings the head
  to the rules in this branch.

## Harvest

At step 9, under `skill@knowledge-architect-decision-recording` and
`skill@knowledge-architect-issue-tracking`. The recording tests decide whether each decision and
each alternative earns an entry; an item they exclude is named in the harvest's commit, with the
test it fails. A slug changes only as `skill@knowledge-architect-decision-recording@head-shape` says.
Each row of a thread names the pair of the thread and its entry slug.

| item | home |
| --- | --- |
| #ci-trigger-shape → #ci-trigger-shape | `rejected@knowledge-architect@ci-skips-a-draft` (its successor `design@knowledge-architect@ci-trigger-shape`) rewritten and renamed, by default to #ci-trigger-shape: CI does not check a branch before its pull request, opened when the work is ready; the reading on the draft filter; every citation of the old slug re-pointed, the old slug beside the new reference where `primer@where-knowledge-goes` asks. `design@knowledge-architect@main-is-guarded-by-a-ruleset` without its gap. The draft bullet of `design@knowledge-architect@git-flow` as step 8 left it |
| #platform-check-scope → `design@knowledge-architect@blocking-jobs` | `design@knowledge-architect@blocking-jobs` reversed, its slug kept, titled by what blocks a merge alone, the system the project is developed on; the owner's report of round 3 as a premise, hedged "as of now"; `design@knowledge-architect@publish-after-merge` cited as its premise that no published version carries a failure; the history's medians with the script named in Names; `design@knowledge-architect@platforms-served`'s first sentence and rival paragraph rewritten |
| #ci-workflow-split → `design@knowledge-architect@one-required-context` | `design@knowledge-architect@one-required-context` rewritten: `ci.yml`'s one job `check`, which runs the gates step itself; the readings on the composed name and on the match by name alone; `platforms.yml` not required, and no other workflow naming a job `check` |
| #release-platform-check → `design@knowledge-architect@publish-after-merge` | `design@knowledge-architect@publish-after-merge` rewritten, the one home of the release gate: the release workflow runs the gates on the three systems at the tagged commit before the approval |
| the release gate's flags | `design@xtask@ci-differs-by-flags`, a member its argument covers: at a tag, no `--require-rebased`, since a tag is judged, not a branch; `design@xtask@gates-list-primary-home` rewritten for the places the gates step runs |
| #post-merge-platform-read → #post-merge-platform-read | a head of its own in `register@knowledge-architect@design`, by the test of one decision per head: its nearest rival, no read with the release gate alone, differs from M's; it passes entry test 2, stated at two sites, `instructions@git-workflow` point 5 and the header comment of `platforms.yml`, which cite it from the harvest on |
| #watch-the-head-run → `design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head` | that head rewritten, its slug kept: no draft flag read, the latest run of `ci.yml` on the head and its conclusion `success`, followed by the watch; the reading on the latest check suite; or a head of its own where it answers another question, as `skill@knowledge-architect-decision-recording@head-shape` decides |
| #shipped-ci-trigger → none | the `%%` comment of step 7, since `klarch init --rust` writes no `ci.yml`, so entry test 1 does not admit the snippet as a file the command writes; a head of `register@agent-skills@design` only where another entry test admits one |
| #workflow-test-home → none | the doc comment of `path@xtask@tests/workflows.rs` states its subject |
| T, W, K, today's shape, P, the predicate reading the job, R2, the snippet taking M | `register@knowledge-architect@rejected`, or `register@agent-skills@rejected` for the last, each as the recording tests admit, cited by the head whose argument covers it; the readings of "Readings" each names |
| the issues of "What is already decided" | each brought to the tree as that section says; every citation of this spec in an issue entry repaired before the spec is deleted |
| the opt-level branch's commit subject, named in Names and in instance 7 of `issue@agent-skills@sessions-misread-which-course-a-design-discussion-takes` | re-checked on main |
| D1, D2 | ruled: nothing more to harvest |
| D3 | ruled at its default: step 8 |
| this spec | deleted by the branch that builds its work, after the review before the merge, cited as `spec@plans@ci-on-ready-pull-requests` |

## Later consequences

- The Windows job keeps its length, now off the merge's path:
  `issue@knowledge-architect@the-windows-ci-job-is-spent-in-two-test-binaries-that-start-processes`.
- A merged state of main can fail on Windows or macOS until the read after the merge has it fixed;
  no published version carries it.
- `issue@knowledge-architect@a-pull-request-s-first-ci-run-starts-with-no-cache` stays open: its run
  on main is not this work.
- A command that waits for the head's run is a lead of
  `issue@xtask@the-reword-the-fold-and-the-merge-predicate-have-no-command`, D2.
