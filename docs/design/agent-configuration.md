# knowledge-architect design: This repository's agent configuration

## Every finding on the workflow that this repository's own use of it produces stays in this repository, never on GitHub `subject:workflow-findings-stay-here`

Here the upstream is this repository. Handle incidental defects here and
repair shared instructions at their source. A finding already fixed or
recorded needs no second copy. Sending a report back to ourselves would
duplicate evidence and divide the backlog.

- `relies-on` `design@knowledge@the-record-lives-in-the-repository`

## Preserve selected reports and investigate by subject `subject:committed-findings-analysis`

A frozen report captures what someone observed under a particular
version of the workflow. Preserve selected reports with provenance.
Keep interpretations separate so later investigation can challenge
them. Exclude only the frozen directory from citation checking once
it exists. The references there describe an earlier project.

Investigate reports together when a question warrants it. See
`design@knowledge@interpreting-reports` for how to use them. A private
collection stays private unless its owner elects to share material.

## Support Claude Code and Codex through the same project operations `subject:supported-clients`

The supported main sessions are Claude Code and Codex. Maintain each alone
and together under `goal@supported-agent-harnesses`. Only the owner initiates
work to support another harness. A client that can run the CLI can try the
operations without creating a support commitment.

A main session must receive project instructions, run the pinned command,
read project files, obtain independent workers and bring judgements back
to the owner. The shared entry supplies discovery and guidance.
Independently installed native skills, nested agent dispatch, remote
control and host-specific orchestration are unnecessary.
Keep CLI and MCP as equal routes. A shell alone reaches all operations,
and direct calls let a session continue when an MCP client cannot start
a server or obtain permission. MCP avoids shell pipelines and can convey
typed arguments. Neither route prevents truncation.

The usual route to a reviewer or an investigator is an agent the harness
launches itself, from the definitions of `design@methodology@agent-definitions`.
Our own operations still serve a session that needs a worker from another
harness. `plan@plans@native-delegation` explains why they will leave. The
usual route has been tried on Claude Code, under
`grounding@methodology@native-delivery-trial`, and not yet on Codex. Supporting a
harness includes a reviewer that starts without the conversation that
produced the work, with its complete role. Codex needs an explicit
argument for the first, and a trusted project for the second.

An agent must also be able to write to its scratch directory and its
checkout. The project provides that environment, and setup teaches what
it takes. We cannot control a harness's sandbox, and covering every
configuration in the methods would bury the work they teach.

Keep the ordinary interactive client. Requiring a replacement host would
couple use of the project's knowledge to another UI, sign-in path and
remote access story. Use the provider's own local session and credentials.
Distinguish support for an interactive main client, transcript access
and worker execution. A supported main session can use another backend
for independent workers. Main support alone promises no reliable journal
association. Verify such a capability before offering it. Continuing a
finished agent worked in a probe of each harness. Never infer authority to
use a provider or to spend quota from the presence of its transcript. Follow
`design@harnesses@worker-selection` and `design@harnesses@adapter-boundary`.

- `relies-on` `grounding@methodology@native-agent-definitions`
  The usual route depends on what each harness passes to an agent.
- `relies-on` `design@harnesses@worker-selection`
- `relies-on` `design@harnesses@adapter-boundary`
