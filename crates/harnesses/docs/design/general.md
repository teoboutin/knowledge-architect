# Design

## Execution `group:execution`

### Keep provider commitments local `##adapter-boundary`

Keep live probes opt-in. Exclude real sessions, credentials and raw provider
streams from fixtures. Recheck installed CLI options and provider guidance
when changing how a worker launches.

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

### Bind each role to an enabled worker `##worker-selection`

The manifest limits the providers under `design@check@agents-table`.
Choose one explicitly for each operation and optionally name a model.
A client default gives no assurance of an exact model version. Never
substitute a different provider when an account or model is unavailable.

Check the choice at preview and again at execution. Check sign-in before
taking the slot and reread the manifest after authentication. A successful
status cannot guarantee quota, model access or permission for the intended
use. Report a failed preflight with the attempt, without launching a
worker. Reading an earlier report needs neither sign-in nor an enabled
provider.

**Relies on:**

- `design@check@agents-table`
