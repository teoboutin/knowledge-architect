---
name: knowledge-architect-bounded-work
description: MUST use once a design discussion on the bounded path of the design skill has converged, before the first edit of its work, and until that work is sent to review. Covers the task list that organises the work's tasks by activity before they are carried out, the load of each activity's skill when its tasks start, the admission of the premortem's acceptance criteria and, at the end of the work, the judgement of its causes by the decision-recording skill's section on them, and the check of every act the work owes before its review. Not for the discussion and the class of the work, which the design skill covers, nor for carrying out a plan document, which the plan-execution skill covers.
---

# Carrying bounded work

%% This skill is one activity, apart from the discussion that decides the work:
%% `design@agent-skills@bounded-work-carried-from-a-skill-of-its-own`.
Scope: bounded work, as `skill@knowledge-architect-design@bounded-work` classes it, from the
convergence of its discussion to the moment its review is sent.

**Not covered here**, each named where it lives:

- **The discussion, the class of the work and the premortem**: `skill@knowledge-architect-design`.
  A decision met during the work that fails the test of bounded work moves the work to the full
  path, as that skill's section `skill@knowledge-architect-design@decision-authority` says.
- **Each task of the work**: the skill of its activity, which the task list names, such as
  `skill@knowledge-architect-decision-recording`, `skill@knowledge-architect-development`,
  `skill@knowledge-architect-agent-configuration` and `skill@knowledge-architect-issue-tracking`,
  with the project's own skills that add to them.
- **The review**: `skill@knowledge-architect-review`.

## The task list {{slug:task-list}}

%% A text loaded at the session's start is applied at its end from memory, and an act it owes is
%% forgotten; a list the session wrote is read again, not recalled. The rival, a closing checklist
%% in the design skill, is loaded at the start with that skill:
%% `design@agent-skills@bounded-work-carried-from-a-skill-of-its-own`. No head records the list
%% itself, since this text alone states it. It is named apart from the work list of the record
%% search, which a bounded session also holds.
**At convergence, before the first edit, write the task list in your scratch space**, beside the
draft of the commit message: every task the work owes, grouped by the activity that carries it out,
each group naming the skill that governs it. Its tasks come from the converged design, from the
action of each verdict of the record search, and from what the project's own instructions ask of a
change, such as a changelog entry or a generated file, copied in from its root `CLAUDE.md`.

- **Load each group's skill when the group starts**, not at convergence for every group: a skill
  loaded early is applied from memory at its group.
%% The partition reads the rivals the discussion argued, which this session holds, and the heads
%% are written from its groups, so it runs before the first head, not at the commit that completes
%% the record: `design@agent-skills@decisions-partitioned-where-the-deliberation-is-recorded`.
- **The group of `skill@knowledge-architect-decision-recording` comes first**, since its reversal
  check comes before anything else; the partition step of
  `skill@knowledge-architect-decision-recording@head-writing` follows it: the decisions of every
  thread, grouped and each given its line, are written into the draft of the commit message before
  any head is written. An activity needed at two moments
  appears twice: its second appearance names the section to read again, such as the record of the
  bounded path in `skill@knowledge-architect-decision-recording@three-homes` before the commit.
- **Read the list again before each group.** Its order is a default: change it when the work
  changes, as when a fix met outside the task takes a commit of its own, per
  `primer@met-outside-the-task`, or a decision met during the work goes back to the design skill.
%% A list whose items are ticked is a state the session must keep current, and goes stale when it
%% is not: `rejected@agent-skills@ledger-written-during-discussion`. Acts read from the tree and the
%% commits need no such upkeep.
- **The list holds no marks of progress, and is never committed.** What is done is read from the
  tree and the branch's commits, as the check before the review does.

## The premortem's criteria and causes {{slug:premortem-outcomes}}

%% The admission sits here, at the end of the work, rather than in the design skill, whose act
%% names the causes and admits none: `design@agent-skills@tripwire-admission-test`. Judging a cause
%% and writing a tripwire apply the whole standard, which the decision-recording skill's section
%% hosts.
- **A cause whose firing would show the decision wrong, and that only the built code can check, is
  an acceptance criterion only where it meets conditions 1, 3 and 4 of the standard below**, and the
  change applies it as a test. No criterion is put to the owner.
- **At the end of the work, in the commit that records the decision, each surviving cause is
  judged on its wording then, and its outcome recorded**, a tripwire written or the condition that
  drops the cause, as `skill@knowledge-architect-decision-recording@ruled-tripwires` says, read
  again whole at the decision-recording group's second appearance, at the end of the task list.

The four conditions of the standard:

{{fragment:tripwire-admission.md}}

## Before the review {{slug:before-review}}

Before the review is sent, check each act against the tree and the branch's commits, not against
the list:

- **every task of the task list is done**, or the commit message says why it is not;
- **the record of the bounded path is where
  `skill@knowledge-architect-decision-recording@three-homes` puts it**, with every content that
  section lists, read again whole at this moment;
- **every premortem cause is listed with its outcome**, and each acceptance criterion has its test;
- **every factual claim of each commit message was checked against the tree its commit holds**, as
  `primer@verify-before-relying` says;
- **each issue the record search's verdicts close or narrow is closed or rewritten** in the work.

Then send the review, per `skill@knowledge-architect-review`.
