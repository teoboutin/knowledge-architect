# Does the Assessment work keep faith with the discussion?

This report compares the owner discussion of Q1415 to Q1438 with the six
commits after dc693974e, ending at 94ee2e582. It also examines the goals
repair, the maintained design and the working document for what a later
contributor could rely on. Q numbers locate numbered proposals and replies.
L numbers belong to the archived discussion, which can be recovered with the
commands under “Where to recover the discussion” in
docs/plans/engineering-knowledge/README.md. The exchange from Q1395 onwards
was supplied to me as a local extract and has no committed copy yet.

## Conclusion

The result is faithful in substance. Every reply from Q1418 to Q1438 has a
matching change. I found no decision reversed and no agent proposal recorded
as agreed when it was not. Axis and subject are separate, small inquiries are
the default, alternatives get the same standing as defects, and an issue can
be the whole result.

I found no reason to withdraw any of the design. Seven points deserve
attention before integration. The first three matter most.

| | Point | Nature |
| --- | --- | --- |
| 1 | The owner's earlier account of audits, and an open issue about axes, were neither used nor mentioned | Demonstrated omission, partial loss of reasoning |
| 2 | The published stopping advice is narrower than what the owner agreed at Q1436 | Demonstrated defect in the method |
| 3 | The goal repair removed another clause without telling the owner | Demonstrated omission, small effect on meaning |
| 4 | The working document gives the wrong reason for renaming the plans directory, and the idea has no lasting home | Demonstrated misattribution |
| 5 | The working documents contradict what has been settled and name no next step | Demonstrated defect in the plan |
| 6 | Whether the complete goals were ever reviewed as a collection is no longer tracked | Demonstrated loss of an open item |
| 7 | The performance axis has less support than the owner may believe | Qualified claim, small |

## Findings

### 1. Earlier experience was listed for examination and then left there

**What existed.** Three sources bear directly on this redesign.

- At L32151 the owner set out a roadmap. Its item on reworking the design
  audit asks for pruning before analysis, less procedure and small batches of
  explorers whose findings are reported and applied before the next batch. It
  gives a concrete reason. Audits kept being postponed because the cost of
  starting one was too high.
- `issue@methodology@audit-axes-beyond-the-design-record` is still open. It
  lists axes the owner named earlier, including consistency of the design as
  a whole and alignment of the implementation with design and goals. It
  leaves open whether an axis should judge that goals are met. It also holds
  three worked audits and their lessons. One is that the owner's reading of a
  sample of verdicts can expose a wrong test, which agents applying that test
  cannot. The issue asks to be reconsidered when the audit is redesigned.
- docs/plans/engineering-knowledge/migration-report.md, lines 403 to 406,
  asks that Audit decide whether ordinary partitions plus validation replace
  the unused audit inventory function.

**What happened.** Lines 118 to 125 of
docs/plans/engineering-knowledge/audit.md still list the roadmap and the cost
of starting an audit as things to look into. None of the later messages to
the owner reports doing so. The one piece of history the owner heard about
was the count from the fifth audit pass, which is accurate. The issue is
absent from the working document, the design subject and the exchange. At
Q1433 alignment with project purposes was offered as the agent's own point
of interest, without saying the owner had raised a closely related axis
before.

**Why it matters.** The owner had just said they expected little to recover
from history. That expectation was left uncorrected although a dedicated
issue existed. The agreed method happens to point the same way as the old
account, so the omission did not lead to a wrong design. Three things are
still at risk.

- **The cost of starting.** The new design subject,
  `design@methodology@assessing-existing-work`, says a predetermined sweep
  can waste effort. It omits the observed consequence, that expensive audits
  were not started at all. A maintainer adding a modest preparatory step
  would not learn that such steps once stopped the activity.
- **Applying as part of the loop.** The owner described finding, applying and
  iterating at L32151 and again when proposing this method. The table under
  “Let a discovery change the next question” in the published method offers a
  small comparative trial. A finished improvement that informs the next
  question appears in the working document at lines 55 and 56 and not in the
  method. Q1426, which the owner accepted, also speaks of trying a change to
  learn from it, so this is a narrowing and no contradiction.
- **The open issue.** It directs readers to an audit reference that no longer
  exists and to a redesign that has now happened. Its proposed resolution is
  a design discussion per axis with its own agent and workflow, which
  conflicts with Q1435. Someone picking it up could rebuild what was just
  retired.

The second item under “Priorities and experiments” in docs/roadmap.md already
plans to audit a few subjects at a time. It is a natural first use of
Assessment and nothing connects the two.

**What would settle it.** Tell the owner that this material exists. Then
narrow or close the issue, keeping the lessons that still help, and record
the cost of starting in the design subject. The inventory question can go to
the owner or to an issue under Query.

### 2. The method tells readers to exhaust their leads

**Where.** Lines 177 to 183 of
.knowledge-architect/handbook/methods/assessment.md, from
crates/knowledge/methodology/src/handbook/bundle/assessment.md.

**What was agreed.** Q1436 gave diminishing value as a reason to stop. It
applies when the most promising leads have been examined and other work would
benefit the project more. The proposal also explained that an assessment may
always find another opportunity, so waiting for none makes little sense.

**What was published.** The matching reason is that the reader has “run out of
promising leads”. The comparison with other work is gone. So is the
explanation that a further opportunity will usually exist.

**A case where the difference matters.** An assessor of the importer has
examined the two best leads and still holds five plausible smaller ones. Under
Q1436 they may stop because other work matters more. Under the published text
they have not run out, have not answered every question and have not reached a
design choice. The opening question about what another pass would change helps
a little, but each small lead could change what they do next.

This is close to the behaviour the owner wanted to leave behind. The
rationale does survive in `design@methodology@convergence-count-scope`, which
says that waiting for an empty report may mean waiting forever. A reader of
the method sees no part of it, and the new design subject neither explains
the reasons for stopping nor links there. The method source cites that
subject only in a comment on another section.

The working document has the better wording at lines 106 to 108, where it
speaks of diminishing prospects. That document will retire.

**What would settle it.** Restore the comparison with other work and say
plainly that remaining leads are normal. Explain the choice in the design
subject.

### 3. The goal repair repeated the omission it was meant to fix

**Where.** `goal@methods-and-project-knowledge` in docs/goals.md, changed by
90d4151f8.

**What the owner heard.** Q1418 reported that an introductory paragraph had
been removed without mention. It proposed restoring the words about deciding
what to change, keep and question within the goal. The owner agreed. The next
messages said the wording would be restored and then that Q1418 and Q1419
were recorded. They showed neither the new text nor any other change to it.

**What changed.** The edit replaced a clause and added nothing alongside it.
The goal used to say that each new investigation, design and review can build
on what the project has learned. It now names those three activities as places
to use knowledge when deciding what to change, keep or question. The commit
title speaks of supported use of the methods and opening the Audit
discussion. It does not mention a goal, and the commit has no body.

**How much was lost.** Little. Deciding from accumulated knowledge largely
implies building on it, and `goal@preserve-project-knowledge` states the
cumulative benefit directly. I think the new wording is better. Questioning
earlier choices is now explicit, as intended.

The concern is the handling. The goal is the text with the most authority in
the project. The Foundations reviewer brief asks whether the owner saw and
accepted what disappeared, a check added in response to the previous review.
Here the owner approved an addition and received a replacement.

**A smaller question about the same sentence.** It names investigation,
design and review. Implementation was never listed, and Assessment has since
become an activity of its own that depends heavily on accumulated knowledge.
I read the three as examples. Another reader could take them as the scope.

**What would settle it.** Show the owner the previous and current text
together. No further edit seems necessary unless they prefer one.

### 4. The reason for renaming the plans directory is not the owner's

**Where.** Lines 113 to 116 of docs/plans/engineering-knowledge/audit.md.

**What the owner said.** In the reply to Q1438 they agreed that assessments
can use the plans directory. They then suggested its name might deserve
reconsideration because it now serves more as a place for temporary,
historical working documents. They offered two names tentatively.

**What was recorded.** The document gives a different ground, that working
documents can precede any proposal. That is a sensible additional argument.
It appears without attribution next to the owner's suggestion, and the
owner's own reason is missing. A later reader weighing names would optimise
for work without a proposal and overlook the temporary and historical
character the owner had in mind. The phrase “This assessment” is also
confusing, because the document describes a design discussion about
Assessment.

**Where it will go.** I found no issue or roadmap entry for the idea, so it
would disappear when the plan retires. The last message in my range promises
to check what depends on the name before judging the scope. The extract ends
there, so the missing answer is unfinished work and no broken promise.

**A lead for that check.** The name reaches beyond a directory. The anchor
`plans` is a reserved constant in crates/knowledge/model/src/entity.rs near
line 165, and the citation forms `plan@plans@<id>` and
`register@plans@plan` depend on it. The scaffold, checker fixtures, the plan
method, setup instructions and every worker brief mention it too. The pending
release already asks adopters to move their plans to docs/plans/<id>/. If the
rename is likely, doing it before that release would spare them a second
migration. That timing is my inference and worth putting to the owner.

### 5. The working documents disagree with what has been settled

- Lines 62 to 65 of audit.md still ask how to decide that an assessment has
  achieved enough and what would justify another pass. Lines 104 to 111
  answer this from Q1436 to Q1438. Someone entering through the heading would
  think the question is open.
- The document names no next step. The independent review promised in the last
  message does not appear, and a new session could not tell that the
  discussion has concluded and scrutiny is under way.
- Line 121 asks the reader to compare the published Audit reference, which
  this branch deleted. Name a revision. The version just before 0f0de02ed
  has it.
- docs/plans/engineering-knowledge/README.md still tells the reader at line
  134 to discuss the owner's ideas for Audit before designing it. Line 357
  still lists Audit among methods yet to change.
- docs/plans/engineering-knowledge/migration-report.md lists the owner's Audit
  proposals as future work under “Where to resume”.

The previous review of this branch found the same kind of defect in the
Foundations document. When appending each new block of answers, compare it with
the open questions above it.

### 6. The reading of the whole goals collection dropped out of the plan

Q1415 agreed that the owner should eventually examine the complete resulting
account. The plan at dc693974e accordingly asked the next contributor to give
the owner the full goals and the Foundations page together. The following
commit removed that sentence.

The owner did receive links to both documents in the message reporting Q1415
to Q1417. Their reply addressed the two numbered questions and Audit. It
neither accepts nor comments on the collection. The evidence therefore shows
an opportunity to read and no outcome. The plan should say so, particularly
since the goal text changed again afterwards.

### 7. Performance has less behind it than the other axes

Q1434 argued that existing methods already offer useful techniques for
several engineering axes. The word several makes the claim defensible, and
the links to architecture and test oracles support two of them. Performance is
an exception the owner was not told about.
`issue@methodology@improving-performance-has-no-activity` remains open. It
says contributors lack a way to choose a workload and compare measurements.
It also records that a performance review axis was once withdrawn because a
reader judging speed from code could not produce reproducible findings. I
found no equivalent technique in the Implementation, Investigation,
Architecture or Test oracles pages.

The published questions avoid the old trap by asking about a representative
workload, and the example measures an import. Nothing is wrong with including
the axis. A link between the issue and the design subject would show the next
maintainer where a specialised reference might be most useful.

## Knowledge at risk when the plan retires

These points are preserved today only in the working document or the exchange.

- **Why the name matters.** The design subject says Audit suggests checking
  against a known standard. The owner's concern went further. They feared the
  name would lead successive agents to reshape the method into compliance
  procedure. That is the reason to resist a later rename, and only audit.md
  has it.
- **What the old approach got wrong.** The owner described an attempt to
  produce a very deep analysis and all its proposals at once, then repeat
  until it converged. The design subject criticises the predetermined sweep.
  It does not describe the single comprehensive set of proposals, which can
  happen even with a small number of readers.
- **Diversity of reasoning during design.** The owner said they had wanted
  this for a long time and agreed it could be deferred. The small addition to
  Design is sound and was disclosed in full. The larger question survives as
  one sentence in audit.md and has no issue.

The design subject also uses the knowledge migration as evidence that a
citation can still resolve after its argument was reversed. It gives no
locator. The evidence is in migration-report.md under “What survived a change
of meaning”, which will retire as well.

## How each group of answers was carried out

| Agreement | Result |
| --- | --- |
| Q1418 | Questioning earlier choices is explicit in the goal. See finding 3 for what was replaced. |
| Q1419 | `design@knowledge-architect@development-scope` says methods may assume the documentation structure and tools, that adaptation is allowed and that we do not support it. This matches the owner's qualification, including that a project decides for itself. |
| Q1420 to Q1423 | Purpose, name, independence of axis and subject, and both directions of examination are present in the method and the design. |
| Q1424 to Q1427 | Assessment is a method with the agreed trigger. The five responses to a discovery appear without an order. Wide coverage is tied to claims about a whole collection. |
| Q1428 to Q1431 | Complementary questions, the existing investigator role, small batches and the standard for passing on an opportunity are present. |
| Q1432 to Q1435 | All eight axes appear as optional questions. Two references exist. No role or mechanical representation was added per axis. |
| Q1436 | The three reasons and interruption are present, with the narrowing in finding 2. |
| Q1437 and Q1438 | Resumable notes are optional, no report or register is required, and a fresh reader can start before seeing old findings. |

## Challenges the work withstood

- **Lost protections.** I compared the old Audit reference with the new
  method. Pruning first, recurring causes, shared examples when readers
  disagree, combined effects of repairs, implementation gaps and the test for
  agent instructions all survive. The local addition for checker rules is
  rewritten with the same responsibility.
- **An agent using Assessment as licence to change things.** The third
  essential responsibility and the closing direction to follow the methods for
  any change prevent this.
- **A small sample presented as a general conclusion.** The second
  responsibility and the section on wider coverage both address it.
- **Adopters who customised the old activity.** The mapping in
  crates/knowledge/methodology/src/handbook/upgrade.rs targets the new method,
  and the added test follows an addition to the assembled page.
- **Delivery.** The source and published text of the method and both
  references differ only in link forms, source comments and the local
  addition. Every worker brief lists Assessment.
- **Claims to the owner.** The figure of 30 out of 38 findings matches
  `grounding@methodology@audit-findings`, and the message correctly refused to
  infer that the repairs caused them all. The quoted Design paragraph matches
  the file. Saved output supports the failed first test run, the later
  passing gates and twenty passing commit checks at 94ee2e582. The remote
  branch pointed at the same commit.

## Opportunities, with no defect implied

- **Occasions.** The owner wants some concerns examined regularly. The old
  reference's catalogue entry offered a symptom, accumulated changes that may
  have hidden a constraint. The agreed trigger describes the activity and
  gives an agent little reason to suggest one. A sentence on when to propose
  an assessment could help without encouraging agents to start one uninvited.
- **Compliance.** The design keeps the name Audit free for projects following
  an external specification. The method does not tell such a reader that
  Review already covers claims of conformance through the specification role.
  A short pointer would help someone who opens Assessment for that purpose.
- **Remaining vocabulary.** `former design audit-scope (orchestration)`,
  `design@query@audit-inventory` and the roadmap still say audit. The first
  describes the same activity as Assessment. Someone searching the record for
  the new name will miss it.

## Coverage and gaps

I read the exchange from Q1415 to the end in full, including progress
messages, and the part from Q1409 of the preceding extract. In the
archived discussion I searched owner messages for audit and read those around
L32151, L72125 and L81994. I did not read the whole archive, so earlier views
expressed in other words could have escaped me.

I read the method, both references, the changed design subjects, the full goal
register, the scope subject, the Assessment working document, the related
issues, the roadmap priorities and the changed upgrade code. I read the parent
plan's README only in part.

I ran no build, gate, test or `klarch` command and changed no Git state. Claims
about checks rest on saved output, which I did not match to each earlier
message. The extract holds messages without tool results. It cannot show what
the interface displayed or whether the owner opened the linked files. The
effect of the stopping advice on real assessors is a prediction from the
wording and has not been observed.
