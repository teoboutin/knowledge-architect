# Newcomer review: investigate, design and record against f96622bee

Reviewer: independent session, reading as a newcomer adopting the chapters.
Standard: `.knowledge-architect/handbook/methods/author.md` (occasion,
obligation, way to succeed, meaning in presentation, delivery across routes,
combination and chaining, cost of following).

## Coverage

- Read in full: the current `methods/investigate.md`, `methods/design.md`,
  `methods/record.md`, the record.md at f96622bee, and `author.md`.
- Diffed the published chapters against the bundle sources. They are
  identical apart from `%%` maintenance comments and `{{command}}`
  substitution, so every finding applies to both copies.
- Ran `cargo klarch show` on the three design subjects cited in the new
  maintenance comments. All three resolve. I read them only to check whether
  the chapters still teach what those subjects say the chapters exist to teach.
- Traced how readers arrive: the AGENTS.md / handbook README catalogue
  descriptions, `implement.md:5-15`, `review.md:207-211`, `plan.md:96`, and
  the roles `searcher.md` and `knowledge.md`.
- I did not read `docs/plans/engineering-knowledge/`, as instructed. I ran
  no gates, and I tested nothing against real worker behaviour. Every claim
  below about how a reader will act is a prediction from the text.

## Findings, most consequential first

### 1. The guidance on implementation-time rationale left record and now sits only in design, where implementers seldom arrive (high confidence)

Removed from record.md (old lines 41-47): "A reader might infer several
plausible reasons for the same code. Preserve the actual reasoning … Check a
rationale formed during implementation against alternatives and evidence. If
the original reason is unknown, say so. Distinguish your present
justification from what anyone decided earlier. Attribute claims accurately
and preserve uncertainty as knowledge changes hands."

What replaces it is `design.md:115-121` ("Keep the grounds of a choice
clear"). Follow the implementer's route:

- `implement.md:14-16` sends them to design only "If a premise fails or
  materially different solutions emerge". Otherwise it says "[Preserve]
  (record.md) important reasoning as you go". The ordinary path therefore
  leads to record.
- The new opening of record.md (`record.md:3-6`) points to design only "to
  ask what another contributor should inherit when the solution changes".
  Nothing there tells an implementer who is writing a rationale that design
  now holds the warning against inventing a plausible one.

The design subject cited for this passage,
`design@methodology@grounds-for-a-choice`, explains the failure it guards
against. A contributor asked afterwards for an argument "can supply the first
plausible one". That situation arises at implementation and recording time,
which is exactly the route that no longer reaches the guidance.

Two further losses:
- "Attribute claims accurately" now appears nowhere in the three chapters.
  A grep of the handbook finds only an unrelated use in `prose.md:83`.
- The design version is weaker. "A convincing reason to keep an existing
  solution today can leave its original motivation unknown" only implies the
  instruction "distinguish your present justification from what anyone
  decided earlier". It no longer states it.

Under author.md ("When moving instructions, trace both routes from the same
starting point", lines 162-165), this is a delivery loss, not just a
relocation.

Possible repairs: keep a short version in record, beside "Choose a home",
and cite the design passage. Or make the record opening's pointer name this
occasion ("when you write down why a choice was made, see …").

### 2. Design's pointer to record for recognising valuable knowledge is now stale, and the two chapters point at each other (high confidence)

`design.md:6-8` still says: "Read [recording] alongside this method so you
can recognise valuable knowledge during the discussion." The recognition
material it promised was removed from record: "Notice what surprised you,
what the owner took for granted, what took effort to establish…". It now
lives in `investigate.md:68-85` and in design's own section (`design.md:76-99`).

Meanwhile `record.md:3-6` sends the reader back to investigate and design. A
newcomer who follows design's opening instruction finds a chapter that
returns them to where they came from. The catalogue entry for record ("Use
before any change, alongside design …") keeps up the same expectation.

The repair is to rewrite design's opening pointer to say what record now
contributes: choosing a home, the claim kinds and the record's structure. It
could also point forward to design's own section on what another contributor
should inherit.

### 3. "When a choice falls to the implementer, examine the strongest alternative" has lost its threshold (medium-high confidence)

`design.md:118-119` gives the instruction for every choice that falls to the
implementer. The sources it derives from both limit it to consequential
choices: old record "a choice worth keeping", and the design subject
"Challenge a consequential choice made during implementation". The
unqualified version conflicts with the same chapter. `design.md:20` says
"Routine implementation detail | Exercise judgement and proceed", and
`design.md:214` says "Leave ordinary implementation freedom elsewhere."

This is the kind of cost author.md:133-143 warns about: a newcomer can read
it as a procedure to run on every helper name or loop shape. The subject
itself gives "a helper's name" as the example of what not to inventory.

It is also unclear whose action this is. The reader of design is the
designer, yet the sentence speaks of the implementer. A designer could take
it to mean "before leaving a choice open, examine the alternative for them".

### 4. The record chapter no longer gives a reader on their own a test of whether something is worth preserving (medium confidence)

The old three-part weighing (consequence of omission, difficulty of
recovery, cost of preservation; old record.md:33-40) has been replaced:

- Difficulty of recovery became "Look at what the next contributor can
  already find" (`record.md:34`).
- Cost became the last sentence of that paragraph (`record.md:38-39`).
- **Consequence of omission** no longer appears in record. Its nearest
  equivalent is the "Contribution" table in `design.md:89-96`.

Readers who arrive at record without design are the implementer
(`implement.md:15`), the main session resolving review findings
(`review.md:211`) and plan retirement (`plan.md:96`). Their test is now "can
they find it already, and could it drift". "Would its absence lead someone
to break something" is gone. That weakens the case for preserving something
hard to discover yet consequential, and it gives no direct reason to skip
something easy to find yet trivial.

Uncertainty: the opening table and the encounter table (`record.md:41-50`)
still carry some of this judgement implicitly, and a reader who also opens
design recovers it. The loss is real only for the single-chapter routes
listed above.

### 5. The worked example in investigate contradicts its own setup (high confidence, local)

`investigate.md:89-101` begins: "Suppose a user asks why an import failed."
The closing paragraph then says the wider question "may be worth pursuing
even if the caller only asked about retries". Nobody in the example asked
about retries. Retries appear only as the *future* contributor's task in the
third row (line 96).

A newcomer working through the example cannot tell whether "the caller" is
the user or a different, imagined requester. They lose the point the
paragraph exists to make: how far to go beyond the question you were asked.
The fix is to make it "even if the user only asked why it failed".

A related ambiguity: "a reader" (line 95) and "readers" (line 100) mean
programs that consume the dataset. Everywhere else in these chapters,
"reader" means a person reading the record. In a chapter about passing
understanding to readers, a newcomer can take "whether a reader treats it as
complete" as a documentation question. "A consuming program" or "downstream
code" would remove the clash.

### 6. Going beyond the question has no pointer to who decides the scope (medium-low confidence)

`investigate.md:98-103` lets the reader choose "how far to investigate, what
to repair now and what to preserve". It encourages pursuing a wider question
"even if the caller only asked …". It does not say that extending
substantially past a request, or repairing something that was not asked for,
may be a choice for the requester or owner. Design's "Decide what needs
discussion" table covers this, and `investigate.md:132-133` gives criteria
for extending the search, but neither is linked from here.

A worker under the searcher role is already told to "Flag anything outside
the question that would change the caller's next decision". The paragraph
reads more permissively than that role. I rate the risk low to medium,
because "Choose separately" plus "If that question must wait" implies some
judgement about deferral. A clause such as "report it to whoever asked if
pursuing it would change their plans" would align the two.

### 7. Two passages give different answers on where a conclusion goes before implementation (medium-low confidence; needs the author's intent)

- `design.md:125-128` says: "Give conclusions that already guide work a
  maintained home while the reasons are fresh. Keep an unimplemented
  proposal distinguishable from a property someone can rely on today."
- `record.md:45` says: "A decision awaits implementation | Keep intended
  behaviour in the plan. Prepare records alongside code on the branch …"
- `record.md:43` says: "A settled principle or assumption already guides
  work | Explain … now."

Take a newcomer who has just settled a design with the owner, before any
code exists. Does the design decision "already guide work" (the
implementation), so that it belongs in the maintained record now? Or is it
"a decision awaiting implementation", so that it stays in the plan? Design
uses "conclusions", which is broader than record's "principle or
assumption". The second sentence half-resolves the question, but the reader
has to work out which of the two tables wins. Using the same vocabulary as
`record.md:43-45` ("a settled principle or assumption …") would close the
gap. I may be misreading the intended distinction.

### 8. Design's new section does not say when it is worth the effort (low-medium confidence)

AGENTS.md tells every contributor to read design "before any change". The
new section (`design.md:76-134`, about 60 lines, two subsections and a
six-row table) opens with "Start while the problem is still being
understood". It never says when a change is too small to warrant it.

The disclaimer at line 98-99 ("no need to label the record or work through
every row") rules out a write-up, not the exercise itself. The neighbouring
"Decide what needs discussion" table does offer a "Routine implementation
detail" exit, so a careful reader can infer one. Investigate's matching
section at line 72-73 is explicit ("examples of occasions to pause … no
inventory"). Something similar here, such as "when the work changes what a
later contributor would need to understand", would meet author.md's
"Identify the occasion".

## Lesser points (nits)

- `design.md:79`: "[surprises and corrections](investigate.md)" links to the
  file, not to the section, whose heading is "Notice discoveries while the
  question is open". The link text does not match any heading a newcomer can
  search for.
- `investigate.md` now sends readers to record three times (lines 16-19, 103
  and 138-141) with overlapping triggers. This is a small cost in repetition,
  and the triggers differ only slightly.
- `investigate.md:77`: the "Surprise" example ("Git reported failure after
  registering a worktree") does not say what was surprising. A newcomer has
  to infer that a reported failure was expected to leave nothing behind. The
  cited design subject has a clearer wording ("a failing hook can leave a
  registered worktree").
- `record.md:12`: the row "Recover how the choice arose" does not point to
  "Keep the circumstances of a decision" (`record.md:183`), where the
  mechanics are. The old journal row's caution ("Verify the observation and
  its context before reuse") now appears only as investigate's "What to
  check" column and the softer `record.md:16`.
- `investigate.md:27`: "docs/plans/" is not in code formatting, and it
  hard-codes a path in a shared method. plan.md does the same, so this is
  consistent but worth noting for adopters with a different layout.

## Combined and stand-alone use

- **All three together:** the triad works. Investigate's "noticed /
  established / inherit" frame (lines 92-96) mirrors design's section title,
  and record's opening names both. Running the import example through all
  three holds together, apart from findings 5 and 7. The examples in
  investigate's table and in design's "Try changing the solution" share a
  domain (samples, partial dataset, cleanup), which helps a reader carry the
  thread from one chapter to the next.
- **Investigate alone:** usable. The recognition table and the
  scope-separation example stand without the others. The only gap is the
  missing authority pointer (finding 6).
- **Design alone:** usable, but the opening pointer is now misleading
  (finding 2), and implementation choices are over-scoped (finding 3).
- **Record alone:** this is the weakest route. Removing the recognition and
  weighing material leaves a reader arriving from implement or review
  without the consequence test or the rationale warning (findings 1 and 4).

## Responsibilities and authority

None of the three chapters has an essential-responsibilities section, and no
obligation was demoted or dropped as such. The losses are of guidance and
delivery (findings 1 and 4). The owner's authority over scope is not reduced,
but finding 6 leaves it less visible at a point where a reader is invited to
widen the scope.

## Uncertainties

- Every behavioural effect is predicted from the text. I did not observe it.
- Findings 4, 7 and 8 depend on whether the owner intends record to be
  usable on its own. The catalogue says "alongside design", which suggests
  partial intent to rely on the pairing. Implement and review still route to
  record alone, however.
- I did not check whether the plan notes already discuss these trade-offs.
  Following the brief, I read the text independently of them.
