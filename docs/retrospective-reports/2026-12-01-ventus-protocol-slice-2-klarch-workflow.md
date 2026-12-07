# 2026-12-01-ventus-protocol-slice-2-klarch-workflow

- **Received file**: 2026-12-01-ventus-protocol-slice-2-klarch-workflow.md, the workflow file of a retrospective of a project that installs the workflow.
- **Version used**: "knowledge-architect 0.11.0, pinned.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@tripwire-admission-test` (seed): conflicts, check-reversal.
  - `design@agent-skills@undesigned-work-is-an-issue`: constrains, respect.
  - `design@agent-skills@installed-text-is-the-crate-s-consumer-interface`: constrains, respect.
  - `design@agent-skills@shared-text-fragment`: constrains, respect.
  - `design@agent-skills@shipped-text-cites-no-entry`: constrains, respect.
  - `design@agent-skills@tripwire-audit-axis`: constrains, respect.
  - `goal@design-is-recorded-with-its-arguments`: constrains, respect.
  - `issue@agent-skills@no-review-compares-the-readings-heads-take-of-one-goal` (pull-in): trigger-met, rule-before-work.
  - `design@agent-skills@searcher-grades-goals` (seed): constrains, respect.
  - `design@agent-skills@verdict-report`: constrains, respect.
  - `design@agent-skills@a-goal-reading-is-reported`: constrains, respect.
  - `issue@agent-skills@a-searcher-misjudges-an-entry-the-work-contradicts` (pull-in): touches, respect.
  - `goal@records-reach-their-reader`: constrains, respect.
  - `design@agent-skills@transcript-reviewer-agent` (seed): conflicts, check-reversal.
  - `design@agent-skills@one-session-cost-weighed-before-removal` (seed): constrains, respect.
  - `principle@reviews-judge-by-the-writer-s-criteria`: constrains, respect.
  - `design@check@plain-word-lint` (seed): conflicts, check-reversal.
  - `design@model@two-segment-ids` (seed): conflicts, check-reversal.
  - `principle@plain-text-is-no-repair`: conflicts, check-reversal.
  - `issue@agent-skills@no-test-keeps-the-failure-tables-and-the-fragment-tests-in-step`: touches, respect.
  - `issue@agent-skills@some-failure-table-fragments-miss-a-source-form-of-their-finding`: touches, respect.
  - `rejected@check@plain-word-mention` (pull-in): constrains, respect.
  - `design@check@checker-directories-are-compiled-in`: constrains, respect.
  - `rejected@check@exempt-directory-manifest-row`: constrains, respect.
  - `design@knowledge-architect@cause-text-by-fragment-unless-absence`: constrains, respect.
  - `issue@model@string-literals-in-code-may-not-need-reading-at-all` (pull-in): touches, respect.
  - `goal@documentation-stays-consistent`: constrains, respect.
  - `goal@documentation-has-a-structure-and-a-model`: constrains, respect.
  - `principle@finding-names-the-repair`: constrains, respect.
  - `principle@printed-paths-with-slashes`: constrains, respect.
  - `design@knowledge-architect@this-repository-s-consumer-interface`: constrains, respect.
  - `design@knowledge-architect@printed-output-internal-unless-named` (seed): constrains, respect.
  - `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data`: touches, respect.
  - `issue@knowledge-architect@command-output-is-not-declared-a-contract`: touches, respect.
  - `principle@no-future-breaking-cost-argument`: constrains, respect.
  - `principle@exit-code-ladder` (seed): constrains, respect.
  - `design@check@id-lints-write-no-fix`: conflicts, check-reversal.
  - `design@check@check-fix-flag`: conflicts, check-reversal.
  - `design@check@fix-scope` (seed): conflicts, check-reversal.
  - `issue@check@no-command-applies-the-repair-a-message-finding-names` (seed): trigger-met, rule-before-work.
  - `goal@tasks-a-tool-does-better-are-the-tool-s`: constrains, respect.
  - `principle@safe-fix-definition` (seed): conflicts, check-reversal.
  - `principle@a-tool-s-writes-lose-nothing-the-project-wrote`: conflicts, check-reversal.
  - `design@model@planned-path-form`: constrains, respect.

## tripwire-condition-1-check-unwritable: condition 1 of the tripwire standard gives no home to a check the work cannot write

Members: 2026-12-01-ventus-protocol-slice-2-klarch-workflow W1, 2026-12-06-knowledge-architect-plan-documents-thinning-klarch-workflow W2.

- **a. What it says.** Two sessions met a premortem cause whose firing a script could compute, in a
  work that could not write the check: in a project that installs the workflow, the check needed a
  host of an operating system the continuous integration lacks, which the slice's spec had left
  out; here, the check was a new notice of a command, a change of a printed form outside bounded
  work. Each read condition 1, "Where a script could compute the firing, write that check instead",
  wrote no check, and left the cause with no home: the first dropped it, and a standing-state
  reviewer caught it; the second deleted the tripwire and opened a `question`, and the re-review
  found the outcome of the audit skill, a `todo` issue, which only that skill states. Both propose
  that condition 1 say where the check goes when the work cannot write it: "recorded as work"
  (the first), "open a `todo` issue for it" (the second), each counted as a rewording that adds no
  instruction.
- **b. Whether it still applies.** Yes. The sentence is at line 14 of
  `path@agent-skills@fragments/tripwire-standard.md` at v0.11.0, at v0.11.0-385-gb10326fb and on
  main, unchanged: "Where a script could compute the firing, write that check instead." The case of
  a check the work cannot write is stated only in the outcome table of the tripwire axis, at line
  417 of `path@agent-skills@content/skills/project-audit/SKILL.md` on main (line 399 at v0.11.0): "|
  converted | a script could compute its firing | applied in the branch: the entry leaves once the
  check exists, the check written in the branch where it is small, else a `todo` issue |". The
  fragment ships in six texts, which `FRAGMENT_HOSTS` in `path@agent-skills@src/lib.rs` lists: the
  decision-recording, design, issue-tracking and planning skills, the decision-record reviewer and
  the tripwire auditor. A harvest or a bounded-path commit judges its causes under the
  decision-recording skill, per `skill@knowledge-architect-decision-recording@ruled-tripwires`, and
  loads no audit skill.
- **c. Whether it is already recorded.** No issue records it. The verdicts:
  `design@agent-skills@tripwire-admission-test`, conflicts, check-reversal: the proposal adds to
  condition 1 of the standard the head argues. The edit leaves what admits a cause unchanged: a
  cause whose firing a script computes is still no tripwire, and the edit says only where its check
  goes when the work cannot write it, so it reverses no statement of the head, whose argument is
  about which causes earn reading. `design@agent-skills@undesigned-work-is-an-issue`, respect: "Work
  that is known but not designed is a `todo` or `deferred` issue in the owning anchor", the home the
  edit names. `design@agent-skills@tripwire-audit-axis`, `design@agent-skills@shared-text-fragment`,
  `design@agent-skills@shipped-text-cites-no-entry`,
  `design@agent-skills@installed-text-is-the-crate-s-consumer-interface` and
  `goal@design-is-recorded-with-its-arguments`, respect: the edit lands in the fragment, cites no
  entry, and owes an entry in the changelog of `agent-skills`.
- **d. Its kind.** A defect of the text, missing at the point of use: two homes for one moment, the
  outcome of a computable cause stated whole only in the audit skill, which a session judging a
  premortem's causes does not load. A provable gap: the act the fragment asks, writing the check,
  has no instruction where the work cannot do it, and two sessions produced two different outcomes,
  a drop and a `question`.
- **e. Its scope.** The installed text, in the fragment, and the audit skill's row that states the
  same outcome. It serves `goal@agents-get-a-complete-workflow`. It reverses no head, per item c.
- **f. A better fix.** The two proposals differ in the trigger: "where the work's scope excludes it"
  against "where the check is work of its own". The audit row's own test is "where it is small". One
  sentence in the fragment, with the audit row turned into a pointer to it, closes the cause and
  leaves one statement of the outcome; the rival, a second sentence in the issue-tracking skill
  alone, would leave the decision-recording skill, where a harvest judges its causes, without it,
  and a third home. The trigger the edit takes is the work's scope, which covers both instances: a
  check outside the slice's planned platforms, and a check outside bounded work. The nearest rival,
  no change and the case left to judgement, is defeated by the two sessions, which judged it two
  ways, and in one of them lost the cause.
- **g. Its route.** A text edit of the installed text, at its source, as
  `path@agent-skills@CLAUDE.md`, section "Editing an installed skill or agent", says.
- **h. The proposal.** Handle now: the edit in the edits file of this subject, one clause added to
  condition 1 of the fragment and the audit row's clause turned into a pointer to it, with an entry
  in the changelog of `agent-skills`. Net instructions: 0.

Default: handle now, condition 1 of the tripwire standard names the `todo` issue for a check the work cannot write, and the tripwire axis's row points to it.
Outcome: decided by the session: handle now. Ground: the outcome is already decided in the audit skill's row, per `design@agent-skills@tripwire-audit-axis` and `design@agent-skills@undesigned-work-is-an-issue`, and the edit delivers it in the fragment every judge of a cause reads, its trigger the work's scope in place of the row's "where it is small", which covers both instances, as item f argues; it changes what a session does only where the text gave no instruction, and reverses no statement of `design@agent-skills@tripwire-admission-test`.

## searcher-goal-readings-unchecked: a searcher's reading of a goal departs from the readings recorded heads state

Members: 2026-12-01-ventus-protocol-slice-2-klarch-workflow W3, 2026-12-01-ventus-protocol-slice-2-klarch-workflow S-missed-entry.

- **a. What it says.** In a project that installs the workflow, at a harvest's in-change record
  search, two searchers reported a reading of a goal under "Decided", ranking a fork the draft had
  called unranked. The session took the reading and extended it to a sibling head. The second
  decision-record round before the merge found that the extension departed from the reading three
  heads of the same Component already stated; the searcher of that Component's cluster had graded
  the head holding the recorded reading `unrelated`. The session restored the sibling head. The
  standing answer on missed entries names the same head, graded `unrelated` and found by that round.
  The file blames `agent@knowledge-architect-record-searcher`, which asks for a verdict per entry
  with no step comparing a reading it proposes with those the record states, and proposes that a
  goal reading under "Decided" name the heads the searcher read that state a reading of the same
  goal, or say it read none, so the session reads them before taking it. Adds 1 instruction.
- **b. Whether it still applies.** Yes. The file's version is knowledge-architect 0.11.0. On main,
  `path@agent-skills@content/agents/record-searcher.md`, lines 127 and 128 (lines 118 and 119 at
  v0.11.0, the same words), asks: "Under `## Decided`, list
  each decision you made that the owner could have made, with its ground", and holds no step that
  compares a reading of a goal listed there with the readings other heads state; no installed text
  of the review compares the readings two heads take of one goal either, as item c's first issue
  states.
- **c. Whether it is already recorded.** Yes, twice, and one entry's trigger is met.
  `issue@agent-skills@no-review-compares-the-readings-heads-take-of-one-goal`, trigger-met,
  rule-before-work: its closing condition is "A design discussion, opened on the owner's word, or
  when a review, an audit or a retrospective finds two heads whose stated constraints from one goal
  cannot both hold". This file is a retrospective that reports a review finding a head whose stated
  constraint departed from the reading three heads of the same Component state, the first instance
  the entry waits for: "An instance found is its evidence; until one is, the comparison stays
  unbuilt." `issue@agent-skills@a-searcher-misjudges-an-entry-the-work-contradicts`, touches,
  respect: "An intake of a retrospective file that reports such a miss adds its instance here", the
  head graded `unrelated` that the work contradicted. The other verdicts, respect:
  `design@agent-skills@searcher-grades-goals`, `design@agent-skills@verdict-report`,
  `design@agent-skills@a-goal-reading-is-reported` and `goal@records-reach-their-reader`.
- **d. Its kind.** A missing step, with one instance from real use: the comparison of a proposed
  reading with recorded ones exists nowhere in the installed text.
- **e. Its scope.** The installed text: the record searcher, or the decision-record axis that the
  first issue names. It threatens `goal@agents-work-without-drift`, as that issue says. The fix is a
  design decision: the issue's discussion decides "whether a review compares the readings, on which
  axis, and with which command of the checker".
- **f. A better fix.** Three rivals stand: the file's step in the searcher's report; the issue's
  comparison on the decision-record axis; and no change, the review catching it, as it did here in a
  second round, after a repair built on the reading. The fact that ranks them is the cost of each
  against the instances, which the issue's discussion weighs; one instance does not rank them, and
  the searcher-side step is a rival that discussion has not yet seen.
- **g. Its route.** An issue only: the discussion the first issue names, under
  `skill@knowledge-architect-design`, on a branch of its own, now due on its trigger.
- **h. The proposal.** Add the instance to both entries, with the file's proposal as a rival in the
  first, as the edits file of this subject writes. The discussion the first entry names is due, and
  is opened on a branch of its own.

Default: open an issue, the instance added to `issue@agent-skills@no-review-compares-the-readings-heads-take-of-one-goal`, whose trigger it meets, and to `issue@agent-skills@a-searcher-misjudges-an-entry-the-work-contradicts`.
Outcome: decided by the session: open an issue, the instance added to both entries and the first entry's discussion due on its own branch. Ground: the first entry's closing condition names a retrospective finding two heads whose readings of one goal cannot both hold, which this file reports, and the shape of the fix is that discussion's to decide; the second entry asks an intake to add each such miss as an instance.

## searcher-goal-readings-unchecked-trigger: the closing condition of the issue on readings two heads take of one goal is met

Members: 2026-12-01-ventus-protocol-slice-2-klarch-workflow W3.

- **The entry.** `issue@agent-skills@no-review-compares-the-readings-heads-take-of-one-goal`, kind
  `design`; the search gave it `trigger-met`, action `rule-before-work`. Its "What would close it":
  "A design discussion, opened on the owner's word, or when a review, an audit or a retrospective
  finds two heads whose stated constraints from one goal cannot both hold: it decides whether a
  review compares the readings, on which axis, and with which command of the checker. An instance
  found is its evidence; until one is, the comparison stays unbuilt."
- **Whether this file meets it.** Yes. W3 reports a review, the second decision-record round before
  the merge, that found a sibling head extended to a reading of a goal that the reading three heads
  of the same Component state cannot hold beside; the session restored the sibling head. It is the
  first instance: the entry's first doubt is that "no instance of the failure is recorded".
- **The response.** The condition opens a design discussion. No outcome of an intake runs one, so
  the intake records the instance in the entry, with the file's proposal as a rival the discussion
  weighs, as the section above and its edits file say, and the discussion is opened on a branch of
  its own under `skill@knowledge-architect-design`. The outcome of the section above, the
  instance added, waits for no answer: it decides nothing the discussion decides.

Default: open an issue: the instance recorded in `issue@agent-skills@no-review-compares-the-readings-heads-take-of-one-goal`, and its design discussion due on a branch of its own.
Outcome: decided by the session: open an issue, the instance recorded and the entry's design discussion due on a branch of its own. Ground: the entry's closing condition names a retrospective that finds two heads whose constraints from one goal cannot both hold, which W3 reports, and that condition opens a design discussion, which no outcome of an intake runs.

## transcript-axis-grading: the transcript axis grades every item with no durable outcome major

Members: 2026-12-01-ventus-protocol-slice-2-klarch-workflow W4.

- **a. What it says.** At the last round of a review before the merge, the transcript reviewer
  graded a duplicated test helper and a dead branch "major, by the definition, trivial in
  substance". The session handled every item the same way, so the grade drove nothing. The file
  calls it needless in part and makes no proposal beyond noting that a single grade carries no
  information, which may be dropped or left to the reviewer's judgement, removing one structure.
- **b. Whether it still applies.** Yes. The severity list is at line 127 of
  `path@agent-skills@content/agents/transcript-reviewer.md` at v0.11.0 and on main, unchanged:
  "**major** for an item of `agent@knowledge-architect-transcript-reviewer@list-what-outlives` with
  no durable outcome". Every such item takes that one grade.
- **c. Whether it is already recorded.** No issue records it. The verdicts:
  `design@agent-skills@transcript-reviewer-agent`, conflicts, check-reversal: the head records
  "The owner ranked where the reviewer's weight goes, which no goal ranks: more on whether something
  from the transcript was forgotten or not handled durably than on flagging every small addition as
  a finding". `design@agent-skills@one-session-cost-weighed-before-removal`, respect: a cost one
  session met in one task is weighed against the instruction's stated reason and every moment it
  serves. `principle@reviews-judge-by-the-writer-s-criteria`, respect.
- **d. Its kind.** An observation. The grade is constant over the class of items with no durable
  outcome, by design: it places that class above the minor slips of attribution, which is the
  owner's ranking the head records. Within one report, the grade tells the dispatcher that each such
  item is routed, never left as a minor slip; the session here routed every item, which is the grade
  working, and no act the file reports went wrong.
- **e. Its scope.** The installed transcript reviewer. Dropping the grade for these items would
  remove a member of the ranking `design@agent-skills@transcript-reviewer-agent` records.
- **f. A better fix.** The rival is the file's own: the grade dropped for these items, or left to
  the reviewer. The fact that decides is the head's ranking: a grade the reviewer chooses per item
  would let a forgotten item read as minor, the weight the owner ranked below it; and the cost the
  file names, one session reading a constant label, is weighed against every review that grades a
  forgotten item, per `design@agent-skills@one-session-cost-weighed-before-removal`.
- **g. Its route.** Nothing.
- **h. The proposal.** No change: an observation; the grade carries the ranking the head records,
  and one session's cost of reading it does not outweigh that.

Default: no change, an observation.
Outcome: decided by the session: no change, an observation. Ground: the constant grade of an item with no durable outcome is the ranking `design@agent-skills@transcript-reviewer-agent` records, forgotten items weighed above small slips, and the file reports no act that went wrong, only one session's cost, which `design@agent-skills@one-session-cost-weighed-before-removal` weighs against every occasion the grade serves.

## plain-word-slug-false-finding: a string literal or a plain word equal to a new slug is reported as the slug written plainly

Members: 2026-12-01-ventus-protocol-slice-2-klarch-workflow C1, 2026-12-05-ventus-backend-protocol-slice-5-klarch-workflow C3, 2026-12-05-ventus-backend-protocol-slice-5-klarch-workflow S-reference-no-checked-form.

- **a. What it says.** In a project that installs the workflow, on knowledge-architect 0.11.0, two
  slices coined slugs equal to words their code already used as data, and `check` reported each use
  as the slug written as a plain word: a test's backend display name passed to a function; a
  function-call argument naming a build directory; two supervisor labels in code; and the
  directory's name written as a plain word in a slice's spec. The sessions renamed the test's
  literals and the labels, and rewrote the spec's sentence so that it no longer named the directory;
  the second file says the session did not try the `path` form in the spec, and that in code no
  checked form fits a string that names a directory at run time. Proposals: in Rust literals, report
  a slug only in a literal holding several words, or never in a call's single argument, or let a
  path segment pass; or an inline opt-out; or a repair message that names the `path` form and an
  exemption.
- **b. Whether it still applies.** Yes. The repair of the finding is at line 666 of
  `path@check@src/check/references.rs` at v0.11.0 and line 687 on main, unchanged: "where the word
  is meant as an ordinary term, rename what it names so that its slug is not an ordinary word". Each
  unbound literal of a Rust file is read as prose, per `design@model@grammars-not-prefixes`. The
  message's "what it names" is the entry the word names, whose slug is renamed; the sessions renamed
  the code that used the word instead, which the message does not ask.
- **c. Whether it is already recorded.** In part. The literals in code are the cost that
  `issue@model@string-literals-in-code-may-not-need-reading-at-all` weighs, touches, respect: "The
  scan reads each unbound string literal of a Rust file as prose"; its closing condition is a design
  discussion that keeps or changes the rule. The other verdicts: `design@check@plain-word-lint`,
  `design@model@two-segment-ids` and `principle@plain-text-is-no-repair`, conflicts,
  check-reversal: each proposal narrows the lint, the id rule or the closed set of exceptions, so it
  is argued as a change of them; `rejected@check@plain-word-mention`, respect: "It is the first
  candidate where the owner rules a finding of the plain-word lint to be on a word that is neither a
  pointer nor a subject slug"; `design@check@checker-directories-are-compiled-in` and
  `rejected@check@exempt-directory-manifest-row`, respect: an exemption is no declared directory;
  `principle@finding-names-the-repair`, `principle@printed-paths-with-slashes` and
  `design@knowledge-architect@cause-text-by-fragment-unless-absence`, respect: they shape a reworded
  message; `issue@agent-skills@no-test-keeps-the-failure-tables-and-the-fragment-tests-in-step` and
  `issue@agent-skills@some-failure-table-fragments-miss-a-source-form-of-their-finding`, touches: a
  reworded finding must match the routing table's fragments; `goal@documentation-stays-consistent`
  and `goal@documentation-has-a-structure-and-a-model`, respect.
- **d. Its kind.** For the literals, a cost of a recorded rule: four literals and labels in code,
  from two files. For the spec's sentence, a checked form likely existed: a backticked `path`
  reference to the directory is a span, not a plain word, so the lint does not read it; that the
  directory resolved in that project's tree is an assumption, since the session did not try it and
  the tree is not read here. The message names no `path` form, so the rewrite is no lapse either;
  that point is the third rival of item f.
- **e. Its scope.** The checker, `model` and `check`. Each proposal reverses or narrows a recorded
  decision, per item c, so it goes through `skill@knowledge-architect-design`, in the discussion the
  model issue names.
- **f. A better fix.** The rivals: the file's narrowings of the lint for literals; the model issue's
  question, whether a literal is read at all; and a repair message naming the `path` form. The
  first two are one question, which the model issue holds with its measurement, and the instances
  here are evidence for it, a project that writes no citation in a literal paying for the rule. The
  third meets `principle@finding-names-the-repair`, which names a cause only where the repair
  differs by cause; a word that names a directory of the tree is such a cause, which that discussion
  can weigh beside the rest.
- **g. Its route.** An issue only: the instances added to the model issue, whose discussion needs a
  branch of its own.
- **h. The proposal.** Add the instances to
  `issue@model@string-literals-in-code-may-not-need-reading-at-all`, with the message's reading and
  the `path` form as points for its discussion, as the edits file of this subject writes.

Default: open an issue, the instances added to `issue@model@string-literals-in-code-may-not-need-reading-at-all`.
Outcome: decided by the session: open an issue, the instances added to `issue@model@string-literals-in-code-may-not-need-reading-at-all`. Ground: every proposal narrows `design@check@plain-word-lint`, `design@model@two-segment-ids` or `principle@plain-text-is-no-repair`, a change argued in a design discussion, and the open discussion on reading literals at all is where its instances weigh.

## tripwires-exit-1-on-empty: a listing with no row exits 1

Members: 2026-12-01-ventus-protocol-slice-2-klarch-workflow C2, 2026-12-04-ventus-backend-protocol-slice-4-klarch-workflow C1.

- **a. What it says.** In a project that installs the workflow, on knowledge-architect 0.11.0,
  `cargo klarch tripwires`, and in one file `cargo klarch issues <anchor>`, printed `(no entry)` and
  exited 1. The first file says no documentation states what a listing's exit code means, and a
  reviewer had to infer that 1 meant an empty listing; the second says that a session reading the
  code as the verdict, as the primer teaches for `check`, takes an empty list for a failure, and
  that `issues` exits 0. Both ask for exit 0 on an empty listing; the first offers documenting the
  code in the command's help as the rival.
- **b. Whether it still applies.** The behaviour stands, and it is documented, at v0.11.0 as on
  main. Measured on main: `cargo klarch tripwires mutate` prints its header and `(no entry)`, exit
  1; `cargo klarch issues cargo-reader`, with no row, prints `(no entry)`, exit 1;
  `cargo klarch issues worktree-pool`, which lists rows, exits 0. The second file's `issues`
  exiting 0 was therefore a listing with rows; the file does not say so, and this is inferred from
  the measurement. The test in `path@testing@tests/binary.rs` asserts it, with the
  comment "No row is a negative answer, and the header still says what was looked for." The code is
  documented in three places: `path@cli@README.md`, section "Exit codes", line 84 at v0.11.0 and 113
  on main, maps code 1 to "`issues` or `tripwires` with no row"; the installed issue-tracking skill,
  line 50 of `path@agent-skills@content/skills/issue-tracking/SKILL.md` at v0.11.0 and on main, in
  the section that lists both commands: "No row is exit 1."; and `principle@exit-code-ladder` gives
  1 to "the command ran, and reports a negative answer about its subject". The commands' `--help`
  does not state it.
- **c. Whether it is already recorded.** It is decided: `principle@exit-code-ladder`, respect,
  whose table the behaviour follows. The other verdicts, respect:
  `design@knowledge-architect@this-repository-s-consumer-interface`, every command of `klarch` being
  in the consumer interface; `design@knowledge-architect@printed-output-internal-unless-named`;
  `principle@no-future-breaking-cost-argument`;
  `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data` and
  `issue@knowledge-architect@command-output-is-not-declared-a-contract`, touches.
- **d. Its kind.** An observation: the documented behaviour of a recorded principle, which the
  sessions did not find. The second session's case, a script that chains on the code, is the case
  the principle serves: a run tells "the command could not run", 2, from "no row", 1.
- **e. Its scope.** The checker, `query` and `cli`. An exit 0 on no row would reverse the mapping
  `path@cli@README.md` documents under `principle@exit-code-ladder`.
- **f. A better fix.** The rivals: exit 0, which loses the negative answer a script reads without
  parsing the output, the principle's stated purpose for every command but the gates; and a line in
  each command's `--help`, which delivers the fact at the point a reader looks. The installed skill
  already states it beside the two commands, at the point a session using them reads, so a line in
  `--help` would be a third statement of a fact two texts hold.
- **g. Its route.** Nothing.
- **h. The proposal.** No change: the behaviour follows `principle@exit-code-ladder` and is
  documented in the installed issue-tracking skill and in `path@cli@README.md`.

Default: no change, an observation.
Outcome: decided by the session: no change, an observation. Ground: exit 1 on no row is the negative answer of `principle@exit-code-ladder`, documented at v0.11.0 in `path@cli@README.md` and in the installed issue-tracking skill's "No row is exit 1.", so the files report a documented behaviour the sessions did not read.

## fix-does-not-apply-named-repair: a finding that names its one replacement is applied by hand

Members: 2026-12-01-ventus-protocol-slice-2-klarch-workflow C3, 2026-12-01-ventus-protocol-slice-2-klarch-workflow S-task-by-hand, 2026-12-05-knowledge-architect-goal-case-answer-by-layer-klarch-workflow C1, 2026-12-06-knowledge-architect-review-rounds-milestone-klarch-workflow C1.

- **a. What it says.** Four items of three files report a repair a finding names with one
  candidate, applied by hand:
  - in a project that installs the workflow, on knowledge-architect 0.11.0, three planned
    references became `path` references once their files existed, which
    `skill@knowledge-architect-planning@spec-contents` puts in the creating commit; `check` reported
    each with its repair, and the session converted them by `sed`, which its standing answer on
    hand tasks names again. Proposal: `check --fix` rewrites
    a planned reference whose target exists to its `path` form;
  - here, at v0.11.0-187-gcde217a8, a first commit's message cited eleven entries without
    backticks, each reported by `commits` with "write it in backticks", applied by a regex over the
    message file and an amend, as "A new occurrence of"
    `issue@check@no-command-applies-the-repair-a-message-finding-names`, with no proposal beyond the
    entry's;
  - here, at v0.11.0-316-g69d42514, after a goal was removed and a head reversed, `check` and
    `commits` named each stale form's exact replacement, applied by hand at nine sites of the goal,
    three of the new head's slug, and two commit messages refused for a bare slug whose first parent
    held the entry. Proposal: a `--fix` that applies a finding's single named replacement.
- **b. Whether it still applies.** Yes. On main, `design@check@fix-scope` admits two kinds of fix,
  the generated files and the installed agent files: "Passing the test makes a repair admissible,
  not owed: each kind of repair `--fix` applies is a member added on purpose";
  `design@check@check-fix-flag` says "`commits` judges history and takes no `--fix`"; and the
  planning skill's sentence, line 321 of `path@agent-skills@content/skills/planning/SKILL.md` on
  main and 309 at v0.11.0, still gives the conversion to the creating commit.
- **c. Whether it is already recorded.** Yes.
  `issue@check@no-command-applies-the-repair-a-message-finding-names`, trigger-met,
  rule-before-work: its re-entry point is "the next design discussion that weighs adding a kind of
  fix to `design@check@fix-scope`, whose question includes this one, or earlier on the owner's
  word". An intake weighs the proposals and decides no kind of fix, so the discussion stays the
  entry's; the instances go to it. The verdicts that make each proposal a design change:
  `design@check@fix-scope`, `design@check@check-fix-flag`, `design@check@id-lints-write-no-fix`,
  `principle@safe-fix-definition` and
  `principle@a-tool-s-writes-lose-nothing-the-project-wrote`, conflicts, check-reversal: "A fix that
  makes a choice, or touches git or a hand-written file, would rewrite what a writer meant, so its
  repair stays the reader's"; `design@model@planned-path-form`, respect: the commit that creates the
  file converts the reference, "and whether the plan still holds is that session's report to make";
  `goal@tasks-a-tool-does-better-are-the-tool-s`, respect.
- **d. Its kind.** A missing tool, recorded, with three new instances: a respelling with one
  candidate, done by hand.
- **e. Its scope.** The checker, `check` and `cli`. A fix of a hand-written file or of a message
  reverses `design@check@id-lints-write-no-fix` and the sentence of `design@check@check-fix-flag`,
  per item c.
- **f. A better fix.** The rivals are those the entry already holds: `commits` writing the repaired
  message to a file for an amend; a `--fix` over a message file; a `--fix` over documents, which
  `principle@safe-fix-definition` refuses. The planned reference is a fourth member with a fact of
  its own for that discussion: `design@model@planned-path-form` leaves the conversion to the session
  that creates the file so that it reports whether the plan still holds, which a fix would skip.
- **g. Its route.** An issue only: the instances added to the entry, whose discussion needs a
  branch of its own.
- **h. The proposal.** Add the three instances to
  `issue@check@no-command-applies-the-repair-a-message-finding-names`, the planned reference with
  the fact of `design@model@planned-path-form`, as the edits file of this subject writes.

Default: open an issue, the instances added to `issue@check@no-command-applies-the-repair-a-message-finding-names`.
Outcome: decided by the session: open an issue, the instances added to `issue@check@no-command-applies-the-repair-a-message-finding-names`. Ground: each proposal adds a kind of fix that `design@check@fix-scope` and `principle@safe-fix-definition` refuse, a decision the entry's re-entry discussion holds, and an intake decides no kind of fix.

## fix-does-not-apply-named-repair-re-entry: the re-entry point of the issue on applying a message finding's repair

Members: 2026-12-01-ventus-protocol-slice-2-klarch-workflow C3, 2026-12-05-knowledge-architect-goal-case-answer-by-layer-klarch-workflow C1, 2026-12-06-knowledge-architect-review-rounds-milestone-klarch-workflow C1.

- **The entry.** `issue@check@no-command-applies-the-repair-a-message-finding-names`, kind
  `design`; the search gave it `trigger-met`, action `rule-before-work`, on the reason that the
  intake weighs proposals to add kinds of fix. Its re-entry point: "held at the next design
  discussion that weighs adding a kind of fix to `design@check@fix-scope`, whose question includes
  this one, or earlier on the owner's word".
- **Whether this file meets it.** No, in substance. The files propose kinds of fix, and the intake
  records them; it holds no design discussion and decides no kind of fix, since each proposal
  reverses `design@check@fix-scope`, `design@check@id-lints-write-no-fix` or the sentence of
  `design@check@check-fix-flag`, per the section above. The verdict's `trigger-met` is refuted: a
  proposal received is not a discussion that weighs it.
- **The response.** None beyond the instances the section above adds. The re-entry point stands as
  written.

Default: no change: the re-entry point of `issue@check@no-command-applies-the-repair-a-message-finding-names` is not met, and stands.
Outcome: decided by the session: no change, the re-entry point not met. Ground: the re-entry point names a design discussion that weighs adding a kind of fix, and an intake holds none; the instances are recorded in the entry by the section above.

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-file-changed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## project-skill-missed-answers: the answers on a project skill's addition missed

Members in this file: S-project-skill-missed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## references-without-backticks-answers: the answers on a reference written without backticks

Members in this file: S-unbackticked-reference. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## code-rules-too-strict-answers: the answers on a rule about code, tests or splits too strict

Members in this file: S-rule-too-strict. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-unfinished-answers: the answers on an agent that came back unfinished

Members in this file: S-agent-unfinished. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusion. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## tools-set-up-answers: the generic part of each tool or procedure the sessions set up

Members in this file: S-tool-set-up. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## milestone-document-too-large: a milestone document read whole at every slice

Members in this file: S-agent-could-carry. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-announced-costs-slice-klarch-workflow.

## proposal-net-counts: each file's net count of instructions its proposals add

Members in this file: net. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-modes-slice-klarch-workflow.

## design-record-auditor-owner-outcomes: a planning drafter proposes the audit's owner outcomes

Members in this file: W2. The cluster is analysed in the analysis of 2026-11-30-knowledge-architect-retrospective-slips-klarch-workflow.
