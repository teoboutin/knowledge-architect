# Designing implementation architecture

Trace a real request and its most important failure. At each step ask
which information is available and what must remain true. Try to make
one meaningful decision testable without running the surrounding system.
The following perspectives help locate responsibilities within and across
components. They imply no particular crate or directory structure.

## Example · reconstruct a report from stored observations

| Perspective | Application |
| --- | --- |
| Model | Represent observations, identities and ordering. Distinguish an unknown outcome from a confirmed failure. |
| Input | Name the subject and interval. A button, command parser or another operation can construct the same request. |
| Logic | Select observations, reconcile their order and determine which conclusions they support. Return a typed outcome including gaps. |
| Render | Present the outcome as text, JSON or a graphical timeline, or write a file. Decide how to display a gap here. Decide whether one exists in Logic. |

Try composing small pure operations. For example, determine coverage for
one interval, then combine those outcomes to decide which parts of the
report are trustworthy. Keep the higher operation focused on combining
evidence. Move decoding a record into the reader that constructs the
model. An outcome from one operation can be input to another.

Look for combinations with no sensible meaning. If only a finished attempt
can have a confirmed exit code, put the code on the appropriate enum
variant. For identities spanning many records, consider a checked constructor
that validates references once. If partial input itself needs diagnosis,
represent the incomplete observation before constructing a validated
model. Preserve unresolved states even when the most recent request
succeeded.

## Example · effects as data

A coordinator deciding whether to pay for a worker can model the decision
separately from creating the process.

| Concept | Example |
| --- | --- |
| State | A request is pending, claimed, running or awaiting reconciliation. |
| Action | Launch this particular attempt with these inputs. |
| Backend | Start the process and observe it. |
| Event | A launch was confirmed, failed or can no longer be established. |
| Transition | Use state and event to determine the next state and any actions. |

Feed a transition a constructed event and inspect its returned actions
without performing them. Try a lost acknowledgement. Would starting again
duplicate work? Ask what must be persisted before the effect, who can
still initiate it and which observation would establish that a retry is
safe. Test actual process death separately. Pure examples cannot establish
the guarantees of the operating system.

Use real temporary files and repositories where they cheaply exercise the
contract. Use a controlled substitute for a costly service or a failure
you cannot trigger reliably. A simple file conversion can work well with
one reader, a pure transformation and one writer. An explicit state machine
earns its keep when choices depend on interactions over time. If copying
a whole model would dominate the work, try borrowing a view, processing
chunks or updating a privately owned value while preserving the same
observable invariants.

## Example · an interface across Rust crates

Suppose an internal `storage` crate defines `Document` and a supported
`reader` crate exposes it with `pub use storage::Document;`. A client
imports `reader::Document` and calls `Document::open`.

| Distinction | What to establish |
| --- | --- |
| Visibility | Rust permits access through both public paths given the corresponding dependencies. |
| Intended audience | The project directs clients to the reader crate. |
| Compatibility | Decide whether the import, method, error behaviour and old files must keep working. |
| Migration responsibility | Decide who updates callers, stored data and any intermediate releases. |

Document the supported import and behaviour at the consumer entry point.
Make maintainers of the defining type aware of that promise. Compile a
client depending on the supported crate alone and open a file from an
earlier release. Moving the definition can preserve this contract. A new
type with the same spelling can still break identity for a caller passing
it to another library. Examine where values cross that boundary.

When choosing component boundaries, ask which responsibilities change
independently and which knowledge a maintainer needs together. Compare
the cost of following a shared invariant across a proposed split with
the benefit of understanding and verifying each side independently.
