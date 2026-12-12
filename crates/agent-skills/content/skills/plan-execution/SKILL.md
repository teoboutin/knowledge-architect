---
name: knowledge-architect-plan-execution
description: MUST use whenever a slice of a milestone is about to be implemented or lands, and when the work of a spec starts or lands. Covers carrying a plan document out - the grounding of a slice or of a spec, its design audit with its record search, the code-split scout and the heads its work touches, the sorts of a gap the audit finds, the claims and the reviews of the work, the report on each acceptance criterion and a criterion that fires, the harvest, the move of a landed slice's spec under its milestone's harvested/, and the deletion that ends a plan document's life. Not for writing a plan document, or a converged design into one, which the planning skill covers.
---

# Carrying a plan document out

%% This skill is one activity, apart from writing the plan document:
%% `design@agent-skills@plan-carried-out-by-a-skill-of-its-own`.
Scope: carrying a plan document out, from the grounding of each slice of a milestone, or of the
work of a spec, through its landing, to the move or the deletion that ends the document's life.

**Not covered here**, each named where it lives:

- **Writing a plan document**, its sections, its assembly and its reviews, and writing a converged
  design into one, as at a load-bearing gap of a design audit: `skill@knowledge-architect-planning`.
- **The design discussion** a design audit opens: `skill@knowledge-architect-design`.
- **Writing the code** of a step, its claims and its tests: `skill@knowledge-architect-development`
  for the project's Rust code, and the project's own development procedure for any other code.
- **Dispatching the reviewers**: `skill@knowledge-architect-review`.
- **Recording** what a landing establishes: `skill@knowledge-architect-decision-recording` for the
  decisions and the rejected designs, and `skill@knowledge-architect-issue-tracking` for the
  tripwires and the issues.
- **Auditing one aspect of the whole project**, which the design audit of a slice or a spec is
  not: `skill@knowledge-architect-project-audit`.

## Terms {{slug:plan-execution-terms}}

{{fragment:plan-terms.md}}

## The files of a plan document the work meets {{slug:plan-document-files}}

The layout of a plan document's directory, and what each of its files holds, is
`skill@knowledge-architect-planning@plans-layout`. These of its rules bind the work:

{{fragment:plan-layout-rules.md}}

## Working a slice, and the work of a spec {{slug:working-a-slice}}

The work of a spec follows this procedure too, as its paragraph "The work of a spec" says.

**Where the owner's word is awaited.** A default the plan documents list as awaiting the owner is
built as they write it until the owner rules on it, and its branch merges once the owner has, per
`primer@question-authority`. A scope change listed there does not start
before its ruling. A load-bearing gap of point 2 is not such a default, even where the message
that puts it to the owner names one: it stops the part of the slice point 2 says.

1. **Ground**: the Component's `CLAUDE.md`, its design home, its `rejected` home; then the
   milestone's `README.md` entire, then the slice's `README.md`, and the items of a
   `deliberation.md` that either cites where a shape's argument is needed. The issues and the
   tripwires, of every anchor, reach the audit through its search: it reads those its selection
   holds, and its seed review reads the trigger, the re-entry point and the firing clause of every
   other one.
%% The fit lines, one per entry given a verdict other than `unrelated`: a judgement that an entry
%% bears on nothing is the claim a later reader cannot check without it, and an entry that did bear
%% and was dismissed is the failure the search exists to prevent. The rival, no record of such an
%% entry, sent the transcript reviewer to report every unrecorded judgement as an item with no
%% outcome. The command writes them, per `design@agent-skills@record-searched-before-the-work`.
%% A fit and a gap, and what the audit reads: `design@agent-skills@design-audit-checks-fit`.
2. **The design audit.** Read the slice's entry and every decided shape it depends on against the
   code as it stands and against the design homes. List every gap: a shape the code refutes, a
   passage of a specification the entry did not read, a name the entry uses that the code does not
   have, a consequence the entry did not see, and **a standing entry the slice's planned code bears on**:
   a tripwire whose firing condition, or a `deferred` issue whose trigger, the planned code meets, and an issue of any kind the slice's code touches, closes, makes worse or depends on. A cause of the milestone document's premortem whose firing condition the planned
   code meets bears on it too: read it in the milestone document, since no register holds it before
   the harvest. Run the
   record search by the steps below, with as its work the milestone's `README.md` and the slice's
   `README.md`, and no other file, the subject `slice-audit`, `--seeds-from` the slice's
   `README.md`, as its planned files the files of the project that the slice's Builds name, the
   files its work will change or create, and `--since` the commit that last changed the slice's
   `README.md`, `git log -1 --format=%H -- <slice>/README.md`; for a spec, as its work and
   `--seeds-from` the spec's `README.md`, the subject `spec-audit`, as its planned files the files of
   the project that its steps' Builds name, and `--since` the commit that last changed it.
   `deliberation.md`, `search/` and `transcripts/` are never the search's work: the decided design
   carries every condition the search checks. `--seeds-from` takes as seeds the design entries and
   the declared-register entries the `README.md`'s section "What is already decided" cites, so a
   seed the seed review doubts is a gap of that section, sorted as the other gaps below.

   {{fragment:record-search-steps.md}}

   The search's check writes, beside the verdict file of its subject, `gaps.md`, each verdict other than `constrains` and
   `unrelated`, with its entry's text: read it, and sort each verdict into the sorts below as a gap;
   a `constrains` verdict is a fit. A gap whose entry `gaps.md` marks `changed-since` is on an entry
   the spec's design could not have read in its current text, since its file changed after the
   spec did. The audit's record is `fit-lines.md`, whole, the line of each
   entry given a verdict other than `unrelated`: in the message of the audit's commit, or, where the
   audit applies nothing in place, in the message of the slice's first commit; and, in that same
   commit, copied as `search/design-audit-<n>.txt` beside the audited `README.md`, the slice's or the
   spec's, `<n>` the next number of the design audits that `search/` holds. Nothing else the search wrote is committed, `gaps.md` included. A firing found at the audit is
   ruled before the code is written, where one found only by the review of the harvest reopens the
   harvest.
%% The scout and the notice again at each audit, since the code and the record move between the
%% plan's writing and its work: `design@agent-skills@design-audit-checks-fit` and
%% `design@agent-skills@code-split-scout`; the report is no file
%% of a plan document's directory, per `design@model@plan-document-directory`.
   Dispatch `agent@knowledge-architect-code-split-scout`, as its description says, with the
   `README.md` of the slice or of the spec as its work, since it reads the code from a point of view
   apart from yours: it judges the units that work writes into. Read the
   notices of the search's own `{{command}} worklist` run as the record side of
   `skill@knowledge-architect-plan-execution@splits-and-heads` reads them, over the audit's area.
   The scout reports signals and decides nothing: weigh each signal and each notice, and decide
   whether and how to split as the sorts below decide any gap, since each one the planned steps do
   not take is a gap, listed with the other gaps in the audit's commit message. The scout's report
   stays in your scratch space.
%% The scoped auditor again at each audit, against the rival of one run at planning alone: the
%% record moves between the plan's writing and each slice's work, so a head that conformed at
%% planning may not at the slice. This text alone states it, so it earns no head; the dispatch it
%% repeats is `design@agent-skills@scoped-auditor-on-touched-heads`.
   Dispatch `agent@knowledge-architect-design-record-auditor` over the
   heads the slice's or the spec's work or harvest touches, as
   `skill@knowledge-architect-plan-execution@splits-and-heads` says, since the record moves
   between the plan's writing and its work: each head it finds non-conformant that no planned step
   conforms is a gap. Sort each gap:
   - **Applied in place.** The gap has one answer the document's decisions already imply, or is a
     choice among shapes the document rules out all but one of. Apply the answer in place, in the
     milestone document or the slice's spec, wherever the shape it changes is written. Commit the
     amended documents and `search/design-audit-<n>.txt` alone, with a subject that names the slice's design audit in those words,
     and a message listing each finding: the gap, the answer and the decision it follows from, and
     the lines of `fit-lines.md`. Where the slice's first change sets what the per-commit gate
     requires, the amended documents end in that change's commit, committed with it or folded into
     it before the review, per `primer@branch-commits`, and its message carries the audit's subject
     and list. Earlier audits are found with
     `git log --grep='design audit'`.
     **An answer that relaxes a ruling of the owner, or turns it from its direction, is a scope
     change even when it is the one answer the document implies.** It is applied with the
     others, and also listed as a default awaiting the owner. A premise
     the session supplied to such a default is checked before the owner rules on it, per
     `primer@owner-word-premise`.
   - **A change to the slices.** An audit that finds the work needs another slice, or a slice split
     or reordered, writes each new slice's spec with its harvest row, adds the slice to the
     implementation sequence and the order rationale, and moves into its spec the design it takes
     from other slices, so that each shape keeps one home. It changes a sequence the owner ruled on, so it is a scope
     change, listed and ruled as above.
   - **A choice between shapes.** The gap is a choice between two or more shapes, none of which the
     document rules out, and it defeats no decided design: the rest of the slice does not rest on
     it. It is put to the owner in the form of the paragraph after these sorts, as a default
     awaiting the owner, built as written, and the branch merges once the owner rules, per
     `primer@question-authority`.
   - **Load-bearing.** The gap is material, or needs a ruling the document marks as the owner's.
     Record it in the slice's spec as open at the audit, with the discriminating fact, stop the
     part of the slice that rests on the decided design the gap defeats or on the ruling the
     documents reserve to the owner, and open a design session with the owner under
     `skill@knowledge-architect-design`. The rest of the slice is built on the decided design as
     it stands.
     - A gap whose ruling the document marks as the owner's, and whose shapes can be stated in
       full, each with its consequence, takes the form of the paragraph after these sorts, and waits
       for the ruling.
     - A gap that defeats a reason, a premise or a criterion a thread closed `approved` or `argued` rests on needs the
       full session. Its converged design goes into the milestone's documents under
       `skill@knowledge-architect-planning`, loaded then, by the rule of
       `skill@knowledge-architect-planning@spec-contents`, on a branch of its own merged before the
       part that stopped, and owes the reviews of `skill@knowledge-architect-planning@plan-reviews`,
       which says how the slice's branch then moves onto the main branch.

     The part that stopped resumes from the ruling or the converged design.

   A choice among shapes that can be stated in full, each with its consequence, is put to the owner
   in one message, with a default; several such gaps go in one question, each under a label,
   `Q<n>`, since each is written in place as a thread with its slug. The slice's documents exist, so
   the ruling is not left to a commit message as the bounded path would leave it: it is written in
   place in the milestone's documents by the rule of
   `skill@knowledge-architect-planning@spec-contents`, as a thread attributing the owner's ruling as
   `skill@knowledge-architect-plan-execution@owner-attribution` says,
   like the audit's other answers, and the audit's commit lists it among its gaps. It is no
   converged design session, so it owes no new review of
   `skill@knowledge-architect-planning@plan-reviews`.
%% The pointer to the primer's section answers its dilution in a long session, per
%% `rejected@agent-skills@head-rules-whole-in-primer`: implementation starts at this point.
3. **Claims, tests, implementation, gates, commits**, per the project's development procedure. The
   commits name each claim of the spec with its test and its outcome, how the test was shown to fail
   against a wrong implementation, and of any claim whose test cannot yet do so, why not. A claim
   that holds over every site of a corpus is tested by reading the corpus: a phrase search is a lead,
   which misses a phrase split over a line break and a site written in other words. Who carries
   the implementation, the session or an agent it dispatches, is judged as
   `primer@dispatching-work` says.
4. **Review of the work at its checkpoints**, per `skill@knowledge-architect-review`, at the
   moments the skill of the activity that produced it names, such as each checkpoint of
   `skill@knowledge-architect-development` for code. It is not the review before the merge, which
   point 6 holds. A repair lands as `skill@knowledge-architect-review@what-review-leaves` says.
5. **The report** on each acceptance criterion judged at this slice, as
   `skill@knowledge-architect-plan-execution@acceptance-criteria` says.
6. **The harvest**, per the harvest row of the slice's spec, and, at the milestone's last slice, the
   harvest row of the milestone document itself, which this harvest completes before the
   milestone leaves: the decisions and the losing
   alternatives under `skill@knowledge-architect-decision-recording`, then the premortem's causes, judged and
   written as `skill@knowledge-architect-decision-recording@ruled-tripwires` says, and the issues under
   `skill@knowledge-architect-issue-tracking`. Load `skill@knowledge-architect-decision-recording`
   before the harvest writes into a design home: it delivers what earns a head and how it is shaped, the thread's slug and its
   mapping included. The row names what is judged; the entry tests and the tests for a losing
   alternative decide whether each decision and each alternative earns an entry,
   `skill@knowledge-architect-decision-recording@when-recording-happens` whether its work has landed,
   the rules on a head's shape
   decide how the decisions are cut into heads, and they govern where the two disagree: an item of the row the tests or that section exclude is named in the harvest's commit,
   with the test or the rule it fails. Where a design home is a directory, a new subdocument is
   linked from its README. A head the harvest touches that the plan's list did not name owes, in the
   harvest, what `skill@knowledge-architect-decision-recording@head-writing` says a head that list
   missed owes, and is named in the harvest's commit as missed by the list. **The harvest's review is the review before the merge**, as
   `skill@knowledge-architect-review@review-axes` defines it and says what it owes: the harvest
   writes the record the decision-record, routing and standing-state axes judge, so the review of
   point 4 cannot see it.
%% What the slice built leaves the milestone: `design@agent-skills@slice-built-design-leaves-the-milestone`.
7. **The slice's spec is harvested** in a commit of its own, after the review before the merge has
   read the tip that holds it, as `skill@knowledge-architect-plan-execution@plan-document-leaves` says. The
   same commit deletes from the milestone document what the slice built, rewriting none of it: the
   decided design the harvest row names, its lines of New names, in one place, its rows of "What is
   already decided", its premortem causes the harvest judged, and "What the work is" at the sites
   no remaining slice touches. A passage that also states what is still to be built, such as "What
   the work is" at a site a later slice touches, or a heading that names both, keeps only that part,
   amended in place where the landing changed it. Where a text left in the milestone relied on what
   is deleted, it cites the heads the harvest wrote in its place; no list of what the slice landed is
   written. The same commit adds to each later slice's spec, in its own "What is already decided",
   the heads it builds on that the spec does not cite yet, since that section seeds its audit. The
   deletion waits for this commit because the review before the
   merge reads the milestone document as the harvest left it.

%% A spec of several steps on one branch, with no stated procedure, cannot tell which points of a
%% slice's procedure apply to which part of its work. Its audit reads the design against the tree as
%% it stands and recovers what a session that did not witness the discussion lacks, so a spec
%% implemented by the session that wrote it, on an unmoved main branch, likely gives it nothing to
%% find. The rival, an audit for every spec as for every slice, costs a reading with nothing to find;
%% it is the first candidate of `issue@agent-skills@a-spec-worked-without-its-design-audit-missed-a-critical-gap`,
%% which reopens this condition.
**The work of a spec** takes the same points once, for the whole spec, on the one branch of its work:

- point 1, the grounding;
- point 2, the design audit, only when the work does not start in the session where the discussion
  converged, or when commits other than those of the branch that wrote the spec have landed on the
  main branch since the spec was written. Otherwise the session goes straight to the work, since the
  design was read against the tree as it stands;
- point 3, the claims and checks of each step;
- point 4, the reviews at the checkpoints of its steps;
- points 5 and 6, the report and the harvest, in the commits that land the work;
- point 7, the deletion of the spec's directory, in a commit of its own after the review before the
  merge, as in `skill@knowledge-architect-plan-execution@plan-document-leaves`.

Where a point names the milestone's or the slice's `README.md`, the work of a spec reads the spec's:
its defaults, its threads, its harvest row, and the design audit its commit subject names.


## Attributing the owner {{slug:owner-attribution}}

%% A design audit writes the owner's rulings as threads: `design@agent-skills@one-home-for-head-rules`.
{{fragment:attribution.md}}

## Splits and heads the work needs {{slug:splits-and-heads}}

At a design audit, a split or a head the planned steps do not take is a gap, sorted as
`skill@knowledge-architect-plan-execution@working-a-slice` says; these rules decide it, and the steps
that carry it.

{{fragment:plan-splits-and-heads.md}}

## Acceptance criteria at the work {{slug:acceptance-criteria}}

%% A firing: `design@agent-skills@criterion-ruled-at-reopening`; a recurring criterion at the
%% leaving: `design@agent-skills@acceptance-criteria-in-the-document`.
An acceptance criterion of a plan document names the decision it guards, the step or the slice that
judges it, and the observable that fires it, as `skill@knowledge-architect-planning@acceptance-criteria`
says.

- **At each landing**, the messages of the commits that land it report on every criterion judged
  there, one line each, naming it as #<id> beside a citation of the whole plan document, per
  `skill@knowledge-architect-planning@spec-contents`: the decision guarded, fired or not, and the evidence.
- **A criterion that fires** leaves the document at once, as a reopened decision: its firing opens
  a design discussion with the owner on the decision it guards, under
  `skill@knowledge-architect-design`. There, the measurement says whether the decision failed, the
  argument settles the shape that replaces it where it can, and the owner rules its forks. The part
  of the work that rests on that decision waits for the discussion, and the rest goes on. A
  criterion is judged by its observable,
  wherever the observation was made: one that a later review or test shows firing after a landing
  reported it as not fired is reported as fired in the next landing commit, which names the earlier
  report as superseded.
- **When the document leaves**, the landing that deletes it reports on every criterion once more.
  One that did not fire and recurs at later work is judged as a cause by the standard below, and
  written as `skill@knowledge-architect-decision-recording@ruled-tripwires` says, or, where an
  entry already guards the same premise, folded into it. One that is spent, or that the standard
  drops, is deleted with the document.

The standard a recurring criterion is judged by:

{{fragment:tripwire-admission.md}}

{{fragment:tripwire-standard.md}}

## When a plan document leaves {{slug:plan-document-leaves}}

%% A slice harvested rather than deleted: `design@agent-skills@harvested-slice-kept`; a spec and the
%% milestone's directory leaving whole: `design@agent-skills@spec-or-milestone-leaves-at-landing`.
**A spec or a milestone is deleted, its whole directory, in a commit of its own, once its last
harvest is complete and the review before the merge has read the tip that holds it, and that
commit's message cites it by its kind**, `spec@plans@<id>` or `milestone@plans@<id>`, which
resolves against the commit's parent. The reviewers of that review, the transcript reviewer's
search included, read the document in the tree they judge, and a mapping a harvest row states is in a
tree `git log -G` reads.

**A slice's spec is harvested when its slice lands**: its directory is moved under its milestone's
`harvested/`, `git mv <milestone>/<slice> <milestone>/harvested/<slice>`, in a commit of its own
after the review before the merge has read the tip that holds it, whose message cites it as
`spec@<milestone>@<slice>`, which resolves against the commit's parent. The move changes nothing in
the slice's files: from that commit on they are frozen, and they leave with the milestone's
directory. The same commit re-points the milestone document's link to the slice, to
`harvested/<slice>/README.md`, writes the milestone's `index.md` again with
`{{command}} index`, which lists the slice as harvested, and repairs each citation of the slice, or of an item it defines,
from outside the milestone's directory, as the paragraphs below say of a leaving document's
citations, since the checker refuses them once the slice is harvested.

The milestone leaves once its last slice has landed and every default it lists is ruled: in a
commit that deletes its directory, the last slice's spec with it, or, where a default is still
unruled then, after the last slice is harvested, in the commit that records the last ruling.

Before deleting a plan document or harvesting a slice:

- every harvest row of the document is done;
- every acceptance criterion has been reported on, and has become a tripwire or left (`skill@knowledge-architect-plan-execution@acceptance-criteria`);
- what the document established is in the design homes and the registers; what stayed a guess
  leaves with it;
%% Later consequences: the work they hand on is neither a decision built nor a guess, so neither of
%% the two bullets above carries it, and deleting the document would take it out of every tree.
- each of its later consequences is in the issue entry or the plan document of the later work it
  names, or in a `todo` issue opened for it where that work has neither, or a `deferred` one if an
  event gates it;
- every default the document lists as awaiting the owner is ruled, since a choice the owner has not
  made must not stay on the main branch, per `primer@question-authority`;
- its row of the roadmap, if it has one, is removed (`skill@knowledge-architect-planning@spec-or-milestone`).

**A citation of the leaving document from another plan document dangles**, and so does a
citation of a harvested slice from outside its milestone. The session that meets
it, the one deleting the document or harvesting the slice, or the one rebasing the citing
document's branch onto that commit, does two things in one commit:

- it removes the citation from the citing document;
- it opens a `question` issue in the root's issue register, under
  `skill@knowledge-architect-issue-tracking`: does the citing document still hold now that the
  leaving document's work is built, accounting for deviations or other unplanned happenings? It is
  answered by reading the citing document against what the leaving document harvested. The
  issue cites the citing document, so it cannot outlive it, and its `Why it matters` cites the
  leaving document's harvested design entries, since the leaving document no longer exists. For a
  milestone, its next slice's audit reads the issue.

A milestone's own documents count as one plan document: a harvested slice's spec still resolves
from inside its milestone's directory, so its milestone document and its sibling specs keep their
citations of it, and no `question` issue is opened.

Any other citation of the leaving document, from an issue, a design head or a `CLAUDE.md`, dangles
too, and `{{command}} check` reports it: the deleting or harvesting commit repairs each, as
`skill@knowledge-architect-issue-tracking` says of a sentence whose reference dangles, and an issue whose
subject was the leaving document closes with it.

A reader who needs the deliberation later finds a harvested slice's under its milestone's
`harvested/` while the milestone is open, and every deleted document's in history:

```sh
git log --diff-filter=D --name-only -- docs/plans/         # every deleted plan document's files, with their commit
git show <commit>^:<path of the file>                       # a file as it stood before deletion
```
