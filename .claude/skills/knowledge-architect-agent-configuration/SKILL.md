---
name: knowledge-architect-agent-configuration
description: MUST use before adding or editing the project's root CLAUDE.md, a scoped CLAUDE.md next to code, the machine-local instruction file CLAUDE.local.md, a project skill, or a project subagent definition, when a design discussion decides what an agent-facing text will instruct, and after an install that changes the installed files. Covers choosing between root, a skill, a scoped file and an agent; how a skill's scope and description are shaped; the standard for what enters agent-facing text and how a change to it is shaped; the project's rows of the knowledge table; and why an installed file is never edited.
---

# Maintaining the agent configuration

Scope: the project's own agent configuration, the text an agent reads to work in this project.
Its root `CLAUDE.md`, its scoped `CLAUDE.md` files, its own skills and its own subagent definitions.
Its standard for what enters agent-facing text,
`skill@knowledge-architect-agent-configuration@admission-standard`, also governs the installed text
wherever a session judges it or proposes a change to it.

Not covered here: **editing the installed files**, every file that `cargo klarch install-agent-skills`
writes. They are never edited by hand (`skill@knowledge-architect-agent-configuration@installed-files-never-edited`). **Where the argument
for a decision about the configuration lands**: `skill@knowledge-architect-decision-recording`.
**Setting the configuration up the first time**: `skill@knowledge-architect-setup`.

## What enters agent-facing text, and how a change to it is shaped `##admission-standard`

This standard binds every statement of agent-facing text, the primer, a `CLAUDE.md`, a skill, a
subagent definition and a saved workflow's prompts included, and every actor that writes or judges
one: a session writing it, a review, an audit and its repairs, a retrospective's proposals, an
intake of a retrospective's findings, `skill@knowledge-architect-retrospective-intake`, and a skill
that moves text into agent-facing text.

### The need test

Every statement in agent-facing text passes one test: **name the act of an agent following the
workflow that would differ without it**: what the agent does, when, where, or a fact it must use.
A statement for which no such act can be named is not written, and an existing one leaves as the
table below gives. The
unit is a sentence, or a clause when only part of a sentence fails.

- **Whose act.** Any agent that reads the text in its work counts, an agent that maintains the text
  or writes a brief from it included. A statement whose only reader is the text's maintainer passes
  the record gate of `primer@record-gate`, and is at most one sentence; in installed text it is a comment of the workflow's source, removed by the
  build, since no installing project maintains the installed text.
- **A reason** passes when it states the mechanism an instruction relies on or the failure it
  prevents, even when the instruction has no exception, and passes the record gate of
  `primer@record-gate`. A second reason for the same instruction
  passes only when it names another mechanism or failure. A sentence that narrates where an
  instruction came from or how it turned out fails: "learned by getting them wrong", "and it
  worked".
- **A duplicate inside one text fails while its twin stays.** A text is read whole once it is
  loaded, so a second statement of the same act adds none. The finding names the copy that stays:
  the one in the section whose subject it is. Texts loaded together at the same moment are one
  text, so a second copy there is read in the same reading, whether it states an instruction or
  information: the primer and the root `CLAUDE.md` that imports it, where the primer's copy stays,
  and a skill of the project with the installed skill it adds to, where the installed skill's copy
  stays. Across other texts, `primer@where-knowledge-goes` decides.
- **A lead, a transition or an emphasis** fails when the statements it introduces or stresses
  already carry every act. A heading is structure, not a statement.
- **A remark about the text itself** fails unless it tells a reader where to look or what to edit:
  what the text is classified as, or that something is not restated here.
- **A definition** passes when an instruction anywhere in the workflow uses the term. **An example**
  passes when it shows how a definition or an instruction applies.
- **A pointer is needed** when its target is needed to act, or when it names the home of a
  restatement.
- **A statement that can turn false with no change to the project** (the state of another project,
  a tool's version, a person's plan) is suspect: it is written only when an act needs it. "This
  issue was reported upstream" fails, since no act differs.

Wording and style follow `primer@working-prose`; placement across files is judged by other rules.

Current reality only: no history, no dates, no commit hashes, no session records. Examples are kept
minimal.

**The outcomes of a need-test failure.**

| the failing statement | outcome |
| --- | --- |
| it carries no instruction: narration, a remark about the text, outside state no act uses, a duplicate whose twin stays, a lead or an emphasis whose statements carry every act | deleted in the branch: by the session, which applies an audit's outcomes, or as a review's repair |
| it is maintainer-only, in installed text | moved to a comment of the workflow's source where it passes the record gate, and deleted otherwise |
| it is maintainer-only, in a project's own text | cut to one sentence where it passes the record gate and is longer, and deleted where it fails the gate |
| it is an instruction whose act no agent performs | a decision, since deleting it changes what agents are told, and whether its act is still wanted is the intent of whoever wrote it, which the project's record may not hold |
| a suspect statement that passes | no finding; a suspect statement found false is a factual error |

In a project that installs the workflow, a finding on installed text, of any row, is sent upstream,
as every finding on installed text of an audit is.

### Evidence and kind

**A defect provable by reading needs no other evidence**: a contradiction, a broken trigger, a
factual error, an instruction whose words allow two acts, a provable gap, divergent verdicts that a
review standard and an audit standard give over one text, a statement that fails the need test,
or one that the shape of a change below makes provable by reading.

**An instruction about how an agent behaves is added only on evidence from real use**, in the
installed text and in a project's own text alike: a behaviour seen in a real session, produced
unprompted or asked for by the owner, with the owner naming what the session would have lacked
without it, and one sentence stating the mechanism that produced the need. A gap that only
predicts what an agent would do is no edit: it is an issue entry stating what a real session would
have to show. A provable gap is an input an act needs that no text supplies and judgement cannot
derive, a fact fixed elsewhere such as a format the checker enforces, a name or a path; its fill
adds an instruction, which that fact determines.

**A lapse is not repaired by adding text.** An instruction that exists, is clear, and was not
followed stays as it is. Where the lapse recurs at one point of delivery, because the instruction
is read at one moment and needed at another, the fix moves where it is delivered, and the
recurrence is its evidence.

**The kind of a gap weighs it.** A missing capability, a move the agent does not have, is worth
text. A conformance rule, for a move the agent has and might not make, is worth text only where the
default behaviour is systematically wrong. A structure imposed on what an agent decides by its
judgement, a fixed sequence, count or mapping between a unit of the work and a unit of what the work
produces, only where the work cannot be carried out as intended without it, or no other instruction
needs to vary it; a
contradiction a structure causes is answered by removing structure. An instruction fixes a dispatch
of an agent at a step only on a property of the step that holds whatever the task's size, such as
a point of view apart from the session's, an output whose form a command checks, or an occasion
most work meets; any other dispatch is the session's to judge, as `primer@dispatching-work` says. For an installed skill, a
finding about a situation that an expectation this text states rules out, of every installed
text or of that skill, is no gap. An installed agent has no expectation set of its own, since it
never works with the owner; the expectations of every installed text bound it as they bound the
others.

The installed workflow is designed for the situations below: its expectations of how the owner
drives the sessions and of the project's shape. Each names what degrades when it does not hold.
They are not rules the owner is asked to follow: they bound what counts as a defect of an
installed text. A finding that describes a situation an expectation rules out is outside the scope
of the text the expectation bounds, and no instruction is written for it; a finding that two
installed instructions leave no move satisfying both is always in scope, whatever the owner did.
An installed skill not listed below states no expectation of its own yet, and the expectations
of every installed text bound it as they bound the others.

**Every installed text:**

- **The owner does not end a session in the middle of its work.** Where a session ends before its
  work or its decisions are written, the owner recovers them, by resuming the session or from the
  harness's transcript of it. No instruction and no check covers a decision that was never
  written, on any path of `skill@knowledge-architect-design`: no rule can make a session write what
  it has not written yet.

**`skill@knowledge-architect-design`:**

- **The owner brings a design question, or a requested change for the skill to ground, not a task
  order to execute unexamined.** The mode assumes the answer is not yet
  known by either party. Given a decision already made, it argues against it, because testing a
  proposal is what it is for. Given bounded work, it takes the bounded path: where no thread keeps a
  surviving rival, it sends one proposal and builds its default; the owner stops it, or redirects it
  with a goal, a fact or an argument, and an argument keeps the work on the bounded path unless it
  shows the test of bounded work fails. An owner who
  neither answers nor argues leaves the default built.
- **The owner gives the word that closes a fork.** The agent closes a thread on its argument where
  one shape stands, and in the other cases the skill declares, and shows each closure for the owner
  to contest; a thread at a fork stays open until the owner's word, and no thread closes before the
  record search has run, a word given before it leaving the thread `presumed-settled`. An owner who neither rules on a
  fork nor contests leaves the fork open, and the discussion cannot converge. There is no way to hand
  a fork to the agent: "your judgement" is an approval like any other, and a finding that defeats
  its premise still returns to the owner.
- **A closed thread is not frozen.** The owner's word reopens one at any time, and needs no new
  argument; the agent does. The reopening decides nothing: a new pick at the same fork needs a
  goal, a fact or an argument.
- **The owner changes a decision through a goal, a fact or an argument, and gives no word that
  decides against an argument without one.** A ruled-out thread carries its reason into the record,
  and the reopening rule reads that reason to decide whether a later proposal is new. A word that
  decides against an argument with no reason cannot do that work, so the same argument comes back,
  and the decision enters the record standing on nothing.
- **The owner reads the summary tables and contests what is wrong in them.** The batch confirmation
  at a checkpoint closes everything in the table at once, once the record search has run. Confirming without reading records
  decisions the owner did not make.
- **The owner corrects a stated misreading.** A message that could close a thread but does not
  clearly leaves it `presumed-settled`, with the agent's reading stated. Uncorrected, a wrong
  reading hardens into the record as though the owner had ruled.
- **The owner ends a discussion rather than dropping it.** "Stop" ends the discussion; "Build X"
  decides only at a fork, or with a reason that survives the challenge. Abandoning silently leaves
  the criteria and the losing arguments unrecorded.
- **The owner states the project's long-term intent as goals, investing early.** A decision that
  rests on an intent no goal states has no ground the agent can weigh, and a later session cannot
  tell it from an approval.
- **The owner is the person who can decide what is the owner's.** A fork, a goal, a contradiction
  no argument resolves, a fact only the owner holds and an action that cannot be undone route to the
  owner, per `primer@question-authority`. If the real authority is not in the conversation, the discussion converges on a verdict nobody present can
  act on.
- **A discussion runs in one session, and its memory does not outlive it.** The ledger lives in the
  conversation and in the harness's transcript of it, and what survives is what
  `skill@knowledge-architect-planning` assembled from it into the plan document, and then the
  records harvested from it. A previous discussion is not resumed in a new session: a new session
  starts a new discussion, grounded on the record. A resumed session with its full transcript
  restored is the same session.
- **The owner is trying to converge**: arguing, ruling, or saying stop. Several rules are released
  only by the owner's word, and withholding it leaves the discussion parked rather than producing a
  wrong result.
- **The owner accepts a methodology, not a script for every exchange.**
- **The project's design intent is discoverable, or the project is new.** The skill grounds itself in
  the goals, the design homes, the rejected designs, the README files, the open issues and the
  tripwires, or failing
  those in the code and its history. Intent that exists only in someone's memory is not reachable,
  and proposals will contradict decisions already made without either party noticing.

**`skill@knowledge-architect-setup`:**

- **The owner is present to rule.** The setup proposes and the owner rules: the Components, the
  goals, the place of each existing document that no row of the knowledge table settles, and each
  choice that changes the project's build or a file it already has. A run without an owner, such as a trial, makes those choices itself, the
  goals excepted, as `skill@knowledge-architect-setup` says, and a gap it reports in a choice it
  had to make alone is not a defect of the skill.

**`skill@knowledge-architect-review`:**

- **A branch spans one session, or a few within a day or two.** The transcript review before a
  merge reads the transcripts of every session that worked on the branch, and the harness deletes a
  transcript after its retention period, 30 days by default in Claude Code. A branch kept open
  longer can lose its early sessions before that review, which then cannot read them.

### The shape of a change

**Every change to agent-facing text is shaped at the scale of the texts it touches, not of its
diff**, a repair of a finding included: a statement added for one need meets the statements around
it, and a diff shows none of them. Before writing, read whole the section the change writes into,
and each section it moves text from or to. Look there for these kinds of cause, and repair a
finding at the cause that produced it, not at its site, since a repair written for one finding adds
a rule, and added rules interact at the next pass:

- **two homes for one moment**: instructions about one moment or one kind of act stated in more
  than one text;
- **a structure the work did not need**: a fixed sequence, count or mapping, imposed on what an
  agent decides by its judgement, that the work can be carried out as intended without and that
  another instruction needs to vary;
- **a restatement that drifted from its home**;
- **a rule written for one interaction**: a narrow rule where judgement already decides;
- **a statement kept for an unneeded one**: a statement there only because another statement
  needs it; the statement that needs it is judged first, and where that one fails, both leave;
- **an instruction away from its moment**: an instruction delivered in a text or a section whose
  act does not apply it, or in the skill of another activity than the one whose act applies it;
- **a group split apart**: instructions that one act applies together, stated apart in one text,
  or in another order than the one they are applied in. Where a text defines a term or a
  mechanism, it defines it in or before the first section that applies it.

A statement that makes two homes for one moment, or one of the last three kinds, is a defect
provable by reading, shown by quotation: the statements, the act that applies them, and the text or
the section where that act is performed. A cause that fits none is a cause of its own, with no kind.
The repairs: the homes merged into one and the others pointing to it; the structure removed; the
restatement brought back to a pointer; the narrow rule deleted and the case left to judgement; the
statement another is kept for judged, and the statement kept for it leaving with it where it fails;
the instruction moved to the text or the section loaded at its moment, or deleted where that text
already holds it; the group joined, in the order it is applied. A move of text between the skills of
two activities, a new skill, text that serves an activity no skill covers, and a move of text that a
design decision places where it is, are decisions, read against the record as
`skill@knowledge-architect-agent-configuration@admission-standard` says in its record check. A
change adds an instruction only where none of these closes the cause. **An instruction** is a
sentence that tells an agent to do, or not to do, an act at a moment; a rewording that makes an
existing instruction's intent clearer adds none, whatever its length.
**A cost one session met in one task is weighed against every other occasion the instruction
serves**, its stated reason and the moments it applies to, before the instruction is removed or
narrowed, and a move is preferred to a removal where it closes the cause. Each change counts the
instructions it adds and removes, and names the nearest rival to itself and the fact that decides
between them. **When the changes applied together add more instructions than they remove, the
owner is told the net figure**, and the record that applies them, a commit message or an audit's
record, states it.

### The record check

**An edit that changes what an agent is told to do is a decision.** Before it is written, and before
the owner rules on a proposed repair, it is read against the record: the goals home; the
principles home of the project's root, whole; the design heads that `cargo klarch show` and a search
of the design homes return for the behaviour the edited text describes; the rejected designs of
each Component that owns an edited text; and the scoped `CLAUDE.md` files and code comments that
`skill@knowledge-architect-decision-recording@reversal-check` searches. The check names each head
or principle the edit would reverse, each rejected design it brings back and each goal it strains,
with its quotation. An edit that writes into a design home, or edits
a text whose behaviour a head describes, loads `skill@knowledge-architect-decision-recording` before
it is written; that skill judges whether it contradicts a head, adds a
member its argument does not cover, or earns text at all. One that strains a goal goes to the
owner, under `skill@knowledge-architect-goal-setting`. A rewording that changes no instruction is
not a decision.

A project's skills and agents are walked by `cargo klarch check`, and a live reference in them must
resolve. Run it after editing one.

## Where a piece of agent-facing text goes `##where-text-goes`

An agent needs two kinds of text: **knowledge** about the project (what exists, how it works) and
**instructions** about the tasks it performs. They are split first by kind, then by **when the place
reaches a session**.

### Knowledge

| place | when it reaches a session | what it holds |
| --- | --- | --- |
| root `CLAUDE.md` | every session, unconditionally | the knowledge every task needs |
| a scoped `CLAUDE.md` | when a session reads, writes or edits a file in that directory, or opens it | the contracts and traps of one Component |
| an issue directory | when a session searches for open issues: before recording a new one, or when asked to fix one | what is outstanding in that Component or location |
| the machine-local instruction file, `CLAUDE.local.md` at the project's root | every session on that machine started inside the checkout's directory, as "The machine-local instruction file" below bounds it | the facts of that machine the project's sessions need, as "The machine-local instruction file" below says |

### Instructions

| place | when it reaches a session | what it holds |
| --- | --- | --- |
| root `CLAUDE.md` | every session, unconditionally | instructions that span all activities, the project's rows of the knowledge table |
| a skill | its description is listed every session; its body loads only when invoked | a procedure, and the knowledge shaped by a task. Length is nearly free, so a skill can be thorough |
| a subagent definition | only when a subagent of that type is spawned, and then from its first token | a task only ever done by a subagent, such as a reviewer following a fixed standard |

**The primer is an extension of the root `CLAUDE.md`**, which imports it: the part every adopting
project's root would say alike. The root `CLAUDE.md` never restates an instruction of the primer; it holds what is the project's own, and a statement it shares with the
primer is a duplicate inside one text, which the need test deletes.

**A text of the project's own never restates an installed instruction, not even in one sentence
with its pointer: it points to the installed section.** The install copies a fragment into
installed texts alone, so a copy in the project's root `CLAUDE.md`, a scoped `CLAUDE.md`, or a
skill, an agent or a saved workflow of its own is written by hand, and drifts from the installed
text at the next version the project installs. **A scoped `CLAUDE.md` restates no information
either, not even in one sentence**: it points to the home of what its Component's work needs.

#### Dispatching between them

**The unit is an activity**: the scope over which a complete set of procedures makes sense.
Decided in order; the first match wins.

1. **Is it needed by every activity?** Then it is **baseline**: root `CLAUDE.md`. **Reading is
   always baseline**, because a session cannot know what it will read before reading it, and so
   cannot know which skill it would have needed. **Producing is an activity, unless the producing
   is itself universal**, as committing is: every session commits.
2. **Otherwise, does it produce a nameable artifact?** Then it is an **activity**, and it owns a
   skill. The discriminator is artifact versus property, not locality: work that produces one work
   list across every file it touches is still an activity, while a property that must hold in
   every file produces no artifact and is baseline.
3. **Is it shared by two or more activities but not all?** Then it is a **sub-activity**: its own
   skill, named as a prerequisite by each activity that needs it. The installed decision-recording,
   issue-tracking and review skills are this.
4. **Is it read only by a fresh subagent?** Then it is a subagent definition. A definition sets a
   **standard**, not a one-off task, because it must be reusable. A review axis whose content
   depends too much on the task to be standardized stays as a line in the activity's skill.

### The machine-local instruction file

The `claude` harness loads `CLAUDE.local.md` at the project's root beside the root `CLAUDE.md`, in
every session on the machine that holds it. A line of `.gitignore` covers it, as `cargo klarch check`
requires, so no commit holds it and each machine's file is its own.

- **What enters is a fact of that machine that the project's sessions there need, and that no
  commit of the project can make false**: a tool installed or missing, a limit of the machine, a
  defect of the harness to work around, the approximate duration of an expensive task, another
  checkout on the machine that the project relates to. A statement a commit could make false, such
  as a decision, a rule of the project or a fact of its code, takes its home from the knowledge
  table of `primer@where-knowledge-goes`. A fact of this file is never the ground of a decision: a
  measurement that supports one goes to that decision's head, as the primer routes a measurement.
- **A measurement enters only when it is expensive to retake, the project has no home for it, and
  later sessions on that machine need it.** It carries the command that retakes it and when it was
  taken, and an approximate or slightly outdated one stays until it is retaken. The date stays,
  against the rule of no dates of
  `skill@knowledge-architect-agent-configuration@admission-standard`, since the date tells how stale
  the figure is.
- **Committed text names the file, never its content.** A reference at the root's anchor,
  `path@<project>@CLAUDE.local.md`, resolves whether or not the file exists, since git ignores it.
- **One file serves a checkout, at the main worktree's root**, the path of the first entry that
  `git worktree list` prints, in any worktree. A session in a worktree inside that directory loads
  that file too. A worktree outside it loads none, unless the project's `.worktreeinclude` lists the
  file, which the harness then copies into a worktree it creates. Such a copy is a copy: read the
  main worktree's file, and edit that one.
- **Before editing the file, copy it as it stands into your scratch directory.** No branch holds an
  edit of it, so no diff shows one: the review's agent-facing-text axis gets the copy and the file,
  and judges what the edit changed.
- **A defect in it is repaired in the file, in place**, never opened as an issue entry, as
  `primer@met-outside-the-task` says.

## Shaping a skill `##shaping-a-skill`

- **Name it by its activity, as a noun of one or two words in common usage** (planning, review,
  issue-tracking), never as an artifact the activity writes: the text names both, and a skill named
  like its artifact cannot be told from it. Give it the project's prefix: the project's name and a
  hyphen, as in `<project>-development`; a name that begins with `knowledge-architect-` is the
  installer's, and the install deletes it, so a project whose name gives that prefix takes another.
  The directory name and the frontmatter `name` are equal. The same prefix names the project's
  other files in the directories the install writes into.
- **End every level-two heading of a skill, a subagent definition and the root `CLAUDE.md` with a
  slug**: two hashes and the id in backticks, the id naming the section's subject. It is what a
  reference such as `skill@<name>@<slug>` cites, and the check reports a heading without one. A
  subagent definition's file name and its frontmatter `name` are equal, as a skill's directory and
  its `name` are where a skill sets one.
- **Begin the description with MUST**, and make the trigger **symptom-shaped, not request-shaped**.
  A session rarely asks to "track open issues"; it does meet a behaviour that looks wrong.
- **State what the skill does not cover**, naming the skill that does. A seam left unnamed becomes a
  dead zone where neither skill loads.
- When two skills legitimately both apply to one change, say so, and in what order.

**One skill covers one activity.** A description naming several unrelated scopes is matched by no
task, so it loads for none. The cause looks like the wording of the description, but the content
was scoped wrong before the description was written: fix the scope, not the wording. Enumerating the facets of one activity is the opposite move and is
correct. The test is whether a single task can want all of them at once.

**A skill is self-sufficient.** It holds every piece of knowledge its activity needs, such as a
build command, a dispatch table or a common trap, even where it is stated elsewhere, delivered as
`primer@where-knowledge-goes` says. **The test, per pointer: could a session complete this
activity correctly without opening it?** If not, the content is delivered in the skill as that
section says. A pointer passes when its target is not needed to act, as an argument is; when it
varies per instance, as task material does; or when it is one complete instruction the session
reads whole: a named prerequisite skill, a home the pointer asks to read whole, the primer or the
root `CLAUDE.md`, which reach every session. What this guards against is dilution rather than
length: each pointer is an extra read a session must remember, and the more there are, the less
likely all are followed.

## The project's rows of the knowledge table `##project-knowledge-rows`

The installed primer carries the workflow's own rows:
where a goal, a decision, a design not kept, an issue, a tripwire, a contract or a plan document
goes. The project's root `CLAUDE.md` carries the rows that are the project's alone, under a heading
of its own: its changelog, a register it declares, a directory with a convention of its own. The
last row of the combined table is **ask the owner before writing it anywhere**. It is for a
statement with no home, not for a choice between two: when two rows could fit, pick one, say which,
and carry on. A genuine gap means the table is incomplete, and what the table holds is a decision
about the shape of the configuration, which is the owner's. **Each answer ends as a new project
row**, so the fallback limits itself: if it fires often, the table is what needs changing, rather
than the entry. A project row may refine a row of the primer with what is the project's own, such as
a README that is also its package's page on a registry; it never contradicts one, and a row that
only repeats one is removed.

## Installed files are never edited `##installed-files-never-edited`

An installed file is compared with the text the pinned version ships, rendered for the project and
line endings apart, and the install overwrites it. **A change the project needs is a project skill
or agent of its own**,
with its own name. It adds to the installed text: an extra step,
an extra review axis, a convention of the project. It never contradicts it. Where it would have to
contradict it, the installed text is wrong for this project: say so to the owner.

## After an install that changes the installed files `##after-installing`

`cargo klarch install-agent-skills` writes the files the checker ships and removes the ones it no
longer ships. When it changes any of them, in the same commit:

- read the new primer's table against the project's rows, per
  `skill@knowledge-architect-agent-configuration@project-knowledge-rows`, read whole;
- read each project skill and agent against the installed text the install changed, for an
  instruction that now contradicts it;
- stage the files the install removed, since the check fails on a deletion git still lists;
- run `cargo klarch check`.

For the rest of the session, tell each installed agent you dispatch whose definition the install
changed to read its definition from disk and to follow the disk where its copy differs, since the
harness runs it on the definition it registered when the session started, as
`skill@knowledge-architect-review@review-invariants` says.

## Reviewing a configuration change `##reviewing-a-change`

Dispatch a review when an instruction is written and a mechanism is in place to deliver it, per
`skill@knowledge-architect-review`. Its axis on agent-facing text,
`agent@knowledge-architect-agent-text-reviewer`, judges the change against
`skill@knowledge-architect-agent-configuration@admission-standard`.
