# Design

## Local workers `group:local-workers`

### Use a separate print invocation `##independent-print`

Start a new conversation with a fresh UUID. For an explicit follow-up,
pass the confirmed worker UUID to `--resume` in a new print invocation.
A two-turn probe with Claude Code 2.1.353 recovered a random key supplied
only on the first turn and reported the second scratch directory from
`pwd`. Leave sign-in to the user and that binary per
`design@harnesses@adapter-boundary`. See the provider's [usage guidance](https://support.claude.com/en/articles/15036540-use-the-claude-agent-sdk-with-your-claude-plan)
and [authentication conditions](https://code.claude.com/docs/en/legal-and-compliance).
A local execution probe gives no assurance for other deployments or terms.

A fresh conversation alone can inherit instructions from an ancestor
directory. Disable memory through the documented [environment variable](https://code.claude.com/docs/en/env-vars),
omit ordinary settings sources, disable slash commands and skills,
restrict MCP configuration and supply an explicit system prompt. The
same settings cover instruction files and skills in added directories.

Start in scratch under `design@agents@worker-request` and add the
checkout, and a target outside it, with `--add-dir`. Offer and allow
`Read,Glob,Grep,Bash,Edit,Write,WebSearch,WebFetch` under
`--permission-mode dontAsk`. Requests requiring further permission
are denied instead of prompting. A worker following a dependency
may discover it needs a manual even if the original task was local.
Searching for the page and reading it require different tools. See
`grounding@harnesses@worker-web-access` for a trial of both and
the limits of a preview. The assignment still bounds what the worker
may send outside the project. File edits stay within the
working directories. Shell commands receive the assigned Cargo target.
The shell is not confined, so the consumer provides host
isolation. A restriction that blocks ordinary investigation is reported
through the launch diagnostic or a worker gap and reopens this decision,
never a silent switch to fewer tools or wider permissions.

The flag names are those of Claude Code 2.1.347's help. The opt-in live
test reads a checkout file and writes a copy there while instruction
markers sit in scratch, the checkout and their parent. This assumes a
trusted installation and host policy.

Put shared responsibilities before revision and scope. Report cache reads
and writes only when observed. Keep the provider session available for
recovery. Reusing the main conversation would compromise independence.

**Relies on:**

- `design@harnesses@adapter-boundary`
- `design@agents@worker-request`

### Preserve uncertain execution `##process-evidence`

Emit the process id and requested session id together at launch. Include
them even in the first sink error so a caller can locate surviving evidence.
Confirm the session at a matching init. Require one correlated result.
Retain its original text even when the result declares a failure.
Keep process exit
separate per `design@agents@worker-response`. Ignore unneeded event
metadata. Reject a broken stream, and after the result any row but a
late notice, as `path@claude@src/wire.rs` defines and argues. Inspect the session
after failure instead of copying raw diagnostics into the project record.

Pass the configured command and requested session id to the shared
supervisor of `design@agents@cli-supervision`. Keep the Claude session check in the adapter's decoder.

**Relies on:**

- `design@agents@worker-response`
- `design@agents@cli-supervision`
