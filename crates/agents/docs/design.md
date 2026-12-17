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
