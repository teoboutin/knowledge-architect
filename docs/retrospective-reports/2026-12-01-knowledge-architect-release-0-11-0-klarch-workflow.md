# 2026-12-01-knowledge-architect-release-0-11-0-klarch-workflow

- **Received file**: 2026-12-01-knowledge-architect-release-0-11-0-klarch-workflow.md, the workflow file of a retrospective of this repository.
- **Version used**: "knowledge-architect built from its own source: the main commit at the session's start is described as `v0.10.0-540-gf8c0066b`; branch `release-0.11.0`; the tree held no uncommitted change.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `goal@tasks-a-tool-does-better-are-the-tool-s`: constrains, respect.
  - `design@xtask@a-local-task-is-the-maintenance-tool-s` (seed): constrains, respect.
  - `design@knowledge-architect@version-lockstep`: constrains, respect.
  - `design@knowledge-architect@changelog-section-fixed-at-release`: constrains, respect.
  - `design@knowledge-architect@changelog-reviewed-at-the-release`: constrains, respect.
  - `design@knowledge-architect@owner-confirms-the-trusted-publisher`: constrains, respect.
  - `design@knowledge-architect@partial-publish-rerun`: constrains, respect.
  - `rejected@knowledge-architect@session-reads-the-trusted-publisher`: constrains, respect.
  - `issue@knowledge-architect@the-publish-order-is-spelled-by-hand` (seed): touches, respect.
  - `design@knowledge-architect@xtask-crate`: constrains, respect.
  - `issue@knowledge-architect@no-release-procedure-is-shipped-to-a-consuming-project` (pull-in): touches, respect.

## release-preflight-by-hand: a release's checks that follow from the tree are run by hand

Members: 2026-12-01-knowledge-architect-release-0-11-0-klarch-workflow S-script-or-hand.

- **a. What it says.** The standing answer lists four groups of work the release of 0.11.0 carried
  by hand or by script: "the release's checks of shipped text (two greps and a name comparison), the
  crates.io queries per crate, the package-list comparison, and the dependency-order comparison of
  the release workflow's hand-spelled list against `cargo metadata`: a release preflight command
  could compute all of them"; "the move of each crate's `Next release` entries under a new version
  heading, by `sed` over every changelog"; three message rewrites and one reorder-and-squash of the
  branch's commits; and "counting a tripwire's horizon in release tags".
- **b. Whether it still applies.** It does. On main,
  `path@agent-config@skills/klarch-release/SKILL.md` still gives the checks of the shipped text as
  `grep` commands at its steps 4 and 5, the crates.io queries as one `curl` per crate at step 6, the
  package lists as `cargo package --list -p <crate>` for each crate compared by reading at step 7,
  and the changelog's new version heading as a hand rename at step 2, "rename that heading to
  `## <version>` and write an empty `## Next release`". No `cargo x` command computes any of them:
  the usage in `path@xtask@README.md` lists `gates`, `skill`, `mutate` and `transcript-kinds` alone.
- **c. Whether it is already recorded.** In part. The dependency-order comparison is
  `issue@knowledge-architect@the-publish-order-is-spelled-by-hand`; the count of a horizon is
  `issue@query@no-command-counts-a-tripwire-s-horizon`; the message rewrites are the subject
  `reword-has-no-command` of this intake, analysed in
  2026-11-26-knowledge-architect-citation-free-slice. The generic part of a release procedure for a
  consuming project, the changelog heading's move among it, is
  `issue@knowledge-architect@no-release-procedure-is-shipped-to-a-consuming-project`. The checks of
  the shipped text, the crates.io queries and the package-list comparison are recorded nowhere.
  `goal@tasks-a-tool-does-better-are-the-tool-s` is given `constrains, respect`.
- **d. Its kind.** An observation of mechanical work, the standing answer's subject: each check
  follows from the tree, the release skill's rules and crates.io's answer, with no judgement.
- **e. Its scope.** The tasks are fixed by `skill@klarch-release`, this repository's own procedure,
  so a command for them is the maintenance tool's, per
  `design@xtask@a-local-task-is-the-maintenance-tool-s`, "A local task that becomes a command is a
  command of this tool, however rarely it recurs".
- **f. A better fix.** The rival, the instances added to the three existing entries alone, leaves
  the three unrecorded checks without a register. One new entry for them, with the two recorded
  parts added as instances to their own entries, keeps each schedule in one place.
- **g. Its route.** An issue only: a command of `cargo x` needs a branch of its own, under
  `skill@klarch-development`.
- **h. The proposal.** Open a `todo` entry in `register@xtask@issue` for a release preflight
  command, and add this file as an instance to the publish-order entry and to the horizon entry.

Default: open an issue.
Outcome: decided by the session: open an issue. Ground: the three checks are recurring local tasks that `design@xtask@a-local-task-is-the-maintenance-tool-s` gives the maintenance tool, recorded nowhere, and the other parts already have entries that take this file as an instance.

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-file-changed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## project-skill-missed-answers: the answers on a project skill's addition missed

Members in this file: S-project-skill-missed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## references-without-backticks-answers: the answers on a reference written without backticks

Members in this file: S-no-backticks. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## code-rules-too-strict-answers: the answers on a rule about code, tests or splits too strict

Members in this file: S-rule-too-strict. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-could-carry-answers: the answers on work an agent could have carried

Members in this file: S-agent-could-carry. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-unfinished-answers: the answers on an agent that came back unfinished

Members in this file: S-agent-unfinished. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusion. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## tools-set-up-answers: the generic part of each tool or procedure the sessions set up

Members in this file: S-tools-set-up. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## light-verdict-demand-unanswered: a light verdict's demand is left unanswered until a review finds it

Members in this file: S-missed-entry. The cluster is analysed in the analysis of 2026-11-27-knowledge-architect-cargo-reader-slice-klarch-workflow.

## worklist-bound-counts-work: the worklist's bound counts the work against every agent

Members in this file: C1, W1. The cluster is analysed in the analysis of 2026-11-27-thaum-cost-parts-klarch-workflow.
