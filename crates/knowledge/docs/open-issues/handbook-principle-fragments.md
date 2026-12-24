---
kind: question
---
# Can a project use its own principle directly in a handbook extension?

A project could choose to present a principle at the point where a
contributor would act on it. Explore this once the design record can
supply an independently readable declaration and its provenance.

## Context

The owner suggested using a project principle as a fragment. A method
about upgrading a consumer, for example, could include the project's
reasoning about migration along with a route back to the full design.
The project chooses the placement. Including every principle in every
method would lose the benefit of delivery at the right moment.

## Why it matters

Keeping a separate paraphrase in the handbook risks contradictory
guidance after the design changes. Reusing the text risks losing a
qualification that exists only in the enclosing subject. Try reading
the resulting method without that subject and check whether the
reader can tell when to follow the explanation.

## Possible resolution

Investigate supplying resolved declarations as assembly inputs. The
caller that reads the selected tree could resolve requested identities
and pass text and provenance to the assembler. See
`path@check@src/check/handbook.rs` and
`path@methodology@src/handbook.rs`. Compare with the inputs available
at first adoption in `path@cli@src/create/setup/adopt.rs`.

Check missing or ambiguous declarations, changes in the staged tree,
historical editions and links relative to the original document. Decide
how to keep quoted examples and literal fragment syntax in design prose
from becoming assembly instructions. A principle should remain readable
without first generating the handbook that uses it.
