# Design

## Delivery

### Identify every range of a frozen answer `##bounded-answer`

A transport can remove the middle of a response. Give each unit its
ordinal, total count, byte interval and original length. Mark both ends
with the document digest, expected span, unit count, summary and payload byte counts, and
continuation or completion.
Distinguish a final part from a complete answer. A reader can spot gaps
and request the original range. Compare the whole page when received bytes
are available. Neither boundary markers nor a successful send prove receipt.

Bind a cursor to the full artifact, including the input revision. A position
alone could silently combine two answers after a change. Prefer complete
units, splitting an oversized one at UTF-8 boundaries. Reject a budget
that cannot advance. Give the same cursor and a retry budget for one
character because larger offsets can grow the envelope. The caller must expose the full artifact for recovery.

### Bound both text and token estimates `##delivery-budget`

A harness may limit bytes independently of model context. Count the
entire rendered page against both limits. Default to 14,800 UTF-8 bytes
and 5,000 estimated tokens based on the transport probes in the plan.
Charge one token per three ASCII bytes rounded up and one per non-ASCII
byte. This deliberately leaves less room for multilingual text. A true
token count would need the specific model's tokenizer. These defaults
are provisional and callers can lower either limit for their transport.

## Guidance

### Select within an activity and role `##guidance-selection`

A main session can decide how to route a question. A searcher needs the
question field and evidence, without the main session's routing duties.
Bind the audience before applying observed conditions or explicit topics.
Return an error for an unavailable topic. A caller can recover a missed
trigger without broadening the worker's assignment. Retain the source and
reason for each selection or exclusion for inspection outside the brief.

Select common requirements first and append matching project additions in
declaration order. A fixed sequence of activity phases would hide a duty
that returns after review. Evaluate current observations each time.
Include the inputs and entire project source revision in the document
identity so changing an inactive condition also expires old cursors.
Transport limits alone leave the selection unchanged.

### Version the project targets `##project-additions`

Use a tracked source with versioned activity and role names. A directory
mirroring a particular harness installation would bind the project to its
layout. Private headings can move without breaking a project addition.
Keep public retrieval topics distinct from record citations. The project
pin selects behaviour, while durable rationale belongs in the record.

Accept text, alternative triggering conditions and shared fragments.
Strip maintenance comments before expansion. Reject indented or fenced
comments to avoid leaking notes or silently deleting example content. Validate all targets and
fragments, including unused ones. Deferring a stale name until activation
could hide a missing requirement for months. Restrict references to named
fragments in the same source. This avoids reading arbitrary files or
accidentally injecting local configuration. Reject cycles and bound depth
and expansion because repeated references can multiply a small input.

### Preserve the configured workflow across environments `##configured-workflow`

Apply the project's pinned methodology together with its additions.
An outside skill or instruction may fill a gap. It cannot silently
displace an applicable project requirement. Otherwise two sessions with
different personal configurations could produce different obligations
from identical project inputs. A user-level worktree preference once
conflicted with the project's pool rules. The owner gave project rules
precedence where they spoke. Report an actual conflict with a binding
harness constraint to the main session for resolution.

The methodology can delegate a mechanism to the harness. Using its
worker dispatch or file reader avoids reimplementing the host and leaves
the project's evidence requirements intact. A mechanism's refusal remains
a blockage. General delegation of requirements to outside instructions
would make the workflow depend on absent configuration, contrary to
`goal@agents-get-a-complete-workflow`. Do not provide a replacement
operation. Where a capability cannot run, preserve the unresolved
obligation and expose the reason.

### Derive review assignments from observations `##review-axes`

Retain the applicability table of `skill@knowledge-architect-review@review-axes`
and checkpoint responsibilities as executable selections. Require the main
session to explain the observed facts, omissions and boundary coverage.
A path can establish that a Rust file changed. It cannot establish that
a decision was made and lost. Always include an independent consistency
reader, and add project responsibilities without dropping built-in ones.

Separate transcript assembly from review of the resulting plan. At
integration examine the transcript again after the other outcomes.
The former catches missing instructions before they bias other readers.
The latter checks what became of findings and owner decisions per
`design@agent-skills@transcript-review-last-before-merge`.
A closing reviewer cannot substitute for a missing initial pass.

**Relies on:**

- `design@agent-skills@transcript-review-last-before-merge`

### Test an instruction by the act it changes `##instruction-admission`

The executable methodology applies one admission test to every proposed
change of behaviour, including an act required by a recorded decision.
The record can settle why a check is needed. It cannot settle whether
every reader needs another instruction. A release step requiring a
version check received opposing readings on this distinction. Treating
a recorded step as exempt would admit the same behavioural rule on
one surface and challenge it on another.

Name the act or essential fact lost without the text. Show how the
failure arises, including what can go wrong by following the instruction
itself. Compare with leaving it to judgement, changing the existing
wording or automating a check. Count the cost each time the instruction
is delivered. Keep a qualification only when a plausible reading or
known mechanism would otherwise lead to a materially different act
that ordinary judgement cannot reliably correct. For example, a module
move can make a symbol reachable by more callers while preserving a
passing build. Preserve reach as part of the move's contract. This
same test applies to a destructive cleanup or a lost record. A separate
exception for code changes would miss both. Listing every imaginable
mishap defeats `goal@only-needed-instructions`.

The staged check can stand on the defect it catches before commit.
Common guidance and additive project instructions need a clear conflict
rule so that a local addition cannot silently remove a duty. Neither
needs an exemption. Keep the arguments that future changes could defeat.
A one-off motivation or rewrite alone earns no permanent design entry.
The installed comparison suite retains its earlier standards until cutover.

### Match evidence to the claim `##evidence-scope`

A harness probe can establish a mechanical fact about a particular
version, such as a tool being listed. A direct observation of a basic
action can establish that under the supplied instructions a worker did
or omitted that action on this occasion. Keep the setup, event and
limitations. A successful read says nothing about the quality of the
judgement that follows. Neither observation estimates a success rate.

Judge work quality from real use. A synthetic assignment graded by its
finished result depends both on how well the assignment represents
real work and on the grading judgement. Repetition alone cannot repair
an unrepresentative task. This restriction leaves room for deterministic
tests of assembly, delivery and state transitions with invented input.
Reasoned arguments, primary external sources and direct observations
can support a change without a prior incident. Separate the predicted
consequence from an observed one. Retain the evidence on which a lasting
decision depends.

## Project entry

### Own only an exact introduction at the root `##root-introduction`

Agents need the project's command and the boundary of required work even before
they know how to reach the tools. Put the entry instructions first in AGENTS.md.
Give examples for discovery, activity guidance and recovery. Keep the procedures
behind the command so each activity can select its own material.

Share one comparison between setup and checking. Accept the exact opening block
with LF or CRLF and preserve subsequent project bytes. A surviving marker elsewhere,
including a duplicate or a block with an outdated command, requires investigation.
The marker alone never grants permission to replace text. If both markers have
disappeared, treat all text as project prose and propose a prefix in the preview.

## Who carries the work

### Write for a frontier main session `##main-session-model`

The owner expects a frontier model to follow complex instructions through
long tasks and rarely miss a simple instruction such as reading a named
file before editing. This is a working assumption about the intended reader.
It gives no measured success rate. Avoid repeating a direction at every
possible entry point on speculation alone. Investigate actual omissions,
including whether the reader received the direction when needed.

Design discussions require this level of judgement. Tracking the requested
format alone gives no assurance that the agent challenged a premise or kept
every unsettled point open. A smaller model can take a bounded assignment
within its abilities. Responsibility for using its conclusions stays with
the main session under `design@methodology@at-least-one-independent-verification`.

### Routine operations can proceed without continuous approval `##routine-tool-permissions`

The owner assumes that adopting projects entrust routine work to agents
or arrange an environment where it can proceed independently. Requiring
a person to stay through every edit and test defeats the reduction in
supervision sought by `goal@agents-work-without-drift`. Leave tool permissions
and isolation to the project and harness. Permission to run a command
settles none of the decisions reserved by `goal@the-owner-decides`.

### Independently verify claims the work acts on `##at-least-one-independent-verification`

The owner reports frequent lapses in self-verification. Before relying on
a worker's conclusion have another session inspect the source evidence.
The main session can do this itself or delegate the check. A successful
exit and a report accepted by the parser establish neither accuracy nor
coverage. Independent branch review covers the main session's own claims.

One independent check suffices unless the activity gives a reason for more.
A verdict alone introduces no new claim requiring another verifier. A new
account of what a repair changed does. A wrong confirmation can lead to
an edit immediately. A wrong refutation can lose a finding, so sample
refutations where the audit requires it. Preserve a decision to leave a
confirmed problem alone for the owner to see. Review the boundary if a
verified claim proves wrong or repeated verification buys no new evidence.
