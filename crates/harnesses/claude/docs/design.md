# Design

## Local workers

### Use a separate print invocation `##independent-print`

Start the installed binary in print mode with a new UUID and a prompt
containing the assignment. Leave sign-in to the user and that binary per
`design@harnesses@adapter-boundary`. See the provider's [usage guidance](https://support.claude.com/en/articles/15036540-use-the-claude-agent-sdk-with-your-claude-plan)
and [authentication conditions](https://code.claude.com/docs/en/legal-and-compliance).
A local execution probe gives no assurance for other deployments or terms.

A fresh conversation alone can inherit instructions from an ancestor
directory. Disable memory through the documented [environment variable](https://code.claude.com/docs/en/env-vars),
omit ordinary settings sources and skills, restrict MCP configuration and
supply an explicit system prompt. Use the CLI's read tools and deny
interactive prompts. An assignment can still direct a worker to read
files in scope. This assumes a trusted installation and host policy.

Put shared responsibilities before revision and scope. Report cache reads
and writes only when observed. Keep the provider session available for
recovery. Reusing the main conversation would compromise independence.

**Relies on:**

- `design@harnesses@adapter-boundary`

### Preserve uncertain execution `##process-evidence`

Emit the process id and requested session id together at launch. Include
them even in the first sink error so a caller can locate surviving evidence.
Confirm the session only after parsing its stream. Require the init
and one final result to identify the assigned session. A result declaring
success must also deliver a recognizable response. Keep process exit
separate per `design@agents@worker-response`. Ignore unneeded event
metadata. Reject a broken stream or trailing events. Inspect the session
after failure instead of copying raw diagnostics into the project record.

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
