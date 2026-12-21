# Design

## Independent execution `group:independent-execution`

### Bind an invocation to one request `##worker-request`

Give a backend the explicit assignment and an opaque attempt identity.
Keep the parent conversation, peer assignments, project database and
decision authority outside this interface. The orchestrator owns the
mapping to durable attempts. It prepares the scope for the worker.
A blind assignment can omit the proposed answer. Passing an
entire session to an adapter would require every adapter to filter it
correctly.

A role may direct a worker to use a method in the assigned checkout.
Treating all documents as evidence only would prevent the worker
from following that method. Treating every instruction it encounters
as binding would let a historical plan redirect the investigation.
Give the role and assignment the power to designate methods. The
published role carries context and navigation from the same sources
as the project introduction. Refer a worker to the full root page
for background when it lacks this context, for example when given
an explicit brief instead. Requiring both would reintroduce the
main session's operational instructions. A list of
starting points helps a worker begin. Respect explicit limits while
letting the worker follow a relevant connection elsewhere.

Carry the lease's scratch, checkout and target together as one
`WorkerEnvironment`. Every path is absolute. The worker starts in scratch
and runs project commands in the checkout. Let Cargo use ordinary build
parallelism. A count computed from one take cannot describe other
concurrent work. Children receive `CARGO_TARGET_DIR` and
no inherited Git location variable, so Git finds the repository from the
directory of each command. The checkout and a target outside it are the
directories an adapter must make writable besides scratch. The paths
change between launches. Name them in the brief after the shared text
and keep them out of the replay identity.

Deliver observations to a fallible sink during execution so launch identity
can survive interruption before the result. A sink failure stops further
work and leaves external effects to reconcile. The scripted implementation
takes the same path through the caller as a live adapter. Its sequence
represents observations directly, without a clock or process simulation.

### Distinguish response from verification `##worker-response`

An answer, a successful process and a valid result are three different
claims. Retain the original text even if a later record contradicts
successful delivery. Only offer a single cleanly delivered answer to the
current automatic report parser. The reader can investigate the rest
through the event history. Only the consumer knows what makes a review
or search response useful.

Use ordinary text. Requiring every worker to encode a long report as a
JSON string makes otherwise useful work depend on escaping and on a
classification the caller is better placed to make. One distinction changes
control flow. A worker needing judgement puts `[klarch:question]` alone on
the first nonblank line. Keep malformed markers and empty requests visible
as ambiguous. A later example of the marker has no such effect.

A conversation belongs to the provider. A requested handle alone cannot
show that context exists. Prepare a continuation only for a matching
confirmed handle. A replacement starts separately with selected material
and explicit provenance. Recompute the working directory, arguments and
environment on every attempt because the previous checkout may already
belong to someone else.

### Supervise a single local worker process `##cli-supervision`

Keep the provider command, session identity and wire decoder in each
adapter. Share the assignment wording and response contract. Put the
revision and scope after shared instructions so identical requests can
share a cache prefix when the provider supports it.

The supervisor records the process id and the adapter's launch detail
before waiting. Hand captured stdout to the adapter after termination.
A process exit cannot establish a valid report under `design@agents@worker-response`. Keep diagnostics private
and tell the caller whether the CLI wrote any on a decoding failure.

Use anonymous files so a descendant holding an inherited pipe cannot
block collection indefinitely. Limit the captured stream read to 16 MiB
plus one overflow byte and check growth while the worker runs. This bounds
parsing, with no disk quota guarantee between polls.

Stop on timeout, cancellation or loss of the observation sink. On Unix
target the new process group, falling back to the child. Elsewhere target
the child. Wait for the process and keep scratch. Neither exit nor a
successful kill proves all descendants stopped or all effects vanished.
An uncertain invocation requires investigation before another launch.

On Unix, once the leader is reaped, probe its process group with signal 0
for up to half a second. A member still present after a clean exit or a
stop is reported as `Surviving` after `Exited`, or appended to the error
of a lost sink. The supervisor leaves a survivor running after a clean
exit because stopping it is the caller's decision. A descendant that left
the group, a detached service or a process on another host goes
unnoticed. Elsewhere no check runs. A missing `Surviving` therefore never
proves termination, and neither does a clean exit or a report, which says nothing of descendants:
earlier workers returned while commands they had started kept running, and a session then removed
checkouts still in use. Retain the lease on a surviving group member, a timeout, a cancellation or
missing terminal evidence.

**Relies on:**

- `design@agents@worker-response`

### Distinguish readiness from launch `##client-readiness`

An adapter identifies the provider and requested model without starting
a process. Check availability separately so a failure can block allocation
without spending a worker attempt. Run a client's local status command
under `design@agents@cli-supervision` with a short timeout and no input.
Accept exactly a launch and successful exit. Keep account information
out of the journal. This result can expire even before launch, so the
normal delivery rules still apply.

**Relies on:**

- `design@agents@cli-supervision`

### State the working conditions in every brief `##worker-conditions`

Deliver the conditions every worker shares in `WorkerRequest::prompt`,
before revision and scope, in shell-neutral words. They govern the
environment of `design@agents@worker-request` and the response boundary of `design@agents@worker-response`:

| Condition | Reason |
| --- | --- |
| Start in scratch, run project commands in the checkout | The checkout is the assigned revision. Scratch survives reclamation |
| Edits, staging and commits in the checkout are disposable | Release reclaims the checkout except its build output |
| Keep findings in the reply or in scratch | Nothing else of the checkout outlives the lease |
| Never change shared Git configuration, stashes, remotes or references, never push | The object store and references are shared with every checkout of the clone |
| Use a repository in scratch with its own target where Git metadata writes are refused | Write access to the whole Git directory is never granted |
| Require explicit delegation for additional agents or paid services and ask before disproportionate work | Tool access cannot establish authority to incur a cost |
| Finish or stop every command before replying, otherwise identify remaining activity and its location | Another lease can destroy live work in a reclaimed checkout |

The consumer provides isolation. These conditions rely on the worker's
conduct. Role guidance supplies independence rules and evidence.

**Relies on:**

- `design@agents@worker-request`
- `design@agents@worker-response`

### Separate expected files from voluntary evidence `##worker-files`

Name each expected output relative to the attempt's scratch space. Offer
the local check command with the assignment. Apply the operation's same
validator to the submitted bytes even when the worker reports a pass.
An individual check can run before peers finish. Check relationships
over the complete set separately. Keep the submitted bytes on a failed
verdict. A follow-up can start with a copy in fresh scratch without
changing the earlier draft.

A supplemental reproducer can span several files. Collect only the
dedicated supplements directory and keep relative names. Skip hidden
entries and Cargo targets, refuse redirection, and report gaps when the
caller's collection limits are reached. The worker must keep unrelated
inputs and build products elsewhere. Never infer permission to execute a
file from its presence. Missing supplemental evidence leaves the text
answer available.
