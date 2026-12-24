# Historical review: how individual instructions reach readers and lead to action

Baseline `0ee70abf6`. This review covers how an individual instruction
is presented and whether a reader can act on it. It does not judge
whether any passage should be included. The sources are Git history
from v0.12.0, through the executable guidance (`caf69475b` to
`0f0fe26db`), to the baseline handbook. No synthetic tasks were run.
Locations use `REV:path:line`.

The plan already records the obvious point. v0.12.0 treated "a group
split apart" as a defect, the primer asked for short sentences, and
neither rule catches unrelated instructions joined in a short paragraph
(`0ee70abf6:docs/plans/engineering-knowledge/authoring.md:112-115`).
The findings below go further.

## 1. Every earlier rule treated the sentence as the unit, and one actively removed what joined sentences

**What the history shows.** Four independent mechanisms judged text one
sentence at a time. None judged how sentences relate within a paragraph.

| Mechanism | Unit | Effect on paragraphs |
| --- | --- | --- |
| The working-prose rules: "short sentences" and "em dashes and semicolons ... usually join two sentences that read better apart" (`v0.12.0:crates/agent-skills/content/PRIMER.md:225,233`) | the sentence | Breaking a compound sentence removes the conjunction that stated how its parts relate. The pieces then sit next to each other with no stated relationship. |
| The need test: "The unit is a sentence, or a clause". "A lead, a transition or an emphasis fails when the statements it introduces ... already carry every act" (`v0.12.0:crates/agent-skills/fragments/admission-need-test.md:5-6,25-26`) | sentence or clause | It deleted the sentence that names a group's occasion, because that sentence carries no act of its own. |
| The port oracle of the executable guidance. Each v0.12 slug became one disposition line (`caf69475b:crates/methodology/tests/baseline/session.txt`). The commit concedes that "Coverage of source names cannot establish that the edited instructions suffice" (`caf69475b`, message). | one source name | Coverage was counted per source name, so packing several names into one sentence looked like full coverage. |
| The local writing rule: "Prefer lists and tables over long prose paragraphs when listing different items" (`caf69475b:CLAUDE.md:52`, now `0ee70abf6:.knowledge-architect/guide.md:49`) | the long paragraph | Its trigger is length. It does not fire on four short sentences. |

**Incidents.** The need test did delete leads in practice. One review
deleted "A lead of the new skill that changed no act" (`97b133860`,
message line 31). Another deleted the lead "The owner sees every
finding and its kind" (`86a94ebe3`, message line 26).

**Scale.** The executable port condensed about 118,000 words of v0.12
Markdown into about 13,300 words of guidance. Shared fragments were
counted at each host, so the ratio is approximate. The planning record
had parked "broad condensation for its own pass" at the time
(`caf69475b:docs/plans/milestones/executable-methodology/deliberation.md:161-164`,
state "parked"). So the condensation happened as a side effect of a
port. No decided compression pass produced it.

The results are the joins the owner objected to. For example, ten
unrelated rules on names, syntax, limits, recheck timing and blocking
sit in one paragraph (`0f0fe26db:crates/methodology/src/guidance/configuration.txt:31`).

**Counterevidence.** The guide's list rule was in force for this whole
period. It was in the root CLAUDE.md from `831519e8b` and is supplied to
reviewers today by the `standards` addition
(`0ee70abf6:.knowledge-architect/handbook/methods/review.md:119`).
Even so, the executable guidance and the first author method shipped
joined paragraphs. Under v0.12's own reasoning ("A lapse is not repaired
by adding text", `v0.12.0:crates/agent-skills/fragments/admission-evidence.md`),
another surface rule is a weak remedy. The gap is a test of the
relationship between sentences, not a rule on their length.

The baseline principle `economy-of-delivery` already contains such a
test: "After shortening, can readers still tell which action follows
under each condition? ... Keep a list when a single sentence would blur
independent conditions" (`0ee70abf6:docs/principles.md:461-467`). The
representation table is in `be1a991c6` (plan discussion). However, this
is a local principle of this repository. Neither `author.md` nor any
file in `crates/methodology/src/handbook/bundle/` refers to it or
carries it, so adopters never receive it.

## 2. The v0.12 grouping rule was about delivery moment and order. Today's addition mechanism splits groups by construction

**What v0.12 solved.** The rule "a group split apart" has real-use
evidence. Agents "never weigh [order and grouping] unless the owner
raises it". The mechanism: "a writer and the reviewer judge the
statements of a diff, never the text the diff lands in, so placement,
reliance and order decay across edits that each pass" (`2e5ebd022`,
message). The same change added related kinds of defect:

- an instruction away from its moment;
- a definition given after the first section that applies it;
- statements stated in a different order from the order in which they are applied

(`v0.12.0:crates/agent-skills/fragments/admission-repair-shape.md`,
the list of kinds, last three). It also added the audit lens L11,
which reads each text whole and in order
(`v0.12.0:crates/agent-skills/content/agents/workflow-auditor.md:155`).

**What the baseline keeps.** The baseline keeps reading from the
recipient's position: "Read what the intended recipient will receive
... Can they discover the instruction before making the choice?"
(`0ee70abf6:.knowledge-architect/handbook/methods/author.md:42-45`).
It drops the defect kinds about moment and order.

**A new structural cause.** The generator appends every addition at the
end of its target document as `## Project addition · id`
(`0ee70abf6:crates/methodology/src/handbook.rs:204`). The handbook
reference says "An addition follows the existing text"
(`0ee70abf6:.knowledge-architect/handbook/references/handbook.md:35`).
Additions can therefore only target whole documents.

At `0f0fe26db` an addition carried `activity`, `role` and `when`. For
example, the `rust` addition was delivered with the `development`
activity (`0f0fe26db:.knowledge-architect/methodology.toml`). At the
baseline the same text, "Read .knowledge-architect/development.md
before editing Rust", appears after "Present the changes for a reader"
(`0ee70abf6:.knowledge-architect/handbook/methods/implement.md:90-92`).
That is after the point where it applies. It is also an example of the
owner's defect: three unrelated duties in one paragraph.

A local replacement of a shared technique has the same problem. The
author method asks authors to "Show which techniques a project
replaces" (`author.md:22`), but the reader reaches the shared
technique first. The design subject records "append text" without
weighing where the text lands
(`0ee70abf6:crates/methodology/docs/design/instruction-delivery.md:56-62`).

**Counterevidence.** In this repository AGENTS.md also routes Rust
changes to `development.md` at entry, so this instance is mitigated
here. Adopters have no such guarantee.

## 3. The working-prose rules have no home at the baseline. Two scope and authority limits went with them

**What they solved.** The rules came from the forked design-discussion
skill (`53fe2d9dd`) and were moved into the primer (`658c44a7d`). Three
of them addressed concrete problems:

- **Non-native readers.** Idioms "read differently to different readers,
  many of whom do not have English as a first language".
- **Qualitative claims used as arguments.** Such claims "carry
  qualitative judgments past argument". The rule offered a test: delete
  the sentence; if the argument falls, replace the sentence with a count,
  a bound, an invariant, a named failure or a runnable test.
- **Undefined metaphor.** A metaphor counts as vocabulary only once it
  is defined.

Sources: `53fe2d9dd:.claude/skills/knowledge-architect-discussing-design-decisions/SKILL.md:146-172`
and `v0.12.0:crates/agent-skills/content/PRIMER.md:219-240`.

**What survived.** The executable guidance reduced these rules to "Use
concrete terms and actionable sentences"
(`0f0fe26db:crates/methodology/src/guidance/session.txt`, section
"Evidence and delegation"). That file was retired in `5f883f650`. The
baseline handbook, the shipped bundle, `docs/principles.md` and
`guide.md` contain none of: idiom, metaphor, qualitative, checkable,
non-native (grep at `0ee70abf6`). The checkable-argument test is the
loss that most affects actionability. It gave a reviewer a concrete
move. The other rules gave only a criterion.

**Authority limits that went with them.**

- **The owner's ruling is exempt.** "An owner's ruling needs no such
  form". Also, "it reads better to me" is a decision the owner is
  entitled to make (`PRIMER.md:240`; `53fe2d9dd` skill lines 168-170).
  A future prose rule without this limit would let a reviewer challenge
  an owner's stylistic ruling as an unsupported claim.
- **Scope is set by the reader.** "Text the product's end users read
  follows the product's own style contract ... The test is who reads
  the text, not where it is stored" (`PRIMER.md:221-224`). Without this
  boundary, guidance written for agent instructions could be applied to
  an adopter's user-facing README or other product prose.

**Counterevidence and scope.**

- In this repository, design discussions can still receive equivalent
  rules from an outside design-discussion skill. Adopters cannot.
- No v0.12 reviewer ever checked working prose. The agent-text reviewer
  excluded it explicitly: "A statement's wording and style are not this
  axis's" (`v0.12.0:crates/agent-skills/content/agents/agent-text-reviewer.md`,
  Reporting).
- These rules were applied only by the writer. Restoring them as they
  were would restore a check that nobody independently made.
- The em-dash and semicolon rule and the short-sentence rule are style
  preferences. Finding 1 shows how they contributed to the defect. I
  found no incident behind either rule.

## 4. The old evidence rule supports repairing the owner's defect without waiting for real-use evidence

v0.12 required evidence from real use before adding an instruction
about behaviour. It exempted "an instruction whose words allow two
readings", which counts as a defect provable by reading
(`admission-evidence.md`, first paragraph). The audit had a lens for it:
L3 "two readings"
(`v0.12.0:crates/agent-skills/content/agents/workflow-auditor.md:126`).

The owner's example fits that class exactly. A reader "might take the
first condition to govern the handoff too"
(`0ee70abf6:docs/plans/engineering-knowledge/authoring.md:107-109`).
A reading whose meaning depends on which sentences sit next to each
other is a two-readings defect. Quoting the paragraph and both readings
demonstrates it.

The executable guidance kept the distinction: "Distinguish demonstrated
contradictions or missing inputs from a case left to judgement"
(`configuration.txt`, "Decide whether to change instructions"). The
baseline `author.md` does not say what evidence a presentation repair
needs. This matters for the parked question about when instructions
should change (`authoring.md`, final section). A repair to the grouping
of existing text adds no duty. v0.12 did not count it as growth: "a
rewording that makes an existing instruction's intent clearer adds
none" (`admission-repair-shape.md`).

## 5. Illustrations and reasons: what the old standard kept and what it pruned

v0.12 kept a reason that names "the mechanism an instruction relies on
or the failure it prevents". It cut narration of where the instruction
came from. It required that "Examples are kept minimal" and allowed
"Current reality only" (`admission-need-test.md:12-18,39-40`).

The distinction between a mechanism and a story of origin still helps
keep rationale. The minimal-example rule and the lead deletion in
finding 1 work against the owner's current aim. The local guide still
says "Current reality only: no history of changes"
(`0ee70abf6:.knowledge-architect/guide.md:50`). Reviewers receive that
guide as a standard, and could use it to strip an incident-based
illustration from a method. Whether such an illustration counts as
"history" is not stated anywhere.

## What cannot be inferred from Git

- **Whether agents misread joined paragraphs in real work.** The owner's
  case is a demonstrated reading defect. I found no session evidence of
  an agent acting on a false relationship.
- **Who chose the compressed style of the executable guidance, and why.**
  No design subject or ruling records a style for `guidance/*.txt`. The
  parked condensation thread suggests the owner did not approve it as a
  compression.
- **Whether the review of `ed4d02f30` received `guide.md`.** The commit
  does not show it. That determines whether the local list rule was
  tested and failed, or never reached the reviewer.
- **The incident, if any, behind the em-dash rule.** Its first
  appearance (`658c44a7d`) merged it in from the root CLAUDE.md without
  an argument.

## Not examined

Inclusion questions (the need test, growth counting) are deferred as
requested. Scoped CLAUDE.md delivery and the content of individual
retired duties are out of scope. Sampling followed leads and was not
exhaustive. The paired guidance files examined were configuration,
session and review.
