# Assessment and retrospective learning

## How do we discover worthwhile changes without a proposal? `subject:assessing-existing-work`

Review can establish that a contribution serves its purpose. A long
succession of such contributions can still leave us maintaining an
entire subsystem whose purpose another tool could serve today.
Investigation can explain exactly why the subsystem exists without
ever asking whether we would build it again.

### Why make Assessment a method?

Discovering what would be worth changing is work someone can set
out to do. The starting question, the evidence to seek next and the
decision to pursue a lead belong together. See
`design@methodology@guidance-selection`. We use Assessment because
Audit suggests checking compliance with a known standard. The owner
feared that successive authors would turn that expectation into
compulsory procedures. A project
implementing an external specification may want a separate activity
for that purpose. Calling the activity Improvement could imply an
obligation to implement what we discover.

### Keep the axis independent of the subject

We might examine worker orchestration for simplicity or for how well
its design record preserves constraints. We could equally examine
simplicity across several components. The concern guides our attention.
It need not define a pass condition. The subject gives us a place to
begin. It need not bound every lead.

A search for defects alone favours findings we can demonstrate against
existing promises. Exploring another way to serve the purpose can
expose an opportunity even when the current solution works perfectly.
Equally, the discovery that apparently needless complexity protects
a real use can save an expensive and harmful simplification.

### What belongs in the method and what needs a reference?

A contributor can recognise a performance opportunity by asking
what work repeats under load. They may never think to ask which
judgements an efficient tool has made less visible. Give readers
a choice of questions in the method itself. Making the axes a fixed
inventory or assigning one worker to each would turn suggestions into
a coverage expectation. A project can add questions and references
specific to its own work without changing the model or the roles.

A performance question can suggest what to measure without teaching
how to choose a workload or make a fair comparison. See
`issue@methodology@improving-performance-has-no-activity` for that
open need.

The knowledge migration exposed citations that still resolved after
the argument they supported had been reversed. Recovering a problem
from earlier records and trying to discover it from a present task
can give different answers. Teach those routes together in the
knowledge reference. A coverage inventory alone would miss the loss.

When assessing methodology, a locally successful practice can conceal
help an adopter would never receive. Trace what each participant could
see, what they did and what changed for the project. Compare the
standards available to authors and reviewers. See
`design@knowledge@learning-from-our-own-use` and
`design@methodology@authoring-occasion`. Keep the techniques in a
reference because someone examining an unrelated subject has little
reason to reconstruct a session.

### Let evidence choose the next inquiry

The owner reported repeatedly postponing audits because even starting
one took so much context. Waiting for a complete set of proposals
also delays learning from the first repair. A predetermined sweep
can spend most of its effort on a question
that the first few cases would have changed. Start small and decide
what to investigate, try, preserve or set aside as understanding grows.
An issue can carry the result without committing anyone to implement it.
The danger of generalising from a small selection remains. When the
answer depends on covering an entire collection, identify that collection
and establish actual coverage. A tool such as the partitions of
`design@query@register-partitions` addresses that narrower need.


### How far to develop an opportunity

A resemblance between two pieces of code alone leaves a maintainer
to rediscover whether sharing them would help. Demanding a complete
solution before raising the possibility spends design effort before
anyone has decided the opportunity merits it. Explain what prompted
the idea, the benefit at stake and what could undermine it. A useful
issue can outlive the proposed solution.

Investigators can pursue complementary questions about the same
subject, as in `design@methodology@delegating-investigations`.
The main session considers their evidence and decides what to
pursue with the owner. An assignment to discover opportunities
does not transfer authority to choose a design.

### Why keep working notes without requiring a report?

An assessment can be expensive to resume even when nobody has proposed
a change. A list of findings loses the leads ruled out and the reasons
the inquiry changed direction. A working document can carry those
forward under the same conditions as `design@methodology@plan-lifetime`.
Another pass can keep finding real opportunities and still be a poor
use of time compared with pursuing one already found. Even the repairs
can generate new findings. See `design@methodology@convergence-count-scope`.

Requiring a separate report would duplicate a sufficient answer or
issue for a small inquiry. An interruption can leave the question open
even when the last few searches yielded nothing.

Resuming that inquiry and taking a fresh look at the same concern
serve different purposes. Earlier findings help trace a recurring
cause. Showing them first can also steer every reader back to the
same cases, hiding a weakness in the original question.

## Is an audit finding old problems or making new ones? `subject:convergence-count-scope`

- `relies-on` `grounding@methodology@audit-findings`
  The classification of the fifth pass by the commit that last wrote the
  defective words supplies the mechanism described here.

### A repair becomes text for the next pass

The fifth pass of our first workflow audit returned 38 findings. Eight
concerned text that
predated the audit. Sixteen concerned repairs made by the first four
passes or related method changes, and fourteen a rewrite made during the
work. In 30 of the 38 cases the defective words had been written on the
audit's own branch.

The repairs were individually reasonable. The first two passes placed 63
of them where each problem had been noticed. By the third pass the
auditors attributed about 25 findings to interactions among those repairs.
A qualification added at one site changes how a reader takes the next one.

### What does a falling or steady count tell us?

A total mixes at least three things. Problems that were always there can
be running out. Repairs can be adding new ones. The scope or the readers
can have changed. An agent asked to look for defects nearly always returns
some, in the owner's experience, so waiting for an empty report may mean
waiting forever.

Compare like with like. Findings on text that has not changed since the
previous pass say something about the original state. Findings on repaired
text say something about how we repair. Even the first comparison has a
limit. The rechecks of our first design record audit found violations that
an earlier reading had missed as well as some that repairs had introduced.
Few findings on old text can mean that the readers have stopped seeing it.

### Repair what produces the findings

When findings recur, trace them to a cause before editing the sites. If
two readers of the same rule disagree, compare their readings of a few
shared examples and clarify the rule. If several qualifications interact,
one explanation of the choice may replace them. Removing a passage that no
longer serves a purpose also removes the next repair to it.

Check repairs together. Dividing a corpus among readers makes a large
audit affordable, and hides a contradiction between two files given to
different people. Someone needs to read the combined result where the
repairs meet.

A shorter instruction can still add a duty, so counting instructions or
words misses growth in what contributors must do. Discuss substantial
changes of that kind with the owner.

### When is another pass worth it?

Ask what the pass would establish that the project would act on. Small
investigations let useful changes reach real work sooner, where experience
can correct them. The cost is that a problem spread across many files can
go unnoticed. A question about the whole corpus, or evidence that small
repairs keep missing a shared cause, can justify a wide audit again.

The evidence comes from a few audits of dense instructions under standards
we have since changed. It explains how an audit can feed itself. It gives
no rate at which other audits will do so.

## Route unexpected transcript data at discovery `subject:unrecognised-entries-reach-upstream`

### Who can see that the reader no longer understands a transcript?

Harnesses change their session files without telling us. The transcript
reader keeps working when it meets an entry it does not recognise, for the
reasons in `design@transcript@transcript-format-tolerated-and-reported`.
Someone reviewing a session can then receive a plausible account with
something missing. The people best placed to notice are using another
project, on a harness version we may never have run.

The reader therefore names what it did not recognise. It asks for a report in the
retrospective where the unknown part could hold a message or its author is unknown. Other new kinds
are only counted. They arrive with most releases, and a request for
each had become a burden without a use (Q1513). The route can fail
when no retrospective is planned. The observation can still reach the
owner or be recorded as an issue. The request sits
with the diagnostic because that is when somebody has the evidence in front
of them. The reviewer accounts for what the gap could hide in the present
review. The report serves the repair of the tool.

### Why not ask at every retrospective?

A standing question would reach sessions that never ran the command. Most
would spend effort answering that they had nothing to say. The owner
preferred the risk of missing an occasional notice. The
diagnostic will appear again for the next person who reads a session
containing the same kind of entry.

A change of format that went unreported through many uses would call for
another route. It would first be worth asking whether readers saw the
request and had anywhere to send it.

### What can be shared?

The session around an unknown entry can contain private work. Start a
report from what the diagnostic says about the entry. A report to
knowledge-architect needs no raw transcript, and sending anything outside
the project remains the owner's decision.

## Learn from selected experiences `subject:targeted-retrospectives`

### When every session reports

We used to offer a retrospective at every merge and ask a fixed set of
questions, including those for which the session had nothing to report. The
owner found that this produced too many reports and led to expensive audits
to handle them. One intake covered 79 files and brought 19 questions to
the owner. Each finding needed an outcome, so receiving a report created
work whether or not anyone had a use for the answer.

The fixed questions also shaped what we learnt. They looked mostly for
failures of our own instructions. A technique that helped, or a way of
testing that another project could use, had no obvious place.

### Start from something we want to know

Ask for concrete episodes that bear on a live question. Trying a new
method before a release is a good occasion. We might ask where reviewers
could investigate on their own and where they were blocked. The question
can stop when the experiment does. An owner can request a retrospective at
any time, and an agent can suggest one after an unusually instructive
session.

Accept an observation without a remedy. An agent in another project can
describe an inconvenience well and still be poorly placed to design a
solution for every adopter.

### Why keep reports apart from their interpretation?

Collecting an experience, searching a collection, investigating a cause and
changing a method can happen months apart. Tying them together forces an
interpretation before we know which question matters. Preserving selected
reports as received lets a later investigation use the observation without
inheriting the first explanation. It can draw on one passage of fifty
reports and leave the rest alone. See
`design@knowledge@interpreting-reports` for what a collection can support.

A frozen report describes the methods of its day. Keep it apart from
maintained knowledge so that nobody takes an old instruction for a current
one. Reports about methods we have since replaced can still explain a
difficulty after their advice has expired.

### What do we give up?

Nobody now counts how often an instruction is missed, or opens an issue
because two reports mention the same lapse. A small recurring problem can
therefore stay invisible until somebody asks about it. We accept this
because those counts compared sessions of very different size and nature,
and a repeated lapse can have several causes. Selected reports also
overrepresent whatever prompted us to ask for them.

Reconsider if we repeatedly discover, late, a problem that ordinary
sessions had seen and had no occasion to mention. A specific question
asked for a limited time may be enough to answer that.
