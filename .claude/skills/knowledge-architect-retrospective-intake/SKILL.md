---
name: knowledge-architect-retrospective-intake
description: MUST use when the owner hands this session one or more of the project's own retrospective files to act on — a `<YYYY-MM-DD>-<project>-<subject>.md` file, the findings of a retrospective on the project's own instructions — or asks what to do with the findings of such a file; and while an outcome of an analysis in docs/retrospective-reports/ is carried out, for what the analysis owes until it leaves. It runs on the owner's word. Covers checking each finding against the text as it stands, against the registers and the history, against the goals and the design, looking for a better fix than the one proposed, writing the analysis to a file, deciding each finding's outcome or putting it to the owner where it is the owner's, and the life of the analysis until it leaves. Not for running a retrospective, nor for the retrospective's workflow file, which goes to the workflow's repository, nor for the work an outcome rules, which its route's skill covers.
---

# Retrospective intake

Scope: the analysis of the findings of the project's own retrospective files, the outcome of each,
and the life of the analysis file until it leaves.

Not covered here:
- **running a retrospective**, and sending its workflow file to the workflow's repository:
  `skill@knowledge-architect-retrospective`;
- **the work an outcome rules**: an issue is opened under
  `skill@knowledge-architect-issue-tracking`; a finding handled now is handled under the skill that
  item g of `skill@knowledge-architect-retrospective-intake@what-to-establish` names for it. What
  the analysis file owes meanwhile is `skill@knowledge-architect-retrospective-intake@after-the-ruling`.

**The session decides each finding's outcome as `primer@question-authority` routes it**: it
decides what the goals, the record, the code and the sources settle. The owner rules on the rest:
most often a goal the finding would change, which goes to
`skill@knowledge-architect-goal-setting`; a fact only the owner holds, such as what a session would
have lacked without an addition about how an agent behaves; two fixes that both survive with nothing
ranking them; and a publication, as the outcome "sent upstream" says.

## What it takes `##what-it-takes`

- **In scope: the project's file of a retrospective**, `<YYYY-MM-DD>-<project>-<subject>.md`, any
  number of them at once. It holds the findings on the project's own instructions (P), the
  project's side of an interaction finding, and the lines of the answer on caught slips that name
  its own instructions. What each of the retrospective's two files holds is
  `skill@knowledge-architect-retrospective-intake@report-format`.
- **For grounding only: the workflow file of the same retrospective**,
  `<YYYY-MM-DD>-<project>-<subject>-klarch-workflow.md`, when it is present. An interaction finding
  has an id in each file, each naming the other; the workflow file gives the other side. Nothing of
  it is resolved here: its findings are the workflow's. It is written to only under the outcome
  "sent upstream".

A finding is cited by its id and its file's stem, in the form
`skill@knowledge-architect-retrospective@what-it-examines` gives.

## The retrospective's two files and its kinds of defect `##report-format`

Each finding goes to the file of the project whose text or code must change:

| file | holds |
| --- | --- |
| `<YYYY-MM-DD>-<project>-<subject>.md` | what the session did and the version it used, the findings on the project's own instructions, the project's side of an interaction, and the lines of the answer on caught slips that name its own instructions |
| `<YYYY-MM-DD>-<project>-<subject>-klarch-workflow.md` | what the session did and the version it used, the findings on the installed files and on the checker, the workflow's side of an interaction, and the answers to the standing questions except the lines of the answer on caught slips that name the project's own instructions |

`<subject>` names the session's work in a few words, in lowercase joined by hyphens, such as
`pin-move`. An interaction finding whose fix may fall on either side goes in both files, each
written from its own side.

An item is **unclear** when it could be read two ways, **missing** when the session could not
follow the workflow, or could not produce a document the checker accepts, without an instruction
that does not exist, **wrong** when following it produced a defect or a correction, and
**needless** when following it cost work that neither the session's result nor the instruction's
stated reason needed. A decision
the session made by its own judgement where no instruction covers it is not missing: the installed
text leaves that room on purpose, per `primer@room-to-judge`.

## Ground before judging any finding `##ground-before-judging`

1. **Read each file whole.** The session usually did not write it, so it knows of the reported
   session only what the file says.
2. **Note the version each file used**, from its version line: the main commit the session's tree
   contained, and the checker's version. A file whose version line names no commit is dated as
   item b of `skill@knowledge-architect-retrospective-intake@what-to-establish` says. Note the main commit you analyse against,
   `git rev-parse --short <main branch>`. A finding against an older commit or an older version of
   the checker may already be repaired.
3. **Cluster the findings.** One defect is often reported in several files, or as two findings of
   one file. A cluster, and a standing entry that several files meet, is analysed once, in the
   analysis of the first file by stem that holds it, and cites every id in it; the analysis of each
   other file holds a section that points there. That a
   finding recurs across sessions is evidence: say how many times. Give each cluster, and each
   finding left alone, an id in the grammar of an entry id: the search's subjects.
4. **Search the record with the received files as the work.** One search covers every file
   received together. Run it by the steps below, with each received file as its work, each id of
   point 3 as a subject, as its seeds the design heads and goals the findings name, or none, and a
   `--component` per Component whose text the findings name, since an intake plans no file: they
   decide the principles in scope and the declared registers read whole. The seeds are the findings'
   own citations, so the seed review contests none. Give the seed reviewer, beside the received
   files, the clusters and the findings left alone of point 3, written into a file of your scratch
   space: it reads that file, and opens a received file only where the file leaves a doubt. A proposed fix on a subject the files did not
   raise runs the search again, with the fix as its work, before its outcome is decided or put to
   the owner.

   **The record search** reads a selection of the project's record against a piece of work. The
   selection is computed by `cargo klarch worklist` from the search's **seeds**, the entries the work
   rests on or may change, each read with the entries that cite it and those it cites, and from its
   **pull-ins**, entries read alone. Its searchers, `agent@knowledge-architect-record-searcher`, each
   read whole the entries of one agent directory and give each a verdict. Run each command below
   yourself, from the project's root, and read what it prints: a command that exits 2 did not run, but
   where search step 5 says otherwise, and its last lines say why, an argument to repair among them.
   `<scratch>` below is a new directory of your scratch space, outside the project.

   **Edit nothing in the project's tree from the first step until the check of search step 5 passes**:
   the seed reviewer and the searchers read the tree while they work, so an edit made meanwhile reaches
   some of them and not others.

   1. **The title listing.** Run `cargo klarch worklist --titles <scratch>/titles`, with a `--seed` per
      seed, a `--planned` per planned file or a `--component` per Component, and `--seeds-from` at a
      design audit, as the occasion gives them. It writes `titles.md`: the seeds, numbered; the entries
      the search will read, each with the numbers of the seeds that select it; and every other entry,
      each by its title, an issue with its trigger and its re-entry point and a tripwire with its
      firing clause.
   2. **The seed review.** Dispatch one `agent@knowledge-architect-seed-reviewer`, with the files of
      the work, the path of `titles.md`, the occasion, and a new directory of your scratch space as its
      own. It judges on the listing alone and returns the seeds it doubts, each with its reason and the
      entries reached through that seed alone that still bear on the work; the entries the search would
      miss, each with what in the work meets it and whether the work changes it; and what it met
      outside its task. A reviewer that returns no lists is dispatched again: the search does not go on
      without them, since what it would have named is then missed with no report. Check each claim
      against the listing and the work as you check your own, then rule:
      - an entry the search would miss is a pull-in, read alone; make it a seed only where the work
        changes it, since a seed brings its neighbours into the search;
      - a doubted seed you gave with `--seed` and drop leaves the search, and each entry the reviewer
        names as reached through it alone and still bearing becomes a pull-in; a doubted seed you keep
        stays, and so does one `--seeds-from` gives, whose doubt the skill of the occasion rules on.
   3. **The work list.** Run `cargo klarch worklist --out <scratch>/search`, with a `--work` per file of
      the work, a `--subject` per subject, a `--seed` per seed, a `--pull-in` per pull-in, the same
      `--planned`, `--component` and `--seeds-from` as search step 1, and `--since` at a design audit.
      It prints one line per agent directory, `agent-<n>`, and its notices.
   4. **The searchers.** Run the saved workflow `knowledge-architect-record-search`, with the `args`
      `search`, `<scratch>/search`, and `agents`, every `agent-<n>` search step 3 printed. It
      dispatches one searcher per agent directory, in parallel, and returns per agent whether it wrote
      its report, or its report as `reportText` where the harness refused every write of it, and as
      `silent` each agent that returned nothing. Write each `reportText` whole and verbatim into its
      `<scratch>/search/agent-<n>/report.md` through a shell redirect, `cat > <path> <<'<delimiter>'`,
      with a delimiter the text holds on no line of its own: the harness can refuse a file named
      `report.md` written with the file tool. A text the harness cut short fails the next check, like a
      silent agent's empty report, and goes back with the others.
   5. **The check.** Run `cargo klarch worklist --verify <scratch>/search`. Exit 0: every report passes,
      and it wrote the outputs below. Exit 1, or exit 2 on a line of a report it cannot parse: each
      line that names the `report.md` of a directory `agent-<n>` is a finding on that report. Run the
      workflow again with `agents` the agents whose reports fail and `findings`, per agent, its lines,
      verbatim, as one text; then the check again. A check that stops on a line it cannot parse judges
      no report after it, so a later run can name a report the earlier one did not. Each report goes
      back at most twice: where one fails a third time, or the check exits 2 on anything but a report,
      the search fails, and you report it so, with the check's output. Repair no report yourself: its
      verdicts are its searcher's judgement.
   6. **The outputs.** The check writes into `<scratch>/search`:
      - `verdicts-<subject>.md` per subject: under `## Act verdicts`, each verdict you must reason over
        to act on, with its entry's text and every reference to it; under `## Light verdicts`, each
        `constrains` or `touches` verdict with the action `respect` or `none` and no `owner-question`,
        which asks the work only to keep within the sentence it quotes, as its line with its quotation
        and its reason;
      - `generated-lines.md`, one line per entry given a verdict other than `unrelated`, a seed's
        marked `(seed)` and a pull-in's `(pull-in)`, or, at a design audit, `gaps.md` and
        `fit-lines.md` in its place;
      - `closing-sections.md`, every report's `## Decided` and `## Met outside the task`.

      Read the verdict files yourself, or hand them to agents you dispatch: read each act verdict with
      its entry, and run `cargo klarch show <reference>` on a light verdict whose line looks like a
      downgrade. Check each verdict as you check your own claims, then act on it by its action, as the
      skill of the occasion says. Put each `owner-question` to the owner as `primer@question-authority`
      says. Carry each item of `closing-sections.md`, and each the seed reviewer met outside its task,
      into your own sections.

   **Where you cannot run the saved workflow**: inside an agent, which holds no `Workflow` tool; where
   the permission mode refuses the run; or without an opt-in for that tool, which a standing
   authorization in the user's or the project's instructions gives. Then dispatch at search step 4 one
   `agent@knowledge-architect-record-searcher` per agent directory yourself, in parallel, each with the
   prompt that the function `briefs` of the script of the saved workflow
   `knowledge-architect-record-search` builds for it, read from the script, and act on what each
   returns as search step 4 says; at search step 5, dispatch each agent whose report fails again the
   same way, with the prompt `briefs` builds from its findings.

   Read the verdict files the search's check writes, one per subject, as the steps above say,
   the agents you hand them to being those of
   `skill@knowledge-architect-retrospective-intake@intake-subagents`, and act on each verdict by
   its action:

   - `respect`: the proposed fix keeps within the quoted sentence;
   - `check-reversal`: a fix that would change the entry goes through
     `skill@knowledge-architect-decision-recording@reversal-check` before it is proposed;
   - `goal-setting`: a change of the goal goes through `skill@knowledge-architect-goal-setting`;
   - `new-argument-needed`: the design is proposed again only with a new argument, as item c says;
   - `close-with-the-work`: the commit that carries out the outcome closes the issue, per
     `skill@knowledge-architect-issue-tracking`;
   - `rule-before-work`: a firing, a trigger or a re-entry point the file meets takes a section of
     its own in the analysis, as `skill@knowledge-architect-retrospective-intake@analysis-and-ruling`
     says, and an outcome that depends on an issue waits for its answer.

   Read with `cargo klarch show <ref>` every other entry a proposal rests on or would change. The search finds what a grep per finding
   does not: a finding already recorded, a deferred issue whose trigger the file meets, a tripwire
   whose firing evidence the file carries, a design issue whose re-entry it meets, and a head or a
   goal a proposed fix would contradict or strain.

## What to establish for each finding or cluster `##what-to-establish`

The order is a suggestion; the content is not.

- **a. What it says.** What happened in the session, which text it blames, quoted, and the fix it
  proposes.
- **b. Whether it still applies.** Read the blamed text at the main commit the version line names,
  `git show <commit>:<path>`, then on the main branch as it stands, which holds the reported
  session's branch once it merged, and quote it, with its place written as a `path` reference, per
  `primer@where-knowledge-goes`, and its line in words. A version line whose commit the repository
  does not hold is read at the commit its `git describe` count gives on the main branch, and a file
  whose version line names no commit is matched by `git log -S '<phrase>'` on the instruction it
  quotes. The report is a claim about the text at its
  version, so it is checked like any claim about the code. A finding may be already repaired: name
  the commit, found with `git log -S '<phrase>'` or `git log --grep`. A report's own "repaired in
  the session" is a claim like any other, and is often wrong: find when the credited wording
  entered, with `git log -L` or `git log -G` on it, and compare with the session's work. A phrase
  searched in a commit message or in wrapped prose is matched across a line break.
- **c. Whether it is already recorded.** An issue or a tripwire, a design head, or a rejected
  design, from the search of `skill@knowledge-architect-retrospective-intake@ground-before-judging`. A proposed fix that already lost is not proposed again: an alternative counts
  as argued and lost only when a recorded reason covers it, per the record test of
  `skill@knowledge-architect-design@threads-and-states`.
- **d. Its kind.**
  - **a defect of the text**: unclear, missing, wrong or needless, as `skill@knowledge-architect-retrospective-intake@report-format` defines the four;
  - **a lapse of the session**: the instruction exists, is clear, and was not followed. What
    repairs it is the lapse rule of `skill@knowledge-architect-retrospective-intake@admission-rules`;
  - **about the owner's behaviour under an installed skill**: judged against the expectations
    below, those of every installed text and that skill's own; a finding on the project's own
    skill has no such test. A finding that two installed instructions leave no move satisfying
    both is never closed by citing an expectation;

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

  - **an observation**: a use that went well, or a behaviour not reproduced. It needs no action.
- **e. Its scope.** The goal it serves or threatens, from the project's goals home,
  `register@goal`; a finding on the installed text or on the checker has its scope in the
  installed text or the checker, and no goal of the project's. The
  owner of the fix: the Component or the location that owns the blamed text; or the installed
  text, which the project never edits, per
  `skill@knowledge-architect-agent-configuration@installed-files-never-edited`; or the checker.
  Whether the fix reverses a recorded decision, per
  `skill@knowledge-architect-decision-recording@reversal-check`: if it does, the fix is a reversal
  and goes through that skill. The record check of item f names the heads it would reverse.
- **f. A better fix.** Name the nearest rival to the fix the report proposes, and the fact that
  decides between them. Rivals worth looking for:
  - the same defect fixed at another site: the checker rather than the text, the installed text
    rather than the project's, or the reverse;
  - one fix for a whole cluster;
  - a fix where the instruction is delivered, rather than more instruction;
  - no change.

  The fix is shaped, and read against the record, as `skill@knowledge-architect-retrospective-intake@admission-rules` says: it is the
  standard of every actor that writes or judges agent-facing text.
- **g. Its route.** What handling it needs, which says what "now" would mean:
  - a text edit of the project's own agent configuration whose design is settled:
    `skill@knowledge-architect-agent-configuration`;
  - a decision, or one whose design is not settled: `skill@knowledge-architect-design`;
  - a change to the project's code: `skill@knowledge-architect-development` for its Rust code, and
    the project's own development procedure for any other code;
  - an issue only, when the work needs a branch of its own;
  - a fix in the installed text or in the checker: sent upstream;
  - nothing.
- **h. The proposal.** The action, its argument, its default outcome, and who holds it: the
  session, or the owner, with the kind of question that makes it the owner's
  (`skill@knowledge-architect-retrospective-intake@analysis-and-ruling`).

**Every verdict carries its evidence**: a quotation with its file and line, a command and its
output, a commit. A verdict without evidence is labelled an assumption.

## The standard on agent-facing text `##admission-rules`

The four parts of `skill@knowledge-architect-agent-configuration@admission-standard`, with the
rule on a text's size cost that the standard places after the shape of a change.

### The need test

Every statement in agent-facing text passes one test: **name the act of an agent following the
workflow that would differ without it**: what the agent does, when, where, or a fact it must use.
A statement for which no such act can be named is not written, and an existing one leaves as the
table below gives. The
unit is a sentence, or a clause when only part of a sentence fails.

- **Whose act.** Any agent that reads the text in its work counts, an agent that maintains the text
  or writes a brief from it included. A statement whose only reader is the text's maintainer is at
  most one sentence; in installed text it is a comment of the workflow's source, removed by the
  build, since no installing project maintains the installed text.
- **A reason** passes when it states the mechanism an instruction relies on or the failure it
  prevents, even when the instruction has no exception. A second reason for the same instruction
  passes only when it names another mechanism or failure. A sentence that narrates where an
  instruction came from or how it turned out fails: "learned by getting them wrong", "and it
  worked".
- **A duplicate inside one text fails while its twin stays.** A text is read whole once it is
  loaded, so a second statement of the same act adds none. The finding names the copy that stays:
  the one in the section whose subject it is. The primer and the root `CLAUDE.md` that imports it
  are one text, since both are loaded together, and the primer's copy is the one that stays. Across
  other texts, `primer@where-knowledge-goes` decides.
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
| it is maintainer-only, in installed text | moved to a comment of the workflow's source |
| it is maintainer-only, in a project's own text, and longer than one sentence | cut to one sentence |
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

**The size cost of agent-facing text is counted in the context of the sessions that load it, never
in the text's length.** A statement a session applies to its act costs that session nothing when
the text it loads delivers it, since the session holds it either way. A pointer the session must
follow costs more: the reference resolved, the location found and the target read, each in context
and in time, and the risk that the session acts from memory instead. A size cost exists only for a
session that loads a statement its act does not apply: the primer's text, in every session that
never meets its occasion, or the copy of a text that the build places in several texts, in a text
whose act does not apply it whole.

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
it is written; that skill, with `primer@design-heads`, judges whether it contradicts a head, adds a
member its argument does not cover, or earns text at all. One that strains a goal goes to the
owner, under `skill@knowledge-architect-goal-setting`. A rewording that changes no instruction is
not a decision.

## Subagents `##intake-subagents`

Agents may establish any of the items a to h, where the session judges that a piece runs better
apart, as `primer@dispatching-work` says.
Brief each with the findings, the files to read, this skill and each skill of the project that adds
to it, to load whole, the verdict files that the search of
`skill@knowledge-architect-retrospective-intake@ground-before-judging` wrote for those findings, and
a scratch directory of its own, never shared. An agent checks item c against those verdicts, and does
not search the registers again for it; the search for a proposed fix on a subject the files did not
raise is the session's. The session itself reads the goal each finding serves or threatens, whichever
agent establishes e. No subagent replays the reported session or builds a scenario of agent
behaviour.

## The analysis file and who holds each outcome `##analysis-and-ruling`

Write the analysis in docs/retrospective-reports/ at the project's root, as `<stem>.md`, where
`<stem>` is the received file's stem.

- A head: the received file's name, the version it used, the main commit analysed against, and,
  for each entry the search gave a verdict other than `unrelated` against a cluster or a finding
  this analysis holds, its line from `generated-lines.md`.
- **One section per finding or cluster**, headed by its ids and a short title, with a bullet per
  item of `skill@knowledge-architect-retrospective-intake@what-to-establish`, in prose. No table:
  the content of each item is too long to read in a cell. A finding that item b shows repaired, or
  item c shows recorded, takes only the bullets that establish it.
- **Every section ends with a `Default` line and an `Outcome` line**, whatever it proposes, no
  change included: a finding, a noted item, and a judgement on a standing entry. A standing entry
  the file may meet gets a section of its own: a tripwire that may have fired, a deferred trigger, a
  design issue's re-entry; whether it fired, and its response, are what its entry and the tripwire
  standard settle. The `Outcome` line holds one of:
  - `decided by the session: <outcome>. Ground: <the argument, with its references>`;
  - `for the owner (<the kind of question>): pending`, then, once the owner rules,
    `for the owner (<the kind of question>): <the choice>. The owner: "<the words, verbatim>"`.

  A section that points to a cluster analysed in another file has neither line: the outcome is
  given where the cluster is analysed, once, so that it cannot be given twice and differ.
- **The project file's lines on caught slips take one section, with one `Default` and one
  `Outcome` line for all of them and no analysis per line**: each line, verified against its file,
  is added with the file's stem and its main commit as a row of one issue entry of the project that
  tallies them by instruction, which the intake opens with its first row, and an instruction whose rows come from two project files or more,
  each no older than the last change of where that instruction is delivered, recurs under the lapse
  rule of `skill@knowledge-architect-retrospective-intake@admission-rules`, so the intake opens an
  issue on its delivery and moves its rows there.
- **A span the checker would refuse is quoted in words**, and an entry an outcome removes, renames
  or creates is named as `primer@where-knowledge-goes` says. A finding about a refused form tempts a
  quotation of that form, and the analysis then fails the check it reports on. The project's paths
  and entries are written in the checked forms, since the file is checked like any other.

Then give the owner the full path of each file, and in the conversation one line per section: its
ids, its kind of item d, the proposal in a few words, and who holds the outcome, "decided: <outcome>" or "for you:
<kind>, default <outcome>", or, for a section that points to a cluster, the file that analyses it.
The owner can add a fact, an argument or an intent to any
section, a decided one included, in the file or in the conversation, where the session copies it
into the section verbatim. The session weighs it as any other, decides the outcome again with the
new ground, or makes the section an owner item where the addition opens a question that is the
owner's. **For an owner item, propose that the owner rules by writing its `Outcome` line in the
file**: a ruling written beside its evidence is easier to give than one in the conversation, and it
lands in the record as written; a ruling given in the conversation is copied in verbatim. **Four
outcomes**:

- **handle now**: the finding's work lands in the branch of the intake, its design settled, or
  settled there on the bounded path of `skill@knowledge-architect-design`; it is handled once
  decided, on that branch, under the skill its route names. It needs no issue
  entry, and the proposal does not suggest one;
- **open an issue**: the work needs a branch of its own; name its anchor and its kind;
- **sent upstream**: the fix lies in the installed text or in the checker. Ask the owner whether
  the workflow file of the same retrospective was sent, and how, a fact only the owner holds:
  - not sent yet: the outcome is the session's; add the finding to the file, as a W finding for the
    installed text or a C finding for the checker, with the next number of its letter in that
    file, the two ids each naming the other, as an interaction finding's do. The owner reads the
    whole file before it leaves;
  - sent: the outcome is `for the owner (an action that cannot be undone)`. Write the text: for an
    issue on the workflow's repository, which
    `skill@knowledge-architect-retrospective@what-becomes-of-files` names, the edit of its body and
    a one-line comment naming the added finding, so that those who follow the issue see it; for a
    file sent with no issue, or an issue that cannot be edited, a new issue for the finding, as the
    retrospective opens one. Run `gh issue edit <n> --repo <that repository> --body-file <file>`,
    `gh issue comment <n> --repo <that repository>` or the new issue's command only on the owner's
    word. Where `gh` is absent or fails, give the owner the text and the address. The outcome is
    carried out once it is sent, which the message of the commit that carries out the analysis's
    last outcome says;
- **no change, with the reason**: a lapse, already repaired, out of scope, or an observation.

A question tool is not the way to collect a ruling: it shows a label, not the evidence and the
rival fix the ruling depends on.

## After the analysis is written `##after-the-ruling`

The analysis is committed as soon as it is written, under the project's own branch rules, owner
items pending; the message lists each outcome the session decided, one line each, and the message of
a later commit each outcome it decides or changes. The work proceeds on every default, a decided
outcome and an owner item's alike, except a part that rests on a goal to change, a contradiction or
an action that cannot be undone, which waits for the owner's word. An owner item's outcome counts as
carried out only once it is ruled, so the analysis cannot leave while one is pending.
**Before the branch that holds the analysis merges, list every `Outcome` line still pending**, with
`grep -rn -E 'Outcome.*for the owner \(.*\): pending' docs/retrospective-reports/`, and ask the
owner for those; the branch merges once none is pending.

The issues the outcomes open are opened, and the findings handled now are handled, in the commits
their routes need. The commit that carries out the last outcome, or a later commit of the same
branch, deletes the analysis, and its message names it by its path. History keeps it:
`git log -- docs/retrospective-reports/` lists every analysis.

Then mark each received project file the analysis carried out: a line at its head saying that it
was analysed and every outcome carried out, and that `git log -- docs/retrospective-reports/<stem>.md`
in the project finds the analysis. Where the owner's instructions name a place for handled files,
move it there; otherwise leave it where it lies. Never delete one. A marked file is not handed to an
intake again.

A finding handled now can turn out to need a design discussion and a plan. Its `Outcome` line is
then rewritten to name the plan document or the issue that now carries it, so the analysis can
still leave.

A file whose cluster other files point to leaves after them, or the commit that deletes it rewrites
the pointing sections, since their references would dangle.
