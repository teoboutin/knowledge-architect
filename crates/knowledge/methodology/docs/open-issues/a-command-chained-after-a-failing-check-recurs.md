---
kind: question
---
# A commit or a push chained after a failing check recurs, in compound commands that run it whatever the check found

A check followed by an unconditional command can still publish a failed commit. Compare these cases with project Git guidance.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

The installed primer asks that a failing staged check be repaired before the commit, and this
repository's root asks that a push follow a passing `commits` check. Sessions keep joining the
check and the commit or the push in one command whose separator runs the second whatever the check
found: fourteen instances in eleven sessions of this repository, six in four sessions of thaum. Each
is a lapse of a clear instruction; the recurrence is the argument for moving where it is delivered.

## Context

The instructions, as they stood when these cases happened. The second is shorter now and says the same:

- the commit, in the installed primer, primer “checker-model”: `cargo klarch check --staged` "Run
  it after staging and before each commit, and repair a failing one before the commit"; and "Never
  chain a command on a verdict that went through a pipe". The primer states no rule on a semicolon
  after a bare check; "repair a failing one before the commit" covers that chain.
  decision “harness-shell-fails-on-a-pipe” delivers `pipefail` at every command, which
  stops the piped chain and not the semicolon, and says the primer's rule against the chain stays,
  for `;`. decision “staged-check-before-each-commit” is the primer's staged-check
  instruction;
- the push, in this repository's root, instructions “git-workflow”: "A commit is pushed only after
  `cargo klarch commits` has passed on it: in a command of its own, or behind `&&` on the bare
  check. A push after `;`, or after a check whose output went through a pipe in a shell without
  `pipefail`, runs whatever the check found", explained in
  `design@knowledge-architect@rebase-merge-alone`.

The instances, as the retrospective workflow and project files of the intake of forty files report
them, each called a lapse by its file:

- the development milestone's plan, 2026-11-01: one command ran the `commits` check, then
  `echo`, `tail` and `git push`, joined with semicolons; the check failed, and the push went out;
- the development milestone's slices, 2026-11-02: two commits followed a failed staged
  check, once chained with `&&` on `tail` of its output, once after a semicolon;
- the slice that renamed `check`, 2026-11-04: one commit, in its standing answers;
- the slice that put `cli` on top, 2026-11-06: twice, a semicolon between the staged check, or a
  failing edit script, and `git commit`;
- the slice that moved the consumers out, 2026-11-06: one commit, in its standing answers;
- a session of thaum's design-record audit, 2026-11-01, in its standing answers;
- the branch that triaged the issue record, 2026-11-11: one command ran `check --fix` with its
  last line read by `tail`, then `git commit`, the `commits` check and `git push`, joined with
  semicolons; both checks failed on a dangling reference, and the commit and its push went out.
  Reported by its session, and by P1 of its retrospective project file.
- the first slice of the goals milestone, 2026-11-10: one command ran the staged check, `git
  commit`, the `commits` check with its output read by `tail`, then `git push`, the push after a
  semicolon; `commits` failed on a branch SHA a committed file cited, the push went out, and
  the amended commit was force-pushed over it. Reported in the standing answers of its workflow
  file; the separator is read from the session's transcript. `pipefail` was set, and a semicolon
  is outside what it stops.

That is three pushes and seven commits in this repository, from 2026-11-01 to 2026-11-11, and one in
thaum. A further lapse of the push rule, of another shape, in the slice that moved the consumers
out: after a `git rebase --onto` that detached HEAD, the session ran `commits` on the detached
commits and pushed the branch's name, which still held the commit that had failed.

Two more, from the retrospective files of the intake of twenty files: in thaum, 2026-11-14, a staged
check redirected to a file, then the commit in the same command line, run after the check whatever
it found; the check had failed on an index not regenerated, and a history edit repaired the
commit's tree (the standing answers of 2026-11-14-thaum-announced-store-slice-klarch-workflow,
which read the slip as sequencing, outside the words of the rule on a piped verdict and inside its
intent). In this repository, 2026-11-16, a repair subagent pushed after a failed `commits` check in
a command chained with `;`, so a message with a bare slug reached origin, repaired by an amend and a
force push (the standing answers of
2026-11-16-knowledge-architect-committed-transcripts-klarch-workflow).

One more, in this repository, 2026-11-27: in slice 3 of the per-crate changelogs, the session
chained the push behind `tail -1` of the redirected output of a `commits` check, which had failed,
and the push went to the branch's draft pull request (P2 of
2026-11-27-knowledge-architect-changelog-checks-slice, which reads it as a slip of a clear
instruction and makes no proposal, since `cargo x gates` refused a pipe at the time and the push is the
session's own act). It accepts one since December 2026, per `design@gates@a-pipe-on-the-report`.

Further instances, from the answers on caught slips of the intake of seventy-nine retrospective
files of 2026-11-26 to 2026-12-07, each caught before the merge. The push chained behind `tail -1`
in the slice on changelog checks, which its workflow file also names, is the instance the subject
push-rule-slips adds from P2 of its project file, and is not added twice:

- 2026-12-01-thaum-invariant-checks-klarch-workflow, 0.10.0: two commits made with a gate failing,
  the separator not named
- 2026-12-02-thaum-invariant-checks-slice-2-klarch-workflow, 0.10.0: a push chained after a failing
  commits check, twice
- 2026-12-06-knowledge-architect-history-slice-1-klarch-workflow and
  2026-12-06-knowledge-architect-history-slice-1, v0.11.0-182-g62bdf2a9, one commit named in both
  files: the issues commit after a failing staged check, joined with a semicolon
- 2026-12-06-knowledge-architect-review-rounds-milestone, v0.11.0-316-g69d42514: a push chained
  after a failed commits check read through tail

No hook is installed in this repository's checkout (its hooks directory holds samples only, and
`git config --get core.hooksPath` exits 1), and the installed setup skill names none.

The candidates:

1. a pre-commit hook running `cargo klarch check --staged`, which the retrospective of the slice
   that put `cli` on top proposes, and itself calls weak: it stops the commit whatever the shell
   chained. Against it: the per-clone configuration that former rejected / check / commit-msg-hook counted,
   "per-clone configuration every clone had to install and every session had to check", and repeated verification on every commit. It does not
   bring back that rejected design, which judged messages, and `check --staged` run from a
   pre-commit hook judges the tree the commit records, per `design@git@index-file-variable-kept`;
2. the root's sentence moved to the commit's moment in its `## Git` section, which the slices'
   project file names: it moves text the session reads at the start, as now;
3. no change: each instance was caught by the next command and cost one amend.

The suspected mechanism, in one sentence: the rule is read once at the session's start and needed
at each commit, inside a compound command written for speed, the same mechanism
`issue@methodology@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`
records for the claim check, whose discussion weighs "a project's commit hook" among its deliveries.

Re-entry point: the design discussion of
`issue@methodology@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`,
since candidate 1, or a delivery that issue weighs, would serve both instructions at once; or the
owner's word.

Source: P1 of the analysis 2026-11-01-knowledge-architect-development-milestone-plan, in the commit
"[intake] The analyses of forty received retrospective files, three outcomes for the owner", with
the findings it groups as cluster H2. It is an entry of its own, not instances of the claim-check
issue, whose title names another instruction.

## Why it matters

A push that runs after a failing check publishes a commit the gate refused, and a commit after a
failing staged check records a tree with findings, each repaired by an amend or a history edit,
against `goal@coherence-across-contributions`. Under the lapse rule of
skill “knowledge-architect-agent-configuration / admission-standard”, a lapse that recurs at one
point of delivery is repaired by moving where the instruction is delivered.

The Contribute method now warns of `;` beside the gates command. Until 24 December 2026 only this repository's guide did. Whether a hook is worth its cost is open.

## Possible resolution

The discussion picks a delivery at the commit and at the push among the candidates above, or rules
that none is worth its cost; the commit rule's delivery is the installed text's or the setup's, and
the push rule's is this repository's root's.
