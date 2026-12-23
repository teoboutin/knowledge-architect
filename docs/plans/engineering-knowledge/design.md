# Design through an argued exchange

Through Q1138 we have covered participation, technical design,
coherence, premortems and readiness. Continue with the trial and
handoff examples in [Planning](planning.md).

## 1. What did we lose even when the owner agreed?

On 20 December, just before Q623, the owner accepted four sensible
directions for reviewer roles in short question forms. They immediately
objected that there had been no discussion. The answers settle some
preferences. They tell us little about the alternatives the owner would
have suggested on hearing the arguments. We could have reproduced the
agreed result, passed a conformance review and still failed the owner.

Q101–102 distinguish an opportunity to supply outside facts from
participating enough to understand the system. The former can be served
by a questionnaire. The latter requires a chance to see how choices
fit together, change the decomposition and challenge us before it is
expensive. A later explanation serves visibility. It cannot give back
a missed opportunity to shape the design.

| What is at stake? | What a session should do | What can go wrong |
| --- | --- | --- |
| Authority | Identify commitments, reservations and decisions the owner must make or delegate. | Treat a proposed solution as permission to publish, or an earlier approval as a permanent veto on better engineering. |
| Participation | Bring a consequential question while alternatives are live. Explain how each would work. | Decide first and ask whether the result looks reasonable. |
| Visibility | Explain consequential uses of discretion, their reasons, risks and remaining doubt. | Mention a local implementation detail while omitting that the change weakens a guarantee. |
| Discretion | Resolve ordinary details and keep independent work moving. | Turn routine choices into a queue of approvals. |

These can apply together. Under Q623–630, use investigation and design
before changing anything. They can establish that a typo has one clear
repair and needs no discussion. Q624 retained independent review even
then. A discovery during implementation can change the scale in either
direction. A previously approved plan is evidence about the decision,
not a reason to ignore new facts.

### Reword smoke test · Q1362–1365

The owner expected the agent to decide how to handle invalid UTF-8
in a replacement message. The refusal changed accepted input and
deserved explanation. It left the project's approach to preserving
message bytes intact. The owner also found the short proposal before
implementing squash-scattered sufficient. The agent later explained
the escape character exception and the choice to examine only text
retained by the fold as refinements it made during implementation.

Return to Q101–102 when judging the scope of participation. What
matters is how fundamentally the choice shapes delivery of a project
goal. Investigation can reveal that significance. Neither the amount
of investigation nor how many alternatives survive determines it.
Keep owner reservations and the visibility of delegated choices
separate. Revisit how the short exchange reached the reviewer when
examining review.

### What an answer can leave out

In the actual exchange the owner expected the harness to supply
AGENTS.md. That was a premise about delivery. The owner selected a
project introduction and pointers to standards. They never requested
the entire entry page for every reviewer. Testing what reaches the
worker addresses the premise. It still leaves a design question. A
reviewer needs the same standard as the writer, yet a cold reader
should have to discover whether the plan itself makes the case.
Which parts of the introduction help apply the standard and which
would accidentally supply a missing argument?

### Earlier draft of the measurement conversation

Superseded at Q1112–1116. This draft prematurely keeps the plot
change. The published example leaves that choice open.

Here is an invented example. The owner asks to simplify a measurement
export by rounding small values to zero.

**Designer.** “Rounding would let the existing plotting program show
a flat baseline. We could round only in the plot, which preserves the
measurements but means other users still see the noise. Who uses the
export besides the person looking at this plot?”

**Owner.** “The laboratory imports it to count periods of inactivity.
Zero means the instrument confirmed there was no flow. The reading
can also be below the detection limit. I hadn't thought of the export
as the input to that calculation.”

**Designer.** “Then I'd keep the plot change and leave the export alone
for now. One concern remains. Does the exporter already write a zero
when the instrument reports a value below the limit? If it does,
leaving it alone preserves a counting error.”

**Owner.** “Find out first. If it does, show me how many published
analyses might depend on that convention before changing the file.”

The owner introduced another consumer and reserved a decision. A
session could now investigate old exports and prototype the display.
A request to change published data would exceed what was agreed.
The example shows where to pause for experience only the owner has
and how an answer can displace the comparison we brought.

### Q1112–1116 · How to develop a proposal together

Design now names authority, participation, visibility and discretion.
Explain the criteria and let the owner question them. Develop the best
realistic version of a proposal from either side. The measurement
dialogue and the questions for examining a proposal show how to bring
consequences into the conversation before asking the owner to choose.
Prefer ordinary discussion in small groups. Question numbers make
responses easier to follow without forcing a choice from a menu.

The owner added that numbers in the working document help recover
the exact context in the transcript. Group related numbers by subject
where useful. A reference can lead to a correction or qualification.
It carries no authority by itself and warrants no prescribed syntax
or special review. The exchange following Q1116 also explains why
iterating on a live result and handing off a settled design for
autonomous implementation both matter. Follow this into
[planning](planning.md).

The [independent reading of the revised exchange](material/design/participation.md)
caught a missing action for reserved decisions. We restored the request
for a ruling or delegation and distinguished it from developing an open
proposal. The example now tests the meaning of zero on the plot too.
Where numbers repeat across sessions, a conversation name can help.
We also added a way to notice drift during sustained iteration.

## 2. Can a useful concept change a technical design?

### Q1117–1120 · Recover vocabulary before inventing it

The Ventus difficulty included losing familiar words even where a
replacement might describe the same thing. The owner had used “artifact”
for the declared subset. Check how users, earlier tools and the wider
field name the concept. Try the term in a public operation or explanation
and ask what the reader will infer. A phrase can fit better than a single
word. Represent a distinction in types when the boundary can prevent
a meaningful mistake.

Keep the method short. Investigation already illustrates the declared
subset. Retain the following examples here for later design work rather
than adding a catalogue to the chapter. See also Q399–408 and Q256–261.

| Candidate distinction | Separating case | What can change as a result |
| --- | --- | --- |
| Review responsibility, technique and assignment | One reader can check both the intended contract and what its examples miss. | Require independent scrutiny without buying a worker for every technique. |
| Conversation, exchange and execution attempt | An interrupted process can leave a native conversation available. Retrying an unanswered request and asking a new question have different duplication risks. | Decide which identifier a caller resumes, which attempt owns a result and what an interruption test should observe. |
| Study outputs and the subset declared for checking | In Ventus (see W1 in the Ventus setup-to-protocol-design workflow retrospective of 1 December 2026 under docs/retrospective-reports at 1c59b37d8^), a study declared only some results for checking. A generic name obscured a distinction users already had. | Try expressing which outputs a verifier must inspect before naming the protocol fields. This is a reported experience. |
| Missing reading and corrupt reading | The same numeric parse fails for an empty field and a malformed value. | Represent the two outcomes before parsing erases the difference. Test what a scientist sees in a summary. |
| New file, old file | If every rule and operation treats both identically, the distinction changes no decision. | Keep an ordinary description. Adding a name, type or heading would suggest an invariant nobody relies on. |

The retrospective attributes the missing distinction to the way
the project reused generic goal wording. Seven reviewers had read
the milestone before the owner caught it. This suggests an occasion
to look for lost vocabulary when replacing a system. It cannot tell
us how often inventing a new term would help technical design.

A question number locates an exchange. A concept lets us reason about
another case. A design subject explains a continuing problem. Forcing
all three into one named thread loses those differences. Naming a
distinction does not require making it a type. Consider a type when it
would rule out a real confusion at a boundary.

The [vocabulary review](material/design/vocabulary.md) pointed out
that familiar terms may suggest different meanings to different
audiences. These are possible readings, not observations of Ventus
users. Design now asks about the intended readers and explicitly
checks broad goal wording against the interface.

### Q1121–1124 · Connect use and implementation while both can move

Agreed to distinguish behaviour, public interfaces, architecture,
implementation details and illustrations. Teach the operation and
failure walkthrough and keep the table on owner understanding in the
method. See `design@methodology@technical-understanding`. The next discussion applies this to individual operations.

The worktree-pool-spec retrospective of 5 December 2026, W2, gives
a reason to qualify the example advice in planning too. The cold
reader found eleven open points after the command properties were
settled. Treating the snippets as illustrative left even interface
choices for a later round. See the intake analysis under docs/retrospective-reports
at the parent of 1c59b37d8. The owner endorsed distinguishing agreed
interfaces from code sketches. The v0.12.0 planning skill explicitly
taught that distinction.

The [independent instructions review](material/design/technical-understanding.md)
of the first Q1121–1124 draft found that a new interface can already
be settled even if nobody calls it yet. Restored that qualification,
the handoff advice about unresolved choices and the cue for an
implementer facing an ambiguous example. Check the real backend can
supply the evidence the design assumes. The owner questioned the
placement of the two-implementer exercise. Use it while developing the
proposal, where a disagreement about identifiers can improve the design.
The review examined the earlier wording and had no transcript.

Q26 gives a reason to do this early. A plan can settle the visible
behaviour while leaving an implementer to choose a representation and
later invent a plausible reason for it. Identify what the example
commits us to and what merely makes it easy to read. A full proposed
implementation in the plan can make incidental choices look binding.

Reconstruct an existing decision here. The example that follows used our
worker manager, since removed. `design@methodology@worker-lifetime-delivery`
keeps what it taught us. Try one ordinary request and one interruption. A user wants to continue
a review. What if the first request ran but its answer was lost?
Show the owner a sketch of responsibilities before choosing storage.

    User asks to continue an existing exchange
      Read the recorded attempt and evidence of native completion
      Decide whether to retrieve a result, await it or request a new action
      Perform any external action and record what was observed
      Present the result or the precise uncertainty to the caller

Our actual retry policy needs evidence of termination and retains the
exchange. Losing a reply alone cannot justify a second paid launch.
If a backend cannot tell us enough to resume safely, reconsider any
promise of automatic recovery. A design of the public interface in
isolation could miss that constraint.

Use Model, Input, Logic, Outcome and Render to ask what state distinguishes these
paths, what operation the user requested, which decision can be tested
from values, what result another operation can use and what the user sees. An action can describe a request to
a backend and an event can carry the observation back. A test can feed
an interrupted state and inspect the proposed action without running a
second process. A separate integration test must establish that a real
backend can supply that observation. Explain the gap to the owner.

Discuss interfaces, component purposes, data representation, testing
infrastructure and what would justify trust. For a scientific routine
show an algorithm in pseudocode, practical exceptions and how to tell
whether the implementation follows it. A clamping step near zero can
change a scientific interpretation even when the code is short. Walk a
boundary case through the computation. Suppose a variance calculation subtracts two
nearly equal large numbers and occasionally gives a negative result.
Clamping hides that signal. Try a stable calculation on deviations
from the mean and compare both with higher precision on nearly equal
samples. When the result is below what the computation can resolve,
would a reported zero be acceptable? The owner may need a distinct
indication of uncertainty, just as in the export example. Consult the architecture and oracle references
when the walk exposes a choice. Schedule useful restructuring here,
before an implementer has good reason to defer it as unrelated.

### Q1125–1128 · Finding a separation

Use questions to derive the roles and give Outcome equal prominence.
The owner clarified that one value can play several roles. The architecture reference works
from a command whose success message hides a delivery decision to
two callers sharing one result. Add explicit actions and events
when further decisions depend on an interaction. See
`design@methodology@separating-responsibilities`. Whether the extra
boundary pays in real use remains open in
`issue@methodology@designing-pure-operations-around-typed-values`.

The [independent review of the draft](material/design/separation.md)
distinguished a complete record showing no reply from a log that
might have lost it. The example now contrasts both and returns the
reason for uncertainty alongside the observations. It uses saved logs
throughout. Neither absence of a reply nor clean exit establishes
that repeating a paid action is safe. The rationale belongs with
implementation architecture. The reader tried the draft on paper.

The owner also identified a scope problem in the closing paragraphs.
Give ending a discussion its own heading. Keep combining a trial and
a handoff with the choice of how to work.

## 3. How can we keep a long discussion coherent?

### Q1129–1131 · Continuity, consistency and convergence

Agreed to distinguish recovering the discussion, following a changed
premise and reconsidering the whole solution. Use a changed premise,
accumulating exceptions or impending substantial work as occasions
for a fresh comparison. No fixed cadence or written assessment.
See `design@methodology@structure-the-flow`.

Keep one live explanation for substantial work. Give a reader an entry
point, current direction and reasons, important unresolved questions
and a way to find the evidence. Organise around the problems now visible.
In conversation, carry forward a short statement of what changed and
why, use stable question numbers when they help replies, and bring up
a small group whose answers can usefully inform each other. Let an
unanticipated answer redirect the next group. Leave unrelated leads
where they can be found again.

Suppose the owner says “yes” after two alternatives and a reservation.
Look back at the question they answered. Preserve the reservation. If
different readings affect what can safely proceed, state your reading
and seek clarification. Silence during an absence settles nothing. A
working document can say that the direction is promising and the
authority to integrate is open. It need not assign a status to every
sentence. When corrected, repair the proposal and the consequences
that relied on it. Keep the sequence of events in the conversation.

At a natural pause reread the emerging solution as a whole. Once
dynamic selection of guidance disappeared, exclusive runtime delivery
lost much of its justification. Revisiting individual answers alone
would have missed the opportunity to publish the handbook. Ask what
could now be removed.

### Q1132–1134 · Premortem

Keep the named technique, the faithful implementation question and
the table of interpretations. Try it while a direction can still
change. The record search and retrospective cases below explain
why we distinguish spotting a failure from judging its consequences.
An independent reader can challenge acceptance. An imagined failure
alone requires no separate record or watch. See
`design@methodology@design-premortem`.

The [independent review of coherence and premortems](material/design/premortem.md)
tried a changed consumer need and a costly retry against the combined
draft. Restored the proportionality cue and the question of what
would reopen an accepted risk. Review can challenge the judgement
without conferring authority. Keep an actionable warning with a
choice if the failure might otherwise go unnoticed. The example
now compares two reports to expose overlap.

### Q1135–1138 · Readiness

Keep the five examples of readiness in Design. An open consequential
choice needs a reason to wait and a way to settle it in time. Ordinary
discretion needs no inventory. Consider owner understanding even when
the implementer has enough to proceed. Planning takes up how to organise
and communicate the work. See `design@methodology@plan-lifetime`.

The [independent review of the handoff](material/design/readiness.md)
tried a trial and autonomous implementation. A benchmark can inform
a reserved choice without conferring authority to decide it. Clarified
who settles an open choice, how to preserve the owner's opportunity
to influence it and what observation could answer a trial question.
Keep the shared work row applicable to several people trying an idea
together as well as to autonomous implementation.

### What changes in the record?

The questions worth preserving can emerge before a solution. Capture
why something matters when the owner supplies the missing context.
Challenge attractive generalisations with a case where they would
mislead. A method useful across projects belongs in the product design
and its teaching. A local principle needs a recurring local reason.
Use the recording method alongside design. For how the ordinary cases
and specialist references fit together see [the delivery trial](recording-tools.md). A review
repair or an investigation with no proposed edit can also establish
something worth preserving.

## Sources to reopen together

Compare Q26–32, Q101–102, Q394–413, the exchange before Q623, Q623–630,
Q653–664, Q857–863 and the owner's latest two design leads. Read the
owner's replies with the proposals. The earlier plan is at
3cf8078f3^ in docs/plans/project-foundations/design-engineering/README.md.
Compare this plan's README section on problems for later stages,
authoring.md on different readings and recording.md on who recognises
knowledge. The question ranges locate conversations. Short assent establishes
less about motivation than the owner's own accounts at Q26, Q101–102
and Q401. Independent challenge exposed how easily my first example
mistook an expectation about harness behaviour for a preference.
The techniques above are proposals. The dialogue and
continuation sketch are worked examples, not claims about an experiment.

## Historical tests of the proposals

### What the change in delivery actually removed

At v0.12.0 read crates/agent-skills/content/skills/design/SKILL.md,
especially Decision authority, The loop (lines 746–790) and Keep-or-change.
The opening tried to catch the slide into approval-seeking. It also
listed many exceptions that required the judgement it was about to
teach. Treating every discussion topic as a potential record identity
once seemed efficient. Compare fbed9d66b with 2627d87a8, which explicitly
untied the two slugs. Q879–882 recalls reviews pushing for splits when
the conversational units no longer served readers.

At 0f0fe26db, crates/methodology/src/guidance/design.txt still demands
an argued exchange, equal development of proposals and evidence. It
also requires an elaborate classification, search and thread closure.
Someone could comply visibly with all three while doing little to improve
either proposal. Before Q1112, *Design with the owner* improved on both in
architecture, authority, identifying valuable knowledge and reading a
partial answer. It offered strong questions but much less help in
conducting the next two turns of an actual disagreement. The dialogue
and comparison above address that gap.

| When the discussion falters | What to recover | What can go |
| --- | --- | --- |
| The owner offers a rough idea. | Work out the details you would have supplied for your own idea. If a third approach meets a criterion both miss, develop it. | A fixed set of fields or a quota of rivals. |
| A decision has a consequence nobody examined. | Name the premise that failed, show the consequence and revisit dependent choices even after assent. | Reopening solely because a previously settled question is interesting, or forbidding a second correction when new evidence warrants it. |
| Both sides repeat intuitions. | Say what outcome would change each judgement. Try a discriminating example, mockup, prototype or measurement. If the distinction costs more to test than it matters, acknowledge a tie. | Further rounds to produce a winning argument. |
| A recurring defect attracts another local fix. | Explain what keeps producing the failure. Compare repair, replacing the mechanism and dropping the disputed promise. Ask which other features share the cause. | Treating the incumbent as inherently superior because it already has a record. |
| The next action is obvious. | State the deciding ground when it helps understanding and proceed within discretion. | A standing approval request or reprinting every unrelated open topic. |

A test of a harness delivering instructions can distinguish two
mechanisms. A contrived task scored by how impressive an agent's design
looks cannot establish the quality of a method under sustained use.
Where another project already solved a related problem, compare the
conditions that made its solution work. When replacing an existing
system, first recover distinctions users already rely on. For instance,
a system may produce many outputs but require a declared subset for
verification. Calling everything a result hides the need for selection.
Try writing the consumer's verification query before inventing new terms.

### Did imagining failure still help?

The owner's Q505 recollection concerned recent discussions. Three
retrievable cases give different reasons to keep the technique.

- e31916807^, docs/plans/milestones/agent-configuration-entities/README.md
  lines 387–390. The premortem reopened an approved choice of definition
  source. The next approval still qualified which projects faced the risk.
- 8c994ace2^, docs/plans/specs/record-search-workflow/deliberation.md
  lines 391–402. Many individually reasonable reports could overload
  the one agent receiving them. The thought experiment changed how
  they were handled and exposed drift in a manual fallback.
- 9f2abcf47^, docs/plans/specs/slips-are-no-findings/README.md,
  Premortem row 2. A session identified a loss of information about
  repeatedly caught slips. An independent plan review elicited a
  change on that very ground. Finding a cause and appreciating its
  consequences were separate achievements.

These are selected examples. They establish possible uses, not the
frequency of benefit. Ask an independent reader to challenge a plausible
failure the author accepted when that judgement carries the design.
Keep the technique without creating a register entry for every cause.

### Disposition of earlier questions

Q1112–1116 cover when the comparison needs the owner's experience,
Q1117–1120 cover vocabulary and Q1131 covers recurring summaries.
See the [managed review](managed-review.md) for what changed after
examining the chapters together.

## Reports from this work

The [historical investigation](material/design/history.md) compared owner participation, discussion and implementation architecture
across earlier methods and the study revision identified in the plan
README. A fresh reader then [challenged the working proposal](material/design/critique.md).
The critique addresses an earlier draft. Use the discussion above to
see which objections changed the proposal.
