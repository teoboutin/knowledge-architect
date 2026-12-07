# 2026-12-04-ventus-backend-protocol-slice-4-klarch-workflow

- **Received file**: 2026-12-04-ventus-backend-protocol-slice-4-klarch-workflow.md, the workflow file of a retrospective of a project that installs the workflow.
- **Version used**: "knowledge-architect pinned at `=0.11.0` (checker, gates and mutate crates).".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@restatement-size-test` (seed): conflicts, check-reversal.
  - `rejected@agent-skills@directive-restated-everywhere`: constrains, respect.
  - `goal@tasks-a-tool-does-better-are-the-tool-s`: constrains, respect.
  - `design@knowledge-architect@checker-asks-git-through-the-crate`: constrains, respect.
  - `design@knowledge-architect@one-program-for-the-tools`: constrains, respect.
  - `rejected@knowledge-architect@one-program-per-tool`: constrains, respect.
  - `design@knowledge-architect@api-facade`: constrains, respect.
  - `issue@query@no-command-searches-a-phrase-across-line-breaks` (pull-in): touches, respect.
  - `design@agent-skills@transcript-reviewer-agent` (seed): conflicts, check-reversal.
  - `design@transcript@transcript-query-verbs`: constrains, respect.
  - `design@agent-skills@attribution-replaces-quotation` (seed): constrains, respect.
  - `design@agent-skills@attribution-keeps-the-hedges-and-is-checked`: constrains, respect.
  - `rejected@agent-skills@owner-words-quoted-in-head`: constrains, respect.
  - `design@knowledge-architect@transcript-crate`: constrains, respect.

## restatement-rule-for-outside-readers: whether the restatement rule binds a document written for readers outside the repository

Members: 2026-12-04-ventus-backend-protocol-slice-4-klarch-workflow W2,
2026-12-04-ventus-backend-protocol-slice-4-klarch-workflow its answer on tools set up.

- **a. What it says.** A project generates a reference document for authors of backends in other
  languages, who cannot follow a pointer into the repository; the document copies whole the
  decisions those authors must respect, each copy with a pointer comment to its head in the
  generating source. A decision-record reviewer raised a conflict between the project's new row
  of the knowledge table for that document and the primer's restatement rule; the session argued
  that the document is end-user text, and the owner approved the row. The file blames
  `primer@where-knowledge-goes`, "More than one sentence of it is never restated", beside
  `primer@working-prose`, which scopes the prose rules by reader. Proposal: say that the
  restatement rule binds text the project's contributors read, and that text for the product's
  users follows the project's own row (adds 0, removes 0). Rival named by the file: leave it to
  each project's rows. The answer on tools set up describes the generator, a document generated
  from code, committed and checked current by a test with a version-and-hash guard, as a generic
  part no version ships.
- **b. Whether it still applies.** Yes. The rule is unchanged in substance, at `v0.11.0` line 429
  of the primer's source and on main, `path@agent-skills@content/PRIMER.md` line 437: "A directive
  is restated where it has to be delivered only when the restatement is no longer than a pointer
  to it ... More than one sentence of it is never restated: a partial copy drifts, and its reader
  takes it for the whole." It names no reader. The prose rules, lines 206 and 207 at `v0.11.0` and lines
  220 and 221 on main, are scoped by reader: "Text the product's end users read follows the product's own
  style contract ... The test is who reads the text, not where it is stored." The knowledge table
  gives a user-facing home of its own, "how a user can use a Component, and what to respect | its
  `README.md`", which the restatement rule neither includes nor excludes. Its one exception is a
  text "the workflow's own build copies", not a project's generator.
- **c. Whether it is already recorded.** The act verdict on
  `design@agent-skills@restatement-size-test` is `conflicts`, `check-reversal`: the proposal
  narrows that head, "A directive is restated at its point of delivery only when the restatement
  is no longer than a pointer to it". The head's reasons are two, keeping "unrelated text out of a
  session's load", which concerns agent-facing text, and "A partial copy drifts", which holds for
  any reader. `rejected@agent-skills@directive-restated-everywhere` (`constrains`, `respect`): a
  scope for outside readers must not bring back a directive restated wherever it is delivered. No
  issue records the question.
- **d. Its kind.** A defect of the text, unclear, provable by reading: one sentence admits two
  acts for a document whose readers cannot follow a pointer, and a reviewer and a session took the
  two. Once, in one project.
- **e. Its scope.** The installed text, the primer, and the head it states. Any fix narrows or
  reads `design@agent-skills@restatement-size-test`, so it goes through
  `skill@knowledge-architect-decision-recording@reversal-check` and the design skill.
- **f. A better fix.** Three shapes survive the reading, and nothing in the record ranks them:
  the file's scope by reader, which drops the drift reason for user text although a hand copy in a
  generator drifts as any copy does; the file's rival, each project's rows, which the reviewer
  showed a reader cannot judge against the primer; and a third, that a document for outside
  readers is the home of the user contract, the knowledge table's README row widened to it, with
  the design head holding the argument and the user text holding the rule as the user meets it,
  so that the two are two statements and no restatement. A fact that decides is not in hand: how a
  generated copy is kept from drifting, which the project's test answers for its document alone.
  The tool part of the answer on tools set up asks nothing and is an observation.
- **g. Its route.** A decision on an installed head, whose design is open: an issue, kind
  `design`, in agent-skills, for a discussion under `skill@knowledge-architect-design`.
- **h. The proposal.** Open the issue `issue@agent-skills@the-restatement-rule-names-no-reader-scope` in the
  agent-skills issue home, holding the instance, the three shapes and the re-entry point. Default:
  that issue. Held by the session: the record leaves the shape open, and an issue decides none.

Default: open an issue.
Outcome: decided by the session: open an issue, `issue@agent-skills@the-restatement-rule-names-no-reader-scope`, kind design, in agent-skills; the tool answer no change, an observation. Ground: the fix narrows `design@agent-skills@restatement-size-test`, a decision whose shape is open among three readings no recorded reason ranks, so it needs a discussion under `skill@knowledge-architect-design`, not an edit now.

## reversal-check-former-wording-search: the reversal check's search for a former wording is a hand grep

Members: 2026-12-04-ventus-backend-protocol-slice-4-klarch-workflow C2.

- **a. What it says.** A branch narrowed or reversed four heads. The reversal check asks for every
  text that restates a reversed decision's former form; the first repair searched for one head's
  wording and missed a stale restatement of another, in a generated document and in another head;
  a re-review caught it and a second repair ran the greps for all four. The file's answer on caught
  slips lists the same miss. Proposal: a command that searches the homes the checker reads, the
  Markdown, the Rust comments and string literals, and the messages of a commit range, for given
  phrases, the reversal check bullet then naming it (adds 0). Rival named: `grep -rn`, which reads
  no commit message and does not know which files are homes.
- **b. Whether it still applies.** Yes. The bullet is unchanged, at `v0.11.0` and on main,
  `path@agent-skills@fragments/reversal-check.md` lines 45 to 48: "Repair every text
  that points at or describes the old behaviour ... Grep the behaviour's wording as well as the
  slug, since a pointer that describes the behaviour without naming it is the one a slug grep
  misses." No command of `klarch` searches a phrase: the issue in c is open.
- **c. Whether it is already recorded.** Yes, the command:
  `issue@query@no-command-searches-a-phrase-across-line-breaks` (`touches`, `respect`), a todo
  that the owner took in at the intake of twenty files, records a search of a given phrase over
  given paths or a revision, matching across a line break and inline markup. The act verdict on
  `goal@tasks-a-tool-does-better-are-the-tool-s` (`constrains`) lists the reversal phrase search
  among the tasks it asks the owner about; the issue answers it, since the phrase search is taken
  in. `design@knowledge-architect@one-program-for-the-tools`,
  `design@knowledge-architect@checker-asks-git-through-the-crate`,
  `rejected@knowledge-architect@one-program-per-tool` and `design@knowledge-architect@api-facade`
  (`constrains`) bound where the command lives, and the issue already places it in `klarch`.
- **d. Its kind.** The missed restatement is a lapse: the bullet is clear and was applied to one
  head of four, which the file's own answer on caught slips names. The ask is a tool for a task the
  record already holds.
- **e. Its scope.** The query Component, through the recorded command.
- **f. A better fix.** The file's reach beyond the issue, commit messages, serves no act of the
  bullet: the texts it repairs are texts of the tree, "the skills, the subagent definitions, the
  scoped `CLAUDE.md` files, the `README.md` of each Component that exposes it, and the generated
  headers", and no commit message, which states its own commit, so a hit there changes nothing the
  session does. The reach to the homes the checker
  reads is a lead for the command's design, which the issue leaves open. One fix for the cluster:
  the instance joins the issue.
- **g. Its route.** An issue only: the command is planned work of its own branch.
- **h. The proposal.** Add the instance to the issue, with the file's ask of the checker's homes
  as a lead and the commit-message reach set aside with its reason. Held by the session.

Default: open an issue, the instance added to `issue@query@no-command-searches-a-phrase-across-line-breaks`.
Outcome: decided by the session: open an issue, the instance added to `issue@query@no-command-searches-a-phrase-across-line-breaks`. Ground: the record holds the task, taken in by the owner; the missed restatement is a lapse of a clear bullet of `skill@knowledge-architect-decision-recording@reversal-check`, and the commit-message reach serves no act of that bullet.

## owner-quotes-in-messages: commit messages quoting the owner are found only by a reviewer

Members: 2026-12-04-ventus-backend-protocol-slice-4-klarch-workflow C3,
2026-12-04-ventus-backend-protocol-slice-4-klarch-workflow its answer on scripted tasks.

- **a. What it says.** Two commit messages of an unmerged branch quoted the owner, against
  `primer@design-heads`, "None of these texts quotes the owner"; the decision-record re-review
  caught them, after two reviews had not, and the repair was a `git filter-branch --msg-filter`
  run with a check that the tip's tree was unchanged. The answer on scripted tasks lists that
  rewrite, the reversal check greps of C2 and a guard of the project's own. Proposal:
  `cargo klarch transcript` reports, for a commit range, each span of a message that repeats eight
  or more consecutive words of an owner message of the branch's sessions, and the transcript axis
  runs it (adds 0). Rival named: the transcript reviewer reading every message by eye.
- **b. Whether it still applies.** The rule stands, at `v0.11.0` and on main, in the fragment
  `path@agent-skills@fragments/head-ground.md`, lines 64 to 66 at `v0.11.0` and 68 to 70 on main,
  which the build copies into the primer's section "What a head stands on": "A plan document's items
  and a commit message attribute the owner's rulings and arguments. None of these texts quotes the
  owner". No verb of `transcript` compares a message with the owner's words: the issues of the
  transcript Component, listed by `cargo klarch issues transcript`, hold none. The rewrite half is
  served since c79a25a4 (`v0.11.0-239`), "`klarch history reword` and `klarch history backups`",
  which the cluster reword-has-no-command of this batch analyses.
- **c. Whether it is already recorded.** No issue records the report. The act verdict on
  `goal@tasks-a-tool-does-better-are-the-tool-s` (`constrains`, `respect`) names the owner's
  question: a tool is provided only once the owner takes the task in. The act verdict on
  `design@agent-skills@transcript-reviewer-agent` (`conflicts`, `check-reversal`) bears on a third
  check of that agent, which this proposal would add only as a command the agent runs. The light
  verdicts bound the shape: `design@agent-skills@attribution-replaces-quotation`,
  `rejected@agent-skills@owner-words-quoted-in-head`, `design@transcript@transcript-query-verbs`
  and `design@knowledge-architect@transcript-crate` (`constrains`, `respect`).
- **d. Its kind.** The quotations are a slip caught before the merge, the review working, as the
  file's own answer on caught slips lists it. The ask is a tool for a task whose result follows
  from the transcript and the messages with no judgement. A second instance in this batch:
  2026-12-06-knowledge-architect-consumer-interface-and-thread-slug-klarch-workflow, its answer on
  caught slips, "a commit message quoted the owner instead of attributing (decision-record review)".
- **e. Its scope.** The transcript Component, and the transcript reviewer's brief if the command
  is built. No goal is threatened: both instances were caught before the merge.
- **f. A better fix.** No change in the text: the rule is clear and the review caught both. The
  tool is the only fix that changes a cost, and whether it is built is the owner's decision under
  the goal, "A task is taken in by a decision of knowledge-architect's owner, never because the
  workflow asks it".
- **g. Its route.** If taken in, an issue of kind `todo` in the transcript Component; otherwise
  nothing.
- **h. The proposal.** Ask the owner whether the task is taken in. Default: not taken in, no
  change, since both instances were caught before the merge by the review that exists for them;
  if taken in, the todo issue written in the edits file.

Default: no change, the task not taken in; the rewrite half no change, served by `klarch history reword`.
Outcome: for the owner (whether the owner takes in the task, per `goal@tasks-a-tool-does-better-are-the-tool-s`): no change, the task not taken in; the rewrite half no change, served by `klarch history reword`. The owner: "Agreed on the others."

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-file-changed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## project-skill-missed-answers: the answers on a project skill's addition missed

Members in this file: S-project-skill-missed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## references-without-backticks-answers: the answers on a reference written without backticks

Members in this file: S-references-without-backticks. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## code-rules-too-strict-answers: the answers on a rule about code, tests or splits too strict

Members in this file: S-rules-too-strict. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-could-carry-answers: the answers on work an agent could have carried

Members in this file: S-work-an-agent-could-carry. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-unfinished-answers: the answers on an agent that came back unfinished

Members in this file: S-agent-unfinished. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusion. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## no-search-miss-found: answers that report no entry the record search missed

Members in this file: S-missed-entry. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## approval-row-reading: the table of what the owner brings reads an approval two ways

Members in this file: W1. The cluster is analysed in the analysis of 2026-11-27-knowledge-architect-cargo-reader-slice-klarch-workflow.

## tripwires-exit-1-on-empty: a listing with no row exits 1

Members in this file: C1. The cluster is analysed in the analysis of 2026-12-01-ventus-protocol-slice-2-klarch-workflow.
