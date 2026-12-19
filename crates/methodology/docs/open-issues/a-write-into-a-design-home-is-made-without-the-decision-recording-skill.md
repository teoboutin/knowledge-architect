---
kind: design
---
# A session editing decisions during another activity may miss recording guidance

## Summary

Session guidance covers all writes. Bounded work, harvest and review repair also
call for recording guidance at the act, under `design@methodology@one-home-for-head-rules`.
The first case below concerns several missed loads. In the second and third,
a ruling or the end of a discussion can still lead straight to a write after
the session instruction has left context. Check these occasions and moves
between homes when revisiting delivery. A test of the delivered words cannot
establish whether a session follows them.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

primer “installed-skills” has a session load skill “knowledge-architect-decision-recording” before
writing into a design home. Three sessions, in two projects, wrote heads without loading it, two of
them heads that reached the main branch unflagged by any review. The primer is read at the
session's start; the write comes later, inside another task. Where to deliver the load at the
moment of the write is a design question.

## Details

### What

The instruction, unchanged from before `v0.11.0` to `v0.11.0-412`:
file “content/PRIMER.md”, "skill “knowledge-architect-decision-recording”: before
writing into a design home; a design decision has been made or reversed." Its decision is
decision “design-home-write-loads-recording”, which names further deliveries, built after
the three instances below began: the review skill's outcome step,
skill “knowledge-architect-review / what-review-leaves”, loads the skill before an item on a design
home is given its outcome; the task list of skill “knowledge-architect-bounded-work / task-list”
loads it at its first group, before the record and the design entries of bounded work are written;
the plan-execution skill's harvest loads it before it writes into a design home. The primer's line
now reads "before writing into a design home, the principles home or a `rejected` home", with no
load when a decision is made. Those deliveries reach a review repair, the end of a bounded discussion and a harvest,
and no other moment of a write: a head moved between homes, a ruling recorded.

Instances, from received workflow files:

- 2026-12-05-knowledge-architect-component-cut-grounds-klarch-workflow, its answer on a project
  skill missed, a session built from this repository's source at `v0.11.0-100`: the session did
  not load the decision-recording skill before writing into a design home, the
  agent-configuration skill before editing installed text, nor the issue-tracking skill before
  opening issues; several slips its reviews caught are what those skills state.
- 2026-12-05-ventus-backend-protocol-slice-5-klarch-workflow, W2, an adopting project pinning
  0.11.0: after a discussion with the owner, the main session wrote a new head and its commit
  itself; its five skill loads were planning, development, issue-tracking, review and
  retrospective, neither decision-recording nor design. No record search and no premortem ran.
  The decision-record and transcript reviewers judged the head's content and did not report the
  skipped procedure. The head reached the main branch.
- 2026-12-06-knowledge-architect-history-slice-1-klarch-workflow, W1, at `v0.11.0-182`: the
  session invoked seven skills and never the decision-recording skill, and wrote into a design home
  three times and into the principles home once; the repair and harvest agents it briefed each
  read the skill. The last write, a head recording a ruling of the owner, merged with no review
  axis reading it. One of the four writes, the arguments of two heads repaired after a
  decision-record re-review, is a moment the review skill's outcome step now reaches.

Suspected mechanism, in one sentence: a load named at the session's start is not recalled at a
write made inside a task that is not recording, such as a discussion's end, a repair or a harvest.

The same mechanism for a Rust edit made inside another task is
`issue@agent-config@a-rust-edit-inside-another-task-is-made-without-the-development-skills`,
which names this one for its discussion; one delivery may serve both.

The rivals, none ranked by the record:

- the transcript reviewer checks, for each head a branch creates or contradicts, that the
  transcript shows skill “knowledge-architect-design” and the decision-recording skill loaded
  before the head's text was written, the ventus file's proposal, which names the design skill
  alone, widened here to the decision-recording skill (adds 1): it catches the miss
  before the merge and changes the two checks decision “transcript-reviewer-agent”
  fixes;
- a delivery at the write: a sentence where the other tasks that write heads are delivered, beside
  the review skill's outcome step that already holds one, which widens
  decision “new-or-reshaped-head-needs-design”; built at two moments, the plan-execution
  skill's harvest and the task list of skill “knowledge-architect-bounded-work”, which now load the
  decision-recording skill,
  and still open at the other writes, such as a head moved between homes or a ruling recorded;
- no change, the review catching the content; the second and third instances defeat it, a head
  merged unflagged in each.

rejection “head-rules-whole-in-primer” excludes putting the head rules whole in the
primer.

The three instances above wrote heads while the primer hosted the entry tests and the rules on a
head's ground, so a copy of those rules in the primer does not prevent the miss.

Re-entry point: a change to the transcript review checks, session routing or
delivery of recording guidance, or the design discussion of the agent-config entry above.
A further instance is added here, as evidence, and reopens nothing by itself.

### Why it matters

A head written without the skill's tests can record a decision with no rival weighed, against
`goal@preserve-project-knowledge`, and settle a question that is the owner's without
its reaching the owner, against `goal@owner-direction-and-authority`, as
decision “design-home-write-loads-recording” argues. Two such heads reached the main
branch.

### What would close it

A decision and delivered prompt covering the remaining writes inside another task,
a check that finds the miss before merge, or a reasoned ruling that neither merits its cost.
