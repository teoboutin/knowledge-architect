# What a reviewer looks for

What a role asks of its reader and why the author passes on no questions, how a reader gets beyond first agreement, what makes a finding useful,
and what to do when two readers understand an instruction differently.

## Which parts of a reviewer's role bind the reader? `subject:levels-in-a-reviewer-role`

A review has two tasks that pull apart. Some mistakes come back so often that someone should look for each of them every time. Others depend on what this work means and does, and nobody can list
them. A role that states both in the same tone leaves the reader to guess which is which. Readers do drop orders without saying so, per `grounding@methodology@how-reviewers-use-their-role`, though we do not know that the tone is why.

So a role uses the three levels of `design@knowledge@how-much-authority-to-give-an-instruction`, each under a heading of its own.

| Part | Level | Holds |
| --- | --- | --- |
| Essential responsibilities | Essential, and the same for every reviewer | How to conduct a review. A report without findings looks the same whether or not anyone looked, so here the process matters in itself. |
| Start here, and Check each time | Plain | The order of reading, and the likely mistakes that we can name |
| Where to look further | Guidance | Questions, techniques and examples |

What concerns the report has one place, and so has what keeps others' work safe.

### What earns a place among the checks?

**A likely mistake that we can name beforehand.** The owner gave this criterion. We add that the reader needs something to look at. "The design may be too complex" is likely and has a name, but it only asks for an opinion.
"Likely" means that we saw it happen, or have a good reason to expect it in most work of that kind. Everything else is guidance.

Without that brake the register of habits would fill the roles, since each entry could ask for a check. That is what `design@methodology@safeguards-lost-when-the-instructions-were-relaxed` warns of.

### Why is looking further essential?

A list of orders invites the reader to stop at its end, and agents tend to take what is worded as advice for optional. So it binds that the reader goes on, and how is guidance.
Readers went further before anyone made it essential, so we do not know that the list would have stopped them.

### Why does each check get a line in the report?

Otherwise a skipped check leaves no sign. The owner was "a bit doubtful", and wants it only "with the limits properly stated so it does not devolve" into the forms of 0.12. So only the checks get a line, "nothing found" is a good result, and the guidance asks for none.
Naming only the skipped checks would be lighter, but a reader who forgot one would not name it. The order of reading gets a line too, since readers drop it more than anything else.

A line shows that the reader says it looked. It does not show that the review was good, or what it missed. Do not count lines or compare reviews by them. The owner had put it this way about reports on lapses, that they
"can only ever report lapses that were caught at review time in any case, which is biased data of little use".

### Why does the caller pass on no questions?

The caller is the author. The owner calls it "a significant issue we had introduced earlier" that the questions which the work raises reached the reviewer in the assignment, since "this amounts pretty much to the implementer deciding on what is likely to be wrong", which is where
they are likely to be wrong themselves. We extended this to pointing at a place. The caller does know what will rest on the work, and says so where the project does not show it, but as a fact and not as a place to look.

So the caller writes what the role cannot know, and the reader chooses at most three questions of its own to follow to the root. A question of the owner, one of another reader and a task that a method gives to the reader do not come from the author's guess, so they are passed on. An author still chooses which reviewers to send. The two that nearly all work gets do not depend on that choice.

This may cost something. In our count most findings answered the assignment, and one matter was hardly ever reported unless the caller asked. In a small trial, five of six readers found the known defect without a question, per `grounding@methodology@trials-of-reviewer-roles`. The owner also felt that the named questions led to deeper review and to more findings on root causes and architecture, "but I can't say for certain on this, so I'd lean to removing this for now and observe before reintroducing". See `issue@methodology@do-reviews-lose-depth-without-questions`.

An investigator is different. Its caller needs an answer, so it has to name the question.

### Why does "no harm" need support?

A reader can choose the right question and settle it by reading. One did in the trial, and answered that there was no harm where the others lost a file by trying. So the roles ask for the worst case to be built and run, or for the
answer to say that it was only read. We saw no sign that this rule helps, since a reader without it found the defect too. It costs little where there is nothing to run.

- `relies-on` `grounding@methodology@how-reviewers-use-their-role`
  It shows which orders readers drop, and what they find outside the lists.
- `relies-on` `design@knowledge@how-much-authority-to-give-an-instruction`

## What does a specialised reviewer look for? `subject:what-a-specialist-reviewer-looks-for`

### What warrants a specialised reviewer?

Different questions can lead capable readers to repeat the same
investigation. Teach each role how to expose a consequential shortcoming
that its reader might otherwise overlook. Give authors and reviewers the
same standards. Keep common review responsibilities in the shared brief.

Offer techniques and examples as choices. Requiring an attempt from every row can
make reviewers seek attacks that fill the report even after they have
ceased to shed light on a consequential risk. Only the few named checks are asked for each
time, per `design@methodology@levels-in-a-reviewer-role`.

| Perspective | What can look convincing | What a specialist can try |
| --- | --- | --- |
| Correctness | Tests cover the documented path. | Find another writer, earlier refusal or adjacent fault. Check wider coverage before attributing a gap to the suite. |
| Knowledge | Every edited statement is accurate. | Make the next decision from an untouched consumer of a changed premise. Recover the need behind a surprising removal. |
| Instructions | The source states the right responsibility. | Reconstruct the actual delivery. Try the next choice with only the information available at that point. |
| Fitness | The proposal handles every use the author named. | Walk a real use and seek an omitted commitment independently of the author's selection. |
| Architecture | A split makes each unit easier to describe. | Trace a shared invariant across the proposed boundary and ask what a maintainer must now understand together. |
| Specification | Implementation and project interpretation agree. | Derive the permitted outcomes directly from the applicable source first. |

A second path can defeat both a code claim and its tests. Keep these
techniques together in correctness review. A knowledge reviewer can
also discover a false code claim while pursuing a different question.
Neither needs to drop a consequential lead because the other could
pursue it.

### How the record uses the model

Ask the knowledge reviewer explicitly to examine how the record uses
the model. A reader who follows every reference by hand can recover
the whole argument while missing what an ordinary lookup leaves out.
In the first grounding migration, the Transcript argument for reading
local Codex events cited the comparison. A reader opening the argument
could miss that it concerned one installation. Declaring reliance makes
that qualification visible. See `design@query@limits-of-direct-premises`
for how the lookup and a worker assignment deliver it.

A general reader can meet a change to the record in a very small change.
Point them to the same guidance, so that they judge by the same standard.

The same comparison illustrates `design@knowledge@grounding-subjects`.
Declaring reliance there would make a change in one installation look
like grounds to reconsider why we give evidence an address. Review
both omissions and overstatement against what the recording method
teaches. The earlier decision reviewer explicitly examined placement
and splits. Requiring a finding for every unused feature could recreate
the disputes over divisions described in `design@knowledge@design-subjects`.
Judge what a reader could miss or infer incorrectly.

### Fitness and architecture

Fitness needs both the intended use and the existing record. A proposal
can overlook a constraint missing from its own brief. Treating every
departure as a defect would give precedent authority even when its
premises no longer hold. Recover the problem behind the old choice
and compare how each solution serves it. Leave changes to goals to
the owner.

Architectural advice is easy to justify with hypothetical requirements.
Ground a change experiment in actual variation, project direction or
history. Look for both needless coupling and the cost of scattering one
responsibility. A better direction may warrant an opportunity issue even
when undertaking it now would disrupt unrelated work.

### May roles be merged or dropped?

On 22 December 2026 we proposed to reduce the reviewer roles, since some had seen no use. The owner found all of them valuable and saw that some might need merging. "Their existence and
independence were extensively discussed and designed. Do not change them on a whim." They put the lack of use down to the roles being new and to instructions
that did not say well when to use each. So look for that first. See `design@methodology@lack-of-use-does-not-justify-removal`.

## How can a reviewer get beyond initial agreement? `subject:reviewers-ask-how-success-could-hide-a-failure`

### Ask how success could hide a failure

An author and a reviewer can share a blind spot even if they work
separately. Repeating the author's checks gives them a particularly
good chance of doing so. Ask how the most convincing evidence of
success could coexist with a consequential failure. This gives
reviewers a way to start even when the change looks right.

For example, the links from a plan can all resolve to the right
reports while a contributor cannot tell which findings apply to the
current proposal. Reconstructing every verdict could fix the ambiguity
at the cost of making people reluctant to save any reports.

### The tests of an author can share the mistake

The tests of an author can contain the coincidence that hides a mistake.
In December 2026 a session made `squash-scattered` refuse a fold whose
joined message would be misread under its target's encoding. In the
author's fixtures the first commit of the range was also the target, and
each fixup named its final target directly. A reviewer separated those
identities and altered the code to confuse them. The existing tests still
passed. One of the altered versions recreated the corruption the change
was meant to prevent. The production code was right, and nothing in the
suite would have noticed if a later edit had made it wrong.

That reviewer also followed the advice the change gave to a caller. The
design said a refused automatic fixup had to be repaired by hand. Naming
the commits, with a UTF-8 commit as the anchor and a message file, worked.
Confirming that the command refused would have left the false advice
standing. When a result tells someone what to do next, try doing it.

### What the roles teach of this

The shared part of the roles gives ways to do this. The first two, using the result for real and searching every place of one kind, are what led to most unexpected findings, per
`grounding@methodology@how-reviewers-use-their-role`. Keep the one that questions the expectation itself, so that a reviewer can question
a costly rule while still assessing conformance to it.

A plausible failure can disappear on following it to the caller.
Have reviewers investigate their own findings before presenting them
as defects. Preserve important doubts they could not resolve. Ask
what meaningful challenges the work withstood so the caller can
distinguish initial agreement from examined confidence. An inventory
of every attempted check would give little insight into their value.

## When is an independent derivation worth its cost? `subject:derive-the-answer-before-seeing-ours`

### What starting from the rule shows

An explanation can make the chosen result seem inevitable. A reviewer
who has seen the implementation may interpret an ambiguous rule through
it. A reviewer who starts with the rule can establish what it requires
and what it leaves open. A different answer can reveal either a defect
or legitimate discretion.

Use that ordering beyond specifications when seeing an answer could
hide a consequential difference. Bound the effort by identifying the
smallest useful comparison. Recovering what an old mechanism protected
may expose a loss without independently designing its replacement.
The dispatcher can preserve this opportunity by describing the problem
without giving away the solution. Readers can also choose this technique
within their assignment while the opportunity remains.
A reader who already knows the answer
can still test it, but cannot demonstrate unaided discovery.

### Asking for the order does not show that it happened

Asking for that order does not show that it happened. The reviewer of the
fold described in `design@methodology@reviewers-ask-how-success-could-hide-a-failure` was asked to derive risky cases before opening the
code, and reported doing so. The first list visible in its transcript
comes after it had read the implementation, and the faults are expressed
in the implementation's terms. The findings stand on their own evidence.
We cannot credit them to the ordering. Where a conclusion depends on the
order, ask the reader to save the expected cases before looking.

### When the project follows an outside source

A project can claim conformance to a standard or fidelity to a
scientific algorithm. Establish the claimed relationship first so
the reader knows which part of the source applies. Derive expectations
before reading the project's detailed interpretation, then account for
authorised departures. This comparison can expose a mistranslation.
It cannot establish the mathematical soundness of the source itself.
That question calls for relevant expertise and a separate assessment
which a project can teach in its own reviewer role.

## What if two readers would act differently? `subject:disputed-instructions`

### A different choice and a different obligation

A contributor can fulfil a responsibility using a technique the
reviewer would never choose. If both agree on what the work owes its
readers, the reviewer can challenge the result by showing what the
chosen technique missed. A preference for another technique alone
cannot establish a defect.

A different problem arises when one reader believes the technique
itself is required and another believes it optional. They might even
choose the same technique today. When a later contributor chooses
another one, a reviewer could reject sound work or accept a real
omission. Settling the question privately for one session leaves the
next pair of readers with the same problem.

### Was the freedom intended?

The absence of a prohibition elsewhere is weak evidence that the author
intended discretion. In the first workflow audit, four of six findings
that such a criterion would have set aside had an intended reading
recorded only in a temporary plan. See the pass 5 account in
`grounding@methodology@audits-kept-finding-faults-in-their-own-repairs`. This is a
reason to look for lost intent before dismissing a disagreement. The
counts cannot tell us whether prescribing a single action would have
improved the work. See `design@knowledge@value-of-guidance` for the
combined pressures on authors.

### What warrants asking for a repair?

A reviewer can construct a second reading even when no contributor
has voiced one. An instruction can say “any design work” and then
list occasions. Try a design choice that arises during a repair outside
that list. The reader who took it as exhaustive may see no reason
to consult the standard. Reviewers who made the same inference can
miss the omission. Establish the intended scope before declaring the
work deficient.

Compare what the readers believe would be permitted in the same
circumstances. Then ask what would change if a contributor took
another course. Two readers can both ask an expert today but disagree
over whether any other qualified reader would be acceptable tomorrow.

| Source of the difference | What would warrant action |
| --- | --- |
| Ambiguous responsibility | The readings change who owes what, when or under which conditions. Clarify that boundary. |
| Legitimate discretion | The choice may still produce a poor result. Identify the consequence before challenging the choice. |
| Difference of judgement | Readers apply the same standard but weigh the evidence differently. Investigate the disputed premise or consequence. |
| Missing design decision | Establish whether the question was settled elsewhere. If it remains open and matters, take it to whoever can decide. |

These explanations can coexist. For example, an author can explicitly
leave the choice of technique open yet omit the knowledge needed to
judge a risk. Ask how the reading could affect a responsibility or
the quality of the decision before recommending a wording change.
A reader can show that risk before a mistake occurs.

An actual contradiction leaves the reader no permitted course. Establish
that both requirements apply together and check for a governing priority.
Removing a constraint that serves no purpose may restore a choice
without adding another rule. See `design@knowledge@precision-and-discretion`
for the distinction between helping someone choose and choosing for them.

## Why does a finding say what acting on it costs? `subject:a-finding-says-what-acting-on-it-costs`

### The findings, and not the number of readers

Reviews had grown costly under 0.12. The owner did not find the number of reviewers excessive, and finds specialists "overall much better at reviewing".

> The real cost of the old reviewers was more in how they performed review and returned findings that tended to manufacture records or over invest in code
> robustness.

See also `design@methodology@adverse-conditions` for a case where review after review added checks.

### A finding comes with its cost

The shared brief asks a reviewer to say what acting on a finding would cost, and lets them report what the project could do without. A first draft told them to leave costly findings out.
The owner corrected it: such a finding "should still get returned", with its cost. Otherwise the reviewer decides alone what the caller never hears of. The session that receives
a finding owes it a judgement and not a change. More specialists make this more important. If reviews
again lead to guards and entries that nobody needs, look at these two passages of the brief before reducing the number of readers.

### A finding needs no remedy

Aim for constructive findings. Identifying a conflict the owner needs
to resolve can change a decision even when the reviewer cannot propose
a remedy. Requiring a solution could suppress the finding or invite
premature design. Conversely, observing an unused suggestion gives the
caller little to act on without showing its consequence. Participation
or verification can itself be promised. Its absence can matter even
when the product works.
