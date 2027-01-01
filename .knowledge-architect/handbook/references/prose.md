# Writing technical prose for contributors

Use this reference when explaining a choice to an owner, maintaining
a design account, planning work, reporting a finding or writing
instructions. For agent instructions, also use [authoring](../methods/author.md).

Choose the standard by audience. A project's own style for end users
applies to user documentation even when it lives beside contributor notes.

## Start with the reader's question

The same observation can answer several questions. Suppose an attempt
to create a checkout failed and a directory remains.

| Reader | What they need from the explanation |
| --- | --- |
| Owner deciding whether to delete the directory | What it might contain, what can be recovered and what remains uncertain |
| Implementer planning recovery | How to distinguish a checkout still registered with Git from a directory left on disk |
| Reviewer assessing a repair | Which failure was reproduced and which states the repair actually handles |
| Maintainer revisiting the design | Why an unsuccessful command alone cannot establish that cleanup is safe |

Give the answer the reader needs first.

Introduce a term when it lets
you distinguish cases that would otherwise sound alike. For instance,
“release a lease” and “remove a checkout” have different consequences.
A checkout is a directory of project files. A lease gives one worker
temporary use of a checkout. Releasing a lease can leave the checkout
and its build cache available for the next worker.

## Show how the parts fit together

Choose a form that shows the relationship the reader needs to see.
These examples can be combined.

| What the reader needs to understand | A useful form |
| --- | --- |
| Several independent properties or responsibilities | A bullet list, or separate sections when each needs explanation |
| A sequence that goes wrong in another order | Numbered steps |
| Several subjects compared on common dimensions | A table with the same questions answered for each subject |
| Relationships or flows | A diagram showing what connects to what and in which direction |
| Alternatives and their consequences | A comparison table followed by the reasoning behind the choice |
| A causal argument | Connected prose that explains how one event leads to another |
| A distinction that is hard to express abstractly | A concrete example and a nearby counterexample |

### Keep the scope of a condition visible

Consider the sentence “If a check fails, save the log and tell the owner
what was verified.” Does the owner receive a report when all checks pass?
If the report is always due, separate the obligations.

- If a check fails, save its log before cleaning up.
- Report what was verified to the owner, including any gaps.

Where order matters, show the dependency. For example, cleanup can
remove the only copy of a log. This explains why the log must be saved
first and helps a reader judge whether an automatically archived copy
serves the same purpose.

## Make the reasoning available for challenge

Distinguish what someone observed from what they concluded. Consider
the claim “The reviewer ignored the instruction.” What could the
evidence establish?

- The published role contained the instruction.
- The worker's report omitted the requested comparison.
- We have yet to establish whether the worker received the instruction
  or performed the comparison without reporting it.

Inspect the delivered brief to check for a delivery failure. If the
instruction reached the reviewer, look for the comparison in their work
before concluding they skipped it.

Blaming the reviewer too soon can send the next contributor looking
for a wording problem in a brief that never arrived.

Try removing a claim such as “the overhead is negligible”. If the
conclusion no longer follows, give the reader a way to judge the cost.
State the measurement, its units and the conditions, or describe the
failure that would change the decision.

An owner can also value a property in its own right. Attribute that
preference directly. Someone who prefers a particular layout need
offer no measurement to justify that preference.

## Edit for clarity

Use familiar, direct language. Replace idioms that readers with
different first languages might interpret differently.

Prefer a precise technical term when everyday wording would hide a
distinction. Explain project vocabulary before asking a newcomer to
reason with it.

Read each paragraph from its opening sentence. If the subject changes,
try a new paragraph or a heading that names the new question. If two
short sentences leave the connection unclear, explain why one follows
from the other.

After shortening, put both versions side by side. The new text alone cannot show what it lost. Restore any condition, exception or reason that a reader needs to make
a different decision. Keep a useful example even when the abstract rule
takes fewer words.
