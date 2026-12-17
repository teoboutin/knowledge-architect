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
