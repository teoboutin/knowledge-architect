# Design review: authoring method, first revision (authority and occasion)

Subject: live tree of `engineering-knowledge` (uncommitted), compared with 662d12c0b.
Scope: the force of instructions (responsibility / guidance / capability), conflict
handling, and when authors reach the new method. Evidence, the "is editing warranted"
question and converting the other methods are left for later work, as the brief says.

## Summary

The main design choices hold up. The authoring method can be found from the catalogue,
from design and from the handbook reference. The worked examples (scientific specialist,
version check, brief vs dispatching method) are good counterexamples. The published
`author.md` matches the bundle, apart from link form and `%%` comments. Most findings
come from one fact. The introduction now makes the class of an instruction matter: it
decides precedence and whether a conflict must be surfaced. But only `author.md` marks
its responsibilities, and the one responsibility the introduction used to state outright
now appears only as an example.

## Findings

### 1. The independent-review requirement now appears only as a table example (significant)

- Location: `crates/methodology/src/handbook/bundle/introduction.md` (published `AGENTS.md:19-24`).
- Evidence: before this change, the introduction said "Obtain independent review of every
  contribution before integration." as a sentence of its own. It now survives only as
  "For example, obtain independent review of every contribution before integration." inside
  the "Essential responsibility" row. `grep -rn "every contribution" .knowledge-architect/handbook`
  finds no other statement of it. `review.md` teaches how to get scrutiny but never says
  scrutiny is required.
- Consequence: the handbook's most important cross-method responsibility is now presented
  as an illustration of a category. The new design text adds that "an imperative in an
  example … should leave the choice of technique open", which encourages readers to treat
  examples as illustrations. The plan says "Keep the existing instruction until its
  replacement reaches the intended reader with the intended authority" (plan README, lines
  ~93-95), and this change runs against that.
- Limit: a careful reader will probably still treat it as binding. The risk is ambiguity
  and skimming, not a certain loss.
- Direction: state the responsibility on its own again and let the table point to it, or
  pick a table example that is not also the only statement of a responsibility.

### 2. Readers cannot tell which instructions are responsibilities in unconverted methods (significant)

- Locations: introduction table and precedence paragraph; `references/handbook.md:36-38`;
  `instruction-delivery.md` "What happens when a local instruction differs?"
- Evidence: the design says "Group essential responsibilities in the method where they
  apply". The introduction never tells readers how responsibilities are marked. Only
  `author.md` has an `## Essential responsibilities` heading. Design, review, investigate,
  record, plan and implement have none.
- Counterexample: `review.md` says "Arrange independent transcript review after design
  discussion with the owner". Is this a responsibility, which takes precedence and makes
  a conflicting local addition need an owner ruling? Or is it a technique, which an addition
  may replace if it explains when? Before, the distinction changed little. Now the answer
  decides whether a conflict is surfaced. The handbook reference now lets additions replace
  only a "technique" and requires a ruling for a conflict with a "responsibility". An
  adopter writing an addition to `review` cannot tell which applies.
- Consequence: authority can be lost in both directions. A reader who sees a method with
  no responsibilities heading may conclude it has no binding responsibilities. An adopter
  may silently replace a responsibility, or raise needless rulings. The design text does
  not record the transition as a known limit.
- Direction: in the introduction, say how responsibilities are identified. Give an interim
  rule for methods not yet converted, for example: an unconditional requirement in a method
  without the heading keeps its force; ask when unsure. Record the transitional state and
  its risk in `##configured-workflow` or the plan.

### 3. An owner-approved departure has no recorded home, so later sessions raise it again or override it (moderate)

- Location: `references/handbook.md:36-38` (bundle `authoring.md`), together with the
  introduction's conflict paragraph.
- Evidence: the reference says to "surface the conflict for an owner ruling before relying
  on the addition". It never says to record the ruling, or to state the departure and its
  scope, in the addition itself. The design asks to "make the departure visible", but the
  delivered text gives the author no way to do that. Meanwhile every later reader is told
  that responsibilities "take precedence over … local principles" and to "surface a conflict
  with a standing instruction … before acting".
- Consequence: after the owner rules, the addition still looks like a conflict. Each new
  session either asks the owner again (recurring cost) or applies precedence and overrides
  the departure the owner approved (lost owner authority). This is the cross-session failure
  the design subject itself warns about.
- Direction: tell the author to name the responsibility the addition departs from, the
  cases covered and the owner's ruling. Tell readers that a departure stated that way is
  the ruling.

### 4. The heading rule creates an obligation that additions cannot meet (moderate)

- Location: `author.md`, "Essential responsibilities", first paragraph ("In a method, put
  its essential responsibilities together under an explicit heading").
- Evidence: this is stated as an essential responsibility. An addition can only follow the
  existing text (handbook reference). It cannot place a local responsibility under the
  shared method's heading, nor add one to a method that has no heading. This change itself
  edits `design.md`, which has no such heading, without converting it. Under `author.md`'s
  own test ("Keep a step essential when the action itself matters"), a heading is one way
  to achieve "make clear what the reader must accomplish". The heading is a means, not the
  responsibility.
- Consequence: every edit to an unconverted method, and every addition that carries a
  local responsibility, technically fails an essential responsibility now. Adopter authors
  get a format obligation that the mechanism they are told to use cannot satisfy.
- Direction: keep "make the force clear" as the responsibility. Put the heading under
  guidance for whole methods. Say how an addition marks the force of its own passage.
  Acknowledge the unconverted methods.

### 5. The conflict rule is unclear for local principles, explicit owner requests and workers (minor)

- Location: introduction precedence paragraph.
- Evidence and cases:
  - "take precedence over … local principles" sits next to "Surface a conflict with a
    standing instruction". A local principle the owner adopted is plausibly a standing
    instruction. The reader is told both that the responsibility wins and to stop and ask.
  - The owner explicitly and knowingly asks to skip something, e.g. "integrate this without
    review, I accept the risk". The text still requires surfacing and seeking a ruling
    "before acting". It does not let the reader treat an informed explicit request as the
    ruling. Only "Make any deliberate departure explicit" points that way. This adds a round
    trip the owner may not intend.
  - "Seek a ruling" names no channel. A managed worker has a `QUESTION` channel to the main
    session (`crates/agents/src/lib.rs:127`), and `##configured-workflow` says to report to
    the main session. The introduction does not.
- Direction: one sentence each. Who rules. When an explicit, informed owner request already
  counts as the ruling (state it and proceed). Workers raise conflicts with the main session.

### 6. "Give a reviewer the same basis … as its author" can be read against cold-reader independence (minor)

- Location: `author.md`, "Essential responsibilities", second paragraph.
- Evidence: `review.md` says "Protect independent starting points by withholding the
  author's argument from cold readers." "Same basis" could mean the author's reasoning,
  not the criteria and the delivered text.
- Direction: say "the same criteria and the text the recipient will receive", or similar.

### 7. Broad trigger and a dropped operating condition (observations)

- The catalogue entry ("deciding what to tell agents … including … worker briefs") makes the
  method apply to every dispatch brief. That seems intended (`##authoring-occasion`, last
  sentence) and the method is short. But "what to tell agents" also covers ordinary prompts
  and messages. Consider limiting it to instructions meant to guide later work.
- The design says "Selecting a tool still commits the caller to that tool's operating
  conditions". The introduction's capability row says only "Use a tool when it helps". Now
  that capabilities are presented as optional, that commitment is not delivered in the
  introduction. It survives only partly, through `review.md`'s pointer to `--help`.
- The changelog does not suggest adopters re-examine existing additions that "replace
  advice" against the new responsibility/technique split. An upgrade note would help once
  methods are labelled.

## What holds

- The discoverability argument (`##authoring-occasion`) is supported. The handbook
  reference used to be reached only at the fragment-declaration step. Linking from design
  "while the choice … is still open" and from the reference's first line fixes the timing
  problem.
- The scientific-specialist case separates changing a technique from waiving a
  responsibility well. It is used the same way in the design text and the method.
- "When moving an instruction, compare the two routes" carries the brief-vs-method lesson
  from `##learning-from-our-own-use` into the delivered method.
- Bundle and published copies agree. The catalogue entry is in `methodology.toml` and
  `bundled()`.

## Coverage and limits

Read: `AGENTS.md`, introduction (bundle and published), `author.md` (both),
`references/handbook.md` / `authoring.md`, the `design.md` change, `review.md` (first half),
`roles/general.md`, the conflict passages in `foundations.md`, `docs/principles.md`
(`##responsibilities-and-techniques`, `##actionable-guidance`),
`instruction-delivery.md` (delivery and authoring sections),
`methodological-knowledge.md`, the plan README and recording notes ("Authoring methods is
itself an activity we support"), the changelogs, and the worker prompt in
`crates/agents/src/lib.rs`. I did not rerun gates or regenerate the edition, did not test
real agent behaviour, and did not inventory past versions. Findings 1-2 are about how a
reader would interpret the text, not observed failures.
