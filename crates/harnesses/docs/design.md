# Design

## Execution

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

Use the set from `design@check@agents-table`. Omitting the table keeps
Claude Code as the default. Either client alone suffices for both grounding
roles. With both enabled choose Claude Code unless the caller selects
Codex. The seed reviewer follows the search provider unless separately
selected. Each role can request a model from its provider or use that
client's default. Pin the choices before creating Work. A default is a
request to the client and gives no assurance of an exact model version.
Do not pick another provider when a client, model or account is unavailable.

The seed reviewer looks for omissions before the partition assignments
narrow attention. The searcher reads the selected evidence against the
proposal. Both responsibilities persist even for one partition, under
`design@agent-skills@dispatch-fixed-only-on-a-step-property`. The client
needs a permitted local sign-in and independent execution with readable
assignment files and a distinguishable final response. Nested dispatch
is unnecessary. Keep the main session responsible for rulings and for
bringing irreversible choices to the owner.

Before allocating for a new launch, check the selected role against the
current manifest and ask that client for sign-in status. Discard its
output. A successful status cannot guarantee available quota, access to
the selected model or permission for the intended use. Keep the launch
queued on preflight failure. Replaying a receipt requires neither a
current sign-in nor an enabled integration. Preserve evidence when a
search predates pinned choices and decline to infer its provider from
today's defaults.

**Relies on:**

- `design@check@agents-table`
- `design@agent-skills@dispatch-fixed-only-on-a-step-property`
