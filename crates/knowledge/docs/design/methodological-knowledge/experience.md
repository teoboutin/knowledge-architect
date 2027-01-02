# Learning from experience

## How project experience can teach a way of working `subject:experience-into-guidance`

A principle can serve two purposes. It records something a particular
project has learnt, and it helps a contributor decide how to act in a
new situation. Someone trying to apply it needs to recognise the
occasion and understand enough of the reason to judge an exception.
Someone questioning it may need the original problem, evidence and
alternatives.

### How far does the lesson travel?

| What we have | What to establish before taking it further |
| --- | --- |
| An observation in one piece of work | What happened, under what conditions and which explanations remain plausible? |
| An explanation of an engineering problem | Which part of the reasoning would change another choice? Where would it mislead? |
| A principle guiding work here | What would a contributor need to recognise and do, and why? |
| A candidate for a shared method or reference | Which premises hold in other projects and which parts require local knowledge? |

These are possible uses of experience. A useful explanation may never
warrant a general recommendation. Seeing the same choice repeatedly
can suggest a question without establishing why anyone should repeat it.

### What is left when we retire the activity?

A prescribed form creates opportunities for mistakes that disappear
when we remove the form. It can also reveal which help a reader needs
when making repeated judgements. Losing the observation along with
the instructions makes the next author start from intuition again.

For example, searchers filled a relation field even when the grade
they had chosen admitted no relation. Others supplied free text where
a prescribed value was needed. See the report form incidents in
`grounding@methodology@what-record-searches-by-many-agents-missed-and-cost`. A free-form
investigation has no relation field to repair. Someone proposing
structured answers can still ask whether readers will recognise
the available choices at each use. Showing the choices locally may
help. Combining the two fields into a single choice can eliminate
invalid combinations altogether. Letting authors check their own
answers can save a round trip while still leaving them to do costly
mechanical repairs.

Ask what a repair would decide. Dropping an inapplicable field can
be mechanical. Choosing which obligation a finding should trigger
can change the investigator's judgement. Give that question back
to the person responsible for the judgement. The incidents leave
open which help would work best in a new setting.

### When a useful technique turns into a burden

An author can mistake success in one situation for a reason to require
the technique everywhere. Subsequent exceptions can make it hard to
recognise where the original technique helped. Try another way to
achieve the purpose and a case outside the original circumstances.
Preserve what makes the method useful and explain how to choose it.

A project extending the handbook faces this choice too. Teach its
authors to try the instruction from the intended reader's position.
Can someone recognise the occasion, find a way to act and interpret
the result? For a command, that can mean showing how to invoke it
and what its answer establishes. For a design choice, readers need
a way to generate alternatives and see what would favour one.
Demanding a single prescribed action would rule out useful guidance
for that second reader.

### When the instruction disappears but its examples remain

A procedure can keep spreading through examples after its requirement
has gone. In a trial on Git history, new tests recorded precise source
edits used to probe them, as nearby tests did. Moving a check in the
next change required editing a recipe even though the assertions still
worked. We know the contributor inspected neighbouring tests. We cannot
tell whether precedent determined the choice.

Reconsider what made the example worth following. A maintainer can
benefit from knowing which two values must differ to expose a mistake.
The exact expression deleted during one experiment may help only
someone repeating that experiment. When retiring a requirement, try
the guidance beside an example that once met it. Can the reader tell
which part still serves a purpose?

## Can our own use reveal what the handbook fails to teach? `subject:learning-from-our-own-use`

We develop knowledge-architect using the methodology we ship. A
contributor here can receive the same advice twice, once in the
handbook and once as a local design principle. That costs attention
even when the two agree. Where the handbook leaves something out,
the local passage can supply exactly what was missing. A good result
here can then hide a difficulty every adopter would face.

For example, our investigation method tells readers to test a
consequential premise. Suppose a local instruction alone taught how to distinguish
establishing a fact, checking whether an earlier result still applies
and obtaining independent scrutiny. Those distinctions can change how much work a
reader repeats. A contributor who learnt them locally cannot tell us
whether the investigation method alone made that choice clear.

| What we are deciding | Where the answer belongs |
| --- | --- |
| What problem do adopters face, why does it arise and how should the product address it? | A design subject explaining the response and its limits |
| What should a contributor recognise and do when that problem arises? | The shared instructions readers encounter on that occasion |
| What further judgement must someone exercise when developing knowledge-architect? | A local principle if that judgement recurs across choices here |

So what a method of ours teaches is an ordinary subject here and no principle. Agents of this project receive it from the handbook, as an adopter's do. They still find more of the reasoning in our record, which we cannot avoid.

On 1 January 2027 five principles were of this kind, although this subject already warned of it. They were on the authority of instructions, rules that make the work worse, what an agent would not think of, features nobody used and where knowledge was lost. One had hidden a gap. It told
where knowledge of a project can get lost on its way to a choice, and the handbook taught this only for instructions that did not work. The reference on assessing the record teaches it since a reviewer noticed.

### What does a retired principle have to leave behind?

The handbook has to give the advice at least the weight it had. The owner set this condition on 20 December 2026. "We also must be careful not to give less weight in the shipped product than our principles did." Every session reads a principle, and a reference only when it seems to help.

| Retired principle | Where agents meet its advice |
| --- | --- |
| Rules that make the work worse | AGENTS.md, which everyone reads |
| Features nobody used | Design, before any change |
| Where knowledge was lost | Investigate, before any change, with a line that leads to the reference on assessing the record |
| The authority of instructions, and what an agent would not think of | Author, when they write or judge instructions. That covers the brief of a reviewer. For the output of a tool, `design@methodology@teach-what-an-agent-would-not-think-of` still says it, and nobody is led there. |

If agents here start to neglect one of them, look first at whether the handbook shows it where the choice is made.

### Distinguish local guidance from what our shared methods should teach `principle:keep-local-only-what-the-handbook-should-not-teach`

Imagine a contributor who follows our shipped methodology perfectly.
What further guidance would change how they design knowledge-architect?
Preserve that reasoning locally. If the difficulty would face an adopter
using the method, examine whether the shared instructions should address
it.

We develop the very methodology we use. We can repair a gap for every
adopter, and our own use helps us discover where a repair is needed.
If a local reminder supplies a missing instruction, success here can
give us false confidence about what an adopter receives.

Apply the shared instructions here with their full force. When moving
guidance, check who will encounter it, when, what they will understand
they must do and where judgement remains. A recommendation hidden in
an optional reference can lose the effect of a principle everyone read.
Keep the reason for requiring something clear without turning every
useful technique into a requirement.

### What can be lost when guidance moves?

Compare what a reader would do before and after the move. Even a
verbatim copy can change the effect of an instruction.

| Dimension | What to try |
| --- | --- |
| Discovery | Start with the problem in the reader's words. Would they know where to look? |
| Timing | Follow an actual task. Has the relevant choice already been made by the time the reader gets the guidance? |
| Authority | Try a different technique. Can the reader tell which responsibilities still bind and which advice they can set aside? |
| Applicability | Compare a case inside the intended scope with a nearby case outside it. Can the reader tell them apart? |
| Understanding | Change a premise. Does the reader know enough of the reason to adapt their response? |

For instance, a reviewer may read a role brief without ever consulting
the method that dispatched them. Moving a responsibility into that
method can leave the person doing the work unaware of it. If the
responsibility itself deserves reconsideration, decide that explicitly
and explain why. Moving the words alone should not settle the question.

### A clear instruction can quietly change who decides

An instruction allowed contributors to fix unrelated mistakes when
the diff established the correction and no behaviour, decision or
test outcome changed. A shorter account kept only the test of whether
the diff showed the fix was right. A behaviour change can pass that
test. Review caught the wider permission. The incident establishes
the difference between the texts. We have no evidence that anyone
used the extra discretion.

Reading the replacement alone can establish that it is intelligible
while missing a transfer of authority. Compare the same action under
both editions, then try the other side of the original boundary.
Losing an exception can also take discretion away. Give authors and
independent reviewers both questions. Whether the old limit still
serves the project is a separate design choice.

### When both uses survive

A reviewer needs to distinguish an actual defect from a challenge to
the criterion used to judge it. Teach that distinction to reviewers.
A contributor designing our review tools faces a further choice. Can
the tool present a reviewer's challenge without treating it as a failed
check? That question can recur in report formats, aggregation and
automated decisions about readiness. Preserve the reasoning behind
those product choices where their designers can find it.

Our own work can expose shortcomings in the shared method. When
judging what that experience establishes, account for local additions,
our familiarity with the implementation and help from the owner.
Personal instructions count as such an addition. A harness loads them in every project on a machine, and nothing in the checkout shows them. An agent can
follow one of them where the handbook says nothing, and the handbook then looks sufficient. Before you conclude from a session that a sentence can leave the handbook, check what
else the agent had received.
Removing duplicate instructions eliminates one source of confusion.
It cannot make us representative of every adopting project.

## What can a collection of reports tell us about a method? `subject:interpreting-reports`

A project receives four reports that a contributor used an unchecked
premise. Does that justify repeating an instruction more often?
The answer depends on how the mistakes arose, which reached the work
and what the reports could capture.

### A caught mistake can show a safeguard working

If a reviewer caught all four, the evidence tells us both that a
mistake was possible and that review exposed it in these cases.
If the instruction never reached the contributor, adding another
sentence to it may leave the cause untouched. If an automated repair
quietly hid the mistake, reports of successful work could conceal the
same underlying problem.

### Extracted findings lose what made each event different

On 25 December 2026 agents extracted 243 findings from 77 reports, and others grouped them. We counted sessions from the groups. When
someone opened the reports, one habit went from eight sessions to four. Another had been given the seven of a wider group, and was clear in one and partly there
in two. Different events had the same summary. So
use such a list to find reports, and count from the reports.

### Start with the question a change would answer

Analysing each report as it arrived forced choices before we knew
which question mattered. Keep observations separately from their
interpretation. Look across projects and editions when distinguishing
a local convention from an effect of shared guidance.

For questions of frequency, compare like opportunities. Ten reports
from a hundred reviews and two from three reviews can reverse the
impression given by raw counts. Check for repeated accounts of the
same event and different descriptions of the same instruction.
Older observations may explain a mechanism even when its frequency
under current conditions is unknown.

## What changes when a tool makes an operation cheap? `subject:automation-and-judgement`

An expensive experiment prompts a contributor to ask what the result
would change. A method can appear to elicit that judgement even when
the cost of complying does much of the work. Once a tool removes the
cost, repeating the experiment can become easier than deciding which
questions deserve it. Our experience with compulsory mutation testing
suggests this explanation. See `design@methodology@choosing-verification`
for the observations and their limits.

### Which judgement still matters?

Consider both ways a contributor might use the time saved. A tool that
updates citations after a rename can leave more time to examine whether
the surrounding arguments still hold. A successful rewrite can also
suggest that the whole task is finished. This is a risk to consider
when designing such a tool, rather than an observed outcome of a trial.

Keep the mechanical saving. Identify which decision the operation
serves, what its result establishes and what remains for a person or
agent to judge. If changing the price of an action makes a requirement
produce unhelpful work, revisit the requirement before adding more
checks on how thoroughly the action was performed.
