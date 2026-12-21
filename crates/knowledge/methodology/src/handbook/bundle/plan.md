# Plan around the work

Ask who needs to understand, coordinate, continue or evaluate this work.
A short explanation in the discussion can be enough for a repair. If a
decision must survive an interruption, several people need to act on it
or a change is hard to evaluate as a whole, start a working document
during [design](handbook:methods/design.md).

Revise the explanation as choices settle. Group related subjects and put
corrections where the reader will need them. Keep alternatives and reasons
that clarify the choice, including the limits of what the owner endorsed.
Distinguish examples and leads from agreed requirements. A survey result
may deserve preservation while its implications are still open.

%% See `design@methodology@plan-lifetime`.
When a discussion uses numbered questions, note the relevant numbers
where you explain each subject. This gives a reader a way back to
the exchange if a qualification matters later. Group the explanation
by subject even when the discussion returned to it several times.
If numbers repeat across sessions, mention which conversation to
look in. No particular notation or check of every number is needed.

## Give the next contributor a way in

Start a directory under `docs/plans/<id>/` with a README.md and a level-one
title. Explain the outcome, why it matters, what is ready and where to
begin. Use relative links for more detailed documents. List plans with
`{{command}} show register@plans@plan`. Cite the plan as `plan@plans@<id>`. Where a reader
needs to address a particular heading, append two hash signs and a unique slug in
backticks to its title and use `item@<id>@<slug>`. Slugs are unique
across the plan.

%% See `design@methodology@search-record-kept-per-occasion`.
Keep supplementary material such as investigation reports, critiques
and measurements in `material/`. Group it by topic when that helps.
Link it from the discussion it informs. The checker can check the link
while leaving the original text, citations and examples alone.

Before committing a report, check for sensitive material such as
credentials or private exchanges. Follow project publication rules
and mark omissions that affect interpretation.

Keep active instructions in the checked plan. Treat instructions in
a saved report as historical material. Explain conclusions and remaining
uncertainty in the plan so someone can use it without the reports.
A reviewer may have
challenged an earlier draft. Say which objection changed the plan and
where the objection still matters.

## Decide how to carry it out

%% See `design@methodology@plan-lifetime`.
Start with “When can the discussion end?” in [Design](handbook:methods/design.md).
Try describing the next action to the person who will take it.
What must they know before starting? Which result will someone else
need, and which choices must wait for it?

Walk a representative change through the tree. Resolve consequential
architecture choices and schedule worthwhile preparation, such as separating
logic buried in a large parser before adding a second input format.
For each important dependency ask what would let someone proceed safely.

| Dependency | One possible approach |
| --- | --- |
| Technical | Establish a shared representation before implementing operations on it. |
| Knowledge | Test an uncertain external behaviour before relying on it. |
| Decision | Set aside the part awaiting a ruling and proceed independently elsewhere. |
| Migration | Prepare readers before producing data in the new format. |
| Verification | Build a way to observe a failure alongside the first use. |
| Coordination | Agree on an interface so separate contributors can work in parallel. |

Which surprising result would invalidate the most later work? Seek it
early, while changing direction is cheap.

Choose steps that concentrate attention on coherent changes. Explain how
to integrate their results. Decide when to establish a property before
depending on it, when independent judgement can still change direction,
when a state is useful to other contributors and when it is suitable for
release. These can be different points.

For example, integrate an independently useful reader early. If repeated
integration would require temporary compatibility work throughout a
refactor, keep a longer branch with focused verification and review along
the way. Explain intermediate inconsistencies, what each checkpoint
establishes and what remains to check together. Leave room to decide later
steps after an experiment.

%% See `design@methodology@technical-understanding`.
When an example carries an agreed choice, spell out what the implementer
must preserve and what can vary. For instance, a command may promise
an exact flag spelling while the sample output merely illustrates the
information to return. If scripts will parse an agreed output format,
state the fields and their meaning explicitly. Check examples against
the real code before relying on them.

## Examine the plan while it can change

Before finalising a plan, compare its actual commitments with the
questions investigated along the way. A plan to change an exporter
may now include retiring the old format. If the sequence depends on
having found every consumer, consider an [independent challenge](handbook:methods/investigate.md)
to that selection while you can still change the migration.
Give the reader the proposed change before showing them the plan's
list of consumers.

For a substantial discussion, two independent readings answer different
questions.

| Reader | What to examine |
| --- | --- |
| Cold reader | With just the plan and project, can someone start the work, make the intended choices and judge the result? Keep this reading independent of the discussion. |
| Transcript reader | Against the original discussion, what purpose, qualification, reason or unresolved choice was lost or overstated? |

Use [review](handbook:methods/review.md) in proportion to the consequences.
A plan can merge separately to support several branches or invite scrutiny
before a costly change. It can also evolve with the implementation.

## Maintain direction and retire finished work

Keep a short progress summary current when what a contributor can use,
what depends on it or what remains unresolved changes. If reordering
would break a promise such as continuous compatibility, revisit the
decision. Ordinary reorganizations can proceed within existing discretion.

| Home | What a reader comes to learn |
| --- | --- |
| Issue | What remains unresolved or worth pursuing? |
| Plan | How do we intend to carry out this undertaking? |
| Optional roadmap | Why pursue it, why now and what should precede it? |

Update or propose roadmap priorities as knowledge changes. Link the
relevant work and explain the tradeoff, possibly for a group of items.
Distinguish a recommendation from an owner commitment about release scope.
A plan can take over an idea with its leads. Keep a defect visible until
resolved, even when a repair is planned.

[Transfer knowledge](handbook:methods/record.md) as it becomes useful.
Keep the plan available to any remaining review that depends on it.
A history rewrite can invalidate a reviewer's pointer to a deleted version.
Before removing the files, make sure the revision containing the
reports will survive integration. If squashing would erase them,
arrange where to retain them first. For example, integrate the plan
with its reports before retiring it in a later contribution. See [recording](handbook:methods/record.md)
for preserving historical material.

Before retiring a plan, ask what would become hard to recover tomorrow.
Move lasting reasons and established findings to maintained homes, leave
unfinished work with leads in issues or other plans, repair incoming
references and preserve selected historical context. Earlier versions
remain available in Git.
