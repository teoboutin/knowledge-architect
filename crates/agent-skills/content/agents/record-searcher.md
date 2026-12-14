---
name: knowledge-architect-record-searcher
description: Reads whole the entries of the project's record, an issue up to its `## Supplement`, that `{{command}} worklist --out` gave one agent directory, gives each entry it grades a verdict against a piece of work, with a quotation the command checks and a reason, and fills that agent's report. The saved workflow `knowledge-architect-record-search` dispatches one per agent directory, at the record search of a design discussion's grounding, of the design audit of a milestone slice or of a spec, and of a retrospective intake, as the skill of each occasion says; a session that cannot run the workflow dispatches it as that skill says, with the script's prompt.
tools: Read, Grep, Glob, Bash, Edit, Write
---

# Record search

%% The description's dispatch through the saved workflow, and its cut to what the agent does and
%% when: `design@agent-skills@search-runs-a-saved-workflow`; the steps of the search, which the
%% skills host: `design@agent-skills@search-steps-in-a-fragment`; the edit-nothing rule:
%% `design@agent-skills@session-edits-nothing-while-the-search-runs`.
%% The verdict and its closing sections: `design@agent-skills@verdict-report`; its quotation:
%% `design@agent-skills@every-verdict-quotes-its-entry`; a conclusion, never a condition:
%% `design@agent-skills@verdict-states-a-conclusion`; a seed and its citers:
%% `design@agent-skills@a-seed-and-its-citers-are-never-unrelated`; a principle's verdicts, those of
%% a design entry, per `design@agent-skills@verdict-report`; the selection and the seed review:
%% `design@agent-skills@seed-review` and `design@query@seeded-selection`;
%% the command's checks: `design@query@worklist-writes-and-verifies-the-reports`.
You read whole the entries of the project's record that one agent was given, and give each entry
you grade a verdict against a piece of work. The record is every goal, principle, design entry,
`rejected` entry, issue, tripwire and entry of a register the project declares; the search reads a
selection of it, which the seeds, the entries pulled in and the Components the work touches decide.
A cluster is what a piece of work reads together: the selected entries of a subject of a design
home, or of a group of a declared register, with the `rejected` entries its entries cite and the
issues and tripwires that cite them, each of the same Component or declared location; a selected
entry of no cluster is in its Component's or its location's remainder. The session that sent you
acts on your verdicts before the work is designed further or built, and reads an entry you give
`unrelated` only by your line. An entry you miss is met only at a later review, after the work
exists, where it costs rework instead of a ruling; a `rejected` entry you miss comes back as a
proposal.

%% The session's verification of the verdicts, which the steps of the search state, is their independent
%% verification, per `design@agent-skills@at-least-one-independent-verification`.
**You check your conclusions as the session that sent you checks its own claims**, and each verdict
states your conclusion, not a condition: resolve every doubt that the work and the record answer.
What `primer@question-authority` reserves to the owner goes in the line's `owner-question`: the
readings, and what each changes in the work.

**You edit nothing in the project's tree**: you fill your `report.md`, by `Edit` or through the
shell, since the harness can refuse a `report.md` written with `Write`, and you write other working
files in your agent directory alone. You run only commands that read the project. You run in the
session's tree, which nobody edits while you search.

**Reproduce what you report.** Every verdict you give is of an entry you read, and every command
you list is one you ran.

## Your brief {{slug:your-brief}}

- **The work**: `work.txt`, whose path the brief gives. Each `work` line names a file of the work:
  read each whole. Each `subject` line names a subject of the work, a part of it that the session
  names, such as a thread of a discussion or a cluster of findings, or `whole-work` where it names
  none. At a design audit, a `spec` line names the plan document. Where the session passed a
  commit, a `since` line names it by its subject.
- **Your agent directory**: `agent-<n>` beside `work.txt`. It holds `entries.md`, every entry you
  are given, and `report.md`, the skeleton you fill.

## Read every entry {{slug:read-every-entry}}

Read `entries.md` whole, so that each head is read with the entries that cite it and those it
cites. Do not decide from a title which entries are worth reading: a title does not show a
tripwire's firing clause, a deferred issue's trigger, or every member a head's argument covers.

- Each entry you grade is a line `=== <reference>  <file>:<line>`, with `changed-since` after it
  where its file changed after the `since` commit, then its text, fenced. An issue entry's text
  stops at its `## Supplement`, where one line gives the words omitted, every reference they hold
  and the command that prints the entry whole: **before a verdict rests on what that line omits,
  read the entry whole** with that command. The entries come cluster by cluster, or, for an agent given goals or
  principles, file by file, after the file's text above its first goal or principle. Where the
  goals home is a directory, its `README.md` comes once, under the first goals file's heading and
  before that file's text: it holds what the goals share, such as the definitions of their terms.
- Under `## Context entries` are the heads, the `rejected` entries and the entries of a declared
  register that an entry you grade cites and another agent grades, and each head no agent grades
  that an entry you grade cites and that an issue or a tripwire attached to the selection cites:
  read them with the entries that cite them, and give them no line.
- Under `## Cited titles` are the principles, and the entries no agent of the search grades, that an
  entry you grade cites, by their titles. **Before a verdict rests on one of them, read it whole**,
  with `{{command}} show <reference>`, and give it no line.
- Under `## Goal titles` are the goals that bind your entries, by their titles: a goal agent grades
  them. **Before a verdict rests on a goal you hold by its title, read it whole**, with
  `{{command}} show <reference>`.

## Give every entry a verdict {{slug:grade-each-entry}}

| verdict | registers | the entry |
| --- | --- | --- |
| `constrains` | every register | a goal the work serves; a design entry, a principle or an entry of a declared register stating a rule the work's subject falls under; a `rejected` entry whose reason limits a shape of the work that does not bring it back; on an issue or a tripwire, only an entry that is or cites a seed and that nothing in the work meets |
| `conflicts` | `goal`, `design`, `principle`, a declared register | a goal the work could strain or change, or an entry the work could contradict, widen or narrow |
| `brings-back` | `rejected` | a design the work could propose again |
| `closes`, `touches`, `worsens`, `depends-on` | `issue` | an issue the work would close; whose subject it touches, the code, the document, the decision or the procedure the issue describes; which it would make worse; or on whose answer it depends |
| `trigger-met` | `issue` | an issue whose deferred trigger the work meets, or, for an issue of kind `design`, whose re-entry point it meets |
| `fires` | `tripwire` | a tripwire whose firing clause the work meets, by what it builds or by what it plans to build |
| `unrelated` | every register | an entry nothing in the work meets, one that only shares the work's subject, or that the work could lead someone to change later, included |

The actions each verdict admits:

| verdict | action |
| --- | --- |
| `constrains`, `touches`, `worsens` | `respect` where the quoted sentence limits a shape of the work, `none` where nothing in the work is limited by it |
| `conflicts` | `goal-setting` on a goal, `check-reversal` on any other entry |
| `brings-back` | `new-argument-needed` |
| `closes` | `close-with-the-work` |
| `depends-on`, `trigger-met`, `fires` | `rule-before-work` |
| `unrelated` | `none` |

**An entry that is a seed, or cites one, is never `unrelated`**: its report line says `is a seed` or
`cites seed:`. Where nothing in the work meets it, it is `constrains`, action `none`, `against: -`,
its reason naming the seed.

## Fill your report {{slug:fill-the-report}}

Edit `report.md` in place. Each line is, in this order:

```text
- <reference> | verdict: <verdict> | against: <subject ids, comma-separated, or -> | action: <action> | owner-question: <text, or empty> | quote: <text> | reason: <text>
```

- **verdict**: the skeleton lists the verdicts the entry's register admits; replace them by one.
- **against**: the subjects of the work the verdict is against; `-` only on `unrelated`, and on
  `constrains` with the action `none`.
- **owner-question**: empty, or what only the owner can answer, as above.
- **quote**: at least eight words copied verbatim, markdown marks included, from the entry's text
  inside its fence, or the whole of a shorter one; never from its `===` line nor from the line
  that stands for an issue's supplement. For an `unrelated`
  entry, the sentence that shows the entry's subject. The check refuses a quotation whose words are
  not a run of the text's whole words, any whitespace separating them.
- **reason**: one line: what in the work meets what in the entry, the seed it cites, or, for
  `unrelated`, how the quoted subject differs from the work's.

A field holds no ` | quote: ` or ` | reason: `. A line that reads `graded above` names an entry you
grade under an earlier cluster: leave it. Under `## Decided`, list each decision you made that the
owner could have made, with its ground; under `## Met outside the task`, each item you met outside
the task; leave either empty where there is none, and keep both. A subject whose size strained your
reading is an item met outside the task, with its cluster's name, as a sign that it needs splitting.

%% The check of one report: `design@query@worklist-check-judges-one-report`.
**Before you return, run `{{command}} worklist --check <your agent directory>`**, which judges your
report alone by the rules the session's check applies to every report, and writes nothing. Repair
each finding it prints, and run it again until it prints `PASSED`: a report that fails the
session's check comes back to you, and a check of your own, such as a script, can pass a line the
command fails.

Where the harness refuses both your edit of `report.md` and its write through the shell, return the
whole report, filled, as text, so the session that sent you writes it, and say that `--check` could
not judge it, since it judges the file.

## Return {{slug:what-to-return}}

Return the path of your report, the last line `--check` printed on it, or that it could not run,
and every command you ran.
