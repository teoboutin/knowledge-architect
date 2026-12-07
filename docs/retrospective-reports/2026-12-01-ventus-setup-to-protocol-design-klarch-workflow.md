# 2026-12-01-ventus-setup-to-protocol-design-klarch-workflow

- **Received file**: 2026-12-01-ventus-setup-to-protocol-design-klarch-workflow.md, the workflow file of a retrospective of a project that installs the workflow.
- **Version used**: "knowledge-architect pinned at `=0.10.0` (checker-version 0.10.0 in the manifest) throughout.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@goal-standard-rules`: constrains, respect.
  - `design@agent-skills@goal-one-meaning-any-breadth`: constrains, respect.
  - `goal@only-needed-instructions`: constrains, respect.
  - `design@agent-skills@shared-text-fragment`: constrains, respect.
  - `goal@design-is-recorded-with-its-arguments`: constrains, respect.
  - `goal@agents-get-a-complete-workflow`: constrains, respect.
  - `design@agent-skills@confirmed-finding-never-left-to-judgement` (seed): constrains, respect.
  - `rejected@agent-skills@two-readings-left-to-judgement`: constrains, respect.
  - `design@agent-skills@goal-reviewer-agent`: constrains, respect.
  - `design@agent-skills@goal-review-stops-on-old-wording` (seed): constrains, respect.
  - `design@agent-skills@whole-set-rounds`: constrains, respect.
  - `rejected@agent-skills@goal-review-stop-over-all-wording`: constrains, respect.
  - `design@agent-skills@no-two-installed-instructions-contradict`: constrains, respect.
  - `design@agent-skills@design-hands-off-to-planning`: constrains, respect.
  - `design@agent-skills@ledger-from-transcript`: constrains, respect.
  - `design@agent-skills@transcript-of-a-design-discussion-alone`: constrains, respect.
  - `design@agent-skills@transcript-ends-at-the-last-checkpoint`: constrains, respect.
  - `goal@design-with-agents-as-counterparts`: constrains, respect.
  - `principle@discussion-in-one-session`: constrains, respect.
  - `design@agent-skills@plan-records-the-exchange`: constrains, respect.
  - `design@agent-skills@capabilities-not-structure`: constrains, respect.
  - `issue@agent-skills@no-head-argues-where-the-rule-against-unneeded-structure-applies`: touches, none.
  - `goal@generic-tools-and-procedures-are-shipped`: constrains, respect.
  - `design@agent-skills@knowledge-table-home` (seed): constrains, respect.
  - `design@agent-skills@tool-report-moment` (seed): constrains, respect.
  - `issue@agent-skills@no-installed-procedure-runs-a-survey-of-prior-art` (pull-in): touches, respect.
  - `goal@every-target-project-can-adopt-it`: constrains, respect.

## goal-generic-words-as-design-terms: a design session took a goal's generic word as a design term

Members: 2026-12-01-ventus-setup-to-protocol-design-klarch-workflow W1.

- **a. What it says.** In a project that adopted the workflow, on knowledge-architect 0.10.0, a
  design session took the goals' generic word for what a study produces as its protocol vocabulary,
  and lost the precise term the earlier tool the project replaces had settled for the subset a
  project declares for checking. The owner found it after the milestone was assembled and reviewed
  by seven reviewers; the file attributes to the owner the diagnosis that the terminology "got lost
  when writing the goals ... Probably happened because goal standard asks to use generic terms and
  avoid refering to design decisions." The repair cost a vocabulary commit, a goal-setting batch of
  six rewordings, three review rounds and two merge-mode passes. It blames rule 2 of
  `skill@knowledge-architect-goal-setting@goal-or-not`, a goal "names no part whose existence comes
  from a design choice", and `skill@knowledge-architect-design@discussion-loop` step 1, which reads
  the goals home first with no warning that its words are generic on purpose. Proposal: one sentence
  in step 1, that the goals' words are generic by their standard, so the design names its own terms
  from the domain and from any system it replaces, and does not adopt a goal's word as a design term
  without checking it against them. Adds 1 instruction.
- **b. Whether it still applies.** The texts stand. Rule 2 is at lines 47 and 48 of
  `path@agent-skills@fragments/goal-standard.md` at v0.10.0 and lines 48 and 49 on main: "it names no part
  whose existence comes from a design choice, a Component included". Step 1 of the loop, line 481 of
  `path@agent-skills@content/skills/design/SKILL.md` at v0.10.0 and line 567 on main, reads the
  goals home among the project's homes and holds no sentence on the words of the goals. Rule 3, line
  61 on main, already says: "Every term has one meaning in the project; a word the project already
  uses in another sense is defined or replaced."
- **c. Whether it is already recorded.** No issue records it. The verdicts, respect:
  `design@agent-skills@goal-standard-rules`, a rewording of rule 2 lands in the fragment;
  `design@agent-skills@goal-one-meaning-any-breadth`, the sentence must keep rule 3, one meaning per
  term; `goal@only-needed-instructions`, "it is not a text that gains an instruction for each edge
  case or lapse found".
- **d. Its kind.** The proposal is an instruction about how an agent behaves, on one occasion from
  real use. The same file reports, under the primer's rules acted on as if absent, that the session
  grounded the design in a partial reading of the earlier tool, against
  `primer@verify-before-relying` ("A transfer from another project names the property it depends on,
  and checks that the property holds here"), and that a comparison agent that read the earlier tool
  whole found three concepts a goal needs that the design lacked. So two causes stand for the lost
  term: the goals' generic word taken as a design term, and a lapse of the rule on a transfer,
  which, followed, reads the earlier tool's term. The record cannot tell them apart.
- **e. Its scope.** The installed text, the design skill's loop. It serves
  `goal@design-is-recorded-with-its-arguments` and strains no goal.
- **f. A better fix.** The rivals: the file's sentence in step 1, at the moment the loss happens; a
  note in goal-setting, which the file defeats since it fires in a goal session; and no change, the
  rule on a transfer and rule 3 covering the case, the loss read as a lapse. The fact that decides
  is whether the session would have kept the term with the sentence and without the lapse, which the
  admission standard asks of a behaviour instruction as "the owner naming what the session would
  have lacked without it". The owner's attributed diagnosis names a probable cause, hedged, and not
  what the session would have lacked; that fact is the owner's.
- **g. Its route.** A text edit of the installed text, as `path@agent-skills@CLAUDE.md`, section
  "Editing an installed skill or agent", says, if the owner names the lack; nothing otherwise.
- **h. The proposal.** Ask the owner whether the design session would have lacked the sentence, the
  partial reading of the earlier tool aside. If yes, handle now: the file's sentence in step 1 of
  the loop, 1 instruction added. If no, no change: a lapse of the rule on a transfer. Default: no
  change.

Default: no change, the lost term read as a lapse of the rule on a transfer of `primer@verify-before-relying`, which the same file reports.
Outcome: for the owner (a fact only the owner holds: whether the session would have lacked the proposed sentence): no change, the lost term read as a lapse of the rule on a transfer of `primer@verify-before-relying`, which the same file reports. The owner: "Agreed on the others."

## owning-component-not-yet-existing: no owning Component question fits a decision about a Component not yet created

Members: 2026-12-01-ventus-setup-to-protocol-design-klarch-workflow W2.

- **a. What it says.** In a project that adopted the workflow, on knowledge-architect 0.10.0, two
  readings of a goal were decided for a part of the project no Component held yet; they fitted none
  of the four questions of `skill@knowledge-architect-decision-recording@owning-component`, whose
  fallback is "If none of these fits, **ask the owner before writing it anywhere.**" A dispatched
  agent wrote them in the root's design home "by analogy", and the session confirmed it without
  asking. The same gap met the decisions of a milestone whose behaviour no slice builds, which the
  milestone sends to the root at its last landing. Proposal: a fifth case, a decision about how a
  Component that does not exist yet will work goes to the root's design home and moves when that
  Component is created, as a relocation; it argues that asking the owner gives the same answer each
  time. Adds 1 instruction.
- **b. Whether it still applies.** The fallback stands: line 30 of
  `path@agent-skills@fragments/owning-component.md` at v0.10.0 and line 38 on main, unchanged in
  words. The four questions changed between the two versions and none names a Component not yet
  created. The case the file reports is covered elsewhere, in the primer, line 98 of
  `path@agent-skills@content/PRIMER.md` on main: "Design that is decided and not built is in a plan
  document until it lands", and a design home holds "the decisions that no work implements and that
  are not part of any spec, recorded when made". A decision about how a future Component will work,
  decided in a discussion that converged on a milestone, is decided and not built: it lives in the
  plan document, and the harvest that lands the Component's work places it by point 4, once the
  Component exists. The decisions no slice builds are part of the milestone, so not the primer's
  second clause, which names decisions "not part of any spec"; the milestone carries them until its
  last landing, and where they go then is placed by the four points, or by the fallback where none
  fits. So the fallback is met only where no point fits at the moment of writing into a design home,
  and the file reports it met once, for the two readings, where the session did not ask.
- **c. Whether it is already recorded.** No issue records it. The verdicts, respect:
  `design@agent-skills@shared-text-fragment`, `goal@design-is-recorded-with-its-arguments` and
  `goal@agents-get-a-complete-workflow`.
- **d. Its kind.** A lapse: the fallback exists, is clear, and was not followed, since the session
  confirmed an agent's placement by analogy instead of asking; and for the readings decided in a
  converging discussion, the primer's rule on decided and unbuilt design applies before the
  fallback is reached.
- **e. Its scope.** The installed text, the fragment hosted by the decision-recording skill.
- **f. A better fix.** The rival is the file's fifth case. It would put unbuilt design in a design
  home, against the primer's rule that a design home is built intent, and add a relocation step at
  each creation. The file's argument, that the owner's answer is the same each time, rests on one
  occasion in which the owner was not asked, so no answer was measured. A lapse is not repaired by
  adding text, per `skill@knowledge-architect-retrospective-intake@admission-rules`.
- **g. Its route.** Nothing.
- **h. The proposal.** No change: a lapse of the fallback, and a case the primer's rule on decided
  and unbuilt design already places.

Default: no change, a lapse.
Outcome: decided by the session: no change, a lapse. Ground: a decision about a Component not yet created, decided in a discussion that plans it, is decided and not built and lives in its plan document until the harvest places it, per `primer@intent-and-claims`; the remaining case meets the fallback of `skill@knowledge-architect-decision-recording@owning-component`, which the session did not follow, and a lapse adds no text.

## goal-review-stop-rule: whether a stopping goal-review round's findings on new wording are shown repaired

Members: 2026-12-01-ventus-setup-to-protocol-design-klarch-workflow W3.

- **a. What it says.** In a project that adopted the workflow, on knowledge-architect 0.10.0, round
  3 of a goal review in draft mode reported three `blocks` findings, all on new wording. The session
  stopped, and showed the owner its own repairs of those findings as proposals, which the owner
  ruled. A later dispatched agent read the same rule as "no stop applied" and recorded a process
  gap. The file blames step 4 of `skill@knowledge-architect-goal-setting@drawing-out-intent`: "Stop
  when a round, from the second on, reports no `blocks` finding on old wording ... The findings of
  the round that stops go to the owner beside the goals, unrepaired", and asks that it say whether
  such findings may be shown with the session's proposed repair beside them. A rewording; adds no
  instruction.
- **b. Whether it still applies.** The text is unchanged: lines 104 to 109 of
  `path@agent-skills@content/skills/goal-setting/SKILL.md` at v0.10.0, lines 114 to 119 on main:
  "**Stop when a round, from the second on, reports no `blocks` finding on old wording, whatever its
  route, or when the owner says so.** ... The findings of the round that stops go to the owner
  beside the goals, unrepaired." It reads one way on both points the file raises. The stop counts
  findings on old wording alone, so round 3, whose `blocks` findings were all on new wording, stops;
  the later agent's "no stop applied" is ruled out by the words "on old wording". "Unrepaired" says
  that the goals the owner sees are the version the stopping round read, which the session kept: its
  repairs were shown as proposals, not applied. A proposal shown beside an unrepaired finding
  repairs nothing, so no reading of the sentence refuses it, and none requires it.
- **c. Whether it is already recorded.** It is decided:
  `design@agent-skills@goal-review-stops-on-old-wording`, respect: "The findings of the round that
  stops go to the owner beside the goals, unrepaired"; `design@agent-skills@whole-set-rounds`,
  respect: "the round that meets the stop writes no repair, and its findings go to the owner beside"
  the goals; `rejected@agent-skills@goal-review-stop-over-all-wording`, respect, the stop over all
  wording that the later agent's reading would bring back. The other verdicts, respect:
  `design@agent-skills@confirmed-finding-never-left-to-judgement`,
  `rejected@agent-skills@two-readings-left-to-judgement`, `design@agent-skills@goal-reviewer-agent`
  and `design@agent-skills@no-two-installed-instructions-contradict`.
- **d. Its kind.** A lapse of the later agent, which read the stop over all wording against the
  words "on old wording"; no defect of the text. The session's own act was within the text. The
  two-readings rule of `design@agent-skills@confirmed-finding-never-left-to-judgement` is not met:
  a reading that confirms two readings of the instruction is what it needs, and here the
  instruction, show the goals unrepaired, reads one way; whether a proposal is shown beside is a
  matter the text leaves to judgement, per `primer@room-to-judge`, not a second reading of it.
- **e. Its scope.** The installed goal-setting skill.
- **f. A better fix.** The rival is the file's rewording, a clause allowing a proposed repair
  beside a stopping round's findings. It would state a permission no act needs, since nothing
  refuses the act; and the later agent misread the stop condition, which the clause does not touch.
- **g. Its route.** Nothing.
- **h. The proposal.** No change: the stop and "unrepaired" each read one way, the session acted
  within them, and the later agent's reading contradicts the words "on old wording".

Default: no change, a lapse of the later agent.
Outcome: decided by the session: no change, a lapse. Ground: step 4 counts `blocks` findings on old wording alone and shows the stopping round's findings with the goals unrepaired, per `design@agent-skills@goal-review-stops-on-old-wording`; the session's proposals beside them repaired nothing, and the later agent's "no stop applied" reads a stop over all wording, which `rejected@agent-skills@goal-review-stop-over-all-wording` records as refused.

## rounds-after-assembly: rounds of a discussion after a plan's assembly reach it from pasted words

Members: 2026-12-01-ventus-setup-to-protocol-design-klarch-workflow W4.

- **a. What it says.** In a project that adopted the workflow, on knowledge-architect 0.10.0,
  thirteen rounds of the owner came after a milestone's assembly, several reopening and closing
  threads. A dispatched agent recorded each from the owner's words, which the session pasted into
  its brief, and from the session's answers "as reported", with no new extraction, and the plan
  document's status section says those rounds are "not from the transcript". The file blames
  `skill@knowledge-architect-planning@when-planning-starts` and the assembly of
  `skill@knowledge-architect-planning@spec-contents`, which say how a plan is assembled and how a
  slice's audit amends it, not how later rounds of the same discussion reach it. Proposal: rounds of
  the same discussion after the assembly are recorded from a new extraction of the transcript, at
  the commit that records them. Adds 1 instruction.
- **b. Whether it still applies.** No: repaired before v0.11.0, after v0.10.0. At v0.10.0,
  `path@agent-skills@content/skills/planning/SKILL.md` held no rule for rounds after the assembly.
  The commit 419b4310, "[review] The committed transcript's end point reads one way, its number is
  taken at its commit, and the record says what the narrower span leaves unchecked"
  (v0.10.0-197-g419b4310), wrote the end point of the committed transcript, on main at line 394:
  "the checkpoint that follows the reopening, the same discussion's file then extracted again", for
  "where a plan review reopens a thread before the branch merges". The commit b5534a77,
  "[agent-skills] A design discussion's committed transcript ends at the owner's word on its last
  convergence checkpoint, one file per discussion, and is pushed with no word of the owner"
  (v0.10.0-193-gb5534a77), wrote the case of a later ruling, on main at line 405: "A ruling given
  after the last checkpoint is in no transcript, so its attribution in the items is its whole
  record." On main, the assembly, line 331, says "It is assembled from the transcript, not from
  memory", and an item cites an owner's message "by the committed transcript and the line number",
  while "A message no committed transcript holds, such as a ruling given after the last checkpoint,
  is cited by the subject of the commit that records it." Both commits are on main and in v0.11.0.
  So a round that reopens a thread is extracted again, and a ruling after the last checkpoint is
  recorded by its attribution, the two cases the file met.
- **c. Whether it is already recorded.** It is decided, in the heads the verdicts name, respect:
  `design@agent-skills@transcript-ends-at-the-last-checkpoint`,
  `design@agent-skills@transcript-of-a-design-discussion-alone`,
  `design@agent-skills@ledger-from-transcript`, `design@agent-skills@design-hands-off-to-planning`,
  `principle@discussion-in-one-session` and `goal@design-with-agents-as-counterparts`.
- **h. The proposal.** No change: already repaired by 419b4310 and b5534a77, both before v0.11.0.

Default: no change, already repaired.
Outcome: decided by the session: no change, already repaired by 419b4310 and b5534a77. Ground: since v0.11.0 the planning skill extracts the same discussion's file again at the checkpoint after a reopening and records a ruling after the last checkpoint by its attribution, per `design@agent-skills@transcript-ends-at-the-last-checkpoint`, the two cases the file met on v0.10.0.

## argument-items-per-argument: one argument item per argument in a long discussion

Members: 2026-12-01-ventus-setup-to-protocol-design-klarch-workflow W5.

- **a. What it says.** In a project that adopted the workflow, on knowledge-architect 0.10.0, a
  long discussion produced 142 argument items in a plan document of about 2,900 lines. Every
  reviewer of every batch read or skimmed them, and several repairs kept the arguments section in
  step with the threads; the transcript reviewer, whom the rule serves, found every argument it
  checked, and no finding rested on an argument item that a thread's own record did not carry. The
  file blames the Arguments row of `skill@knowledge-architect-planning@spec-contents`, "one item per
  argument of the discussion ... and its key words verbatim", and leaves to the maintainers whether
  arguments can live inside the threads they move; no proposal from one occasion.
- **b. Whether it still applies.** In part. The row stands on main, at line 230 of
  `path@agent-skills@content/skills/planning/SKILL.md` (line 178 at v0.10.0), now "in
  `deliberation.md`: one item per argument of the discussion". The commit a48434f2, "[agent-skills,
  query] A plan document holds what its work needs: no history, no round table, verdict outcomes as
  arguments, each slice's rows in its spec, and landed design deleted when the slice is harvested",
  on main, moved the threads and the arguments out of the `README.md` that the searches and the
  design audit read, line 157: "the document the searches read: every section of
  `skill@knowledge-architect-planning@spec-contents` but Threads and Arguments". So the reading cost
  the file names no longer falls on every reader of the plan; the writing cost of one item per
  argument stands.
- **c. Whether it is already recorded.** It is decided:
  `design@agent-skills@plan-records-the-exchange`, respect: "each thread is in the document that
  carries it, with every argument that thread uses", whose body names the cost, "a longer plan
  document to write and to read". The other verdicts:
  `design@agent-skills@capabilities-not-structure` and `goal@only-needed-instructions`, respect;
  `issue@agent-skills@no-head-argues-where-the-rule-against-unneeded-structure-applies`, touches,
  with no action.
- **d. Its kind.** An observation: a cost the head names, met once, with no failure.
- **h. The proposal.** No change: the head records the cost against the record it buys, the file
  makes no proposal from one occasion, and a48434f2 took the arguments out of the file every search
  and audit reads.

Default: no change, an observation.
Outcome: decided by the session: no change, an observation. Ground: `design@agent-skills@plan-records-the-exchange` names the cost of a longer plan document and argues the record it buys; one occasion with no failure, and no proposal, reopens nothing, per `design@agent-skills@one-session-cost-weighed-before-removal`; and a48434f2 moved the arguments into `deliberation.md`, out of the file the searches read.

## prose-rewrap-by-script: edited prose rewrapped to the line width by scratch scripts

Members: 2026-12-01-ventus-setup-to-protocol-design-klarch-workflow S-task-by-hand, 2026-12-06-knowledge-architect-review-rounds-milestone-klarch-workflow S-hand-tasks.

- **a. What it says.** Two standing answers on tasks carried by hand: in a project that adopted
  the workflow, "reflowing paragraphs to the documents' width after edits, by small scripts, several
  times"; here, at v0.11.0-316-g69d42514, "a rewrap of edited prose to the line width, by a scratch
  script, which merged list items twice; repaired before each commit". No text is blamed and no fix
  proposed.
- **b. Whether it still applies.** No installed text and no check sets a width for prose. A search
  of `path@agent-skills@content/` and of the root `CLAUDE.md` for "columns" or "line width" finds no
  rule; the two occurrences of "wrapped prose", in the primer and in the intake skill, tell a
  search to match across a line break. The width is each project's own style, and no gate of the
  workflow reads it.
- **c. Whether it is already recorded.** No entry records it; the record search gave no verdict on
  this subject. `cargo klarch issues wrap` lists three entries whose text matches "wrap", none on
  rewrapping prose.
- **d. Its kind.** Out of scope: the task follows from a style the workflow does not set, and the
  scripts were the sessions' tools; the merged list items were caught before each commit.
- **h. The proposal.** No change, out of scope.

Default: no change, out of scope.
Outcome: decided by the session: no change, out of scope. Ground: no installed instruction and no check of knowledge-architect asks prose to be wrapped to a width, so the rewrap is a task of each project's own style, not one the workflow asks, which the standing question on hand tasks covers.

## prior-art-survey-home: an adopting project set up a home for prior art and three procedures of design work

Members: 2026-12-01-ventus-setup-to-protocol-design-klarch-workflow S-tool-set-up.

- **a. What it says.** The standing answer on tools or procedures set up, from a project that
  adopted the workflow on knowledge-architect 0.10.0, names four:
  - **a home for prior art**: one file per external project a survey read, with its sources, what
    was not read, and the survey's implications labelled as the survey's, rewritten when a later
    survey reads the project again; generic to any project that runs prior-art surveys at design
    time; the version used has no row of the knowledge table for it, so the project added one;
  - **leads from design work**: what a design's investigations surface that bears on later work is
    written, with its source, as a lead in each later item's issue at the end of that design work;
    generic; partly shipped, since the version ships the leads of a `todo` issue and the harvest of
    a plan document, but no rule that a design's investigations feed other items' leads;
  - **a comparison with the earlier system**: one agent that lists every concept crossing the
    boundary of the system the new design replaces and says where the design places each; it found
    three gaps a goal required; generic to any project rewritten from an earlier one; not shipped;
  - **grounding in the earlier system's current source**: particular to that project.
- **b. Whether it still applies.** Yes. The knowledge table of the primer, in
  `path@agent-skills@content/PRIMER.md` on main, holds no row for the findings of a survey of prior
  art; this repository's root `CLAUDE.md` holds its own row for a finding read outside the project,
  `docs/grounding/<subject>.md` in the Component a decision belongs to, which no installed text
  ships. The design skill proposes a survey and gives no procedure for one, as item c's issue says.
- **c. Whether it is already recorded.** In part.
  `issue@agent-skills@no-installed-procedure-runs-a-survey-of-prior-art`, touches, respect: kind
  `todo`, a procedure the owner took in at an earlier intake, "A procedure designed under
  `skill@knowledge-architect-design`, on the owner's plans, and shipped in the installed text"; the
  home for its results is part of that procedure. The other verdicts:
  `goal@generic-tools-and-procedures-are-shipped`, constrains, respect, with the question for the
  owner whether the generic part of each tool is taken in: "A part is taken in by that owner's
  choice, and not because it is generic"; `design@agent-skills@tool-report-moment`, respect: "the
  choice is the owner's, per `goal@the-owner-decides`, so the session reports and does not filter";
  `design@agent-skills@knowledge-table-home`, respect: a project row refines a primer row and never
  contradicts it; `goal@every-target-project-can-adopt-it`, respect.
- **d. Its kind.** An observation, a report of tools set up, whose generic parts reach the owner.
- **e. Its scope.** The installed text: the primer's knowledge table and the design skill. The
  choice to take a generic part in is reserved to the owner by
  `goal@generic-tools-and-procedures-are-shipped`.
- **f. A better fix.** The home for prior art belongs to the survey procedure the owner already
  took in, so it is a lead of that entry, not a choice of its own. The comparison with the earlier
  system is a survey of one prior system read whole, and could join the same entry as a lead, or
  stay apart as a tool of its own; the leads from design work is a separate procedure. Whether each
  of these two is taken in is the owner's choice; the particular part stays in that project.
- **g. Its route.** An issue only: leads added to the survey entry, for what the owner takes in.
- **h. The proposal.** Put to the owner whether the comparison with the earlier system and the
  leads from design work are taken in. The default: the home for prior art and the comparison added
  as leads of `issue@agent-skills@no-installed-procedure-runs-a-survey-of-prior-art`, as the edits
  file of this subject writes, and the leads from design work not taken in.

Default: open an issue, the home for prior art and the comparison with an earlier system added as leads of `issue@agent-skills@no-installed-procedure-runs-a-survey-of-prior-art`, the leads from design work not taken in.
Outcome: for the owner (whether the owner takes in each generic part, which `goal@generic-tools-and-procedures-are-shipped` reserves to the owner): open an issue, the home for prior art and the comparison with an earlier system added as leads of `issue@agent-skills@no-installed-procedure-runs-a-survey-of-prior-art`, the leads from design work not taken in. The owner: "Agreed on the others."

## reword-has-no-command: rewording an older commit's message is carried by a hand-written script

Members in this file: C4. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice.

## reports-invisible-to-transcript-axis: reports that reach the session through a dispatcher or a workflow's journal are absent from its transcript

Members in this file: C2. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-file-changed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-primer-rule-absent. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## project-skill-missed-answers: the answers on a project skill's addition missed

Members in this file: S-project-skill-missed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## references-without-backticks-answers: the answers on a reference written without backticks

Members in this file: S-unbackticked-reference. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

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

## transcript-unrecognised-record-types: the transcript reader names harness types it does not class

Members in this file: C1. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-announced-costs-slice-klarch-workflow.

## proposal-net-counts: each file's net count of instructions its proposals add

Members in this file: net. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-modes-slice-klarch-workflow.

## commit-message-check-before-commit: a commit message is judged only after its commit exists

Members in this file: C3. The cluster is analysed in the analysis of 2026-11-27-knowledge-architect-cargo-reader-slice-klarch-workflow.

## searcher-misgrades-bearing-entry: a searcher graded an entry by its subject, not by what the work did to it

Members in this file: S-missed-entry. The cluster is analysed in the analysis of 2026-11-30-knowledge-architect-retrospective-slips-klarch-workflow.
