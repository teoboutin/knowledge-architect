---
kind: defect
---
# A transcript reviewer needs a call ID the journal helper omits

Two managed transcript reviewers could read the owner exchanges
but could not select the tool evidence behind claims about checks
and earlier reviews. Both reported the same obstacle independently.
This limits the evidence route in `design@cli@operation-host`.

In a session with tool use, run `cargo klarch journal transcript`
over a range containing a tool request and its result. The output
counts omitted tool observations. Removing the conversation filter
still leaves them out. The help offers selection by native call ID.
In `path@cli@src/cli/journal/native.rs`, the renderer skips the tool
event before printing its ID unless that ID was already selected.

## Lead

Offer a way to discover calls in a bounded range, with enough context
to choose one without loading all results. Preserve the review's
evidence cutoff and distinguish a request from a result. An ID known
from elsewhere can already be used with the existing selector.
