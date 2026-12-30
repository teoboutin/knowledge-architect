# Establish or reconsider project foundations

Use this when writing or revising goals, starting a project, changing
direction or examining the foundations as a whole. An ordinary [design discussion](handbook:methods/discuss.md)
can also reveal a missing purpose or put one commitment in doubt.
Explore it here and bring the result back to the choice at hand.
An incomplete record is a starting point. Establish enough for the
choices ahead and identify consequential unknowns.

%% See `design@methodology@forming-a-purpose`. Keep the four approaches
%% independent. A draft can be the first way to discover the question.
## Discover the purpose

Ask the owner to describe someone using the project successfully.
What can they do, where, with whom, and why is it worth enabling?
If the owner can describe a difficulty more easily than a desired
outcome, start there. They may form a view as you explore what
different answers would mean.

When two desired outcomes seem to compete, try a design that could
serve both. If a conflict remains, show who would lose what. Which
outcome should take priority here? Would that priority hold in
other circumstances?

### What could bring a purpose into view?

Choose a comparison that speaks to the uncertainty. These approaches
can help at different moments in the same discussion.

| Approach | What to try | Where it can mislead |
| --- | --- | --- |
| Imagine a disappointing success | Suppose every requested feature works. Walk through a day using it. What would still leave someone dissatisfied? | An invented mishap can distract from ordinary use. Ask who would encounter it and why it matters. |
| Rebuild the project from nothing | Set the current structure aside. What would you want first? What would that give someone a reason to build next? | Priorities and ways of working can matter even if the finished software looks identical. |
| Apply a proposed rule to concrete cases | Try a familiar use and a neighbouring one. What would the rule require, allow or rule out? Which consequence surprises the owner? | Settling how to handle one case can suggest a restriction nobody wants for future designs. |
| Examine an unexplained preference | When the owner keeps favouring one approach, ask what they would miss if another worked equally well. Vary the cost or circumstances. | A preference can reflect a temporary constraint. Even a recurring choice can be a useful technique the team is free to reconsider. |

### Offer an idea the owner can challenge

You can propose a purpose the owner has never mentioned. Say how
you arrived at it and what pursuing it would change. Distinguish
your suggestion from an interpretation of something the owner said.
Give them room to reject the premise or suggest a different aim.

For instance, an owner wants to keep an editor simple. You suspect
that one person should be able to work without coordinating with
anyone else. Try a deliberately broad draft.

> To explore what simplicity means here, suppose we ruled out
> collaborative editing. That would exclude two people merging
> simultaneous edits. Would we also want to rule out a presenter
> asking an agent to move a picture in the window they share?

Perhaps the owner wants that second use and only wants to avoid
reconciling conflicting edits. Or perhaps neither case gets at their
concern. Ask what would make the editor feel complicated to them.

Label an exploratory draft as a trial. It can leave gaps or push an
idea further than you would recommend. Working notes can keep useful reactions
while the purpose is still taking shape. An answer about one case
can guide design while the wider purpose remains open.

When asking for approval, show the wording you actually propose to
keep and the consequences a future contributor could draw from it.
Check what the owner wants future work held to before treating an
answer as a commitment.

%% See `design@methodology@review-goals-as-a-set`. These are two
%% starting points for reasoning, even after reading the whole record.
## Reconsider an existing project

When first documenting an existing project or substantially revisiting
its direction, use both approaches, in either order. You can set the current organisation of the goals aside even
if you have already read them.

| Starting point | What to try | What you could miss |
| --- | --- | --- |
| The owner's purposes | Describe who should benefit and what they should be able to do. Which needs have no place in the current goals? | A commitment the owner took for granted or forgot. |
| The existing project | Pick a significant capability or recurring restriction. What gave someone a reason to introduce it? Who would miss it today? | Explaining why today's solution exists can make it seem essential even when the need has changed. |

Imagine the same software developed another way. Who chose the
direction? Who understands the result? What did it cost them?
A priority can change which tradeoffs the owner accepts even when
the list of features stays the same.

If an old restriction seems unnecessary, [recover its purpose](handbook:references/knowledge/recovery.md)
before proposing to drop it. Ask which circumstances still hold and
what else now protects the people who depended on it.

## What kind of knowledge emerged?

Classify claims by what a reader can do with them. A single explanation
can contain several kinds of knowledge.

| Kind | Reader's question | Response to contrary evidence |
| --- | --- | --- |
| Goal | What does the owner independently require or want? | Explain the conflict. Obtain the owner's ruling before changing the commitment. |
| Principle | What reasoning should guide similar choices? | Apply it, explain an exception or revise through ordinary design authority. |
| Assumption | Which conditions or expectations do we rely on, and where? | Check applicability and reconsider dependent choices. |
| Grounding | Who observed, reported or inferred what, under which conditions? | Verify at source, qualify, refresh or correct. |
| Design | How does this work, which choices are intentional and why? | Compare current alternatives and consequences within the authority available. |

**Test a proposed goal.** If a better solution served every other purpose
without this property, would the owner still want it? Include the actual
operating cost. A separate service might offer identical search while
adding a second system to maintain. A stated preference can itself be
binding. A reason for wanting something helps readers interpret it.

**Test a boundary.** Would the owner welcome a compatible contribution
extending support without burdening intended uses? Distinguish required
support, cases outside the support promise and cases the owner positively
excludes. Depending on Git today need imply no objection to another
version control system tomorrow.

**Try the reasoning elsewhere.** A principle should tell a reader when
to act, how and why. Test a second application and a counterexample.
Outside its scope, leave it alone. For an exceptional cost, explain the
departure. For repeated exceptions, reconsider its scope. If its premise
fails, revise the reasoning and revisit choices that depended on it.

**Separate expectation from evidence.** Observed short discussions may
justify expecting most to fit one session. Describe what that expectation
allows, how to recover from exceptions and what would undermine future
reliance. A condition required for correctness deserves a stronger warning
than an ordinary case. Keep a premise used by one choice with that choice.

Declare a principle or assumption within the design subject that
explains why the project needs it. In the declaration itself include
enough context to judge when to apply it, even when reading the whole
collection separately. Check that reading with `{{command}} show principles`
or `{{command}} show assumptions`. Edit the source subject and regenerate
the reading copies with `{{command}} generate`.

%% See `design@methodology@goal-one-meaning-any-breadth`. Keep the
%% unfamiliar case. Replaying only the original requests can miss the error.
## How far does the wording reach?

**Distil the intent.** Look across the owner's requests. What would
still matter in a situation they haven't described? Propose wording
that captures that purpose. Check that it preserves the distinctions
that mattered in the original cases.

**Test the wording.** Try a plausible case outside those examples.
Read the draft as a contributor deciding what to build. What does
this goal require? What does it permit without requiring? What does
it rule out? Check the other goals before concluding the project
leaves a choice open.

Suppose an author wants to read slide text without the editor and
review wording changes in Git. For text slides, “Keep the entire
presentation in one human-readable text file” sounds promising.

Now add a photograph. Could a contributor store it beside the text
file? The word “entire” would give a reviewer grounds to object.
Ask whether the author also wants to send the presentation as a
single file. Would that matter only for distribution?

If the concern is reviewing text, try “Let authors read slide text
and inspect wording changes with ordinary text tools.” This rules
out a format only the slide editor can read. It leaves room for a
separate photograph without committing the project to image support.

Bring surprising consequences to the owner. Revise the goal where
the case reveals a missing or unintended commitment. Leave choices
about how to handle the case to design when the purpose is clear.

%% See `design@methodology@what-shows-a-goal-met-is-design`.
## What would show that we are meeting the goal?

When a draft says how to tell whether the project succeeds, separate
three questions. Suppose a team wants new contributors to be able to
work without waiting for someone to explain each task.

| Concept | Question | Example |
| --- | --- | --- |
| Commitment | What should the project achieve? | Help newcomers recognise and carry out unfamiliar tasks independently. |
| Evaluation | What evidence would give us confidence? | Observe whether a newcomer can find the relevant guidance and use it to complete a task. |
| Solution | How could we deliver that outcome? | Publish a handbook organised by activity. |

Suppose we require a separate handbook chapter for each activity
as evidence that contributors have the help they need.
Try challenging that criterion in both directions.

- **Could we pass and still disappoint the owner?** Every chapter
  could exist while newcomers have no idea which one to open.
- **Could a better solution fail?** A single worked chapter could
  help newcomers understand how two activities fit together and
  when to switch between them.

Counting chapters might still expose an omission. Explain in design
what the check can tell you and where you need other evidence.
That lets contributors improve the evaluation as they learn more.

Ask whether the owner needs the property itself. An instrument may
have to deliver a result before the next measurement starts because
the operator uses it to set up that measurement. Keep that deadline
in the goal. The trial you run to check it can change.

## Examine the proposed commitments

%% See `design@methodology@review-goals-as-a-set`.
### What belongs in the introduction?

Use the introduction to explain the project and how its commitments
fit together. Include priorities the owner wants contributors to
respect when purposes compete. Say when each priority applies and
which tradeoffs remain open. A choice made in one design can depend
on circumstances that will change.

Try satisfying every individual goal while losing something the
introduction promises. If the owner would still require that outcome,
give it a goal of its own. Keep the explanation that helps readers
understand the collection.

A group introduction can qualify all its members. Suppose several
tools must each work without the rest of the suite. State that once
above their goals. Before moving a goal into or out of the group,
check whether the owner wants that condition to change with it.

When judging a proposal against one goal, read the register opening
and any introduction to its group. A priority or shared qualification
can change which compromise the owner would accept. A lookup of the goal
with `{{command}} show` includes both. To weigh several goals, read the source
files directly as described in [Investigation](handbook:methods/investigate.md).

### Read the commitments together

Use a short opening, optional level-two groups and level-three goal
headings ending in stable slugs. For example, the heading below
gives the goal the identifier `offline-use`. AGENTS.md lists the titles
for readers who have no reason yet to look for a goal, so write each one
to be recognised. Run `{{command}} generate` after changing one.

```markdown
### Keep field notes accessible offline `##offline-use`
```

Let a list expose several outcomes
where a compressed sentence could hide one. Include explanations that
clarify intent. Keep separate technical claims traceable to their sources.

Discuss related choices in small groups. Give the owner a chance to
read the complete resulting account together, including the opening
and group introductions. What would someone pursuing these goals
prioritise? Has a purpose fallen between two groups? Would the owner
recognise the project they want?

Seek [independent examination](handbook:roles/foundations.md) against the
discussion, the other commitments and what downstream readers might
conclude. For an individual change, focus on the affected meaning and
its interactions. For a redirection, look across the whole set for
lost purposes.

### What should change after a finding?

Ask for a case where the disputed reading would change a decision.
What would the project owe, allow or exclude under each reading?

| What the case reveals | What to try |
| --- | --- |
| Both designs honour all the commitments and the owner leaves the choice open | Leave the choice open. Explain the discretion if readers are likely to miss it. |
| A reader missed a qualification already present | Trace how they reached the goal. Would moving the qualification or changing how they find it help? |
| An example has become a requirement | Recover what the owner wanted to protect. If the example offers a useful solution, take it into design. |
| Readers disagree about the outcome owed | Check the exchange and related commitments. Show the owner any remaining difference and ask which outcome to preserve. |

If a binding goal seems harmful, unachievable or in conflict with
another, explain the consequences and ask the owner what to reopen.
Keep existing commitments in force pending a ruling. Continue work
that leaves the disputed choice open.

### When have we settled enough?

If successive reviews keep finding problems in the last repair,
return to the original concern. Are we trying to settle every possible
design in the goal? Would the reviewer's standard reject a decision
the owner wants to leave open? Try the shorter wording on the original
case and on the cases that prompted each consequential change.
Check which qualifications protect a ruling the owner still wants.

A finding can help the owner confirm that the words leave exactly
the freedom they intended. Keep the wording when it still serves.
A round without findings cannot settle a known conflict.

Show the owner the resulting text and its consequential implications
together. Point out any commitment the proposal would drop or weaken. Moving
a goal into a principle or assumption can change who may revise it
even if the wording stays the same. Obtain the owner's ruling on
those changes. Faithful editorial improvements
can proceed without another ruling on each phrase. Recheck substantive
changes and interactions. If a question remains, identify what depends
on it. Bring material disagreement or a stalled decision back to the
owner. Use [Review](handbook:methods/review.md) to judge whether
further scrutiny is needed.

Whenever you revisit goals, reread the opening of AGENTS.md. Would
a newcomer form the right idea of the project's purpose, users and
conditions of use? If that understanding has changed, revise the
[project introduction](handbook:references/handbook.md) and check the
regenerated page. Keep the full commitments in the goal home.

%% See `design@methodology@goal-one-meaning-any-breadth`.
## What did the earlier wording protect?

Suppose an old goal calls for a linked documentation website. An
interactive viewer inside the editor could make navigation easier.
What would someone outside the project lose? If the owner also wants
to publish documentation for independent readers, preserve both
purposes. Leave the format open unless it matters in its own right.

Follow [incoming references](handbook:methods/record.md#what-depends-on-the-passage-you-are-editing)
while the old goal still resolves. Search for uses in other words too.
Ask what each argument needs from it.

- An editor command that follows a link might depend only on navigation.
- A release procedure that makes the manual available to users might
  depend only on publication.
- A choice of hosting service may still need a design explanation.
  Neither new goal by itself requires that service.

For a large revision, a temporary table in the [working document](handbook:methods/plan.md)
can help. Put the earlier wording beside the purposes it served and
where each belongs now. A former requirement could become a principle
or an operating assumption. If the owner retires it, check what still
relies on it. Revise affected decisions and instructions even when
their citations still resolve.

A newly approved goal can precede its implementation. Make the gaps
visible in issues or a plan. For substantial reconsideration, retain
a short account of context, examination, rulings and where displaced
knowledge went in the branch history, in the message of a commit of its own.
