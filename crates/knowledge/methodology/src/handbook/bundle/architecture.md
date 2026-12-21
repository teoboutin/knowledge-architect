# Designing implementation architecture

Trace a real request and its most important failure. At each step ask
which information is available and what must remain true. Try to make
one meaningful decision testable without running the surrounding system.
The following perspectives help locate responsibilities within and across
components. They imply no particular crate or directory structure.

%% See `design@methodology@separating-responsibilities`.
## Example · reconstruct a report from stored observations

Suppose a command reports on one worker attempt. It reads a saved
log, prints the replies it finds and prints “success” if the worker
exited cleanly. Now a second caller wants to use the answer in an
automated comparison. Can it rely on that success message?

### Find the decision hidden in the output

Try two complete logs. In both, the worker starts and exits cleanly. In one
it sends an answer. In the other it only reports progress. The
comparison needs to know whether it received an answer. The exit
code alone cannot tell it that.

Choose a delivery rule for this example. Expect one start, one
nonempty final reply and a clean exit in that order. Allow progress
messages between start and exit. A complete log with a clean exit
and only progress after start establishes that no reply arrived.
If the log can lose messages, the same lines leave delivery unresolved.
Ask what establishes completeness, such as a final count and consecutive
sequence numbers from the producer. Treat conflicting or incomplete
evidence as unresolved. Keep the observations for diagnosis. A caller
can still read a reply received just before a crash.

### What would let us decide on paper?

Give yourself the observations for one attempt in delivery order.
Can you associate each observation with that attempt? Can you tell
progress from a final reply? If the log flattens both into lines of
text, change what the writer preserves or reconsider the promise.

A reader can decode the log into a **Model** that preserves the
distinctions. The requested attempt is **Input**. A command parser
and the comparison tool can supply the same identifier.

### Give the decision a result of its own

Try writing what the caller does in terms of the decisions it needs.
Here is one sketch in pseudocode.

    observations = read_log(path)
    delivery = assess_delivery(observations, requested_attempt)
    display(delivery)

Inside the pure operation, stay at the level of the question.

    assess_delivery(observations, attempt)
        events = select_attempt(observations, attempt)
        return interpret_sequence(events)

Selecting the events and interpreting their order can be tested
without opening a file. The **Logic** decides whether the evidence
establishes delivery. Give both callers the same **Outcome**.

| Outcome | What the command can show | What the comparison can do |
| --- | --- | --- |
| Delivered with reply | Display the answer | Check whether the answer fits the comparison |
| Finished without a reply | Report that the worker exited cleanly but sent no answer | Mark the answer missing |
| Unresolved with reason and observations | Explain the gap and show available evidence | Defer this comparison |

The command can **Render** the outcome as text or JSON. Neither
format has to decide whether progress counts as an answer. Delivery
alone says nothing about whether the answer is correct.

Now change viewpoint. The very same delivery value is a model of
what we know about the attempt and an input to the comparison. A
new type or conversion for each name would add work without preserving
another distinction.

### Where should we stop?

Try the two logs again. Then give the interpreter two final replies.
Can you tell from the result why the comparison cannot proceed?
If it returns only the events, each caller may have to detect the
conflict again. Return the reason alongside the evidence so the
command can explain “two final replies” without repeating the logic.
Check separately with a real log that the reader preserves the order
and distinguishes message kinds. If selecting an attempt is already
a simple lookup, that expression can stay beside the interpretation.
A separate function earns its place when it expresses a useful
operation, such as reconciling identities across files.

Try composing decisions at a larger scale too. For a report covering
many intervals, determine coverage for one interval, then combine
those outcomes to identify gaps. Let each renderer choose how to
show a gap. Keep the decision about whether one exists in the logic.

%% See `design@methodology@function-boundaries`.
### At what level should the caller describe the work?

Imagine the report routine grew to read like this, in pseudocode.

    observations = read_log(path)
    events = []
    for event in observations:
        if event.attempt == requested_attempt:
            events.append(event)
    delivery = interpret_sequence(events)
    display(delivery)

While following the report, readers now have to infer that the loop
selects one attempt and keeps its events in order. Try replacing the
loop and interpretation with the call to `assess_delivery` above.
The caller now explains the report in three steps. Someone verifying
the decision can give the assessment events from interleaved attempts
without reading a file.

Now try extracting `event.attempt == requested_attempt` into a helper
called `attempt_equals`. What does the name tell you that the comparison
didn't? If attempt numbers can repeat across sessions, however,
deciding whether an event belongs to this attempt needs a rule about
identity. A named operation that applies that rule can help even if
only this loop calls it. Test it with two sessions using the same number.

### What can the representation guarantee?

Look for combinations with no sensible meaning. If only a finished attempt
can have a confirmed exit code, put the code on the appropriate enum
variant. For identities spanning many records, consider a checked constructor
that validates references once. If partial input itself needs diagnosis,
represent the incomplete observation before constructing a validated
model. Preserve unresolved states even when the most recent request
succeeded.

## Example · effects as data

The sketch above separates the delivery decision from reading the
log and writing the report. Now suppose the caller can request a new paid
attempt. A decision to launch changes the world only when someone
acts on it. What can we decide before that happens, and what must
wait for a further observation?

Knowing that no answer arrived does not establish that the worker
performed no external action. Check what repeating that action would
cost and who can authorise it.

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

%% See `design@methodology@module-split-guidelines`.
## Example · moving a Rust parser

Suppose the public function `import::read` calls a private decoder
`decode` and checks the units of the measurements. A second format is
coming. You want to work on decoding independently while keeping
one place responsible for checking units. A separate reporting
module should only receive checked measurements.

Try moving the first decoder in two ways. Assume `import` and
`report` are children of the crate root.

| Layout | How the importer calls the decoder | Can the reporting module call it directly? |
| --- | --- | --- |
| Private function in `import` | `decode` | No. |
| Private child module `import::format` with `pub(super) fn decode` | `format::decode` | No. The parent and its descendants retain access. |
| Crate root module `format` with `pub(crate) fn decode` | `crate::format::decode` | Yes. A report could now use measurements without checking units. |

In each layout `report` can still use `crate::import::read`. Try
compiling a direct call from `report` to the decoder at its current
path. In order, try `crate::import::decode`, `crate::import::format::decode`
and `crate::format::decode` in the corresponding layouts.

Expect privacy errors for the first two. A missing name can mean
you tried an old path. Even a privacy error establishes only that
one route is closed. Look for re-exports and try those paths too.

The child layout fits if each decoder can change independently and
the importer can check units for both. If decoding a quantity requires
interpreting the units at every step, trace a unit conversion through
the proposed split. Would someone changing a conversion need to
reconcile two accounts of the same rule? Consider keeping that work
together or returning a quantity whose type guarantees its units.

If another module genuinely needs unchecked measurements, for example
to diagnose a faulty instrument, decide what that use should expose.
A diagnostic operation could report the original reading and unit
without letting callers mistake it for a checked value.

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
