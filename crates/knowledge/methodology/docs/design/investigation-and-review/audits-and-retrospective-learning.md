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
`design@methodology@a-method-guides-an-activity`. We use Assessment because
Audit suggests checking compliance with a known standard. The owner
feared that successive authors would turn that expectation into
compulsory procedures. A project
implementing an external specification may want a separate activity
for that purpose. Calling the activity Improvement could imply an
obligation to implement what we discover.

### Keep the concern independent of where one starts

We might examine worker orchestration for simplicity or for how well
its design record preserves constraints. We could equally examine
simplicity across several components. The concern guides our attention.
It need not define a pass condition. The part we start with need not bound every lead.

A search for defects alone favours findings we can demonstrate against
existing promises. Exploring another way to serve the purpose can
expose an opportunity even when the current solution works perfectly.
Equally, the discovery that apparently needless complexity protects
a real use can save an expensive and harmful simplification.

### What belongs in the method and what needs a reference?

A contributor can recognise a performance opportunity by asking
what work repeats under load. They may never think to ask which
judgements an efficient tool has made less visible. Give readers
a choice of questions in the method itself. Making the concerns a fixed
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

### The owner chooses the direction, and decides by default when to stop

An assessment starts without a proposal, so its subject is the first consequential choice. We had thought of letting the agent
start on the question it recommends while the owner could still redirect it. The owner prefers to discuss a few questions
and settle on one before the work starts.

That another pass would teach little is a sign, which an agent can recognise. Whether to stop then is for the owner by default. They can value
a lead that the agent would drop, and they can leave the decision to the agent.

Following a cause to another part needs no new agreement while it answers the question they chose. An assessment can also run while the owner is
away, so the agent settles beforehand what it may decide alone.

### Let evidence choose the next inquiry

The owner reported repeatedly postponing audits because even starting
one took so much context. Waiting for a complete set of proposals
also delays learning from the first repair. A predetermined sweep
can spend most of its effort on a question
that the first few cases would have changed. Start small, in the
direction agreed with the owner, and decide what to investigate, try, preserve or set aside as understanding grows.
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

The owner would have notes "done all the time". A rule that ties them to a costly resumption also asks for a forecast that is hard to make.
An assessment can be expensive to resume even when nobody has proposed
a change. A list of findings loses the leads ruled out and the reasons
the inquiry changed direction. A working document can carry those
forward, and retires under the same conditions as `design@methodology@retiring-plans`.
Another pass can keep finding real opportunities and still be a poor
use of time compared with pursuing one already found. Even the repairs
can generate new findings. See `design@methodology@an-audit-can-find-problems-its-repairs-made`.

Requiring a separate report would duplicate a sufficient answer or
issue for a small inquiry. An interruption can leave the question open
even when the last few searches yielded nothing.

Resuming that inquiry and taking a fresh look at the same concern
serve different purposes. Earlier findings help trace a recurring
cause. Showing them first can also steer every reader back to the
same cases, hiding a weakness in the original question.

## Is an audit finding old problems or making new ones? `subject:an-audit-can-find-problems-its-repairs-made`

- `relies-on` `grounding@methodology@audits-kept-finding-faults-in-their-own-repairs`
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

## Route unexpected transcript data at discovery `subject:unknown-transcript-data-is-reported-where-it-is-met`

### Who can see that the reader no longer understands a transcript?

Harnesses change their session files without telling us. The transcript
reader keeps working when it meets an entry it does not recognise, for the
reasons in `design@transcript@transcript-format-tolerated-and-reported`.
Someone reviewing a session can then receive a plausible account with
something missing. The people best placed to notice are using another
project, on a harness version we may never have run.

The reader therefore names what it did not recognise. It asks the agent to tell the
owner where the unknown part could hold a message or its author is unknown. Other new kinds
are only counted. They arrive with most releases, and a request for
each had become a burden without a use. Until December 2026 it asked for a finding in the
retrospective, which nobody has to answer any more. The request sits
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

## How does the owner follow the way agents work? `subject:session-reports`

The owner of this project already sees "a lot from normal use". That shows them less of what an agent met on its own, and gives no record to
compare one month with another. We expect other owners to be in the same position, and have not asked any. An agent that follows a method faithfully seldom notices that the method is wrong. In two cases
we traced, it was the owner who noticed.

### What the reports were good for

From October to December 2026 sessions were to propose a report at each merge. The owner used them "to keep track of what had happened in sessions". They
opened the pending ones from time to time and read the summaries that agents gave them. That let them "notice trends sometimes, or points that truly were wrong".
The reports give them "the pov of the agents doing the work, and also a way to keep track over time".

Trying a new method belongs here too. Agents work under our methods, so real sessions show how a method does.

### What went wrong was that they proposed local repairs

The owner gave the root cause on 25 December 2026. The reports "were proposing local repairs to larger issues, and often for very specific questions". That
they came regularly "only contributed to increase the actual defects". 

We explain it this way. A session sees the place where a trouble showed, and proposes a repair for that
place. The larger issue stays. In the nine findings below, new tools and corrected ideas lasted, and rewordings of our own procedures mostly did not.

So a report tells what happened and leaves the repair out. Whoever looks for a cause later can compare several reports. A proposal in an old one is
only an idea.

### "What was missing" asks for half a solution

The first report in this form ended with "What was missing". Its writer had given the owner wrong counts, and wrote that nothing had shown, during
the writing, that a statement had no source. The owner answered that this was "the kind of defective conclusions I fear most". It seems "to
imply a wrong premise, that something could show you while writing, upon which an agent will try to act, for example creating absurd
tools trying to mechanically verify the truthfulness of what agents write".

In the owner's words the question asks for a solution "but not to the end", so "it does not push to writing a proposal that can even make sense". They
find a full proposal better than such a vague question, and still prefer none from "the top
of the head of the agent facing the difficulty". The earlier reports did hold proposals, and those were the local repairs described above. They want "a well thought one formulated later, if any is even really needed".

So the question is gone, and the page asks the writer to leave repairs out. The events that a report tells can
still show a lack, for instance when three sessions each wrote the same script. The page warns the writer, and also whoever reads the reports
later, since old ones hold such sentences too. See `habit@agents@reasons-from-a-wrong-premise`.

### What made them too many and too costly

On 19 December the owner thought of two causes, with a "rigid shape that could not adapt to volume and scope" behind them. A report was proposed at each merge, whatever had happened, and a "forced questionnaire" made every session answer.
Reports became "excessively numerous and led to expensive audits to handle them". The questions looked mostly for failures of our own
instructions, so a technique that helped had no obvious place. Each finding then needed an outcome. One
intake covered 79 files and brought 19 questions to the owner.

So we dropped the outcomes and also the regular reports, and asked for reports only on a live question. That also took away what the owner
used them for, which nobody had asked about.

### Write regularly, briefly, and owe nothing afterwards

So where someone chose a directory, a substantial piece of work ends with a short file and a few lines to the owner. Nobody
sorts or answers it. That keeps what the owner used and drops what cost so much. Without a chosen directory nothing is required, since a project whose
owner never reads them would only collect them. We first wrote the few lines to the owner as a duty for every project. That would have
made a method that suits this owner mandatory for everyone, which the owner had named on 18 December as a source of trouble.

This brings a regular occasion back, which the owner had first named among the causes and later called a contribution only. Three things differ. Small tasks need no report, work that belongs together gets
one however often it merges, and a report without findings is complete after saying what happened.
`design@methodology@improvement-opportunities` warns that a duty to learn can "produce a
report even when the work revealed nothing worth pursuing". We accept such reports, because the owner reads them to follow the work too, and each costs a few lines.

The project's own instructions can fit badly too, so the reports serve a project that never sends us anything.

### Why not read the transcripts instead?

An agent can read past sessions when a question comes up, and writing nothing would be cheaper. The owner would then have nothing to browse, and
would lose the trends they notice without having asked. Claude Code also deletes old transcripts. Reading them stays useful for a question that no
report answers.

### What changed something

We traced nine findings that had an effect. Those that lasted came from one concrete episode that showed a missing tool or a wrong idea, and
someone took it up alone and soon. The worktree pool began with reviewers who each built everything from nothing. Lapses that a review
had already caught led to little. Nine cases are few, and we chose them because they had an effect.

The owner had suspected another failure on 18 December. We start to require everywhere a method that worked in one case, and the findings then made us "twist the method slowly to make it apply, which can break it, or twist its application conditions". They
said that they had not measured it. We think that local
repairs are how the twisting happens. So the page asks whether a method fits at all before anyone adds to it.

### Why keep reports apart from their interpretation?

Collecting an experience, searching a collection, investigating a cause and changing a method can happen months apart. Tying them
together forces an interpretation before we know which question matters. A report left as it was written lets a later
investigation use the observation without inheriting the first explanation. The redesign of December 2026 drew on old reports in this way.
See `design@knowledge@interpreting-reports` for what a collection can support.

### What do we give up?

Nobody counts how often an instruction is missed, and reports leave out most lapses that were caught. A small recurring problem can stay
invisible until somebody asks. We accept this because the old counts compared sessions of very different size and nature, and a repeated lapse can have
several causes. Reconsider if we repeatedly discover, late, a problem that ordinary sessions had seen.

### The volume could come back `tag:warning`

An agent may call every task substantial, or fill a report because it has to write one. If the owner stops opening them, ask whether to stop writing them. If
someone starts to owe the reports an answer again, or they fill with repairs, we are back where we were.
