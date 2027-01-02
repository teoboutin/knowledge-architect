# Reviewing the exchange with the owner

Why someone compares what the owner was told and agreed to with what was done.

## Check the account the owner received `subject:check-the-account-the-owner-received`

### What disappears without leaving a trace in the diff

A reviewer can read the entire change and still miss a condition the
owner attached to an approval. To establish what the owner was told,
read the exchange, including progress messages and later corrections.
An author's summary can omit the very qualification under review.

A discovery dropped from the work can leave other traces. An
investigator's report may describe a defect that nobody mentioned to
the owner. An earlier plan revision may explain a constraint that
disappeared during editing. Follow those sources to establish what
was known. Check the exchange separately before concluding that the
owner heard about it.

First establish whether the work matches the account the owner received.
They will direct future work from that understanding. The implementation
and record can agree with each other while both depart from it. Recovering
other valuable knowledge comes second. A closing comparison after repairs
can establish what became of findings that an earlier reader could only
see being raised.

### Why does the owner value this review above the others?

They proposed it, and on 15 December 2026 called it "probably the single best idea I got in this project". They then noticed that
their reasons "have never been recorded in the project actually. We must not forget to do that." In their words, it makes sure that an
agent has

1. "not forgotten to fix or record anything of value"
2. "not overstated my words or invented any fact"
3. "not taken any action that I should have been informed of"

They called all three "extremely important so that a project that is developed fully by agent does not "crumble" due to all sort of
documentation and knowledge debt". A reader of the code or the record alone cannot see them. The transcript reviewer's
role asks about each.

The reading has found such losses. When our first skills were installed,
one of six reviewers noticed a decision recorded more narrowly than the
owner had approved. It was the one comparing the record with the
conversation. Later transcript reviewers found two findings that had been
acted on only in part, and four items of review reports that had vanished
across two branches. During the migration of our record, first drafts bent
the owner's words six times in one day, and readers caught them. These cases show what the comparison can expose.
They do not tell us how often it is needed.

For a while the role relied on this reader to see dropped findings and did not say so. In that time a session acted on
part of a finding, dropped the rest and merged. The role now asks what became of each point, and the caller gives it
the reports. It asks the author for no list. In 0.12 every item had to get one of a fixed set of outcomes, and points were dropped all the
same. This reader was often the one who found them. See `habit@agents@drops-part-of-a-report`.

### Start from what the owner saw

Compare what the owner was shown with the work, including what happened to
findings and decisions. Quoting an approval verbatim can still attribute
the agent's reasoning to the owner. A technically coherent account can omit
the condition under which the owner accepted a choice. Even if the record
is the whole result, someone independent needs to compare it with the
design discussion.

The transcript shows what was sent. It cannot show what the owner read or
which consequences they understood.

### What authority will the next contributor infer?

The owner saw agents turn ordinary approvals into binding rulings.
Later agents treated those records as reasons to stop exercising
engineering judgement. The owner holds that agents are trained to give
excessive weight to a user's words. Published studies show the same tendency in
conversation. We can observe the attribution
error without knowing what in the training might explain it. See `habit@agents@overweights-the-owner`
and `grounding@methodology@following-a-wrong-user`.

The owner recalled needing extensive instructions to prevent this.
We now teach the distinction on arrival, when recording a choice
and when comparing it with the exchange. The error came back under the shorter guidance of 0.13.
`design@methodology@designs-rest-on-argument` tells what we found in December 2026 and the test
we added.

An earlier audit found that about two in five citations to the owner
in its sample recorded approval of an agent's position. See
`grounding@methodology@misattributed-owner-words-and-conflicting-rules`. The sample tells us
neither how many approvals became constraints nor how often agents
do this today.

A transcript reader can catch a change of authority even when every
word quoted is accurate. Compare what the owner was asked to settle
with what a later contributor would think they needed permission to
change. The implementation and the record can agree perfectly while
the record gives an ordinary choice lasting authority. Conversely,
a genuine limit can disappear when a record preserves the solution
but omits what the owner required. See
`design@methodology@which-choices-the-owner-takes-part-in`.

### Which differences matter?

The owner reported that when they accept a proposal they are rarely
approving its exact wording. They agree with an idea and a direction. A
refinement in that direction is ordinary work. A change that weakens a
condition, narrows what was promised or turns the choice another way takes
a decision the owner did not make. A reader who reports every added detail
buries that finding, and the owner asked for more attention to what was
forgotten than to small additions.

A tighter goal can look like a refinement while ruling out work the
owner intended to allow. See `design@methodology@goal-one-meaning-any-breadth`.

Agreement also leaves the premises open to correction. The owner once
agreed to a proposal whose account of a workaround later proved false.
Correcting it and telling them respected the agreement better than
preserving the words would have.

### Does a short exchange need its own reader?

Base the obligation on what the exchange decided or explored together,
regardless of the number of messages or files changed. A clarification
that locates evidence may settle no design question.

The smallest cases are where this is hardest to apply. In the session that
changed `squash-scattered`, the agent proposed the behaviour and the owner
answered with one word before any code was written. The review method
called for a transcript review. The session had read that method in full,
arranged none and did not say so. The reviewer of this change worked
from the session's summary, which left out the claim about the workaround.
That reader met the claim in the design and disproved it. A later
comparison found no loss from the omission.

Transcript review remains essential before work that rests on the exchange is integrated.
Departing from that responsibility requires a deliberate owner decision,
for the case or as a standing exception with its scope. Reporting an omission alone cannot authorise it.

Should we change that rule for a proposal and a one-word answer?
We keep it for now. One harmless case cannot settle it. Cases where a short
agreement was misrecorded, or a run of short exchanges where the reading
added nothing, would help.

### When is it due?

Until 24 December 2026 it was due "as the discussion concludes". The session that prepared release 0.13 answered questions, built, and asked
again for days, so nothing ever concluded. It read the rule twice and left the comparison out for a day, in which a large
branch was merged. The owner was not told. Two readers then found an agreement cited for its opposite and a choice made on counts that did not match.

It is now due before integration. That moment is clear, and what the reader finds can still be repaired. It costs one more reader on many contributions.
Waiting for the end of a session or a plan would cost fewer, and is how it was missed.

### Why divide a long discussion?

For long work inspect bounded parts while the discussion and evidence
remain available. One reader asked to reconstruct a long refactor at the
end can miss an entire subject. Reconcile later changes and unresolved
gaps before integration, since a part examined early may have been
superseded. Requiring a report on every clause merely makes the main
session perform the comparison again.
