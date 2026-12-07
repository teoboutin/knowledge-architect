# 2026-12-02-knowledge-architect-dev-profile-and-ci-klarch-workflow

- **Received file**: 2026-12-02-knowledge-architect-dev-profile-and-ci-klarch-workflow.md, the workflow file of a retrospective of this repository.
- **Version used**: "knowledge-architect built from its own source; main at the session's start was v0.11.0 (`git describe --tags`), the tree clean; work on three branches, each merged by rebase.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@fallback-dispatch-line` (seed): conflicts, check-reversal.
  - `design@agent-skills@dispatch-fixed-only-on-a-step-property`: constrains, respect.
  - `goal@agents-get-a-complete-workflow`: constrains, respect.
  - `design@transcript@transcript-session-split`: constrains, respect.
  - `issue@transcript@list-containing-misses-a-fork-s-continuation` (pull-in): touches, respect.
  - `rejected@agent-skills@checked-commit-form-by-subject` (pull-in): brings-back, new-argument-needed.
  - `principle@no-history-beyond-the-branch`: conflicts, check-reversal.
  - `design@git@git-is-asked-through-invocation`: constrains, respect.
  - `design@git@failed-git-is-an-error` (seed): constrains, respect.
  - `issue@history@the-dropped-options-of-reword-wait-for-triage` (pull-in): touches, respect.
  - `issue@check@a-message-with-no-blank-line-after-its-subject-passes`: touches, respect.
  - `design@knowledge-architect@no-branch-sha-is-cited`: constrains, respect.
  - `design@knowledge-architect@checker-asks-git-through-the-crate`: constrains, respect.
  - `design@model@one-entity-table`: constrains, respect.
  - `goal@documentation-stays-consistent`: constrains, respect.
  - `goal@branch-work-shaped-for-review`: constrains, respect.
  - `principle@failed-git-or-cargo-is-an-error`: constrains, respect.

## record-search-inside-dispatched-agent: a dispatched agent that owes a record search dispatches its searchers by hand

Members: 2026-12-02-knowledge-architect-dev-profile-and-ci-klarch-workflow W4.

- **a. What it says.** At v0.11.0, the implementing agent of a spec owed the spec's design audit,
  whose record search is the saved workflow `knowledge-architect-record-search`. Having no Workflow
  tool, it dispatched 32 searchers by hand, as the searcher's description allows, "dispatches its
  steps by hand, in the script's order": a task carried by hand over many steps whose shape follows
  from the workflow. Proposal: the searcher's description says that a dispatched agent returns to
  the session for the search instead of dispatching it by hand. Adds one instruction, removes one.
- **b. Whether it still applies.** Yes. The description of
  `agent@knowledge-architect-record-searcher`, in
  `path@agent-skills@content/agents/record-searcher.md` on main as at v0.11.0, keeps the line: "A
  session that cannot run the workflow, inside an agent, which holds no `Workflow` tool, where the
  permission mode refuses the run, or without an opt-in for that tool, ... dispatches its steps by
  hand". The design audit of `skill@knowledge-architect-planning@working-a-slice`, point 2, runs the
  search, and names no actor that must carry the audit, so a session may dispatch the audit whole.
- **c. Whether it is already recorded.** No issue records it. The verdicts:
  `design@agent-skills@fallback-dispatch-line`, conflicts, check-reversal: the head records the
  line for "one running inside an agent", and its argument weighs a line that restates the steps,
  not a return to the session, so the file's argument, the cost of a hand dispatch inside an agent
  against a run by the session, is one the head's record does not hold;
  `design@agent-skills@dispatch-fixed-only-on-a-step-property`, respect: "An instruction fixes a
  dispatch at a step only on a property of the step that holds whatever the task's size";
  `goal@agents-get-a-complete-workflow`, respect.
- **d. Its kind.** Needless in part, by one instance from real use: the act the text gives was
  carried as written, with a correct result, at a cost the file names in steps, not in tokens.
- **e. Its scope.** The installed text, the searcher's description. The proposal reverses the
  member of `design@agent-skills@fallback-dispatch-line` for a session inside an agent, so it goes
  through `skill@knowledge-architect-design`.
- **f. A better fix.** The rivals: the file's return to the session; the line where the
  instruction is delivered instead, in the text of a session that briefs an agent with a step that
  owes a search, which would run the search before the dispatch, as the intake does; and no change,
  the hand dispatch costing steps and giving the same search. A return to the session stops the
  agent's piece, which then comes back unfinished, a new piece the session judges, per
  `primer@dispatching-work`; and a rule on who carries a design audit fixes a dispatch, which
  `design@agent-skills@dispatch-fixed-only-on-a-step-property` admits only on a property of the
  step. None of these facts ranks the rivals on one instance; the cost per hand-dispatched search is
  not measured.
- **g. Its route.** An issue only, of kind `design`, in `agent-skills`: a reversal of a member of a
  head, weighed on a cost the record does not hold.
- **h. The proposal.** Open the issue entry of the edits file of this subject, with the instance,
  the rivals and the measurement that would rank them.

Default: open an issue, a new entry of kind `design` in `agent-skills` on the record search dispatched by hand inside an agent.
Outcome: decided by the session: open an issue, a new entry of kind `design` in `agent-skills`. Ground: the proposal reverses the member of `design@agent-skills@fallback-dispatch-line` for a session inside an agent on a cost its record does not weigh, a change for `skill@knowledge-architect-design`, and one instance with no measured cost ranks none of its rivals.

## transcript-forked-file-missed: `transcript list --containing` misses a conversation continued in a forked file

Members: 2026-12-02-knowledge-architect-dev-profile-and-ci-klarch-workflow C1.

- **a. What it says.** At v0.11.0, the session's later turns sat in a second file under another
  session id, with a `derived-from` line naming a fork; `cargo klarch transcript list --containing`
  with the opening words listed only the first. A reviewer found the later turns by
  `transcript search` on later owner messages. The file says it was recorded as an issue.
- **c. Whether it is already recorded.** Yes:
  `issue@transcript@list-containing-misses-a-fork-s-continuation`, touches, respect, which records
  this very instance, the transcript reviewer of the branch that made `platforms.yml` pass no
  `--require-rebased`, with the file's lines and the measurement of `derived-from` lines on the
  owner's machine. It was opened by the commit "[transcript] Two gaps of `klarch transcript` met by
  this branch's transcript review, recorded as issues", 3e0f52ab, on main.
  `design@transcript@transcript-session-split`, respect, is the rule that cuts the file where the
  `sessionId` changes.
- **h. The proposal.** No change: already recorded in
  `issue@transcript@list-containing-misses-a-fork-s-continuation`.

Default: no change, already recorded.
Outcome: decided by the session: no change, already recorded in `issue@transcript@list-containing-misses-a-fork-s-continuation`. Ground: the entry holds this instance and its measurement, opened by 3e0f52ab, and an item already recorded is no finding here, per `instructions@repository-skills`.

## commit-subject-citation-unchecked: a commit cited by its subject goes stale when a fold or a reword changes the subject

Members: 2026-12-02-knowledge-architect-dev-profile-and-ci-klarch-workflow C6, 2026-12-06-knowledge-architect-four-small-issues-klarch-workflow C2, 2026-12-06-knowledge-architect-four-small-issues-klarch-workflow S-hand-tasks.

- **a. What it says.** A branch's commit is cited by its subject, never by its SHA. Two sessions of
  this repository met citations made stale by a later history edit:
  - at v0.11.0, twice a quoted subject went stale when a later fold changed the subject, in a
    rejected entry, a spec's table of names and an issue's instance; reviewers found each by
    `git log --grep --fixed-strings`. Proposal: a check that a quoted commit subject names a commit
    of the history;
  - at v0.11.0-270-g1891a458, a reword changed a commit's subject, and two later messages of the
    branch cited it by its old subject; the session found them by a hand `grep` over
    `git log --format=%B`, which its standing answer on hand tasks names again. Proposal:
    `cargo klarch history reword` warns, at its plan, about any other message in the range that
    quotes a subject it rewrites, or `cargo klarch commits` reports a quoted subject that matches no
    commit in the range; the file calls the reword the cheaper home, "since it holds both subjects".
- **b. Whether it still applies.** Yes. The rule is the root `CLAUDE.md`'s, `## Git` point 5,
  lines 389 and 390 on main: "neither a commit message nor a document cites the SHA of a commit of
  its own branch: name that commit by its subject". The primer counts "a commit named by its
  subject" among the text "not in the checker's syntax", lines 533 and 534 of
  `path@agent-skills@content/PRIMER.md` on main. On main, the plan of `cargo klarch history reword`, built in
  `path@history@src/reword.rs`, prints each rewritten commit's old and new subject and reads no
  other message for a quotation of them.
- **c. Whether it is already recorded.** In part. The `commits` check is a rejected design:
  `rejected@agent-skills@checked-commit-form-by-subject`, brings-back, new-argument-needed: "A
  checked form would read the history on every run, a cost that grows with the age of the project
  ... A check bounded to the range `commits` judges fails too: a later branch's documents and
  messages cite, by subject, commits that are no longer in its range"; and
  `principle@no-history-beyond-the-branch`, conflicts, check-reversal, for a check that reads past
  the branch's base. The files bring no new argument for it. The reword's warning is a shape the
  rejected entry does not cover: it runs once, at the history edit that makes the citation stale,
  over the range the reword already reads and the subjects it already holds, so neither the cost on
  every run nor the citations outside the range applies to it. The other verdicts, respect:
  `issue@history@the-dropped-options-of-reword-wait-for-triage`, touches, on what reword's plan
  names; `issue@check@a-message-with-no-blank-line-after-its-subject-passes`, touches, a subject of
  several lines, which such a match meets first;
  `design@knowledge-architect@no-branch-sha-is-cited`;
  `design@knowledge-architect@checker-asks-git-through-the-crate`,
  `design@git@git-is-asked-through-invocation`, `design@git@failed-git-is-an-error` and
  `principle@failed-git-or-cargo-is-an-error`, which shape any reading of git;
  `design@model@one-entity-table`; `goal@documentation-stays-consistent` and
  `goal@branch-work-shaped-for-review`.
- **d. Its kind.** A missing tool: a task that follows from the tree and the range, done by hand
  after each reword, three times in two sessions.
- **e. Its scope.** The `history` tool, its command in `cli`; it serves
  `goal@tasks-a-tool-does-better-are-the-tool-s` and `goal@branch-work-shaped-for-review`. A fold by
  `git rebase --autosquash`, the dev-profile session's case, runs no command of knowledge-architect,
  so a warning of the reword does not reach it; a fold that keeps the target's subject changes no
  subject, so the case is a fold combined with a reword of the message.
- **f. A better fix.** The rivals: the `commits` check, rejected with no new argument; the reword's
  warning at its plan, over the messages of its range and the files of HEAD's tree that quote a
  subject it rewrites; and no change, the hand search. The fact that ranks the warning above no
  change is that the reword holds both subjects at the moment the citation goes stale, so the
  search costs no reading of history the command does not already do; its shape, a line of the
  plan, a printed form of a command, is a design question.
- **g. Its route.** An issue only, of kind `todo`, in `history`: work on a command, whose printed
  plan is designed under `skill@knowledge-architect-design`.
- **h. The proposal.** The reword's warning is a new task for a tool, which only
  knowledge-architect's owner takes in: "A task is taken in by a decision of knowledge-architect's
  owner, never because the workflow asks it", per `goal@tasks-a-tool-does-better-are-the-tool-s`.
  Put to the owner whether the task is taken in; the default, the issue entry of the edits file of
  this subject, on the reword's warning, whose closing condition also admits the owner's refusal.
  The `commits` check: no change, already rejected in
  `rejected@agent-skills@checked-commit-form-by-subject`, with no new argument.

Default: open an issue, a new entry of kind `todo` in `history` on a warning of `history reword` naming the messages and files that quote a subject it rewrites; the `commits` check stays rejected.
Outcome: for the owner (whether the owner takes the task in, which `goal@tasks-a-tool-does-better-are-the-tool-s` reserves to the owner): open an issue, a new entry of kind `todo` in `history` on a warning of `history reword` naming the messages and files that quote a subject it rewrites; the `commits` check stays rejected. The owner: "Agreed on the others."

## relocation-comparison-by-script: reviewers of relocation compared moved text with its origin by scripts

Members: 2026-12-02-knowledge-architect-dev-profile-and-ci-klarch-workflow S-task-by-hand.

- **a. What it says.** The standing answer on tasks carried by hand, at v0.11.0, names, among
  others analysed under their own subjects, "comparing a moved test or sentence with its origin,
  whitespace aside, for the relocation axis (two reviews wrote a script)". No text is blamed and no
  fix proposed.
- **b. Whether it still applies.** The axis stands: the row "fidelity of relocation" of the table
  of `skill@knowledge-architect-review@review-axes`, line 39 of
  `path@agent-skills@content/skills/review/SKILL.md` on main, asks "where content moved, was
  anything lost?", and names no tool. Git makes most of the comparison the reviewers scripted:
  `git diff --color-moved` with `--color-moved-ws` marks lines moved within a diff, across files,
  with indentation or whitespace changes inside a line ignored as asked, and `git diff --word-diff`
  compares prose whose line breaks changed in place; both options are in `git diff --help` of git
  2.53.0 on the owner's machine. Neither matches a paragraph that both moved and was rewrapped,
  which a script that drops all whitespace does; whether the reviewers' text was such a case the
  file does not say.
- **c. Whether it is already recorded.** No entry records it; the record search gave no verdict on
  this subject.
- **d. Its kind.** An observation: a task an existing tool does, carried by a script the reviewers
  wrote, with no failure reported.
- **h. The proposal.** No change: git's own options carry most of the comparison, and a reviewer's
  choice of tool is its own; naming them in the axis's row would be an instruction for a move the
  reviewer has, which two reviews of one session do not show to be systematically missed.

Default: no change, an observation.
Outcome: decided by the session: no change, an observation. Ground: `git diff --color-moved`, `--color-moved-ws` and `--word-diff` make the comparison the reviewers scripted for lines moved or rewrapped in place, and the file reports no failure and no case they miss, and a conformance rule naming them is worth text only where the default behaviour is systematically wrong, per `skill@knowledge-architect-retrospective-intake@admission-rules`, which one session does not show.

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-file-changed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## project-skill-missed-answers: the answers on a project skill's addition missed

Members in this file: S-project-skill-missed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## references-without-backticks-answers: the answers on a reference written without backticks

Members in this file: S-unbackticked-reference. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-could-carry-answers: the answers on work an agent could have carried

Members in this file: S-agent-could-carry. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-unfinished-answers: the answers on an agent that came back unfinished

Members in this file: S-agent-unfinished. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusion. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## ci-wait-and-merge-predicate-by-hand: the root's CI wait and platforms read fail on states the merge meets

Members in this file: S-tool-set-up. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-per-crate-changelogs.

## record-search-one-size: the record search ran over the whole record whatever the work's reach

Members in this file: W3. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-announced-costs-slice-klarch-workflow.

## transcript-unrecognised-record-types: the transcript reader names harness types it does not class

Members in this file: C2. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-announced-costs-slice-klarch-workflow.

## proposal-net-counts: each file's net count of instructions its proposals add

Members in this file: net. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-modes-slice-klarch-workflow.

## head-split-review-cascade: a repair that splits a head owes a re-review whose own split owes another

Members in this file: W2, S-rule-too-strict. The cluster is analysed in the analysis of 2026-11-27-knowledge-architect-cargo-reader-slice-klarch-workflow.

## references-outside-markdown-and-rust: a reference in a TOML or a YAML comment is read by no check

Members in this file: C5. The cluster is analysed in the analysis of 2026-11-27-knowledge-architect-cargo-reader-slice-klarch-workflow.

## mutate-run-gaps: gaps of `cargo x mutate run` met by reviewers and sessions

Members in this file: C3, C4. The cluster is analysed in the analysis of 2026-11-27-thaum-cost-parts-klarch-workflow.

## path-choice-by-start-time: the design skill chose its path by when the work began

Members in this file: W1. The cluster is analysed in the analysis of 2026-11-30-knowledge-architect-retrospective-slips-klarch-workflow.

## light-verdict-understates-conflict: a light verdict given to an entry the work contradicted

Members in this file: S-missed-entry. The cluster is analysed in the analysis of 2026-12-01-knowledge-architect-version-lockstep-kept-klarch-workflow.

## met-outside-installed-text-routing: items of the installed text kept for the retrospective, against this repository's routing

Members in this file: W5. The cluster is analysed in the analysis of 2026-12-02-knowledge-architect-dev-profile-and-ci.
