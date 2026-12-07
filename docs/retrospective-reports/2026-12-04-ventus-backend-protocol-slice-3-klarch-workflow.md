# 2026-12-04-ventus-backend-protocol-slice-3-klarch-workflow

- **Received file**: 2026-12-04-ventus-backend-protocol-slice-3-klarch-workflow.md, the workflow file of a retrospective of a project that installs the workflow.
- **Version used**: "knowledge-architect checker pinned at 0.11.0 (the manifest's `checker-version`).".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@knowledge-architect@no-operation-loses-content` (seed): conflicts, check-reversal.
  - `design@knowledge-architect@history-edited-only-with-a-clean-tree` (seed): conflicts, check-reversal.
  - `design@history@reword-admitted-with-a-dirty-tree`: constrains, respect.
  - `design@agent-skills@a-message-repaired-by-reword-with-a-dirty-tree` (seed): constrains, respect.
  - `design@knowledge-architect@a-stopped-rebase-keeps-its-message` (seed): constrains, respect.
  - `goal@branch-work-shaped-for-review`: constrains, respect.
  - `design@agent-skills@standing-state-review-before-every-merge`: constrains, respect.
  - `design@agent-skills@spec-or-milestone-leaves-at-landing` (seed): constrains, respect.
  - `design@agent-skills@harvested-slice-kept`: constrains, respect.
  - `rejected@agent-skills@plan-document-deleted-with-its-harvest`: constrains, respect.
  - `design@model@a-harvested-slice-is-frozen`: constrains, respect.
  - `principle@reviews-judge-by-the-writer-s-criteria`: constrains, respect.
  - `design@agent-skills@a-past-sentence-is-rewritten` (seed): conflicts, check-reversal.
  - `design@agent-skills@plain-text-exceptions` (seed): conflicts, check-reversal.
  - `design@check@backticked-bare-id`: conflicts, check-reversal.
  - `design@check@quotation-read-by-no-id-lint`: conflicts, check-reversal.
  - `principle@plain-text-is-no-repair`: conflicts, check-reversal.
  - `design@agent-skills@entry-slug-unrelated-to-its-thread` (seed): constrains, respect.
  - `rejected@agent-skills@thread-slug-is-entry-id` (seed): constrains, respect.
  - `issue@agent-skills@no-test-keeps-the-failure-tables-and-the-fragment-tests-in-step`: touches, respect.
  - `issue@agent-skills@some-failure-table-fragments-miss-a-source-form-of-their-finding`: touches, respect.
  - `design@knowledge-architect@cause-text-by-fragment-unless-absence`: constrains, respect.
  - `design@model@one-entity-table`: constrains, respect.
  - `design@model@plan-items-by-section`: constrains, respect.
  - `goal@documentation-has-a-structure-and-a-model`: constrains, respect.
  - `principle@finding-names-the-repair`: constrains, respect.

## history-edit-confirmation-misses-messages: a history edit confirmed by files, not messages

Members: 2026-12-04-ventus-backend-protocol-slice-3-klarch-workflow W1.

- **a. What it says.** Under 0.11.0 a reviewer found an imprecise sentence in an older commit
  message. The session reworded it with a non-interactive `git rebase -i` and confirmed no file
  changed, as `skill@knowledge-architect-review@what-review-leaves` asked: "each confirmed
  afterwards to have lost no content: for an amend, that it changed no file". Git's default cleanup
  of an edited message dropped a line opening with `#`, a plan item named in the primer's hash form
  wrapped to the head of the line; the transcript reviewer found the loss, and two more rewords
  repaired it. The file proposes confirming "that each message it rewrote differs from its original
  only where it meant to".
- **b. Whether it still applies.** No: repaired on main by 1a823280. At v0.11.0 the bullet read, at
  line 214 of `path@agent-skills@content/skills/review/SKILL.md`: "repaired by amending while it is
  the newest commit, and by a history edit of the branch after that". On main, lines 258 to 261:
  "repaired by amending while it is the newest commit and the tree holds no uncommitted work,
  confirmed afterwards to have changed no file, and otherwise by" the declared command's
  `history reword`, "which replaces only the messages it names, keeps every tree". `reword` writes
  each message "byte for byte from a file", per
  `design@history@reword-takes-each-message-from-a-file`, so no cleanup drops a line, and checks
  "that every rewritten commit keeps its tree ... and every commit it did not name its message", per
  `design@history@reword-admitted-with-a-dirty-tree`. The amend that remains takes its message from
  a file too: measured here with git 2.53.0, `git commit --allow-empty --amend -F <file>` with a
  line `#item kept?` kept that line, as git's documentation of `--cleanup` says: its default strips
  comment lines only from a message opened in an editor. For a stopped rebase, this repository's
  root `CLAUDE.md` keeps the message verbatim, per
  `design@knowledge-architect@a-stopped-rebase-keeps-its-message`.
- **h. The proposal.** No change: the history edit that lost the line is replaced by a command that
  keeps every byte of the message it is given and checks the others.

Default: no change, already repaired (1a823280).
Outcome: decided by the session: no change, already repaired. Ground: 1a823280 sends every message repair but the newest commit's amend to `history reword`, which writes the message byte for byte and checks every other message, per `design@history@reword-takes-each-message-from-a-file` and `design@history@reword-admitted-with-a-dirty-tree`.

## pending-harvested-move-reported: reviewers report a slice's pending move under `harvested/`

Members: 2026-12-04-ventus-backend-protocol-slice-3-klarch-workflow W2.

- **a. What it says.** Of the nine axes of the first round of a slice's review before the merge,
  four reported that the spec had not yet moved under its milestone's `harvested/`, which comes
  after that review: spec conformity, standing state, fidelity of relocation, and later the
  transcript axis. The session gave each the outcome "still owed". Kind given: needless, at one item
  per report. The file proposes saying, in the standing-state reviewer's definition where it reads a
  landing plan's criteria, that the move follows the review and is no finding before the merge.
- **b. Whether it still applies.** The order is stated in two installed texts, at v0.11.0 as on
  main. `skill@knowledge-architect-review@review-axes`, lines 56 to 59 of
  `path@agent-skills@content/skills/review/SKILL.md`: the review before a merge is followed only by
  its own repairs, among them "the commit that deletes a plan document the review read or moves a
  slice's spec under its milestone's `harvested/`". And
  `agent@knowledge-architect-standing-state-reviewer`, the reviewer the file proposes to edit, at
  lines 110 to 113 of its source at v0.11.0 (lines 111 to 113 on main): "or the branch's plan
  document leaves or is so moved after this review, in the commit of its own its planning skill
  gives it". For that reviewer the report is a lapse; the other three definitions say nothing of the
  move.
- **c. Whether it is already recorded.** No issue. The move after the review is
  `design@agent-skills@harvested-slice-kept` and
  `design@agent-skills@spec-or-milestone-leaves-at-landing` (verdicts `constrains`).
- **d. Its kind.** For the standing-state reviewer, a lapse: its definition already states the
  order. For the other three, a cost of one item and one outcome per report, in one round. Of the 10
  received files of this intake that mention `harvested/`, this is the only one that reports
  reviewers raising the pending move: `grep -l 'harvested/'` over the 79 files lists 10, and each
  of their lines that name `harvested` was read.
- **f. A better fix.** A sentence in three more reviewer definitions is a conformance rule, worth
  text only where the default behaviour is systematically wrong, per
  `skill@knowledge-architect-retrospective-intake@admission-rules`; one round's four items across
  the slice merges this intake received do not show that. The file's own rival, leave it, costs one
  item per report where it recurs.
- **h. The proposal.** No change. A recurrence in another file is the evidence that would reopen it.

Default: no change, a lapse for the standing-state reviewer and a cost met once for the others.
Outcome: decided by the session: no change, a lapse for the standing-state reviewer and, for the other three, a needless cost the standard does not weigh as worth text. Ground: the standing-state reviewer's definition states the move follows the review; for the other reviewers a conformance rule needs a systematically wrong default, which one instance among this intake's slice merges does not show, per `skill@knowledge-architect-retrospective-intake@admission-rules`.

## removed-entry-shares-thread-id: a removed head sharing a thread's id, and a retargeting repair

Members: 2026-12-04-ventus-backend-protocol-slice-3-klarch-workflow C1,
2026-12-04-ventus-backend-protocol-slice-3-klarch-workflow S-references-without-backticks,
2026-12-04-ventus-backend-protocol-slice-3-klarch-workflow S-scripts.

- **a. What it says.** Under 0.11.0, a harvest removed a design head whose id is also the id of the
  thread of the same milestone that produced it. The plan documents named the removed head by its
  bare slug in backticks, as `primer@where-knowledge-goes` admits for an entry "that the work it
  records removes"; the checker read the slug as the live thread and its repair said to write the
  thread's reference. The session followed it and retargeted 15 sentences and one quotation, which
  `skill@knowledge-architect-decision-recording@reversal-check` forbids ("never retargeted"); two
  review axes caught it, and the repair named the removed head in words with its successor's
  reference beside it (S-references-without-backticks); each rewrite of the 16 occurrences was a
  script (S-scripts). The transcript reviewer measured that the checker accepts the same bare slug
  inside a quotation and refuses it outside one. The file asks the repair to offer the primer's
  alternatives, or a checked form for a removed entry that resolves against the history, and the
  quotation difference explained or removed; +0 instructions.
- **b. Whether it still applies.** In part. (1) The collision was the rule at the file's version:
  the design skill's naming paragraph at v0.11.0 said "a decided thread whose decision earns a
  design entry gives that entry its slug". c5cd7cdb removed the tie:
  `design@agent-skills@entry-slug-unrelated-to-its-thread`, "the slug of the thread the decision
  came from is no input to it", the tie now `rejected@agent-skills@thread-slug-is-entry-id`. A head
  can still take a thread's id, since `klarch id` leaves "which collision matters" to the reader,
  and the plans and heads written before c5cd7cdb keep theirs. (2) The repair is unchanged:
  `id_finding` in `path@check@src/check/references.rs` gives, for an id one entity defines, "write
  `{form}`" (line 687 at v0.11.0, line 708 on main), and nothing else. (3) The quotation difference
  is by design: `design@check@quotation-read-by-no-id-lint`, at v0.11.0 as on main, "None of the
  three lints on ids ... reads one", since a quotation is someone else's words.
- **c. Whether it is already recorded.** No issue records the repair's single form. Verdicts:
  `design@check@backticked-bare-id`, `check-reversal`: "Its repair is the entry's reference, or, in
  a file a glob of `[walk.citation-free]` matches, at either level, a rewrite in words";
  `principle@plain-text-is-no-repair`, `check-reversal`, against a new exception, which a rewrite in
  words is not, since the primer counts "a rewritten sentence" among the forms a finding is repaired
  in; `principle@finding-names-the-repair`, `constrains`;
  `design@agent-skills@a-past-sentence-is-rewritten`, `check-reversal`, whose retarget clause the
  session's repair met and which no proposal here changes; `design@model@one-entity-table`, against
  a name resolved against the history outside the entity table;
  `design@check@quotation-read-by-no-id-lint`, `check-reversal`, against removing the quotation
  difference, which no proposal here does; `design@agent-skills@plain-text-exceptions`,
  `check-reversal`, whose second exception admits the bare slug of an entry the work removes and
  which no rival here widens.
- **d. Its kind.** A defect of the checker's repair, provable by reading: two causes produce the
  finding, a span meant as the live entry, repaired by its reference, and a span naming an entry the
  work removed whose id a live entity shares, repaired by a rewrite in words, and the repair names
  the first alone. `principle@finding-names-the-repair` asks a finding to name each cause with its
  repair "when several causes can produce the finding and each needs a different repair";
  `design@check@backticked-bare-id` does not argue a departure from it, so the head is presumed the
  defect, per `primer@goals-bind`.
- **e. Its scope.** The checker, `check`; `goal@documentation-has-a-structure-and-a-model`. The fix
  reverses part of `design@check@backticked-bare-id`, its statement of the repair, and so goes
  through `skill@knowledge-architect-decision-recording@reversal-check`.
- **f. A better fix.** Rivals: (1) every bare-id finding with one form also names the rewrite in
  words for a removed entry, which adds a clause to the common case; (2) only where the span stands
  in a record of a deliberation, a plan document or a commit message, the one place the primer
  admits a bare slug; (3) a checked form for a removed entry resolved against the history, which
  `design@model@one-entity-table` refuses as a name resolved outside the table, a new argument
  needed. Which wording and where is a design question; with c5cd7cdb the case no longer arises by
  rule, so it needs no work in this intake's branch.
- **g. Its route.** An issue only, of kind `design`, in `check`, whose discussion takes one of the
  rivals under `skill@knowledge-architect-design` and then `skill@klarch-development`.
- **h. The proposal.** Open the issue in this intake's edits file. The quotation difference needs
  nothing: the head that decides it is quoted above.

Default: open an issue in `check`, kind `design`, on the repair of a bare id that names a removed entry.
Outcome: decided by the session: open an issue. Ground: the cause by rule is repaired (c5cd7cdb), the repair still names one cause of two against `principle@finding-names-the-repair`, and its fix changes `design@check@backticked-bare-id` among rivals no record ranks yet, which needs a discussion; the quotation silence is `design@check@quotation-read-by-no-id-lint`.

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-file-changed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## project-skill-missed-answers: the answers on a project skill's addition missed

Members in this file: S-project-skill-missed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## code-rules-too-strict-answers: the answers on a rule about code, tests or splits too strict

Members in this file: S-rules-too-strict. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-could-carry-answers: the answers on work an agent could have carried

Members in this file: S-work-an-agent-could-carry. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-unfinished-answers: the answers on an agent that came back unfinished

Members in this file: S-agent-unfinished. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusion. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## tools-set-up-answers: the generic part of each tool or procedure the sessions set up

Members in this file: S-tools-set-up. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## search-misses-later-work: entries that bore on a part of the work added after the record search

Members in this file: S-missed-entry. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-intake-twenty-files-klarch-workflow.

## harvest-row-schedules-unbuilt-design: a harvest row schedules into a head a decision whose work has not landed

Members in this file: W3. The cluster is analysed in the analysis of 2026-12-01-ventus-protocol-slice-1-klarch-workflow.
