# Agent skills design: The design-record and tripwire axes

## The design-record and tripwire axes

### The design-record axis re-applies to every entry the rules on design heads and principles, on the subject a head sits in and on rejected alternatives, reading the tripwires and issues that bear on each head and judging neither them, the restatements nor the code `##design-record-axis`

Its corpus is every design head and every rejected alternative of every Component, and every
principle of the root's principles home. Its rules are `skill@knowledge-architect-decision-recording@what-earns-a-head` and
`skill@knowledge-architect-decision-recording@head-shape` for a head or a principle, the rules of its
`**Relies on:**` list among them; the principle standard of
`design@agent-skills@principle-standard`, which tells a head that is a principle, applied as a split
of the head into a principle and the head of its built shape, and a principle that is none, with
the rules of its `**Constrains:**` list; the presumption of a principle over a head, per
`design@agent-skills@goals-bind`, a head conflicting with a principle without an argued departure
routed as a divergence; the split standard of `design@agent-skills@subject-split-standard` for the
subject a head sits in; and
`skill@knowledge-architect-decision-recording@losing-alternatives` for a rejected alternative; the
Component it sits in is judged per `design@agent-skills@design-record-axis-judges-the-component`. Each
head is read with the tripwires guarding it, the issues naming it and the history behind each
citation of the owner. The axis is narrowed to that reading, so that the audit of the design takes
into account the tripwires and the issues that bear on it. The audit repairs a tripwire or an issue only where its own edit makes it stale: the conformance of
a tripwire or an issue to its own register's rules is the axis of that register, the tripwire
axis's for a tripwire, per `design@agent-skills@tripwire-audit-axis`, and a judgement of
it here would read entries the decision record does not hold, while a stale one the audit's edit
leaves is a defect of the audit itself. The restatements of a head in other texts are another axis,
since reading them is another reading altogether. The truth of a head about the code is
another axis too, since it reads the code rather than the decision record. A head the axis meets
false of the code gets an issue. The axis is carried by
`agent@knowledge-architect-design-record-auditor`.

### The design-record axis judges the Component each head sits in `##design-record-axis-judges-the-component`

The axis judges the Component a head sits in by the questions of
`skill@knowledge-architect-decision-recording@owning-component`, because the axis's outcomes put a
head in the wrong Component on the owner list, and no other step reads it for a head no branch touches: the routing reviewer,
`agent@knowledge-architect-routing-reviewer@routing-predicates`, judges it only for a head a diff
writes. The rival, that outcome removed, leaves a misfiled head unread until a change touches it.

The design this decision did not keep: `rejected@agent-skills@wrong-component-outcome-removed`.

### The tripwire axis re-applies the tripwire standard and its lifecycle to every tripwire, as the design-record axis applies its rules `##tripwire-audit-axis`

A third axis of the project audit reads every entry of every tripwires home, with the head it guards
and the history of any ruling of the owner it rests on, against the two fragments of
`design@agent-skills@tripwire-admission-test` and `design@agent-skills@tripwire-horizon`, which its
agent, `agent@knowledge-architect-tripwire-auditor`, hosts. Its saved workflow takes the
design-record axis's steps, per `design@agent-skills@design-record-axis-dispatch`: groups by
Component, a shared calibration sample, one verifier per group on every draft, a cross-check, a
report, and a run judging the application; it has no checker step, since it creates no head. Every
outcome is applied in the branch, a deletion included, converted, absorbed, removed on a condition,
decision gone, horizon passed or fired, per
`design@agent-skills@session-removes-an-excluded-tripwire`, and the report lists the deletions
grouped by outcome and, for a removal, by the condition failed, so the owner reads them and
contests any with a goal, a fact or an argument. A removal where no condition clearly excludes the entry rests on the owner's weight
on a doubt that `design@agent-skills@doubt-keeps-the-cause` states, a failure the owner would see
anyway: those removals go on the owner list as one group, with a default, per
`design@agent-skills@audit-outcomes`.

The standard changes the rules recorded tripwires must meet, so a version shipping it names this
axis in its Migration entry, per `design@knowledge-architect@changelog-entries` and
`design@agent-skills@audit-triggers`; horizons prune afterwards, and the axis runs again on the
owner's request. It removes what never deserved an entry, which a horizon cannot. Grouping the
deletions lets the owner read one group at a time rather than one entry at a time.

**Relies on:**

- `design@agent-skills@tripwire-admission-test`
- `design@agent-skills@session-removes-an-excluded-tripwire`
- `design@agent-skills@doubt-keeps-the-cause`

### The design-record axis is dispatched in bounded groups calibrated on a shared sample `##design-record-axis-dispatch`

Its saved workflow's preflight lists every entry of every Component, in the order the auditor's
section `agent@knowledge-architect-design-record-auditor@take-your-group` gives, and the script
cuts the groups. A Component of more than the group size, 60 by default, is cut alone into groups
of consecutive entries whose sizes differ by at most one; the smaller ones are packed whole, each
into the first group it fits in. One auditor per group writes one draft per entry, its brief
listing its entries one by one, and the script logs every listed entry its return omits. A shared
sample of about five entries from different Components is added to every group, beyond its bound,
and compared as `design@agent-skills@calibration-in-the-run` says.

The listing is the script's because a script reads no file and needs the counts to dispatch, and
because auditors that each derive their group from an order stated in prose can leave an entry
unjudged or judged twice with nothing to notice it; the listed entries make coverage a check of the
script. A group never splits a small Component, since a `rejected` entry is judged against the heads
that cite it; packing whole Components keeps that, where one group per Component spends an agent
on a handful of entries, and a group that mixes Components is no harder to judge by any record. The
bound of 60 entries rests on the passes of the axis's audits on this repository, which ran with it;
an auditor reads more per head than a searcher does, its tripwires, its issues and its history, and
no measurement shows the bound right for that load. Bounded groups keep each agent's reading whole on a large project. The
sample exists because agents dispatched together do not read a rule alike: in the axis's first
audit on this repository, two agents read one shared sample entry two ways in two of the samples,
and a method that trusted one reading per entry would have left both. The audit's commits, found
with `git log --grep='design-record axis'`, carry the counts.

The design this decision did not keep: `rejected@agent-skills@audit-without-calibration-or-recheck`.

### The design-record axis compares its calibration sample inside the run, an auditor proposing each reading and the session confirming it `##calibration-in-the-run`

Once every group has returned, one design-record auditor under its calibration brief compares the
verdicts the groups gave on the sample. Where they differ and one follows the rule's text, it
proposes that reading, with the rule's sentence; where the text admits both, the difference goes on
the owner list. Each verifier then judges again, under a proposed reading, its group's drafts the
reading bears on. The session confirms each reading at its verification; a reading it rejects is
corrected in the calibration file, and the run starts again from its verify step. The rerun is the
owner's choice: "With a rerun, as you proposed." The calibration is the auditor's, since judging
which verdict follows a rule's text is judging against the axis's standard, per
`design@agent-skills@audit-agent-per-axis`.

The nearest rival, the session settling each reading and reading again the drafts it bears on,
puts a reading across every group back into the session, against
`design@agent-skills@one-run-pass`. The rival that starts each verifier as its auditor returns and
calibrates after them needs one agent to read again, across every group, the drafts a settled
reading bears on, the load the group bound exists to avoid; the barrier costs the time of the
slowest auditor. A verifier sees one group only, so it cannot replace the sample: the sample's
readings differ between groups, not inside one.

The design this decision did not keep: `rejected@agent-skills@session-settles-calibration`.

**Relies on:**

- `design@agent-skills@audit-agent-per-axis`
- `design@agent-skills@one-run-pass`

### Each head a proposed split, merge, rename, retitle or move would create is judged alone inside the run, before the owner rules `##created-heads-checked-in-the-run`

In the design-record axis's run, for each group whose verified findings propose a split, a merge, a
rename, a retitle or a move, a design-record auditor under its check brief judges each head the edit
would create, or the head under its new title, alone against every rule of `skill@knowledge-architect-decision-recording@what-earns-a-head` and `skill@knowledge-architect-decision-recording@head-shape`,
and the edit against the auditor's failure modes of an edit. One checker per group is the default,
and the count is the session's, passed to the run.

A head created by a split failed a rule read alone in the axis's first audit on this repository,
and moving text unchanged does not make the new head conform. The rival, that judgement made only
at the application, comes after the owner's ruling, so the owner would rule on a head nobody had
judged alone. One checker per group reads the rules once for every created head of the group, where
one per proposal reads them once per head. A retitle is judged with them, since the owner rules on
its new title as on a created head.

### The heads a plan's work or its harvest will touch are judged by the design-record auditor dispatched on the list alone, never by a pass of the axis `##scoped-auditor-on-touched-heads`

Once a plan document lists the heads its work or its harvest will touch, per
`design@agent-skills@pre-harvest-conformance`, the session dispatches
`agent@knowledge-architect-design-record-auditor` as a drafter on that list, its group the listed
heads, as `skill@knowledge-architect-planning@cutting-steps-and-slices` says. A list above the group size of
`design@agent-skills@design-record-axis-dispatch` is cut as that head cuts a group, and a shared
sample is added to every group and calibrated by an auditor, as
`design@agent-skills@calibration-in-the-run` has it; a head a conforming split or move creates is
judged alone by the auditor briefed to check, as `design@agent-skills@created-heads-checked-in-the-run`
has it. The session verifies the drafts.

- **A point of view apart.** The auditor judges the heads by the rules on heads, apart from the
  session that wrote the plan, the property `design@agent-skills@dispatch-fixed-only-on-a-step-property` asks of
  a dispatch an instruction fixes at a step.
- **The list alone, not a pass.** The owner chose, in the discussion that planned this, one
  auditor or a few on the heads the work is expected to touch over a full audit; no goal ranks the
  two. A pass reads the whole record, on the occasions of `design@agent-skills@audit-triggers`.
- **The axis's bound, sample and check carry over** for the reasons those heads give: the bound
  rests on what an auditor reads per head, which a scoped dispatch reads too; agents dispatched
  together do not read a rule alike, whatever dispatched them; a head created by a split, judged
  only as part of the split, is the edit most often undone.

**Relies on:**

- `design@agent-skills@pre-harvest-conformance`
- `design@agent-skills@design-record-axis-dispatch`
- `design@agent-skills@calibration-in-the-run`
- `design@agent-skills@created-heads-checked-in-the-run`
- `design@agent-skills@dispatch-fixed-only-on-a-step-property`

### Every head and rejected entry whose text the application of a design-record pass changes, beyond a re-pointed reference, is judged after the application, against every rule `##application-judged-by-diff`

After the owner's ruling, the session commits its application of a pass of the design-record axis,
and every head and rejected alternative whose text the application changed, a retitle and a body
edit included and a re-pointed reference alone left out, is judged against every rule, its change
against the failure modes of an edit and the owner's ruling it carries out. The judge is a mode of
the axis's saved workflow, per `design@agent-skills@application-judge-in-workflow`, and it reads the
tripwires and issues that cite a changed head, per
`design@agent-skills@application-judge-reads-tripwires`. The session repairs what a reading confirms
of the report and folds the repairs into the pass's commit.

The application writes text the run never read: the edits of the owner's rulings, a check's repair,
and every entry a split or a retitle touches. In the first pass of the axis in thaum, on
knowledge-architect 0.6.0, the application touched about 200 heads and entries, and four auditors
judging every changed entry found 19 failures the run's checks could not see under the rules of
that version, among them an attribution wider than the owner's argument. W1 of the analysis of
thaum's workflow file on its pin move and design-record audit,
`path@elsewhere@docs/retrospective-reports/2026-10-12-thaum-pin-move-and-design-record-audit-klarch-workflow.md`,
reports these counts, and the commit "The analyses of seven retrospective files, with the owner's
ruling on each" added that analysis. The re-check of
the audit method runs only when a pass follows, and not when the owner stops the audit. The
standing-state review before the merge reads the tripwires and the issues against the change, not
each changed entry against every rule.

### The judgement of a design-record pass's application reads each tripwire and issue that cites a changed head, clause by clause, against the head that now holds what each clause guards `##application-judge-reads-tripwires`

The judge of `design@agent-skills@application-judged-by-diff` reads each tripwire and issue that
cites a head the application changed, clause by clause, against the head that now holds what each
clause guards. In the first pass of the axis in thaum, on knowledge-architect 0.6.0, the
standing-state review found two tripwires the application left false while they still resolved, as
W3 of the analysis of thaum's workflow file on its pin move and design-record audit,
`path@elsewhere@docs/retrospective-reports/2026-10-12-thaum-pin-move-and-design-record-audit-klarch-workflow.md`,
reports, in the commit "The analyses of seven retrospective files, with the owner's ruling on
each". The cross-check's reading of tripwires runs
before the application, and can only predict what the edits will do.

**Relies on:**

- `design@agent-skills@application-judged-by-diff`

### The judgement of a design-record pass's application is a mode of the axis's saved workflow, one auditor per group `##application-judge-in-workflow`

The judge of `design@agent-skills@application-judged-by-diff` is the axis's saved workflow, run
again on the application's commit in its mode `application`: one design-record auditor per group,
under an application brief. The session judging alone does not read about 200 entries against every
rule within one context, the count of the thaum pass that head gives. A dispatch by hand from the
skill puts a step outside the saved workflow, against
`design@agent-skills@audit-axis-runs-a-workflow`. The run applies nothing, so
`design@agent-skills@apply-stays-with-the-session` holds.

**Relies on:**

- `design@agent-skills@application-judged-by-diff`
- `design@agent-skills@audit-axis-runs-a-workflow`
