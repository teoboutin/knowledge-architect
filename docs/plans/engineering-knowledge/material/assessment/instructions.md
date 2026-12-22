# Instructions review of the Assessment method

Range examined is `dc693974e..94ee2e582`. Paths start at the repository
root. Line numbers refer to `94ee2e582`.

## Conclusion

Assessment works as a method for someone who has already decided to look
for worthwhile changes. It separates a promising idea from a problem,
gives a usable shape for an opportunity issue and explains when coverage
matters. I found nothing that makes it unusable.

Two passages can lead a faithful reader to a worse result and deserve
repair before integration. One recommends pruning the record before
examining it. The other recommends a fresh reader without saying how to
keep the earlier findings from them. Three smaller findings concern the
occasion for starting an assessment, surviving references to the retired
Audit guidance and the local checker addition.

No finding rests on an observed failure by an agent using this text.
They come from reading the delivered pages, following the routes a
reader would take and trying cases by hand.

## Findings

### 1. The advice to prune first has no condition of authority or evidence

**Kind.** Conflict between instructions, demonstrated in the text. The
resulting loss is a credible risk.

**Passage.** `.knowledge-architect/handbook/methods/assessment.md:158-162`
says “Try pruning obscuring material before detailed examination.” The
source is the same sentence in
`crates/knowledge/methodology/src/handbook/bundle/assessment.md`.

**Case.** An owner asks for an assessment of whether a component's design
record still helps its readers. The contributor finds a long subject
defending a rejected alternative. It looks obsolete and obscures its
neighbours.

- One reader deletes it now, because the method recommends pruning before
  detailed examination.
- Another treats pruning as a proposal or a thought experiment, because
  lines 19 and 20 say that discovering an opportunity gives no additional
  authority to change the project.

Both readings are plausible. The row about trying a change at line 116
says “If authorised”. The pruning sentence has no such condition.

**Why the order matters.** The knowledge reference warns that a rejected
alternative may explain why an attractive simplification would bring a
problem back
(`.knowledge-architect/handbook/references/assessment/knowledge.md:55-58`).
A contributor learns that only through the examination this sentence
postpones. The project has relevant experience. The account at
`grounding@methodology@record-pruning` reports that review repairs
restored some reasons lost in two pruning passes. The discussion in
`crates/knowledge/docs/design/project-knowledge/preserving-understanding.md`
draws the same lesson.

**What changed.** The sentence comes from the retired Audit reference,
which also said “Apply useful repairs”. The new method deliberately drops
any mandate to implement. The sentence kept its wording while the
permission around it narrowed.

**What limits the finding.** The Recording method requires checking what
depends on an account before removing it. A contributor who opens it
before editing has a safeguard. The plan also lists early pruning as a
lead worth examining, so the technique itself may be valuable.

**Possible repair, assessed separately.** Say what makes material safe to
set aside before close reading, and that removing it needs the same
authority and checks as any other change. Setting it aside for the
purpose of the reading may be enough. Deleting the sentence would lose a
technique that can make a large record affordable to assess.

### 2. A fresh reader is likely to meet the old findings anyway

**Kind.** Credible risk from an interaction between two methods.

**Passage.** `.knowledge-architect/handbook/methods/assessment.md:203-205`
in the section on returning to the same concern suggests that a fresh
reader examine it “before seeing the old findings”. Lines 95 to 98 make a
similar suggestion about withholding a preferred solution. Neither says
what the assignment must contain for this to work.

**Case.** A contributor asks an investigator to look again at how the
project notices that it misses its goals. The investigator follows the
full Investigation method, as the role requires.

- `.knowledge-architect/handbook/methods/investigate.md:42` offers working
  documents as the first place to look.
- Lines 160 to 169 of that file advise searching existing issues before
  treating a problem as new.
- Assessment itself tells the previous assessor to leave open questions in
  issues, and notes and reports under docs/plans/.

I tried that search here. `klarch issues audit` returned
`issue@methodology@audit-axes-beyond-the-design-record` immediately. It
contains the earlier axes, worked instances and lessons. An investigator
who does what the methods recommend therefore loses the fresh starting
point, unless the caller thought to prevent it.

**Consequence.** The caller compares two readings believing they were
independent. Agreement could then be mistaken for confirmation, which is
the weakness the passage tries to expose.

**What limits the finding.** Review teaches the missing step. It says to
tell the reader when to consult the proposed solution
(`.knowledge-architect/handbook/methods/review.md`, section “When would
independent derivation help?”). Investigation gives an example of keeping
a plan's list of consumers until later. Assessment points to neither at
this moment. An experienced caller may supply the instruction unaided.

**Possible repair, assessed separately.** Ask the caller to name the
earlier issues, plans and reports in the assignment and to say when the
reader may open them. A pointer to the Review section would also serve.
Naming the documents reveals that earlier work exists, which is usually a
smaller cost than an accidental reading.

### 3. The catalogue no longer says what should prompt an assessment

**Kind.** Credible loss of discovery. Its frequency is unknown.

**Passage.** The retired catalogue entry said to use Audit “when
accumulated changes may have hidden a constraint, left misleading
explanations or caused a recurring problem”. The new entry at
`AGENTS.md:315` says to use Assessment “when examining an existing project
or part of it to discover defects, worthwhile improvements or alternatives
without starting from a proposed change”.

**Case.** A contributor repairs the third similar defect in an importer.
Nobody has asked for an assessment. The old entry described what the
contributor can observe. The new entry describes an activity they have
not yet thought of starting. The methodology reference retains the cue
“especially when difficulties recur”, but only for instructions and
tools. A recurring software problem has no equivalent cue in the
catalogue.

**Other routes tried.** I searched the published methods for pointers to
Assessment. Review mentions it for accumulated problems beyond a large
refactor. Investigation mentions it when listing implementation gaps.
Planning mentions it as a use for working documents. The entries for
Implementation and Retrospective give no such pointer, and neither does
the end of AGENTS.md, which asks contributors to look for opportunities.

**Standard.** Authoring asks authors to describe a situation the reader
can observe before learning the technique
(`.knowledge-architect/handbook/methods/author.md:173-183`).

**What limits the finding.** The design subject
`design@methodology@assessing-existing-work` describes work someone can
set out to do. If the project intends only owner-requested assessments,
the new entry suits that purpose. The record does not say that this was
the reason for dropping the old cues. An explicit request such as “where
could this component be simpler?” matches the new entry well.

### 4. Maintained records still send readers to the retired Audit guidance

**Kind.** Demonstrated stale references. Low consequence each.

- `crates/knowledge/methodology/docs/open-issues/audit-axes-beyond-the-design-record.md:9`
  tells the reader to reconsider the proposals “against today's audit
  reference”. This range deletes that reference. The issue asks how to
  discover where a project misses its goals. The new method now offers an
  axis on alignment with project purposes, so the issue also needs its
  remaining question restated.
- `docs/design/versions-and-releases.md:150` tells changelog authors to
  name “the affected audit axis” in some migration entries. Axes are now
  suggestions that a reader can vary freely, so an adopter would have no
  fixed axis to look up. The mismatch may predate this range, because the
  Audit reference had no named axes either.
- `docs/roadmap.md:41` and `docs/roadmap.md:49` propose auditing a few
  subjects at a time without pointing to the method that now guides it.

None of the delivered catalogue entries or the Assessment page mentions
the word audit. A reader arriving from these records must infer the
connection. The checker reports nothing because these are ordinary words
and not citations. I do not suggest renaming historical accounts of
audits, which remain accurate.

### 5. The checker addition names too narrow a set of design material

**Kind.** Demonstrated omission in a local instruction. Low consequence
when the reader has the whole checkout.

**Passage.** `.knowledge-architect/handbook-src/additions/checker-rules.md`,
published at `.knowledge-architect/handbook/methods/assessment.md:207-211`,
asks callers to supply the checker's design register, applicable project
principles and the checker's README.

**Case.** Assess whether the checker should continue to refuse relative
links in design documents. The checker subject
`design@check@links-are-navigation-rows` says that
`design@model@every-path-names-its-anchor` gives the argument in full.
That subject belongs to the Model register. It explains that a link can
keep resolving after a move and lead to the wrong file. A reader who
stays with the listed material could recommend allowing links without
meeting the main objection.

This is common. The checker's README contains 34 references to subjects
in the Check register and 16 to subjects in the Model register. The
opening of the Check design register also sends readers to
`register@knowledge@design` for why a property warrants mechanical
enforcement.

**What limits the finding.** The citations are visible and a reader with
the checkout can follow them. The old addition had the same omission. The
rewrite was an opportunity to correct it. The addition says “alongside”
and does not forbid other sources.

**Possible repair, assessed separately.** Ask callers to include the Model
and Knowledge subjects that explain the rule. Listing whole registers
would cost readers much more than following the rule's own citations.

## Opportunities

- **Reviewer roles could help an assessment.** The method links only to
  the investigator role. The instructions and knowledge roles contain
  techniques that apply to existing work, and the undertaking's notes at
  `docs/plans/engineering-knowledge/audit.md` say that investigator and
  reviewer roles were both reused. A contributor assessing instructions
  currently reaches the instructions role through Authoring.
- **Investigators may not learn what makes a lead worth passing on.** The
  advice on benefit and defeating uncertainties sits in Assessment. An
  investigator receives the role and the Investigation method, which ask
  for evidence and consequences more generally. Suggesting that callers
  request these points would spare a second round.

## Cases the text withstood

- **A useful restriction looks like needless complexity.** The method asks
  the reader to recover its reason first and accepts keeping it as a
  result. The closing advice to record what others will need covers a
  conclusion that changes nothing.
- **An assessor finds a small false statement.** The scope responsibility
  denies additional authority. It leaves intact the existing permission in
  AGENTS.md for incidental repairs, so the two can be followed together.
- **A question about every public operation.** The method asks for the full
  set, actual coverage and entry points the inventory could miss. It does
  not turn a large subject into an automatic sweep.
- **A performance lead that proves unimportant.** The table permits
  redirecting or stopping and keeps the new question within the
  assignment.
- **An opportunity without a chosen remedy.** The example issue fits the
  opportunity kind in Recording and leaves the design open.
- **An interrupted inquiry.** The method distinguishes running out of time
  from reaching a conclusion and gives notes a place before any proposal
  exists.
- **An implementation gap that may be stale.** Listing marked gaps returned
  19 headings in 18 subjects. I followed the one stating that Setup is
  still published as a reference. The catalogue confirms it.

## Delivery and migration

- All three published pages match their sources once maintenance comments,
  link rewriting and the local addition are accounted for.
- Relative links and heading anchors across the published handbook resolve.
  My script flagged one apparent exception in the handbook reference, which
  is sample link syntax.
- The new method is about 11 KB and each reference about 4 KB. Size gives
  no reason for a split.
- Version-one additions for the main session's audit activity now target
  Assessment (`crates/knowledge/methodology/src/handbook/upgrade.rs:113`).
  A test checks that the text reaches the published page. I read the test
  and did not run it.
- The Audit reference is absent from tag v0.12.0, which supports the claim
  that it was unreleased. A project tracking an unreleased edition with an
  addition targeting `references/audit` would get an error naming the
  unknown target (`crates/knowledge/methodology/src/handbook.rs:264-266`).

## Limits of this review

- I used a checker binary already present in the checkout for read-only
  lookups and a check, which reported no findings. I did not establish
  which revision it was built from. I ran no builds or test suites.
- I had no transcript of the owner discussion and did not judge whether
  the text represents it faithfully.
- I saw the author's design account and plan before completing my
  analysis. A reader without them would give better evidence on whether a
  newcomer discovers the method.
- Nobody has yet used these pages for a full assessment as far as this
  review could establish. Watching one would best settle findings 2 and 3.
