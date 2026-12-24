# Assessment · Discover worthwhile changes to an existing project

## Purpose and name · Q1420–1421

The owner wants a way to ask where the project could be better even
when nobody has proposed a change or identified a defect. Examining
a suspected complication and finding a good reason to keep it can
also settle where further effort would be worthwhile.

| Activity | Starting point | What someone wants to learn |
| --- | --- | --- |
| Investigation | An uncertainty | What can we establish and rely on? |
| Design | A problem or opportunity | What should we do about it and why? |
| Review | A contribution or proposal | What might be wrong with it? |
| Assessment | A concern about the existing project | Where would change be worthwhile? |

These activities can overlap. An investigation can stand alone.
Assessment gives someone the task of discovering opportunities even
when existing work satisfies all its requirements.

We favour Assessment. Audit can suggest a fixed standard and encourage
successive maintainers to add compliance procedures. A project working
against an external specification might want that name for a separate
activity. Improve could suggest a duty to implement what we discover.

## Choosing a question · Q1422–1423

An **axis** is the quality or concern worth examining. A **subject**
is the part of the project or use to start from. Vary either one.

| Axis | Subject | Question |
| --- | --- | --- |
| Simplicity | Worker orchestration | Which responsibilities could we return to the harness? |
| Performance | Documentation lookup | What work could we avoid repeating? |
| Knowledge integrity | Worker orchestration | Could someone replacing the implementation discover what it must preserve? |
| Methodology | Documentation lookup | Would contributors recognise when a lookup could help them? |

Try either direction or combine them.

- **Challenge the existing approach.** Look for failures, unnecessary
  costs and doubtful premises under actual conditions of use.
- **Explore alternatives.** Given what we know today, how else could
  we serve the purpose? Starting from the existing solution alone can
  hide opportunities that use different concepts or divide the work
  differently. A useful alternative need not expose a defect.

## How the owner proposes to work

- Start small enough to learn something that can change the next
  question. Follow a useful lead across the initial boundary or
  change direction as understanding develops.
- Combine investigation, review and design techniques. Avoid asking
  for a comprehensive analysis and a complete set of proposals before
  trying anything, then repeating the whole exercise until it converges.
- Often the useful result is a well-grounded issue. A repair or a small
  trial can also inform the next inquiry. Discovering a problem carries
  no general mandate to undertake a redesign.
- Look for new opportunities too. A substantially different approach
  can be worth investigating even if the current one fulfils its
  promises. Keep a promising lead distinct from a decision to pursue it.

## First published draft · Q1424–1427

Assessment replaces the Audit reference. Begin with a question that
can evolve. Let discoveries suggest further investigation, alternatives,
a trial, preservation, redirection or stopping. Systematic examination
serves questions whose answers depend on coverage. A large subject
alone gives no reason for a complete sweep.

The catalogue, Review, Investigation and local checker addition now
point to the method. Migrating a version-one Audit addition targets
the new method. The former reference itself was unreleased.

## Independent perspectives and opportunity issues · Q1428–1431

Use the investigator role with complementary questions. Start with
one or a small batch and let the results redirect the search. Divide
large collections where that helps. Preserve enough evidence, potential
benefit and uncertainty to judge whether a lead deserves attention.
Completing the proposed design is a separate undertaking.

The owner also suggested using independent perspectives during design.
We added a short cue under reframing a problem when alternatives share
an assumption. Broader design delegation remains open.

## Where to start · Q1432–1435

The method suggests questions on eight axes. A reader can combine
questions or bring a different concern. We kept the axes in prose
and reused existing investigator and reviewer roles. Projects can
add domain knowledge through their own handbook.

The two initial references cover assessing the knowledge record and
assessing methodology. Compare [what independent readings changed](migration-report.md#what-the-independent-readings-changed)
with the advice to follow a citation after a change of meaning.
The [Foundations reviews](foundations.md) informed the example of
an earlier promise missing from the discussion.

## Stopping and returning · Q1436–1438

An answer, diminishing prospects or a handoff to another activity
can conclude an assessment. Exhausting the available time can simply
interrupt it. Keep enough to resume substantial work here, including
reports in `material/`. No special register or report is required.
For recurring questions, choose between tracing earlier findings and
seeking a fresh perspective before comparing results.

The owner suggested `work` or `work-in-progress` because the directory
now holds temporary working documents that remain useful in history.
Assessment adds a reason to consider the change. Exploration may precede
any proposal.

At Q1439–1440 we chose docs/work/ for a separate change. A plan and
an assessment can differ only in how they began. An assessment can
lead directly into planning in the same document. Keep the internal
organisation free. Revisit the citation forms with the directory.
See `design@model@plan-document-kinds` for the forms we settled on later.

## Independent readings and next steps

The [instructions reader](material/assessment/instructions.md) and
[transcript reader](material/assessment/transcript.md) examined the
edition ending with the guidance on returning to an assessment.
They inspected the draft and examples. We have yet to observe an
assessment carried out under these instructions.

- Restored the comparison with other uses of time. A promising lead
  can remain even when another pass is a poor investment.
- Distinguished setting material aside while reading from removing it.
  Explained how to delay exposure to previous findings and how to
  interpret agreement when a reader has already seen them.
- Restored recurrence as a cue in the catalogue. Updated the checker
  addition, roadmap and guidance for describing affected records.
- The owner reported after Q102 that the cost of starting an audit
  repeatedly kept it from happening. That experience now informs
  `design@methodology@assessing-existing-work`. The earlier fifth
  pass in `design@methodology@convergence-count-scope` also explains
  why an empty report makes a poor stopping condition.
- `issue@methodology@audit-axes-beyond-the-design-record` preserves
  earlier applications. In particular, comparing a sample with the
  owner can expose a flawed standard that readers applied consistently.
  Try this where the standard itself is doubtful. We left the question
  of further guidance open. The performance axis also leaves the
  design of repeatable measurements open.
- No new inventory is needed to start. For a coverage claim, revisit
  the audit inventory of Query, since removed, before extending the tools.

Q1441 settled the [goal wording](foundations.md). The owner subsequently
approved the complete goals and Foundations reference. The
[discussion](README.md#where-to-recover-the-discussion) is preserved
in history. Keep the larger undertaking open.
