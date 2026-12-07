# 2026-12-05-knowledge-architect-history-milestone-plan-klarch-workflow

- **Received file**: 2026-12-05-knowledge-architect-history-milestone-plan-klarch-workflow.md, the workflow file of a retrospective of this repository.
- **Version used**: "knowledge-architect built from its own source: main at `v0.11.0-116-ge6f9e18b` when the work began, branch `history-crate`, tree clean.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@plain-text-exceptions` (seed): conflicts, check-reversal.
  - `design@check@backticked-bare-id`: conflicts, check-reversal.
  - `principle@no-history-beyond-the-branch`: conflicts, check-reversal.
  - `principle@safe-fix-definition` (seed): conflicts, check-reversal.
  - `principle@plain-text-is-no-repair`: conflicts, check-reversal.
  - `design@check@a-commit-message-is-a-document`: constrains, respect.
  - `design@check@message-references-resolve-in-either-tree` (seed): constrains, respect.
  - `design@model@an-unresolved-reference-is-reported`: constrains, respect.
  - `goal@documentation-has-a-structure-and-a-model`: constrains, respect.
  - `goal@branch-work-shaped-for-review`: constrains, respect.
  - `principle@finding-names-the-repair`: constrains, respect.

## entry-removed-by-another-branch: a record of a deliberation has no form for an entry another branch removed or renamed

Members: 2026-12-05-knowledge-architect-history-milestone-plan-klarch-workflow C2, W1 and its
answer on scripted tasks; 2026-12-05-knowledge-architect-split-reach-rule-klarch-workflow W1, C1
and its answer on references without a checked form;
2026-12-06-knowledge-architect-history-slice-1-klarch-workflow C2. Three retrospectives.

- **a. What it says.** A commit message or a plan cites an entry as it stood when written; another
  branch, merged first, renames, splits or closes it; after the rebase `cargo klarch commits`
  refuses the reference, since neither the commit's tree nor its first parent's holds the entry.
  History milestone plan: a head split by another plan's work (W1); 8 of 10 commits failed on 4
  stale forms, repaired by a `git filter-branch` tree and message filter (C2 and its answer). Split
  reach rule: three issue entries closed on main between the search and the merge, rewritten in
  words, "closed on the main branch after the search", which nothing checks (W1, C1 and its answer).
  History slice 1: a design audit's message carried 310 fit lines, and each of three rebases failed
  one of them, a head renamed, an issue closed in favour of a milestone, an issue closed by a
  commit, each repaired by `cargo klarch history reword` (C2). Proposals: drop the clause "that the
  work it records removes, renames or is still to create" and keep the tree condition (milestone
  plan W1), or add "or that the main branch removed after the record was written" (split reach W1),
  both adding 0; `commits` names the commit that deleted the entry and the bare slug as the repair,
  a `--fix` perhaps (split reach C1); the finding names the case, the reword command and the
  admitted form (history slice C2).
- **b. Whether it still applies.** Yes. The primer's sentence is the same at `v0.11.0`, line 509 of
  its source, and on main, `path@agent-skills@content/PRIMER.md` lines 523 to 528: "A record of a
  deliberation ... names by its bare slug in backticks an entry that the work it records removes,
  renames or is still to create ... Either takes that form only where its tree does not hold the
  entry or the skill, nor, for a commit message, its first parent's". The finding the history slice
  quotes, at `v0.11.0-182` and later, says the reference names an issue the Component does not
  define, and offers two repairs, to define it in the Component's open-issues home or to "repair the
  reference": it names neither the case nor a form for it. The rewrite half is served since c79a25a4
  (`v0.11.0-239`), `klarch history reword`, which the history slice used.
- **c. Whether it is already recorded.** No issue records the form. Every fix proposed meets an act
  verdict `conflicts`, `check-reversal`: `design@agent-skills@plain-text-exceptions`, "removed or
  renamed by the work the record carries, or still to be created by it, named there by its bare slug
  in backticks"; `principle@plain-text-is-no-repair`, "The set of exceptions is closed: each lets a
  finding clear without a checked form, so another one weakens the check, and is argued as a change
  of this principle"; `design@check@backticked-bare-id`, whose finding and repair the `commits`
  proposal changes; `principle@no-history-beyond-the-branch`, "no check compares a file with its
  content at a tag, a release or any commit before that base", which naming the deleting commit, a
  commit before the rebased base, crosses; `principle@safe-fix-definition`, "A fix that makes a
  choice, or touches git or a hand-written file, would rewrite what a writer meant", which a `--fix`
  rewriting a message crosses. `design@check@message-references-resolve-in-either-tree`,
  `design@check@a-commit-message-is-a-document`, `design@model@an-unresolved-reference-is-reported`,
  `principle@finding-names-the-repair`, `goal@documentation-has-a-structure-and-a-model` and
  `goal@branch-work-shaped-for-review` (`constrains`, `respect`) bound any shape.
- **d. Its kind.** A defect of the text, missing: a record written before another branch's merge can
  name such an entry in no form the checker admits, so each session writes words, which the closed
  set refuses, a successor's reference that misstates what the older commit planned, or, as the
  milestone plan did in its older commits, a bare slug outside the admitted case. Five
  occurrences in three files.
- **e. Its scope.** The installed text, the primer's closed set of plain-text exceptions, and the
  checker's finding on a reference both trees refuse. Any fix changes
  `principle@plain-text-is-no-repair` or a head of check, so it goes through
  `skill@knowledge-architect-decision-recording@reversal-check`.
- **f. A better fix.** The two text proposals differ: dropping the clause makes every bare slug an
  absent entry's name in any record, a wider exception; adding the case keeps the closed set's shape
  and widens it by one member. A third shape stays in checked forms: the renamed entry's successor
  reference beside its old slug, which the primer already gives a rename, extended to a closure as
  the closing commit's subject or the plan that took the entry; the history slice used both by hand.
  On the checker's side, a finding that names the reword command and the admitted forms reads no
  history, where naming the deleting commit does. Nothing in the record ranks these; each crosses a
  principle or a head, so the choice is a design discussion, not an edit now.
- **g. Its route.** An issue, kind `design`, in agent-skills, whose discussion decides the form and
  the finding's repair together, under `skill@knowledge-architect-design`.
- **h. The proposal.** Open the issue
  `issue@agent-skills@a-record-of-a-deliberation-has-no-form-for-an-entry-another-branch-removed`. The scripted rewrite
  after a rebase (milestone plan C2 and its answer) needs nothing beyond it: its proposal is "none
  beyond the work already planned", and `klarch history reword` now serves the message half. Held by
  the session.

Default: open an issue.
Outcome: decided by the session: open an issue, `issue@agent-skills@a-record-of-a-deliberation-has-no-form-for-an-entry-another-branch-removed`, kind design, in agent-skills; the scripted rewrite no change. Ground: five occurrences in three files show the missing form, and every proposed fix changes `principle@plain-text-is-no-repair`, `design@agent-skills@plain-text-exceptions` or `design@check@backticked-bare-id`, or crosses `principle@no-history-beyond-the-branch`, a decision whose shapes no recorded reason ranks.

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-change. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## project-skill-missed-answers: the answers on a project skill's addition missed

Members in this file: S-project-skill. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## references-without-backticks-answers: the answers on a reference written without backticks

Members in this file: S-backticks. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## code-rules-too-strict-answers: the answers on a rule about code, tests or splits too strict

Members in this file: S-rules-strict. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-could-carry-answers: the answers on work an agent could have carried

Members in this file: S-agent-work. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-unfinished-answers: the answers on an agent that came back unfinished

Members in this file: S-unfinished. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusion. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## tools-set-up-answers: the generic part of each tool or procedure the sessions set up

Members in this file: S-tools. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## search-misses-later-work: entries that bore on a part of the work added after the record search

Members in this file: S-search-missed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-intake-twenty-files-klarch-workflow.

## index-regeneration-in-rebase: a generated index at a rebase stop cannot always be regenerated

Members in this file: C1. The cluster is analysed in the analysis of 2026-11-27-thaum-cost-parts-klarch-workflow.
