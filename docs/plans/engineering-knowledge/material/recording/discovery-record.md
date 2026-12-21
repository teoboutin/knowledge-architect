# Independent review: discovery and preservation (Q864–Q868)

Branch `engineering-knowledge`, working tree against `f96622bee`.
Reviewer: independent session. No files changed except this report.

## Coverage

Read in full:

- The working-tree diff against `f96622bee` for
  `crates/knowledge/docs/design/project-knowledge.md`,
  `crates/methodology/docs/design/project-knowledge.md`,
  `crates/methodology/CHANGELOG.md`, the three bundle chapters
  (`investigate.md`, `design.md`, `record.md`) and the plan README.
- The current full text of `investigate.md`, `design.md` and `record.md`
  (bundle sources). Also the subjects `design@knowledge@preserving-understanding`,
  `design@knowledge@explicit-knowledge` (the "When authors choose what to
  signal" passage), `design@methodology@recognise-valuable-knowledge`
  and `design@methodology@grounds-for-a-choice`.
- `target/discovery-exchange.txt` (the proposal and the owner's answers to Q864–Q868).
- Delivered chapters: I compared `.knowledge-architect/handbook/methods/{design,investigate,record}.md`
  with the bundle sources. They differ only in link rewriting,
  `{{command}}` substitution and stripped `%%` comments, so they are faithful.
- Historical evidence: `crates/methodology/docs/grounding/workflow-experience.md`
  ("Writing decisions" and the missed-consultation reports), and the cited
  source `crates/methodology/docs/rejected.md` at `04ff0c3a9`
  (`##entry-test-for-unbuilt-work`).
- For delivery paths: `implement.md`, `review.md` and `plan.md` (only the links
  to record and design, and the passages near them). Also the uncommitted
  addition to `docs/plans/engineering-knowledge/recording.md` ("From noticing
  a discovery to maintaining the account"), which appeared during the review.
  I treated it as context only.

Not covered: the broader redesign of the methods, the move of `record.md`
to references, other reviews, gate runs, and any behavioural trial of the
chapters on synthetic tasks.

## Overall judgement

The change follows the owner's answers closely. All five answers are
reflected:

- the occasions table (Q864);
- the three questions (Q865);
- the six contributions, kept as unlabelled prompts (Q866);
- the three uses of material (Q867);
- the investigation-and-design-first sequencing (Q868).

The guards against eligibility tests are explicit and well placed:

- "They require no inventory of discoveries";
- "There is no need to label the record or work through every row";
- "Requiring a plan and an archive for every finding…".

Q866 adds an owner criterion to the knowledge record: before introducing a
classification, ask what a tool would recover with it. That is a valuable,
durable addition.

The main weaknesses are about delivery and grounds:

- the guidance on implementation-time rationales has lost its route to
  implementers;
- design still points to recording for a recognition role that recording
  no longer has;
- the historical citation is given a cause the source does not state;
- the positive reason for letting working documents be mistaken lives
  only in the handbook and a plan that will retire.

## Findings, most consequential first

### 1. Guidance on implementation-time rationales no longer reaches implementers

At `f96622bee`, `record.md` "Classify, weigh, then place" said:

> Check a rationale formed during implementation against alternatives and
> evidence. If the original reason is unknown, say so. Distinguish your
> present justification from what anyone decided earlier. Attribute claims
> accurately and preserve uncertainty as knowledge changes hands.

The change removes this passage. Its substance now appears only in
`design.md` under "Keep the grounds of a choice clear" ("When a choice falls
to the implementer, examine the strongest alternative… If nobody weighed the
alternatives, say so…").

`design@methodology@grounds-for-a-choice` names implementation as the
occasion of the risk: "The owner reports a particular risk when
implementation settles a choice left open in discussion." The routes an
implementer actually follows are these:

- `implement.md:13-16` sends the reader to design only "If a premise fails
  or materially different solutions emerge". Settling a choice that was
  left open triggers neither condition. For the ordinary case it sends
  them to `record.md` ("Preserve important reasoning as you go").
- `record.md:4-7` now says to use design "to ask what another contributor
  should inherit when the solution changes". Nothing tells an implementer
  that design holds the guidance against supplying a plausible reason after
  the fact.

As a result, the reader most exposed to the invented-rationale risk lost
the guidance. "Attribute claims accurately" also has no other home in the
handbook (`review.md:181` covers attribution only for transcripts).

Two remedies would work. Keep one sentence in `record.md` that names the
implementation case and links to the design section. Or widen the design
trigger in `implement.md` to include settling an open choice. This needs no
new eligibility rule.

### 2. Design still sends readers to recording to recognise valuable knowledge

`design.md:6-8` still says: "Read [recording] alongside this method so you
can recognise valuable knowledge during the discussion." The change removed
the recognition passage from `record.md` ("Notice what surprised you, what
the owner took for granted…"). Recognition is now taught in
`investigate.md` ("Notice discoveries while the question is open") and in
design's own "What should another contributor inherit?".

A design reader who follows the opening finds only a pointer back to
investigation and design. `investigate.md:16-19` has the same circularity:
it sends a surprise to recording "while the evidence is available", and
recording now sends the reader back to investigation to separate what was
noticed from what was established. The new section in investigate itself is
the better target.

The plan defers catalogue and link revision until the maintenance reference
exists. These two in-chapter pointers are not catalogue entries, though.
They now misdirect readers on exactly the activity this change taught.

### 3. The cited historical failure is given a cause the source does not state

`design@methodology@recognise-valuable-knowledge`, "Why give examples of
value without an admission test?", says:

> Turning that thought into a rule that an entry must govern future work
> asks the writer to predict the scope of later tasks. In a historical
> exercise, a broad reading … admitted almost everything and a narrow one
> almost nothing.

The source (`rejected.md` at `04ff0c3a9`, `##entry-test-for-unbuilt-work`)
gives a different mechanism:

- the wide reading ("governs future work") does not discriminate;
- two of the four readers reported that on their own;
- the narrow reading had almost nothing left because "designed work that
  is not built has its home in a plan document".

The source says nothing about writers having to predict the scope of later
tasks. The new text's opening sentence is the session's own interpretation,
and the citation makes it look evidenced.

This matters for challenge. A maintainer might think a better-scoped
future-work test would fix the problem. The recorded failure was in fact
non-discrimination plus a narrow reading that the plan home already
emptied. Separate the interpretation from the evidence, or restate the
evidence's own explanation. Mentioning the two readers' unprompted
remarks would also strengthen the account.

(The exchange's own wording, "Four readers once applied a test about future
work to 178 existing decisions", is accurate. The distortion entered when
it was turned into a design explanation.)

### 4. The reason for letting a working document contain mistakes is not in the maintained record

The exchange argued that a working document "is a tool for developing
understanding. Writing down an incomplete explanation is often what enables
someone else to recognise what is missing or incorrect. Requiring everything
written in it to be sufficiently established … would deprive us of one of
its most valuable applications." The owner endorsed the three-way
distinction as "very important" (Q867).

Where that reason now lives:

- `design@knowledge@preserving-understanding` ("What may a reader rely
  on?") lists only the risk for working documents ("An early guess …
  passes for a conclusion"), not why we accept that risk.
- The positive reason survives only in `design.md:125-127` ("so others can
  challenge it") and in `recording.md:1503`. That plan will be retired.

A later maintainer who sees only the risk column could reasonably tighten
planning towards requiring established content. That is the failure the
exchange warned about. One sentence in the subject would preserve the
grounds.

### 5. Q867's "shared foundation" is recorded as an untagged subsection

The owner answered yes to making the distinction "a shared foundation of
the methodology". The owner gave the reasons: it "gives an actual
destination to everything when designing and working, and orientation
about where to search for investigating."

The record holds it as an untagged `####` inside
`design@knowledge@preserving-understanding`. Other `####` headings in the
same subject carry `principle:` and `assumption:` tags. Several readers
will rely on it: planning, review and implementation in Stage III. As an
untagged passage it cannot be the target of a `Relies on` declaration or
found among principles.

Whether "foundation" meant a tagged principle is uncertain, and an owner
question would settle it. As written, the record does not show that the
owner ruled on it, and it does not carry the owner's stated reasons
(destination and orientation). The plan note points to the subject but
does not settle its status.

### 6. The investigation example answers a different question than the one it raised

In `investigate.md:95-99`, "noticed" says the samples might come from a
previous run. "Established" then reproduces the failure in an empty
destination and concludes "this importer can leave partial output under
these conditions". That conclusion is a general property. It does not
settle whether the original files came from this run, and the row never
says that question stays open.

The section exists to keep evidence from acquiring more authority than it
supports. Here a reader can take the example as showing that a reproduction
explains the original observation. Add a clause such as "whether this run
left the files we found is still unknown".

The same example has two coherence nits:

- The user "asks why an import failed" (l.92), but l.104 says "even if the
  caller only asked about retries".
- "Whether a reader treats it as complete" (l.98) and "whether readers can
  silently accept partial results" (l.103) use "reader" for a consuming
  program. Everywhere else in the handbook "reader" means a reader of
  documents.

### 7. Smaller points about the questions and examples

- **The Correction question now names a narrower source.** The new question
  is "What did the other person know that I had missed?". The exchange
  asked "What understanding was missing when we reached the earlier
  conclusion?" and noted that a correction may expose a defect in the
  methodology itself. Design's follow-up ("What would lead another
  competent contributor to make the same mistake?") partly recovers this.
  The investigation row alone points only at the other person. That loses
  the case where the project record or its instructions misled the
  contributor, which AGENTS.md treats as a project finding.
- **Reasons added to the owner's Q866 rationale.** The owner's ground was
  that no mechanical selection has a use for these categories, unlike
  warnings or principles. The knowledge record states that faithfully and
  then adds "suggest a precision the labels cannot support" and "depends on
  the reader and task". These are plausible but come from the session, not
  the owner. By the project's own grounds-for-a-choice principle they could
  be marked as supporting arguments. Principles, the owner's second
  example, are omitted.
- **Changelog omission.** The CHANGELOG entry describes investigation and
  design. It does not say that recording lost its "Classify, weigh, then
  place" section and its weighing criteria. An adopter following local
  references to that heading would not learn of the change.

## Risk of reintroducing eligibility tests

No new admission test appears. Three places to watch:

- `record.md:47` ("Preserve costly reusable findings") and
  `investigate.md:141-142` ("including costly findings") predate this
  change. They now sit next to the six contributions without the old
  weighing context. "Costly" could become a threshold. It reads better as
  one example of Reuse than as a gate.
- The heading "What should another contributor inherit?" could invite a
  written answer per decision. Unlike `implement.md`, `design.md` never says
  "They need no written answer". The table guard covers the contributions,
  not the heading's question.
- Future repair of finding 1 should avoid restoring "Consequence of omission
  / Difficulty of recovery" as a weighing gate. A pointer to the design
  section is enough.

The removed weighing bullets were not lost as knowledge. The principle
`preserve-knowledge-for-future-decisions` still says "Weigh what they could
miss and the effort of rediscovery", and record keeps the cost of
preservation.

## Uncertainties

- I did not test whether agents given `implement.md` actually miss the
  grounds guidance (finding 1). The claim rests on link tracing only.
- The intended meaning of "shared foundation" (finding 5) is for the owner
  to confirm.
- `docs/plans/engineering-knowledge/recording.md` changed during the review.
  I read the state at the time of writing.
