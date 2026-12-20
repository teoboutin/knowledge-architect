# Preserve knowledge as it emerges

%% See `design@methodology@recognise-valuable-knowledge`.
Imagine the next person changing this part of the project. What
could they break or have to rediscover if they had only the result?
Would they even suspect that they needed to check? Use
[investigation](handbook:methods/investigate.md) to distinguish what
you noticed from what you established. Use [design](handbook:methods/design.md)
to explore what would still matter if the solution changed.

| Purpose | Where to put it |
| --- | --- |
| Develop an explanation or coordinate a trial | A [working document](handbook:methods/plan.md) can hold guesses, open questions and corrections. Mark what is settled before someone acts on it. |
| Guide future work | Maintain the explanation with the project. State the grounds and qualifications a reader needs today. |
| Recover how the choice arose | Preserve useful historical material with enough context to interpret it. |

One finding can serve several purposes. A reproducible observation can
go straight into the maintained record even if there is no plan.
A session's local journal can help recover the details while you work.
Check the original observation and its context before relying on a note.

For a tentative lead try
`{{command}} journal note 'Check the timeout premise' --source 'experiment at revision …'`.
A source can point to a saved artifact. Save the artifact separately.
A note needs no disposition. Keep standing instructions and contracts in
the maintained project. Autonomous harness memory can keep directing
work toward an API long after it disappeared.

## Choose a home for the knowledge

When moving an explanation into the record, keep its attribution
and uncertainty intact. If the owner reported a failure and you
suspect a cause, distinguish their account from your explanation.
If the original reason for a choice is unknown, say so. Explain
separately any grounds for keeping it today.

Ask what kind of claim the reader will encounter.
A goal binds because the owner requires it. A principle offers transferable reasoning. An assumption
states a condition we rely on. Grounding tells us what was observed,
reported or inferred. A design explains a subject and the choices behind
it. See [foundations](handbook:references/foundations.md) for how to
challenge each and when to seek an owner ruling.

You know where to look because you just did the work. Even a reader
who can reliably reconstruct the explanation may benefit from being
spared the effort. Ask what the existing material already explains
and what would lead a newcomer to it.

A test may explain the behaviour it protects while leaving the reason obscure.
A short explanation beside it may be enough. If several callers
depend on the reason, give them a common account they can find and
challenge. Consider where an explanation might drift, hide something
important or make an incidental choice look binding.

| What you encounter | Possible response |
| --- | --- |
| A settled principle or assumption already guides work | Explain its basis, scope, application and limits now. |
| A record conflicts with reality | Expose the discrepancy in an issue while establishing which side needs correction. |
| A decision awaits implementation | Keep intended behaviour in the plan. Prepare records alongside code on the branch and check what is true before integration. |
| An investigation establishes more than you needed | Preserve costly reusable findings with their sources and conditions. |
| An implementation detail matters only at its use | Explain a surprising mechanism locally or a caller obligation in API documentation. |

These are examples. A routine search command might add little. Unusual
flags needed to reproduce a measurement can be essential.

## Write for a question a reader will bring

A **subject** is a coherent question about the design. Give it one
addressable explanation, possibly covering several choices with different
grounds. Use a level-two grouping for related subjects and a level-three
entry with a stable slug. A useful title lets readers anticipate the
answer. Explain how the parts fit, which properties matter to preserve,
and why. Describing today's mechanism creates no promise to keep it.

%% See `design@methodology@partition-by-argument` and `design@query@register-partitions`.
Use the design README opening before navigation to explain the scope
of the register and how to interpret it. End the opening with a level-two
heading or start the navigation list directly. Begin exactly one bullet
per area with its citation in reading order. To mention an area elsewhere
in a bullet, put the words introducing it first.

A reader following a subject
citation gets a pointer to that map. Keep premises needed to understand
the choice closer to the subject.

When several subjects share a premise, use the narrowest introduction
they share. For example, explain once beneath a group heading which
operations a disposable checkout permits. Use the area file opening
if the premise applies across groups. Explain within each subject how
the constraint affects the choice. A subject lookup includes its area
and group introductions. A design partition also includes the register
opening, even when the assignment begins halfway through a group.

Keep pieces together when they explain one another. Separate them when
readers ask distinct questions, changes are independent or a precise
address would help. Read each proposed entry alone. How much must the
reader reconstruct or skim past? Give understanding priority.

### Find a home for a shared concern

%% See `design@methodology@recognising-design-areas`.
Imagine someone revisiting the problem without knowing which code
implements the solution. What would they look for? Compare the nearby
subjects. If those readers need a distinct starting point for several
related questions, introduce a **design area** in its own document
and describe its purpose in the design map. A group can give readers
a landmark within an existing area.

Choose the register by asking who remains responsible for the problem
if the implementation moves. A concern specific to one component can
live there. A shared concern may belong with a common parent or the
project as a whole. For example, keep a project's interpretation of
measurement uncertainty together. Explain the consequence for rounding
beside the display design and point back to the interpretation.

### Keep the reasoning with the choice

Explain an attractive alternative likely to come up again alongside
the choice it helps explain. Make its status clear to someone arriving
through search. Give a shared constraint or comparison a discoverable
home where several subjects can refer to it. A deliberate absence can deserve its own subject. If a silent
failure would undermine an important premise, explain the observation
that should prompt reconsideration there. Build a check or open an issue
if specific follow-up is worthwhile.

## Connect and maintain the account

Ask what a link lets a reader establish, verify, find or reconsider.
Cite the particular premise or explanation. A general goal about owner
participation rarely explains an individual choice the owner made.
Use `{{command}} show` to inspect the target and incoming references.
Search by concept too. Tests and other callers can rely on a premise
without citing it.

Where a design, principle or assumption depends directly on another
such entry, ask whether losing that premise would require reconsideration.
An optional final declaration can express this connection by itself.

```markdown
**Relies on:**

- `assumption@<id>`
- `design@<component>@<id>`
```

Explain an unclear connection in prose. If A relies on B and B on C,
declare A's reliance on C when it also matters independently. Silence
leaves the question open.

Keep a slug through a reversal while it still identifies the subject.
Reconsider it if the scope changes or it now implies a false answer.
At completion compare the proposal with what you learned and actually built.
On a change of meaning check the conclusions readers still draw, even
when identifiers survive. Redirect links by purpose after a split or
merger. Look into history before losing a surprising constraint. Remove
obsolete material and expose remaining discrepancies. Run
`{{command}} check` for mechanical problems. A resolving link can still
support a mistaken inference.

## Track unfinished work

Use the responsible component's open issues directory. Give the file a
stable slug, a kind in frontmatter, a useful title and enough introductory
prose to judge relevance before any further heading.

```markdown
---
kind: observation
---
# Different file counts for the same commit

Two machines reported success with different counts. We have yet to
establish whether Git supplied the same files to both walks.
```

| Kind | Why open it? |
| --- | --- |
| Defect | A known problem needs correction. Give expected and observed behaviour. |
| Observation | A finding may matter but its interpretation is uncertain. |
| Question | An answer would inform a decision. |
| Opportunity | An improvement looks promising without a commitment to pursue it. |
| Task | Intent is established and work remains. |

File an incidental observation with what you know. It can wait for
investigation. A **lead** is a promising direction to examine. A lead
in an issue, a plan example or a reviewer's suggested fix gains no
authority from appearing there. Distinguish it from the
observation, a possible explanation and the desired outcome. Preserve
ideas along the way, optionally under Leads. Say what would distinguish
explanations and what affects timing. Put detailed measurements or
reproduction notes in an optional final level-two Supplement. Keep
essential qualifications in the introduction or main account.

When revisiting an issue, check what still matters. Another solution may
meet the need or the concern may have lost its purpose. Explain what
resolved it, preserve remaining leads and repair references before removal.
A planned repair alone leaves a defect open.

## Keep the circumstances of a decision

Normally preserve the useful exchanges from a substantial design
discussion. Focus on questions a future investigation might ask. Which
problem prompted the change? What did the owner actually agree to?
Include enough of the question to interpret a short answer. For other
work, choose evidence when reconstructing the sequence would be valuable.

Use `{{command}} journal export --help` to select observations and native
transcript ranges. Inspect the redacted result under the project's
publication policy. Check attribution and flag gaps or later corrections.
Commit the selection under .knowledge-architect/history/ and remove it
in a later commit. Keep both commits through integration. If the project
squashes changes, agree on a lasting location first.

A historical exchange can explain how an idea arose. Preserve the reasons
that still justify a choice in the maintained record itself.
