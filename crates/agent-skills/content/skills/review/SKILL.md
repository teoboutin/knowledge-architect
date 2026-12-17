---
name: knowledge-architect-review
description: MUST use before merging anything to the main branch, and whenever an activity's own skill says a unit of its work is ready for review — how to send independent subagent reviewers at it, how to write a brief that cannot mislead them, and where their findings land. The axes to send are every axis of its table whose condition holds, and those the skill of each activity whose work it reviews adds.
---

# Dispatching a review

Scope: sending independent reviewers at work you produced, whatever kind of work it is. One
sub-activity, required as a prerequisite by every activity that produces something reviewable.

**When to dispatch is the activity's**, because the moment differs and so does the vocabulary that
names it: `skill@knowledge-architect-development` says when a piece of code is ready,
`skill@knowledge-architect-planning` says when a plan document is,
`skill@knowledge-architect-plan-execution` when the work of a slice or a spec is, and
`skill@knowledge-architect-agent-configuration` says when a configuration change is. Read your
activity's skill for its moment. The one moment that belongs to no activity is **before merging
anything to the main branch**: `skill@knowledge-architect-review@review-axes` says what that
review owes.

Not covered here: **being** any of the reviewers (the record reviewers
`agent@knowledge-architect-routing-reviewer`, `agent@knowledge-architect-decision-record-reviewer`
and `agent@knowledge-architect-standing-state-reviewer`; the plan-document reviewers
`agent@knowledge-architect-cold-implementer-reviewer`,
`agent@knowledge-architect-code-claims-reviewer`, which also reads a branch's statements about
code, and `agent@knowledge-architect-design-conformance-reviewer`, which also reads a commit message carrying
the generated lines of a grounding's record search; and
`agent@knowledge-architect-transcript-reviewer`; and the code reviewers
`agent@knowledge-architect-code-shape-reviewer`, `agent@knowledge-architect-adversarial-reviewer` and
`agent@knowledge-architect-spec-first-reviewer`), **recording**
what a review changes (`skill@knowledge-architect-decision-recording`,
`skill@knowledge-architect-issue-tracking`), and **auditing** one aspect of the whole project
rather than a diff (`skill@knowledge-architect-project-audit`).

## The axes {{slug:review-axes}}

| axis | what it does | applicable when |
| --- | --- | --- |
| spec conformity | does the work implement what was decided, item by item. If deviations happened during implementation, are they justified? | a spec or a milestone slice's spec was written before the work |
| self-consistency | does the result contradict itself. Two instructions a reader cannot both obey, a pointer into content that is not there, a statement no longer true | nearly all the time |
| fidelity of relocation | where content moved, was anything lost? A reason dropped, a number changed, an argument compressed to an assertion | content was relocated, or forked from another source |
| routing of knowledge | `agent@knowledge-architect-routing-reviewer` | a durable statement was added or moved |
| agent-facing text | `agent@knowledge-architect-agent-text-reviewer` | the diff adds to or changes agent-facing text, installed or the project's own; or the work edited the machine-local instruction file, whose copy from before the edit the brief names beside the file |
| goals | `agent@knowledge-architect-goal-reviewer`, in its merge mode | the diff adds, rewords or removes a goal |
| decision recording | `agent@knowledge-architect-decision-record-reviewer`. If a plan document was written, hand it to this reviewer too | a decision about how the project is built was made, reversed or harvested, whether or not it earned an entry, or a tripwire was added; a change that only relocates or rewords recorded decisions makes none |
| standing state | `agent@knowledge-architect-standing-state-reviewer` | at the review before a merge, since it is the standing re-entry point of every tripwire and every deferred trigger |
| cold implementer | `agent@knowledge-architect-cold-implementer-reviewer`: can a session that did not see the discussion act on the plan document | a spec or a milestone was written under `skill@knowledge-architect-planning`, or a decided shape in one revised; that skill names the moment |
%% The two code rows run once per branch, before the transcript reviewer, per
%% `design@agent-skills@review-cadence`; the checkpoint axes for code are the development skill's,
%% per `design@agent-skills@code-axes-rows-home`.
| code claims | `agent@knowledge-architect-code-claims-reviewer`: is every statement the plan document, or the diff, makes about existing code true of the tree, and does the documentation of each public item the diff adds to or changes in the project's consumer interface state what a caller must respect | the same moment; and at the review before a merge, where the diff writes a statement about code or changes the project's consumer interface |
| code shape | `agent@knowledge-architect-code-shape-reviewer`: does each unit of code the diff writes or edits keep the default shape and the module guidelines, does each test it adds name its claim and carry the evidence its kind owes, and does a module it edits meet a signal for a split over code the diff does not write | at the review before a merge, where the diff writes or edits code |
| design conformance | `agent@knowledge-architect-design-conformance-reviewer`: does the plan document fit the project's goals, principles, design heads and rejected designs, and answer the verdicts of its record search | the same moment; and at the review before the merge of a branch whose commit message carries the generated lines of a design grounding's record search, a bounded path's, on that message and the branch's diff, the test's quotations and migration instructions included; its brief names the directory that search's `{{command}} worklist --out` wrote, where the session still holds it, for the entries the search left out |
| transcript | `agent@knowledge-architect-transcript-reviewer`: has everything the work's sessions established that must outlive them a durable outcome, and is no ruling of the owner misstated | the transcripts of the sessions that produced the work are available; at the review before a merge, alone and last (below), not also with the other axes; and, where the branch's work is a plan document assembled from a transcript, also alone and first (below) |

**A review owes every axis of this table whose condition holds, and every axis that the skill of an
activity whose work it reviews adds, where that axis's condition holds.** The review before a merge is the last review of a branch, after
which only its own repairs land: a commit that lands after it on the owner's answer to an item it
raised, or to meet a gate before the merge, is one of them, and so is the commit
that deletes a plan document the review read or moves a slice's spec under its milestone's
`harvested/`, as `skill@knowledge-architect-plan-execution@plan-document-leaves` says. This holds whichever activity's skill dispatched it, such as the review of a
plan document, whose branch holds nothing else; the work it reviews is the whole branch. **An axis named by
an agent is dispatched as that agent. An axis with no agent is dispatched as a fresh
general-purpose subagent**, briefed with the axis's question as this table states it, the commit range, and the files that carry the standard. **An axis that applies and was not run is said,
with the reason, in the record of the review.**

**Last, at the review before a merge, the transcript reviewer runs alone**:
after every other axis has run, the re-review that each repair adding, removing or reversing a
design head owes included, their repairs are committed and every item of their reports has its
outcome under `skill@knowledge-architect-review@what-review-leaves`, since an answer of the owner
given after its extraction reads to it as missing. Its range is the whole branch,
`<main branch>..<head>`, and its brief names the transcripts of every session that worked on the
branch, with the message where the branch's work begins in each. Where that work begins at a line
the owner did not type, such as the agent's after a merge, the brief names the owner's last message
before it and the number of that line, which `{{command}} transcript search` prints. It is the one axis that can see whether the findings of the others were acted on, since
their reports reach the session as messages of its transcript.

%% The first run on a plan branch: `design@agent-skills@transcript-review-last-before-merge`.
**First, where the branch's work is a plan document assembled from a transcript, the transcript
reviewer also runs alone, before every other axis**, and its repairs are committed and every item
of its report has its outcome before they are dispatched: the assembly can drop a decision, an
argument or a condition of a long discussion, which no other axis can see, since none reads the
transcript, and run first its repairs reach the reviewers that judge the document. Its brief names
the sessions the assembly read, as `skill@knowledge-architect-planning@plan-reviews` says.

**Find each session with `{{command}} transcript list`, never by a session identifier**: after
`/clear`, the harness keeps the earlier session's identifier in its paths. `--branch <branch>` lists
the sessions that worked on the branch, and `--containing "<opening words>"` the session holding the
message of the owner the brief names. Branch evidence can be missing.
Keep each handle's harness prefix. Inspect linked continuations for work
in scope and identify each by its own opening words.

## The invariants {{slug:review-invariants}}

%% Reproduce before claiming is the instruction most likely to be dropped when the procedure is rewritten.
- **Each axis is a separate subagent, and none sees another's findings.** Reviewers given a shared
  findings list converge on it. The transcript reviewer is the one exception: its subject is the
  session, and the session received the other axes' reports, so it reads them as items to find
  an outcome for, never as a list to agree with.
- **Each reviewer is fresh, never a fork.** A fork inherits the session's discussion and reads the
  work as its author.
- **At least one reviewer is briefed blind**: given the task and no list of what anyone else found,
  and no summary of what is believed to be true. The finding that changes a design is usually the
  one nobody was looking for.
- **Reproduce before claiming.** Every reviewer is told to reproduce anything it asserts, and to
  drop what it cannot. It is the whole difference between a finding you act on and a finding you
  re-check.
- **A brief must not assert what the tree contains.** Give the task and the standard, and tell the
  reviewer to establish the state itself. A brief that describes the implementation sends a reviewer
  to test something that may not be there, and it cannot tell a wrong brief from a broken artifact
  unless it was told to look.
- **Name what is reviewed as a commit range**, `<main branch>..<commit under review>` for a branch
  about to merge, unless the axis names its own range: the diff and every commit message in it
  are the subject, and a reviewer given a branch name alone guesses the base.
- **Name the files that carry the standard rather than restating it.** A subagent inherits the
  session's snapshot of the root `CLAUDE.md` and of the primer it imports, and runs on its agent
  definition as the harness registered it when the session started, so once any of them changes
  on disk, by an edit or by an install, the session is briefing from a copy that no longer matches
  disk. Point at the file; do not paraphrase what it says. Where the file changed on disk after
  the session started, tell the subagent to read it from disk and to follow the disk where its
  copy differs.
%% The report file: `design@agent-skills@reviewer-writes-its-report`, its shell write
%% `design@agent-skills@report-written-through-the-shell`, and its return as text
%% `design@agent-skills@reviewer-returns-its-report-whole`.
- **Every brief names a path for the reviewer's report, in its scratch directory, and asks the
  reviewer to write it as `primer@dispatching-work` says, and to return the same report whole as
  text.** The file is the copy the
  record of the review is built from, since a compaction of the conversation keeps no report, and
  the text returned keeps the findings in the transcript the transcript reviewer reads.
%% One independent verification of a finding: `design@agent-skills@at-least-one-independent-verification`.
- **The dispatcher does not defend the work.** Findings arrive as claims to check, not as attacks to
  answer. Verify each against the tree before relaying or acting on it; a reviewer can be wrong, and
  saying so requires the same reproduction the reviewer owed.
- **Every subagent that judges a commit, and runs tests, a mutation, or any command of the checker
  or of a program the project builds, gets its own worktree, detached at that commit, never the
  live tree**: a reviewer at the commit under review, an auditor at the commit audited. A run in
  the live tree races the dispatcher's own edits, and a worktree that shares the branch ref moves
  under the subagent at the dispatcher's next commit. **The worktree is a slot of the project's
  pool, and one command takes the slots of a batch**:
  `{{command}} worktree take --at <commit> --agent <name> --agent <name> ...`, one `--agent` per
  subagent, each name of ASCII letters, digits, `-` and `_`, distinct within the take; an
  `--agent <name>=<kind>` prefers a free slot whose last take had that kind word, such as one that
  last built the whole project. It prints
  a take id, then, for each agent, its slot's path, its target directory, its scratch directory and
  its build job count, each slot and each scratch directory distinct, so subagents dispatched
  together never build inside one another's worktree. A slot outlives its lease and keeps its
  build, so its next take builds incrementally; the next take also deletes the slot's untracked
  files that no ignore rule covers, so a slot holds no work between takes: no commit is made and no
  file is kept in a slot outside its ignored build output, and working files go in the scratch
  directory. **A test whose result depends on the Cargo configuration, such as a mutation of a
  configuration file, runs in no slot**: the dispatcher adds a worktree for it outside the main
  checkout, and removes it once the test is done. A slot lies inside the main checkout, and Cargo
  merges the configuration files of every parent directory, so in a slot the main checkout's file
  restores a key the test removed, and the test reports the main checkout's configuration as the
  commit's. **The dispatcher copies each
  subagent's slot, target directory, scratch directory and job count into its brief**, with the
  instruction to run every cargo command of the project in its slot: a take writes into each
  scratch directory the `Cargo.toml` of a workspace of its own, so in the scratch directory such a
  command finds that workspace, where no package of the project is, and refuses. If a reviewer
  needs a test project there, include in the brief how to create it. In a new child directory
  run the checker binary as `klarch init --vcs git` so the child has its own repository.
  Plain `init` can find the main checkout, which ignores the scratch directory. The dispatcher runs
  `{{command}} worktree release <take id>` once every subagent's findings have their outcomes,
  which leaves the slots and the scratch directories in place. **The dispatcher never enters a
  slot**, by `cd` or by an edit there: its shell's working directory carries to its later commands,
  so an edit or a commit it makes for the branch would land in a detached checkout, on no branch,
  where a new file is deleted at the next take, and in the worktree of the agent that holds the
  lease. Reading a report in a scratch
  directory, which lies outside every slot, enters none.
  **`{{command}} worktree prune` and `{{command}} worktree release --force` are the owner's**,
  run by the owner or on the owner's word, never on an instruction of the installed text: `prune`
  deletes take directories that can hold a report's only copy, and `release --force` ends a lease
  whose holder may still run, under which the next take resets the slot.
%% A slot for every agent given a worktree: `design@agent-skills@slot-users`; one take per batch, its
%% output in the briefs: `design@agent-skills@dispatch-shape`; the dispatcher outside every slot:
%% `design@agent-skills@dispatcher-never-enters-a-slot`; `prune` and `release --force` the owner's:
%% `design@agent-skills@pool-deletions-are-the-owner-s`; a test of the Cargo configuration outside the
%% pool: `design@agent-skills@cargo-configuration-outside-the-pool`; the scratch directory's own
%% workspace: `design@worktree-pool@scratch-holds-a-workspace-of-its-own`; no commit and no file kept
%% in a slot: `design@agent-skills@branch-work-takes-no-slot`.
- **Every subagent dispatched together gets a scratch directory distinct from every other's**, the
  one `take` printed for a subagent the session dispatches into a slot, or, for an agent of a saved
  workflow's run, the directory the run names under the directory its `args` give it, and a
  subagent that writes working files
  writes them there only: subagents sharing one scratch directory overwrite one another's files.
%% A workflow's agents under the directory its `args` give: `design@agent-skills@workflow-scratch-root`.
- **The subagent's build output stays inside its worktree.** Unless every target is tied to its
  checkout, as the setup skill shows, a build directory two checkouts share lets the live checkout
  run the subagent's build, which judges the live tree with the subagent's code. Where every
  target is tied, a shared directory costs a rebuild at each switch between the two checkouts
  instead. In a Rust project, the subagent sets `CARGO_TARGET_DIR` to a directory inside its
  worktree that the project's ignore rules cover, the target directory `take` printed, and
  `CARGO_BUILD_JOBS` to the job count it printed,
  `export CARGO_TARGET_DIR=<target> CARGO_BUILD_JOBS=<jobs>`: a build directory git does not ignore
  is walked by the checker, and a finding in any of its files fails the run, and subagents building
  at once at Cargo's default job count can exhaust the machine's memory.
%% The sentence on `CARGO_TARGET_DIR`, which stays though `take` prints the target:
%% `design@agent-skills@target-dir-sentence`.
%% The dispatcher's comparison: a reviewer that writes into the live tree does so by accident, as an
%% unquoted path in its own script can, so a stronger brief to it does not reach the cause; the
%% dispatcher's check sees every cause before a commit records what it did not write.
- **No reviewer edits the live tree, and none runs there an operation that can lose content**: no
  stash, no reset, no checkout of a path. After the reviewers return, the dispatcher compares
  `git status --short` of the live tree with its own changes, and puts anything else to the
  reviewer before touching it.

## What a review leaves behind {{slug:what-review-leaves}}

**Findings** become one of:

- repairs, done on the branch before merge;
- issues, one file each in the affected anchor's issue directory
  (`skill@knowledge-architect-issue-tracking`);
- nothing, where the finding is judged to need nothing, with the reason.

A repair that rewords a goal is drafted as its own item under
`skill@knowledge-architect-goal-setting@drawing-out-intent`, never ruled inside a batch of items that are not goals.

**A finding that makes several claims gets an outcome for each claim**: repaired, opened as an
issue, or judged to need nothing, with the reason. A claim left without an outcome of its own is
lost unless a later review finds it.

**Every item of a report gets an outcome, not only its numbered findings**: a note outside the
reviewer's axis, an observation it declined to call a finding, a remark that a defect predates the
change. Each is a claim about the work like any finding. So is a repair the dispatcher promised the
owner while answering a review.
%% The load at the outcome step: `design@agent-skills@design-home-write-loads-recording`.
Before giving an item its outcome, load the skill that governs what
the item is about, as the primer's list of installed skills names it: for an item on a design home,
`skill@knowledge-architect-decision-recording`, since choosing a split or a repair of a head is
writing into that home. The record of the review lists each item with its outcome. The
dispatcher builds the record from the report files the reviewers wrote, and restates none: a
compaction of the conversation keeps neither the reports nor their items. Where a reviewer's write
was refused, the dispatcher writes the report it returned as text into the file the brief named,
before acting on any of its items.

%% The trigger is a heading whose slug appears or disappears, so a split, which writes a new heading,
%% is reviewed again: `design@agent-skills@only-a-head-changing-repair-is-reviewed-again`.
**A repair that adds, removes or reverses a design head, a split of a head included, is reviewed by
the decision-record axis**, and by any other axis whose condition it meets, whichever axis's finding it answers. A repair of the last transcript review
is reviewed after it, and the review ends with the repairs of that decision-record review;
`skill@knowledge-architect-review@review-axes` says when one made before it is reviewed. Any other repair, a rewording
or an argument, a mention or a reference added inside an existing head included, and a title
brought to what its head's body already argues, is reviewed by no axis again; one made before the
last transcript review is still read by it.

%% The `Q` label: `design@agent-skills@ruled-items-labelled`.
**An item whose outcome `primer@question-authority` gives the owner is put to the owner** before its
outcome is recorded; an item whose outcome the record, a measurement or a source settles takes it
from the session, and the record of the review and the turn's "Decided" section report it. Either
way, its outcome is then one of the three above. Several items put to the owner go in one
message, each under a label, `Q<n>`, so the owner rules on each by its label; the record of the
review names each item by its content, not by the label. Where the dispatching skill gives such an
item a label of its own, as the planning skill gives a plan document's defaults `D<n>`, that label
is used instead. Where that skill writes such an item into its document as a default awaiting
the owner, as planning does, that listing puts it to the owner and is its outcome, a repair, and
the record of the review names it as awaiting the owner's word. **A defect that predates the
change** is routed by `primer@met-outside-the-task`: a fix checkable from the
diff alone lands in a commit of its own, and the record of the review names that commit by its
subject.

A transcript reviewer's finding that something **has no durable outcome** is acted on by the
dispatcher without waiting for the owner: it is recorded in its home, repaired, opened as an issue,
or judged to need nothing, with the reason. The exception is a decision that creates a design head,
contradicts a statement of one, or adds a member its argument does not cover, and was not argued:
it goes to `skill@knowledge-architect-design` first, per the backstop of `primer@reading-heads`. Each
outcome is reported to the owner, in the record of the review and in the turn's "Decided" section,
per `primer@decided-section`. A ruling
the reviewer finds misstated is the owner's, and is put to the owner.

**Where the branch's commits reach the main branch as they are** (a fast-forward, or a rebase merge):

- **A repair of the branch's tree is a new commit, appended**, which edits no history, except one
  that `primer@branch-commits` folds into an earlier commit. Either way, the paragraph recording
  the review says what was repaired, and what was folded.
- **A commit message carrying a mistake is repaired by amending** while it is the newest commit and
  the tree holds no uncommitted work, confirmed afterwards to have changed no file, and otherwise by
  `{{command}} history reword`, which replaces only the messages it names, keeps every tree, and
  leaves uncommitted work in the index and the working tree untouched. A
  correction written into a later commit's message is not a repair: the mistaken message still
  reads as it did. A message is judged against its own commit: a plan it states that a later commit
  of the branch changes is no mistake when the later commit's message names the change.
%% One record per round, in a commit written once its items have their outcomes, so no record moves
%% and none is placed by a history edit: a record in one fixed commit for the whole review was moved
%% four times by one session's rewords, and a record bound to its round's last repair commit took a
%% history edit of nineteen commits where the next round's repairs landed before it was written.
%% The rival, a command that moves the record, is needed only by a record that moves.
- **A paragraph in the commit message** records each round of the review, the axes dispatched
  together and the repairs of their findings: the message of a repair commit of that round, or of a
  later commit of the branch, which names the round it records; or, where the round leaves no
  repair commit and no commit follows it, the message of the branch's last commit, reworded as the
  bullet above repairs a message. A record stays in the commit that holds it: a later round's
  record names, by subject, each commit that holds an earlier round's record. A record carried by a message rides on a commit that
  changes a file: a commit of its own changes none, and the rebase merge drops it. Where no
  commit of the branch changes a file, the record is the report to the owner.

**Where the project squashes a branch into one commit on merge**, the record of the review goes
where the project keeps what survives the merge: the squashed commit's message, or the pull
request.

The record tells what was reviewed, on which axes, how consequential the
findings were, which were repaired, which were left and why, and which axis was not run and why.
It names each reviewed commit by its subject, not by its SHA: a SHA of the branch may name nothing
once the branch reaches the main branch, since a rebase before the merge or at it gives the
branch's commits new SHAs.
Every claim that paragraph makes about the tree is checked before it is written, like any other.
