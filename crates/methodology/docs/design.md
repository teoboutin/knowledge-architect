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
