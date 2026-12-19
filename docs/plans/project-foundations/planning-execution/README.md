# Develop a plan that can guide its own execution `##planning-execution`

Phase 5. Author the plan method and revise roadmap and execution advice
against the layout already established in `item@project-foundations@register-transition`.
Use this refactor to examine where progress notes helped and where
prescribing the next action would have interfered.

## Builds

### Planning as the discussion develops (Q281–285)

The owner used this evolving document to recover what we had discussed,
what we chose, what was already done and what still needed attention.
Those questions recur during the discussion itself. Waiting until the end
to assemble a plan would have left them to the conversation and memory.
The owner valued being able to change the shape of the explanation freely.
This is experience from one long discussion. A small decision can go
straight to its enduring home.

For the planning redesign, maintain the explanation while choices
are made. Group related decisions with their reasons, examples and open
questions. Mark a proposal as tentative wherever a reader might mistake
it for a choice. When ready to implement, read from the position of a
contributor who missed the discussion. Supply the missing order, concrete
work, verification and unresolved dependencies. Reuse the explanation
where possible so the writer need not reconstruct it and the owner need
not compare two independently maintained accounts.

Distinguish three uses of structure when deciding what to keep.

| Use | Example in the present implementation | What to examine |
| --- | --- | --- |
| Discover and relate documents | Plan directories identify milestones and slices. The harvested location changes how files are checked. | Which documents should be discoverable, editable and subject to current checks? |
| Address a particular item | A slug under Threads, Arguments, Criteria or Acceptance criteria can serve as a citation target within a plan. | Which references actually help a contributor follow an argument or locate a commitment? |
| Prompt consideration of a subject | The checker expects eighteen ordered headings in a milestone or standalone spec and five in a slice. | Does a reader or tool use the position or presence of this section? Would an example or a design question help the author more? |

The foundations milestone uses thread and argument citations in its
deliberation. This shows a use for addressable items without establishing
a need for the complete outline. Test readiness by having an independent
reader explain how to carry out the work and identify unresolved choices.
A complete list of headings cannot establish that the reasoning is sound.

Use writing guidance to keep a long document navigable. Consolidate
scattered conclusions by subject, resolve superseded wording and keep
open questions easy to locate. Offer outline examples. Move away from
mandatory section outlines while retaining useful navigation and references.

| Review perspective | Material | Question |
| --- | --- | --- |
| Outward, cold reader | Plan and project as a new implementer would find them | Can the reader act on the plan without reconstructing the conversation? |
| Inward, transcript reader | Plan and the discussion that produced it | Which decisions, qualifications, reasons or open questions were lost or overstated? |

Keep the cold reading independent of the discussion. A faithful plan can
still leave its implementer guessing. An actionable plan can implement
something the participants never agreed to.

One concrete consumer of a plan heading is the audit seed selector.
It reads citations under "What is already decided". Preserve the useful
selection behaviour or replace its input explicitly when relaxing outlines.

### Planning around the work (Q414–417)

Ask what would be difficult, unreliable or unnecessarily expensive
without a plan. The same session may benefit from one even when it will
start implementing immediately. A substantial discussion can also end
with a correction to durable knowledge and no implementation plan.

| Purpose | What the plan helps a contributor do |
| --- | --- |
| Communication | Understand the intended change and why it matters. |
| Coordination | See dependencies, parallel opportunities and how to integrate the work. |
| Continuity | Resume or delegate work without reconstructing the discussion. |
| Evaluation | Determine whether the result serves the intended purpose. |

Develop the working explanation into the plan. Consolidate the reasoning,
retain consequential qualifications and add what a contributor needs to
carry out and verify the work. A plan can develop unevenly. An experiment
may determine how later parts should be built. Keep the dependency visible
without inventing a sequence of branches, steps or commits in advance.

Use one mechanically recognized kind of plan with flexible subdivisions.
Retire the distinction between standalone specifications and milestones.
A milestone or slice can still be useful for explaining the work. Neither
needs to predict how it will be divided across branches or reviews.
Keep enough structure to discover a plan and navigate its contents.
The existing checker continues to govern the two plans being prepared
until the implementation changes it.

Allow supplementary material in whatever form helps the work. For example,
a raw survey can preserve costly observations while their implications
are still being examined. Later contributors can recover the source
material and judge what belongs in a maintained account. Preparing that
account can itself be substantial work. Keeping the survey with the plan
does not establish its claims or require immediate conversion. The design
of a grounding register remains deferred.

#### Plan structure and progress (Q418–421)

Give each plan an identified directory with a README.md and a title for
discovery. List plans in a generated index. Let authors organize the
remaining documents according to the work. Resolve a reference to the
plan as a whole. Support ordinary relative Markdown navigation within
it and optional addressable headings when another reader or document
needs to identify a particular item. Avoid assigning identifiers to every
heading or prescribing a sequence of sections. Give each addressable
heading a slug unique across the plan's documents. Refer to it with
`item@<plan>@<slug>`.

Use a conventional material/ directory for arbitrary supplementary files.
A survey can quote obsolete entries, an experiment can use another
project's conventions and measurements can be in a non-text format. Keep
these files outside ordinary documentation-content checks. A plan link
to a supplement should still resolve. Exercise a Markdown survey that
quotes a missing citation and a plan document containing the same broken
citation in its own prose. Only the latter should raise a citation finding.

Replace frozen harvested slices with a short, maintained account of
progress. Help the next reader understand what is already usable, how
that changes the remaining work and which decisions or checks are still
open. Update that account when the answer changes. Remove superseded
instructions and preserve relevant reasons in the appropriate homes.
Git history retains earlier versions. Avoid duplicating a commit log or
requiring an update for each action.

When migrating active plans, read completed slices for consequences still
relevant to later work. For example, the history commands milestone has
two completed slices and a remaining path rewrite. Its new reader needs
to know what earlier commands and interfaces the remaining work can use.
Keep that earlier milestone intact under material/previous/ and link it
from the short new README. No mechanical navigation inside the old
material is needed. The two plans driving this change keep their live
documents as described in `item@project-foundations@register-transition`.

#### Maintaining and retiring a plan (Q422–425)

Decide when to integrate a plan according to the undertaking. An early
independent merge can make a design available across branches and sessions
and invite scrutiny before reversal becomes expensive. A plan for a single
branch can evolve alongside the implementation. Keep the opportunity for
useful independent examination in either case. The separate planning merge
chosen for the present refactor still stands.

Close an issue when its purpose has been fulfilled or transferred. For
example, a plan can take over an unscheduled idea once it preserves the
leads and intended outcome. A defect still affects users while its repair
is planned. Keep it discoverable until resolved. A design question can
close when answered even if implementation has yet to begin.

Apply ordinary principles of owner involvement to changes in the plan.
Reordering or splitting work may be routine. Reconsideration becomes
consequential if the original sequence protected a commitment such as
keeping a public interface usable throughout migration.

Transfer knowledge progressively. At retirement ask what useful knowledge
or unfinished work would become difficult to recover if the plan disappeared
today. Move remaining reasons and established findings to maintained homes.
Keep unfinished work with its leads in issues or other plans. Preserve
selected historical circumstances and let obsolete instructions remain
in Git history. Check references from continuing work while the plan is
still available. Avoid requiring a separate disposition for each passage.

#### The optional roadmap (Q426)

A roadmap helps contributors and owners decide what to tackle next across
undertakings. It can cover known work before its design exists. The owner
has used whole design discussions to order work in Thaum, where a large
external specification makes much of the eventual scope knowable early.
Keep that use possible. Defer a dedicated roadmap planning method.

| Home | What a reader comes to learn |
| --- | --- |
| Issue | What remains unresolved or worth pursuing? |
| Plan | How do we intend to carry out this undertaking? |
| Roadmap | Why pursue it, why now and what should precede it? |

Keep checked references to the work. Preserve the reasons for inclusion
and ordering on the roadmap itself. A reason can apply to a whole group.
Thaum explains why it prioritizes coverage of the classic game and which
limitations might surface late as a consequence of postponing variants.
An ordered list alone would lose the tradeoff. An upcoming release can
likewise explain why several otherwise unrelated items matter together
without ordering every pair.

Agents can update priorities or propose changes on their own initiative.
Remove the blanket requirement for owner instruction before adding or
moving a row. Apply the same judgement as for other decisions. Distinguish
an agent's recommendation from an owner commitment, particularly around
release scope. Revisit the current repository roadmap's opening description
when applying this change. Preserve what an owner actually chose.

#### Choosing an implementation approach (Q427–431)

Ask what one change needs from another. Different dependencies suggest
different ways to make progress.

| Dependency | Example | Planning opportunity |
| --- | --- | --- |
| Technical | An operation needs a new data representation. | Establish the representation first. |
| Knowledge | A design depends on whether a harness can continue an interrupted conversation. | Try the uncertain behaviour early. |
| Decision | An owner choice affects one of several independent changes. | Isolate the dependent work and proceed elsewhere. |
| Migration | A writer will produce a format existing readers cannot interpret. | Prepare readers before switching writers. |
| Verification | A claim needs an observation the current tests cannot make. | Build the means of observing it alongside the first use. |
| Coordination | Two contributors need a common interface. | Settle enough of its meaning to work independently. |

Ask which surprising result would invalidate the most subsequent work.
Where practical, seek that result early. For example, testing what happens
to a worker's subprocesses on interruption can change the supervision
design before several orchestration drivers rely on it.

Separate the reasons for dividing the work.

| Boundary | Purpose |
| --- | --- |
| Implementation step | Concentrate on a coherent piece of work. |
| Verification checkpoint | Establish a property important to subsequent work. |
| Review checkpoint | Obtain independent judgement while it can influence later choices. |
| Integration boundary | Share a state suitable for continued development. |
| Release boundary | Provide a state suitable for consumers. |

These can coincide or occur at different times. Offer examples of how
to combine them. Integrate independently useful additions incrementally.
Use a long-lived refactor branch when intermediate integration would
require substantial temporary compatibility work. Work in parallel where
responsibilities are clear, experiment where important doubts remain
and migrate progressively where representations can coexist. A plan can
combine these approaches without declaring a strategy.

Explain what an important checkpoint establishes and what remains open,
especially during deliberate intermediate inconsistencies. A generated
handbook passing structural checks establishes currency and navigation
within those checks. Whether a new contributor recognizes the method they
need remains a separate question. Choose subsequent verification or
review accordingly.

## Claims

A cold reader can begin the work, identify the unresolved choices and
check a proposed change to its order. A discussion can also end with
knowledge, an issue or an explanation alone. A plan with no separate
specification or harvested directory remains navigable.

## Fixtures

Use a small repair, a previously interrupted milestone and the two
interdependent plans here. Try a survey in material containing obsolete
citations, a working example mistaken for a requirement and a significant
change to a premise discovered during implementation.

## Audit subjects

Reconcile planning, issue closure, roadmap, preservation, guidance for
changes during implementation and review of plans. Check the fate of
consumers of the former section headings.

## Fails alone on

A complete outline cannot demonstrate that the plan is executable.
Compare a cold reading with the original discussions independently.

## Premises that expire

Revisit progress and dependencies when later evidence changes the route.
Record the lessons of this branch before retiring the plans.
