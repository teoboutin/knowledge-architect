# Design

## Execution

### Keep provider commitments local `##adapter-boundary`

A worker invocation and a transcript query can use different interfaces
and have different prerequisites. Reading evidence must never require
permission to launch. Keep provider quirks in their respective Components
and assemble adapters at the application boundary. A common runner that
assumes a particular login, metadata stream or cancellation guarantee
would couple every provider to those assumptions.

A provider can report cache activity. Keep omitted counters unknown and
allow a cold start. A worker must get its own explicit assignment under
`design@agents@worker-request` regardless of a potential cache hit.
Recheck authentication, permissions and invocation support when the
installed provider or intended use changes. Leave credentials with the
provider's ordinary client.

**Relies on:**

- `design@agents@worker-request`
