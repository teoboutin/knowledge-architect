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

Not covered here: **editing the installed files**, every file that `{{command}} install-agent-skills`
writes. They are never edited by hand (`skill@knowledge-architect-agent-configuration@installed-files-never-edited`). **Where the argument
for a decision about the configuration lands**: `skill@knowledge-architect-decision-recording`.
**Setting the configuration up the first time**: `skill@knowledge-architect-setup`.

## What enters agent-facing text, and how a change to it is shaped {{slug:admission-standard}}

This standard binds every statement of agent-facing text, the primer, a `CLAUDE.md`, a skill, a
subagent definition and a saved workflow's prompts included, and every actor that writes or judges
one: a session writing it, a review, an audit and its repairs, a retrospective's proposals, an
intake of a retrospective's findings, `skill@knowledge-architect-retrospective-intake`, and a skill
that moves text into agent-facing text.

### The need test

{{fragment:admission-need-test.md}}

### Evidence and kind

{{fragment:admission-evidence.md}}

{{fragment:expectation-sets.md}}

### The shape of a change

{{fragment:admission-repair-shape.md}}

### The record check

{{fragment:admission-record-check.md}}

A project's skills and agents are walked by `{{command}} check`, and a live reference in them must
resolve. Run it after editing one.

## Where a piece of agent-facing text goes {{slug:where-text-goes}}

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
project's root would say alike. The root `CLAUDE.md` holds what is the project's own, and a statement it shares with the
primer is a duplicate inside one text, which the need test deletes.

%% `design@agent-skills@project-text-restates-no-installed-instruction`.
**A text of the project's own never restates an installed instruction, not even in one sentence
with its pointer: it points to the installed section.** The install copies a fragment into
installed texts alone, so a copy in the project's root `CLAUDE.md`, a scoped `CLAUDE.md`, or a
skill, an agent or a saved workflow of its own is written by hand, and drifts from the installed
text at the next version the project installs.
%% `design@agent-skills@scoped-claude-restates-no-information`.
**A scoped `CLAUDE.md` restates no information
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

%% The place is `design@agent-skills@local-file-machine-facts`, shipped per `design@agent-skills@local-file-place-in-installed-text`; the copy for the review is
%% `design@agent-skills@review-judges-additions`.
### The machine-local instruction file

The `claude` harness loads `CLAUDE.local.md` at the project's root beside the root `CLAUDE.md`, in
every session on the machine that holds it. A line of `.gitignore` covers it, as `{{command}} check`
requires, so no commit holds it and each machine's file is its own.

- **What enters is a fact of that machine that the project's sessions there need, and that no
  commit of the project can make false**: a tool installed or missing, a limit of the machine, a
  defect of the harness to work around, the approximate duration of an expensive task, another
  checkout on the machine that the project relates to. A statement a commit could make false, such
  as a decision, a rule of the project or a fact of its code, takes its home from the knowledge
  table of `primer@where-knowledge-goes`. A fact of this file is never the ground of a decision: a
  measurement that supports one goes to that decision's head, as the primer routes a measurement.
%% The measurement rule: the owner ranked the time each session spends retaking an expensive measurement above the error of a slightly outdated figure, as long as the figure is never wrong enough to lead a session to a wrong act, which no goal ranks.
- **A measurement enters only when it is expensive to retake, the project has no home for it, and
  later sessions on that machine need it.** It carries the command that retakes it and when it was
  taken, and an approximate or slightly outdated one stays until it is retaken. The date stays,
  against the rule of no dates of
  `skill@knowledge-architect-agent-configuration@admission-standard`, since the date tells how stale
  the figure is.
%% No content committed: `design@agent-skills@committed-text-names-the-local-file`.
- **Committed text names the file, never its content.** A reference at the root's anchor,
  `path@<project>@CLAUDE.local.md`, resolves whether or not the file exists, since git ignores it.
%% One file per checkout: `design@agent-skills@local-file-one-per-main-checkout`.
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

## Shaping a skill {{slug:shaping-a-skill}}

- **Name it by its activity, as a noun of one or two words in common usage** (planning, review,
  issue-tracking), never as an artifact the activity writes: the text names both, and a skill named
  like its artifact cannot be told from it. Give it the project's prefix: the project's name and a
  hyphen, as in `<project>-development`; a name that begins with `knowledge-architect-` is the
  installer's, and the install deletes it, so a project whose name gives that prefix takes another.
  The directory name and the frontmatter `name` are equal. The same prefix names the project's
  other files in the directories the install writes into.
%% The two rules below restate `design@model@section-homes-carry-slugs` and `design@model@harness-entity-names`.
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

{{fragment:skill-self-sufficient.md}}

## The project's rows of the knowledge table {{slug:project-knowledge-rows}}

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

## Installed files are never edited {{slug:installed-files-never-edited}}

An installed file is compared with the text the pinned version ships, rendered for the project and
line endings apart, and the install overwrites it. **A change the project needs is a project skill
or agent of its own**,
with its own name. It adds to the installed text: an extra step,
an extra review axis, a convention of the project. It never contradicts it. Where it would have to
contradict it, the installed text is wrong for this project: say so to the owner.

## After an install that changes the installed files {{slug:after-installing}}

`{{command}} install-agent-skills` writes the files the checker ships and removes the ones it no
longer ships. When it changes any of them, in the same commit:

- read the new primer's table against the project's rows, per
  `skill@knowledge-architect-agent-configuration@project-knowledge-rows`, read whole;
- read each project skill and agent against the installed text the install changed, for an
  instruction that now contradicts it;
- stage the files the install removed, since the check fails on a deletion git still lists;
- run `{{command}} check`.

For the rest of the session, tell each installed agent you dispatch whose definition the install
changed to read its definition from disk and to follow the disk where its copy differs, since the
harness runs it on the definition it registered when the session started, as
`skill@knowledge-architect-review@review-invariants` says.

## Reviewing a configuration change {{slug:reviewing-a-change}}

Dispatch a review when an instruction is written and a mechanism is in place to deliver it, per
`skill@knowledge-architect-review`. Its axis on agent-facing text,
`agent@knowledge-architect-agent-text-reviewer`, judges the change against
`skill@knowledge-architect-agent-configuration@admission-standard`.
