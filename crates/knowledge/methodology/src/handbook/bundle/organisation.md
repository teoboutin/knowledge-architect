# Organise explanations that readers use together

%% See `design@methodology@subjects-follow-the-question-a-reader-brings`.
When a subject grows, try entering it from two different tasks.
Would the readers need the same answer? See [recording](handbook:methods/record.md)
for the distinction between an independently useful explanation
and a part that needs only a heading. The last section has the form of the maps, for a register that
starts or an area that has grown.

## Which questions need to stay together?

Try sending a contributor to the proposed subject with this sentence.

> Before changing how we enumerate Git references, read what keeps
> a commit reachable after we delete its backup.

A detached worktree's HEAD can keep a commit reachable even when
no branch does. But what if Git can prune the worktree record? And
could two backups justify deleting each other in the same cleanup?
Examine each case carefully. Give them landmarks within the explanation
of what survives cleanup so the reader can judge the whole rule.

Try the reverse too. If you keep everything together, how much will
a reader have to skim to find the reasoning they need?

> Before changing the search display, read which introductions a
> reader needs when opening a result.

An author of the search display and someone checking whether area
paths are unique both care about navigation. Each can use a different
answer independently. Give them more precise destinations than a
single subject called “Navigation”.

Existing citations can show you what brought readers to the same
subject. For new knowledge, imagine situations where someone would
use it. Consider what a future editor might miss. If changing a rule
always requires finding its exceptions elsewhere, try keeping them
together. If the parts change separately, try naming the question
each change answers. Several arrangements may serve those readers well.

## When explanations share a premise

%% See `design@knowledge@shared-premises` and `design@methodology@subjects-follow-the-question-a-reader-brings`.
Explain the premise in the terms that make each argument clear.
Keep the qualifications that could change the conclusion. To decide
what to connect, ask what establishes the premise.

Imagine a tool that saves backups when rewriting Git history. Relying
on reflog entries alone could leave users without a way to recover old
commits once those entries expire. A separate cleanup tool discounts
reflog entries when deciding which backups are safe to delete. Try
two changes.

| Imagine this change | Example |
| --- | --- |
| Replace one solution. Which other explanations need revisiting? | If the rewrite tool switches to another recovery mechanism, the cleanup tool still needs to judge whether it can discard existing backups. |
| Correct the shared premise. Who might now be drawing the wrong conclusion? | If we misunderstood when entries expire, check both the recovery and cleanup arguments under the conditions each assumes. |

Both explanations can mention expiry. Neither needs to cite the other
just because it mentions the same fact. If cleanup also promises to
honour the rewrite tool's recovery policy, point to that policy and
explain which guarantee constrains deletion.

Consider what the next contributor will need to know about expiry
itself. If establishing the behaviour took a difficult investigation,
preserve the evidence with its limits and point to it from the uses.
Even one use can justify saving that work.

An easy lookup can still have serious consequences. Imagine correcting
the fact. How would you find the other uses? If overlooking one could
lose data, keep a short account of the conditions and
link to it from each use. When correcting it, also search for the
operations affected. A writer might have mentioned recovery without
ever using the word “expiry”.

## When several readers need the same rule

Cite the policy that governs the choice and explain its local effect.
Suppose the project lets each new occupant discard the contents of
a review checkout. That explains why the reviewer must save a
reproducer elsewhere before releasing the checkout. A change to the
disposal policy could affect that advice. Including the exact directory
layout could leave stale instructions after an unrelated move.

When several readers must apply the same evolving standard, prefer
one maintained text. Link to it or derive the presentations from it
when that gives each reader what they need.
For instance, an author and a reviewer need the same criteria for
reporting a measurement. A shared passage can deliver those criteria
to both while each receives different advice on applying them.
For instruction delivery, see [authoring](handbook:methods/author.md).

## What will the reader already know?

Use an area introduction to help someone interpret the
collection. What question brings these subjects together? Which terms
or conditions would a newcomer need throughout? For example, introduce
the difference between preserving a file tree and preserving the history
that produced it before discussing operations that promise one or both.

Try entering halfway through the collection. Give `{{command}} show`
a design subject citation. Both this lookup and
`{{command}} partition design --bodies` give readers the register
opening and the introductions to enclosing areas. In a map, put shared
qualifications before the first area row or level-two heading. Later
remarks may only reach someone who opens the map itself.

If the reasoning behind an introductory statement answers a question
readers would pursue independently, consider giving it its own subject.
The introduction can still explain the conclusion readers need and
point to the argument.

## Open a register or divide an area

%% See `design@knowledge@design-navigation` and `design@query@register-partitions`.
Use the design README opening before navigation to explain the scope
of the register and how to interpret it. End the opening with a level-two
heading or start the navigation list directly. Begin exactly one bullet
per immediate child with its full area citation in reading order.
Suppose the area comparing.md grows. You can replace it with comparing/README.md
and child files such as timing.md. Keep the parent map entry unchanged.
In the new README, list the child as `design-area@<component>@comparing/timing`.
Subject citations such as `design@<component>@<id>`
continue to work wherever the subject moves in this register.
