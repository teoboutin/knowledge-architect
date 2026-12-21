# What should survive a change of solution?

The owner remembers two recurring outcomes when asking agents to record
important information. Some sessions omitted consequential knowledge.
Others kept choices as minor as the name of a helper. Asking for every
decision, then excluding cases, left a rich history but made it difficult
to tell what a future reader would actually need. It could also invite
a plausible justification for a choice nobody had examined.

## Where to resume the migration

### The structural switch

All 25 design registers now use recursive areas. The conversion check
compared 670 subjects in their previous reading order, 445 reliance
statements and 23 embedded declarations before editing the explanations
of the change. The switch preserves subject identities. A former group
can become a child area or disappear into its parent when both would
serve the same readers. See [Investigation](investigation.md) Q966–1017.

The two relocation trials in [Foundations](recording-foundations.md)
and [Tools](recording-tools.md) describe the choices behind the 15
principles and eight assumptions. Read the live collections with
`cargo klarch show principles` and `cargo klarch show assumptions`.
Their generated copies replace the authored registers. Earlier counts
and references to former principles describe those trials.

### What remains

The structural conversion does not establish that the arguments hold.
Recover the reasons by subject, starting with Knowledge and its children.
Check the inherited introductions and the authority of each surviving
instruction. Treat old component lists as leads when assessing actual
dependencies. Keep the legacy exception for missing internal headings
until that work reaches the affected subjects.

The [intermediate conversion](recording-conversion.md) is historical.
Q1007–1014 favour manual migration with a worked example and diagnostics.
Selecting every warning by tag still needs separate work.

## Agreed direction

Keep the design register. Call the unit of explanation a **design subject**.
An engineering problem may be a need, opportunity, difficulty or tension.
A subject can explain several interdependent problems and choices. Give
the reader a way to recognise the problem from the title and opening,
including when they have never heard of the solution.

| Aspect | Question that helps recover the reasoning |
| --- | --- |
| Problem | What would become difficult, unsafe or impossible if we removed the solution? |
| Context | Whose work is affected, under what conditions? |
| Resolution | How do the parts of the present design address it? |
| Reasoning | What matters when comparing solutions here? What made an attractive alternative unsuitable? |
| Limits | What remains uncertain, which compromises did we accept, and what could change the answer? |

Use these questions to investigate and explain. They impose no fields,
order or quota. Sometimes several options were adequate and an owner
preferred one. Say so. A convincing explanation invented afterwards can
misdirect a later designer. Distinguish a present justification from an
unknown original motivation.

For example, independent reviewers need isolation without paying for
cold builds on every review. Persistent slots address that difficulty.
If a future build cache serves disposable checkouts equally well, the
difficulty still matters even if retaining a slot ceases to be useful.
See `design@worktree-pool@slot-persistence`.

A principle needs enough explanation to recognise the problem and apply
the reasoning independently. Deeper experience can live in a design
subject where useful. An assumption can rule out a difficulty or state
a premise of the solution. Explain what degrades when it fails.

## Discover useful knowledge before classifying it

Begin with the problem and what we learned. What might a competent
contributor reasonably fail to anticipate? What consequence would that
have for their next change? This is a strong signal. Even a familiar
problem may have a hard-won resolution whose parts are difficult to
understand together. Decide what understanding should survive before
choosing its kind, home and form.

Resolving a problem and discovering knowledge about it are separate.
Investigate the symptom, how it arose, why that mechanism could cause
harm, where else the same reasoning might fail and whether a different
approach removes the difficulty. Follow productive questions as far as
they matter. Judge separately how far to investigate, what to repair now
and what to preserve. A narrow repair can leave a wider discovery.

The person who established a fact may now find it obvious. Independent
review should be particularly thorough about what another contributor
could miss. Include omissions that leave no edited design entry to inspect.

### Who recognises knowledge and who maintains the record?

Fold the judgement about what to preserve into design. Investigation
can establish and preserve a finding directly, even when the owner
only wanted an explanation. Consult design when a discovery exposes a
new engineering problem or changes our understanding of the resolution.
A repair during review can be such an occasion.

Q1035–1043 refine the earlier proposal to replace recording with
a maintenance reference. Keep the recording method alongside design
and investigation. It teaches ordinary cases and points to specialised
references for harder ones. See [the split and delivery trials](recording-tools.md).

### What should a future contributor have to reconstruct?

A successful reconstruction shows what one reviewer could establish
with the leads, time and attention available on this occasion. Even
reliably repeatable work can be worth saving every later contributor.
For example, we recovered the reason to explain citations before their
first use by comparing obsolete instructions and migration inventories.
A maintainer changing the introduction should be able to start with
that reasoning and examine whether it still holds.

Where practical, approach the resulting project before reading the
author's account. Notice which connections you had to make, where you
had to search and which clues made you suspect a constraint. Then look
for important discoveries in the work evidence that you never thought
to seek. A reader who already knows the answer can still identify which
steps another contributor would have to repeat.

Ground a request for documentation in a plausible future task. Explain
what someone could miss, misinterpret, struggle to piece together or
needlessly investigate again. Ask what would let them build on the
established result while checking that it still applies. A successful
cold reading alone cannot settle whether the record is adequate.

## Investigate before retiring

Find the difficulty the earlier choice addressed. Does it still arise?
Some difficulties came from procedures since removed. Others remain but
are minor, or another mechanism now handles them. Where a problem still
matters, compare the old response, alternatives and the consequences of
accepting the difficulty. Reconsider the premises and costs, including
what the old response itself made harder. Follow the reader or operation
through the replacement to check what actually survives.

For the primer example, compare the checker-model-in-primer subject in
crates/agent-skills/docs/design/project-configuration.md at v0.12.0 with
the session and setup inventories under crates/methodology/tests/baseline
in the parent of 25ec38900. The inventory test in tests/port.rs checked
that each decision identifier appeared. The reason for delivery before
first use was lost. Repeating that inventory alone would miss this failure.

An issue identifies something unresolved. A design subject can explain a
difficulty long after the issue closes. Investigate how the symptom arose,
including mismatched abstractions, conflicting priorities or an impractical
requirement. Separate how far to investigate, what to fix now and what
knowledge or outstanding work to preserve. A specific repair can be
appropriate while a broader explanation remains tentative.

## Evidence and questions for the first application

- A historical exercise with four readers and 178 entries gave widely
  different interpretations of a test about future work. See the writing
  decisions in `path@methodology@docs/grounding/workflow-experience.md`.
  Can we help readers notice valuable knowledge without a new eligibility test?
- Two thaum retrospectives reported repeated passes to uncover choices
  bundled together (one-decision-per-head in design-skill-and-heads.md
  at v0.12.0). Four audits found that independent reversal could split a
  rule from its own exception (head-split-by-independent-reversal in
  crates/agent-skills/docs/rejected.md). Could someone seeking either
  concern discover it and still recover the complete tradeoff?
- A comparison of old and new issues must distinguish planning a task
  from actually fixing a defect. Examine real closures. Where should a
  reader learn why a fix worked, and when is its commit enough?
- Test the method on its own rationale in the methodology component.
  Compare a problem that recurs under different solutions, one caused
  by a retired process and an ordinary local choice. Check what a reader
  could rediscover without us. The earlier observations identify risks,
  not a measured improvement from the proposed method.

Keep the general questions in `design@knowledge@preserving-understanding`
and `design@methodology@partition-by-argument` in view. Revisit the
recording method, principles, maintained rationale and issue guidance
together. Apply to touched subjects as we go.

## Compare two real closures

Both concern a failed attempt to add a worker checkout.

- In the parent of 1a88eac7c the defect report describes a failing
  post-checkout hook. Git could fail after registering a worktree. A
  retry could obscure the diagnostic, and a later take could treat a
  partial checkout as usable. That fix removed the worktree in the
  observed case. Today `design@worktree-pool@take-resets-slot` explains
  when to preserve and report it instead. A failed operation may have
  made changes, and a hook may have left work outside our disposal
  authority. Preserve the distinction even as cleanup changes.
- The task closed by 7361a1fa7 concerned a refusal before Git wrote into
  the reserved directory. Cleanup existed but a reviewer could remove
  it without failing the suite. A test and its commit can explain why
  we exercise the refusal. Does a separate subject add anything a reader
  changing slot reservation would otherwise miss?

These are candidate examples for discussion. The difference to examine
is what a later contributor needs to recognise about the next change.
Either issue could have exposed a wider design problem.

## Recognise areas independently of the current components

What must remain intelligible together if we replace the current solution?
Try that question during design. Then choose a home from the problem
a future contributor will bring. Our own shared design now starts at
`design-area@knowledge@project-knowledge`. For how to
teach this distinction see `design@methodology@recognising-design-areas`.

Apply the test in both directions. Design and the architecture reference
now compare a shared change and a local one. See
`design@methodology@component-cut-grounds`. The shared design includes
what a reader can recover through mechanical exploration. Query owns
how the answer is built. Keep the requirement and reason visible to
any future implementation.

The four crates now sit under Knowledge. Reconsidering the boundary between
Model and Check would need to account for Query's current ability to
depend on Model without also depending on Check and its handbook
dependency. Preserve the distinction between trusting a representation
and judging the content even if the code moves. See
`design@knowledge-architect@model-crate`.

### Recover shared reasons across the implementation

Read existing subjects from the perspectives of semantics, organisation,
exploration and integrity in `design-area@knowledge@project-knowledge`.
Keep these as questions to ask of the material. One explanation can
cover all four. Keep an algorithm's selection meaning and the reasons
for mechanical enforcement with the shared problem. Keep representations,
diagnostics and optimisations local when they preserve that meaning.

The first application, `design@knowledge@explicit-knowledge`,
distinguishes finding every subject from finding every declared warning.
Check what an outline includes before treating it as an inventory of warnings.

## Reports from this work

Early comparisons covered [what earned a record](material/recording/early-selection.md),
[splitting and grouping](material/recording/early-boundaries.md) and [closing issues and transferring knowledge](material/recording/early-closure.md).
The later reports challenge successive drafts from different perspectives.

| Question | Earlier practice | Reader experience | Record review |
| --- | --- | --- | --- |
| What should survive? | [Discovery](material/recording/discovery-history.md) | [Newcomer](material/recording/discovery-reader.md) | [Preservation](material/recording/discovery-record.md) |
| How should we explain it? | [Exposition](material/recording/exposition-history.md) | [Reading the method](material/recording/exposition-reader.md) | [Reasons](material/recording/exposition-record.md) |
| What belongs together? | [Boundaries](material/recording/exposition-boundary-history.md) | [Shared premises](material/recording/exposition-boundary-cold.md) | [Reasons](material/recording/exposition-boundary-record.md) |
| What should a citation convey? | [Routes](material/recording/exposition-routes-history.md) | [Following citations](material/recording/exposition-routes-cold.md) | [Reasons](material/recording/exposition-routes-record.md) |

### Reviewing the switch

The [independent comparison](material/recording/switch/knowledge.md)
found the subject identities, reading order, inherited introductions and
reliance endpoints intact. The original probes compare
[subjects](material/recording/switch/cmp.py),
[context](material/recording/switch/context.py) and
[remaining differences](material/recording/switch/residual.py).
They refer to the two revisions reviewed before any history rewrite.

The reviewer also followed the CLI README in a new project and lost
a handwritten assumption on regeneration. The notice on the file
could not compensate for instructions sending an author there.
We corrected the destination in the README and the heading level in
the recording method. Old directory entries now lead to declarations
in design. Inspect introductions separately when migrating. Ordinary
prose can carry important context without a recognisable marker.

The [correctness review](material/recording/switch/correctness.md)
also compared all reliance pairs. It reproduced three test failures
on the first conversion commit. We kept the typed misplaced-slug
diagnostic and gave it a design-specific repair. The full suite then
passed. The reviewer's mutation showed why generation must distinguish
an unreadable original from a missing file. Exercise that case directly.

The migration inventory describes work allowed to wait. It can miss
a blocking repair such as relocating an authored reading copy. Direct
the reader to check the selected tree for those repairs. Keep review
of legacy introductions with the contributor doing the migration.

### Follow up when we revisit the checker

A recognisable attempt at a declaration can still read as ordinary
prose. The review gives examples involving ordered lists, capitalisation
and indentation. Consider which near misses are unambiguous enough
to diagnose without treating ordinary examples as instructions. Keep
the accepted forms narrow. Check the effect of a second generator
claiming the same destination when revisiting extensions.

The new commits pass their individual checks. The current reader
rejects the earlier layouts throughout the branch. Revisit how to
judge the history before integration as agreed with the owner.
