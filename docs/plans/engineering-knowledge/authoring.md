# How should contributors teach agents a way of working?

Start here before relocating the remaining principles or rebuilding the
other methods. A project can already extend the handbook. Correct file
assembly tells its authors little about whether their addition helps.
We have the same problem when deciding what to ship to every project.
Use the emerging method ourselves as we work.

## Recover one problem at a time

Find an occasion where a reader needed help. Ask what could go wrong
and how earlier approaches addressed it. Test the need against today's
product, including whether the old procedure itself caused the problem.
Discuss the response while the owner can shape it. Maintain the design
subject, the source of the guidance and the delivered experience together.
Look for the same problem elsewhere before adding another rule.

Try this approach on later methods if it helps. At useful intervals ask
two independent readers different questions.

| Perspective | What to investigate |
| --- | --- |
| Correctness of the recovered design | Try to disprove an argument we now rely on. Follow a case from the proposed method through its delivered surroundings. Can an author and a reviewer recognise the same responsibilities, decide what applies and act on it? |
| Historical omissions | Start from earlier materials and their history. Which problems and safeguards would we overlook by starting with the new design? Has a requirement lost its force, audience or occasion without a reason? Which past problems have disappeared? |

Give each reader enough scope to follow unexpected evidence. Preserve
the distinction between a historical observation, a prediction and a
current defect. An omission is a lead. Decide whether the underlying
problem warrants action before reinstating a solution. Compare the five ways guidance can lose its effect in
`design@knowledge@learning-from-our-own-use`.

## First subject — what does the author require?

The first increment addresses `design@methodology@configured-workflow`
and `design@methodology@authoring-occasion`. Make essential responsibilities
recognisable in a section of their own. Explain guidance and capabilities
at entry. Surface conflicts with durable instructions as well as requests.
Compare two cases. Substituting a specialist for a managed reviewer
can preserve independent scrutiny. Waiving scrutiny because tests pass
changes what the workflow guarantees. Leave an explicit departure up
to the owner. Revisit existing methods as we reach their subjects.

### What the first correctness review caught

We weakened the review requirement while trying to explain the new
distinction. The first draft moved the only direct statement that
every contribution receives independent review into a table example.
The reviewer questioned whether that still read as binding. Restore
the direct requirement. Check examples against the actual surrounding
instructions whenever the example itself carries a responsibility.

A project addition follows the shared method. It can identify its own
responsibilities where it appears, but cannot move them into the
opening of the shared method. Keep the distinction essential and
teach the heading as a way to make it visible. Other methods still
need their responsibilities made explicit as we revisit them. In
particular, decide how a reviewer or extension author should recognise
the scope of transcript review after design.

The review also distinguished identifying an owner's ruling from
repeatedly asking for one, and sharing criteria from supplying an
author's argument to an independent reader. Try these cases again
as the authoring method grows.

### What the historical review recovered

The earlier design at caf69475b explicitly recognised that an addition
could silently remove a duty. The reorganisation in the commit
“Organize the methodology record by subject and leave migration mode”
removed that sentence. The handbook reference still told readers how
to replace advice. The gap was about what could be replaced. The
first increment restores the distinction, including local additions
and conflicts with outside instructions.

The spec at ad641a4be, especially arguments a1 to a3, records the
difference between what the authoring skill and the audit would admit
for the same prediction. Keep one standard accessible to everyone
judging a proposal, including retrospective intake. Revisit inherited
issue arguments about repeated lapses before using them to decide
a repair. Examples include
`issue@methodology@where-knowledge-goes-slips-recur-in-commit-messages-and-heads`
and `issue@orchestration@review-briefs-recur-against-the-review-invariants`.
The historical review sampled the transition and relied in part on
earlier summaries. It identifies design risks without establishing
how often agents make any of these mistakes today.

## Next question — when should the instructions change?

Compare the agent-configuration skill and the account of how installed
text changes in the agent-skills design at v0.12.0, configuration
guidance at 0f0fe26db, `design@methodology@instruction-admission`
and the current handbook reference. The reference explains how to
publish an addition. A reader could formerly find help deciding whether
to make it.

The old need test asked what an agent would do differently without a
statement. Its recorded occasion was a root instruction about an issue
in another project that could go stale without a change here. A later
rule applied the question at clause level. Test whether that unit
obscures the value of an explanation, a term or an example that helps
readers recognise a situation. Compare an author adding a useful way to
investigate with one adding another reminder after a missed instruction.

The old account of changes judged in isolation describes a design
section kept for the sake of one paragraph that belonged to a later
activity. Moving that paragraph changed the need for the whole section.
Explore the instructions received together and their order. A review
of changed sentences alone can miss this interaction.
