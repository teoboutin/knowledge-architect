---
name: knowledge-architect-retrospective
description: MUST use once per session, at the first of these moments (deferred to the end of a task under way), to offer a retrospective to the owner - a branch the session worked on has merged into the main branch, a plan document has left, or the owner says the session is ending - and run it only if the owner accepts. Covers what the retrospective examines (the installed files, the project's own instructions, how the two interact, and the checker), the standing questions it always asks, the expectation sets that bound what counts as a defect of an installed skill, the two files it writes outside the project, and where each file goes: the project's file to an intake the owner starts, the workflow's file to the workflow's repository.
---

# Retrospective

Scope: looking back at one session's use of the workflow, and turning what was unclear, missing,
wrong or needless into findings the owner can act on.

Not covered here: **analysing the project's file and ruling on its findings**,
`skill@knowledge-architect-retrospective-intake`; **opening an issue entry in the project**,
`skill@knowledge-architect-issue-tracking`.

## When it is offered `##when-offered`

**Once per session, at the first of these moments**, and never during a task:

- a branch the session worked on has merged into the main branch;
- a plan document has left the repository;
- the owner says the session is ending.

A moment that falls during a task defers the offer to the end of that task. Offer it in one line,
and run it only if the owner accepts. A declined retrospective is not offered again in that session.

## What it examines `##what-it-examines`

Open with **what the session did**: one paragraph, at the level of the workflow ("a design
discussion and two merged branches"), not of the project's subject matter.

Then **the version the session used**, in one line:

- in both files, the version of knowledge-architect: where the project pins the checker, the exact
  version of the pin; where the project builds the checker from its own source, the main commit
  the session's tree contained when its work began, described with `git describe --tags` on that
  commit, the branch the session worked on, and whether the tree held uncommitted changes;
- in the project's file, also the project's main commit the session's tree contained when its work
  began, `git rev-parse --short` on that commit, the branch the session worked on, and whether the
  tree held uncommitted changes. The workflow's file does not name them, since it
  may become public; where the project builds the checker from source, the first bullet names
  that commit there.

That commit is the main commit the session saw at its start, as its first look at the tree
reported it; `git merge-base <branch> <main branch>` gives it only on a branch never rebased,
before it merges. After the merge, the main branch holds the session's own work, and
the command run on it names the merged result, a commit a rebase merge can replace. A commit of the
branch itself is not named: a merge that rewrites the branch's commits leaves it pointing at
nothing.

Then read back over the session: the instructions that were followed, where they were followed with
difficulty, where they were not followed, and what the owner corrected. Then, for each of the four
subjects below, list what was unclear, missing, wrong or needless:

An item is **unclear** when it could be read two ways, **missing** when the session could not
follow the workflow, or could not produce a document the checker accepts, without an instruction
that does not exist, **wrong** when following it produced a defect or a correction, and
**needless** when following it cost work that neither the session's result nor the instruction's
stated reason needed. A decision
the session made by its own judgement where no instruction covers it is not missing: the installed
text leaves that room on purpose, per `primer@room-to-judge`.

Each item quotes the instruction, says what happened when it was followed, and what was done
instead.
A needless item names the task and the moment it was met. A cost that a rule about code, tests or
the split into Components imposed is answered under the standing question on those rules below, not
as a needless item.

**A slip is no finding.** A slip is a failure to follow an instruction that exists and is clear,
which the review of the session's own work, a check run on it, or the session itself caught
before the merge; it is named under the standing question on caught slips below, and nowhere
else. A slip that reached the main branch is a finding. A misstated ruling of the owner that the
paragraph on such a ruling below makes a finding, and a case that a standing question below names
also a finding, stay findings, each named as that finding alone.

**An item already recorded or fixed is no finding of the project's file**: an occurrence that an
issue entry of the project already records, such as one the session added to it, or one whose fix,
the change its proposal would make, the session already made. A new occurrence of a defect an issue
entry records is still a finding, and cites the entry. An interaction finding whose side in the
project's file this drops keeps its side in the workflow's file, which cites the entry or the fix
in place of the other id. The answers to the standing questions stay as they are.

**Each finding is named by a letter and a number**, so that a fix, an issue or a commit can cite it
by its id and the stem of its file (`skill@knowledge-architect-retrospective@two-files`), as "W3 of <date>-<project>-<subject>-klarch-workflow":
**W** for the installed files, **C** for the checker, **P** for the project's own
instructions. Numbers follow `primer@labelled-items`, so an id is unique within its file, and the
stem makes the citation unique across retrospectives. An interaction
finding gets one id in each file, each naming the other, since the two files may be read apart. The standing questions below take no id: they are answers, not findings.

1. **The installed files.**
2. **The project's own instructions**: its root `CLAUDE.md`, its scoped `CLAUDE.md` files, its own
   skills and agents.
3. **How the two interact**: an installed instruction and a project instruction that contradicted
   each other, overlapped, or each assumed the other would cover something.
4. **The checker**: a defect; a blind spot, something it should have reported and did not; a false
   finding; and what would make it easier to use, such as a missing command or option, or a message
   that did not say what to do.

**Always ask these standing questions**, and answer each with what the session shows:

- Did this session need to change an installed file, and what for?
- Which instructions, installed or the project's own, did a review, a check or the session itself
  catch this session not following before the merge? One line each, nothing else: for an installed
  one, its skill and section or its primer section, in the workflow's file; for one of the project's
  own, its file and section, in the project's file.
- Did this session miss something a project skill adds to an installed skill?
- Did this session need to write a reference or a path without backticks, because no checked form
  expresses what it points at? For each: what it pointed at, the checked form that was missing, and
  whether it was written beside a reference to an issue entry of the project or bare. A missing
  form is also a finding on the checker, in the workflow's file. One written bare is also a finding
  on the project, in the project's file. Text outside the checker's syntax, such as a commit of
  another project, is no answer to this question.
- Did this session, or one of its subagents, write a script or carry by hand over several steps a
  task the installed workflow asks of it, whose result follows from the tree and the workflow's
  rules with no judgement? For each: the task, the instruction that asks it, and the steps or the
  script. Each is also a finding on the checker, in the workflow's file.
- Did an installed rule or guideline about code or tests, a lint the setup skill ships included,
  prove too hard or too strict to follow in this session's Rust work, or get followed against the
  change's interest? And did one about splitting the project into Components, a module of its code,
  or a subject of a design home, prove too hard or too strict to follow, or get followed against the
  project's interest? For each: the rule, the code or the split, and what following it cost. Each is a finding on the installed text, in the workflow's
  file.
- Did this session act on a returned conclusion that proved wrong after its independent
  verification, or verify a conclusion again where no skill asked for it? For each: the
  conclusion, and who verified it.
- Did a review, the owner or a later step find an entry of the project's registers that bore on the
  session's work, which the record search of its grounding had not returned? For each, in words:
  the entry, the work, what found it, and why the search missed it: a searcher graded it
  `unrelated`, it was recorded after the search ran, it bore on a part of the work added after
  the search, or it was outside the search's selection and its seed review did not name it, as
  a review's label "left out by the search" marks it.
- For each branch merged in this session before the retrospective: the review rounds it went
  through before its merge, each dispatch of one or more reviewers counted once, the commits that
  repaired a review's findings, a repair folded into an earlier commit counted as one, and the times the owner corrected work that departed from a recorded
  decision, apart from ruling on a decision.
- Did this session, or one of its subagents, set up or change a tool or a procedure that makes the
  project's development more efficient or the project better, such as a gate, a maintenance
  command, a skill or an agent of the project's own, a kind of reviewer, an external survey, a
  testing method or a publishing method? For each, whatever the session judges of its worth: what
  it does, the part the session finds generic to every project that carries out the activity and,
  in words, the part particular to this one, and whether the version of knowledge-architect the
  session used already ships the generic part, wholly, in part or not.

**A ruling of the owner recorded a little relaxed, or firmer than its hedges, on a detail that is
not load-bearing, or an argument or a reading attributed to the owner that is not the owner's, or
an argument or an approval that a design head, a `rejected` entry, a tripwire or an issue entry
attributes, once caught before the merge, is no finding**, and a refinement within the
ruling's direction is none at all, except in a goal, which binds outright: a goal that rules out
what the owner has not ruled out knowingly is a finding. The
transcript reviewer exists to catch that expected rate. A misstated ruling that changed what was
built, or reached the main branch, is one.

**A finding about how the owner works is judged against the expectations**, those of every
installed text and the skill's own, in `skill@knowledge-architect-retrospective@expectation-sets`. A
finding outside a skill's scope is reported with the expectation quoted, rather than as a defect of
it.

End with **proposals**: for each finding that has one, what to change, and where, shaped as
`skill@knowledge-architect-retrospective@proposal-shape` says.

## How a proposal is shaped `##proposal-shape`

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

**The size cost of agent-facing text is counted in the context of the sessions that load it, never
in the text's length.** A statement a session applies to its act costs that session nothing when
the text it loads delivers it, since the session holds it either way. A pointer the session must
follow costs more: the reference resolved, the location found and the target read, each in context
and in time, and the risk that the session acts from memory instead. A size cost exists only for a
session that loads a statement its act does not apply: the primer's text, in every session that
never meets its occasion, or the copy of a text that the build places in several texts, in a text
whose act does not apply it whole.

## Two files, sorted by whose text must change `##two-files`

Each finding goes to the file of the project whose text or code must change:

| file | holds |
| --- | --- |
| `<YYYY-MM-DD>-<project>-<subject>.md` | what the session did and the version it used, the findings on the project's own instructions, the project's side of an interaction, and the lines of the answer on caught slips that name its own instructions |
| `<YYYY-MM-DD>-<project>-<subject>-klarch-workflow.md` | what the session did and the version it used, the findings on the installed files and on the checker, the workflow's side of an interaction, and the answers to the standing questions except the lines of the answer on caught slips that name the project's own instructions |

`<subject>` names the session's work in a few words, in lowercase joined by hyphens, such as
`pin-move`. An interaction finding whose fix may fall on either side goes in both files, each
written from its own side.

The session proposes the subject, and the owner may change it on reading the files. Before writing,
check that neither name exists in the directory: a file is never overwritten, and two
retrospectives of one project on one day differ by their subject.

**The second file may become public.** It holds nothing of the project beyond what a finding needs
to be understood: no code, no names of the project's code items, no content of its documents beyond
the instruction quoted.

**Where the files go**: a directory outside the project, chosen by the owner. If the owner's
user-level agent configuration names one, use it. Otherwise ask, propose a directory under the
owner's home, and offer to record the answer in that user-level configuration, on the owner's word,
so later sessions find it. Never inside the project: committed, the files would enter its history;
ignored, they would be lost to the next clean.

## What becomes of each file `##what-becomes-of-files`

Give the owner the full path of each file, and never print either file into the conversation: the
owner reads both files at those paths, verbatim, and may edit them. Then, **on the owner's word
only, and where the owner directs**:

- **The project's file**: it stays where the files went until the owner hands it to an intake,
  usually in a later session and with other files, under
  `skill@knowledge-architect-retrospective-intake`.
- **The workflow's file**: it becomes an issue on the repository of knowledge-architect,
  <https://github.com/teoboutin/knowledge-architect>, opened with
  `gh issue create --repo teoboutin/knowledge-architect --title "<title>" --body-file <file>`.
  If `gh` is absent or fails, give the owner the path of the workflow's file, whose text is the
  issue's body, and the address of the repository's new-issue page.

Nothing leaves the machine without the owner having read it.

## What the installed skills expect of the owner `##expectation-sets`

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
