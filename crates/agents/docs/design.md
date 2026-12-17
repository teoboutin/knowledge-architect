# Design

## Independent execution

### Bind an invocation to one request `##worker-request`

Give a backend the explicit assignment and an opaque attempt identity.
Keep the parent conversation, peer assignments, project database and
decision authority outside this interface. The orchestrator owns the
mapping to durable attempts. It prepares the directory and scope for the
worker. A blind assignment can omit the proposed answer. Passing an
entire session to an adapter would require every adapter to filter it
correctly.

Deliver observations to a fallible sink during execution so launch identity
can survive interruption before the result. A sink failure stops further
work and leaves external effects to reconcile. The scripted implementation
takes the same path through the caller as a live adapter. Its sequence
represents observations directly, without a clock or process simulation.

### Distinguish response from verification `##worker-response`

Keep launch, provider session, cache observations, response and process
exit distinct. A successful process can omit a result. A failed one can
leave valuable evidence. Offer a response only for a single valid reply
between launch and clean exit with no contrary observations. Retain the
events in all cases. Questions, partial coverage and refusals do not
satisfy a report contract. The caller judges content and coverage even
after a successful delivery.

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
