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
client depending on the supported crate alone. Moving the definition
can preserve this contract. A new type with the same spelling can still
break identity for a caller passing it to another library. Examine
where values cross that boundary.

### Must the reader still open files in the previous format?

Find out who has files, what they would lose, whether they can recreate
them and what the project has promised. Try the same question on two
changes to a measurement importer.

| What you establish | What follows |
| --- | --- |
| Scientists keep original observations in an archive. The project promises to read those files for ten years. | Preserve access throughout that period. Exercise the reader on representative files from supported releases. |
| Two edits between releases changed an experiment's temporary format. Only the developers used it. They can regenerate every file from the originals and nobody relies on the intermediate format. | Regenerate the temporary files. Maintaining a reader for the intermediate format would add a second path to test without serving an identified need. |

Release history is a lead. People can depend on an unpublished build,
and publishing a format alone tells you little about the promised
support period.

## Example · when knowledge suggests a different component boundary

%% See `design@methodology@component-cut-grounds` and `design@methodology@recognising-design-areas`.
Suppose a project imports measurements from two instruments. Both
produce observations with uncertainty. Each instrument has its own
calibration procedure and file format.

Try two changes before choosing a boundary.

- **Shared change.** The instruments use the same calibration standard.
  Errors once treated as independent may be correlated. Who needs to
  reconsider how measurements are combined? Follow the assumption
  through import, computation, tests and display.
- **Local change.** One instrument changes its file format. Can a
  maintainer update and verify that reader without learning the other
  instrument's protocol? If both readers must change, find out why.

Look for the knowledge behind the dependencies you find. A shared
decoder may rely on a convention neither instrument promises. That
could justify separating the readers. A shared unit conversion may
instead express a rule both readers must continue to follow.

| Decision | What would make the change useful? |
| --- | --- |
| Give the concern a design area | Readers need one place to understand uncertainty across the project. |
| Split a component | Each instrument has its own substantial body of knowledge, changes and issues that maintainers can follow independently. |
| Nest components | The instrument family has a lasting responsibility of its own, such as a common calibration protocol, and each instrument has specialised obligations. The intermediate component holds shared knowledge and has no Rust crate of its own. |
| Split a Rust crate | A consumer needs one reader alone, or Cargo should enforce a dependency direction, and a usable interface can separate the parts. |

A concern that also governs computation and display may belong at
project scope even if the readers are siblings. Try locating the
reasoning from each affected part. Compare the cost of following a
shared rule across the proposed boundary with the benefit of working
on each side independently. Modules may give the implementation all
the separation it needs.
