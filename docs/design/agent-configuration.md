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
and together under `goal@supported-agent-harnesses`. Together means that
sessions of different harnesses can work on one project. It promises no way
for one to launch workers of the other. Only the owner initiates
work to support another harness. A client that can run the CLI can try the
operations without creating a support commitment.

A main session must receive project instructions, run the pinned command,
read project files, obtain independent workers and bring judgements back
to the owner. The shared entry supplies discovery and guidance.
Installed skills, nested agents and remote control are unnecessary. A shell
alone reaches every command of ours. We once offered some through MCP too.
See `issue@query@record-queries-through-mcp` for whether to do so again.

The usual route to a reviewer or an investigator is an agent the harness
launches itself, from the definitions of `design@methodology@agent-definitions`.
It has been tried on both, under
`grounding@harnesses@native-delivery-trial`. We once launched and supervised
workers ourselves, from either harness, and stopped because the maintenance
exceeded our means. A session that wants a worker from the other harness can
use its command line. See `grounding-area@harnesses@headless-runs`. Supporting a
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
Distinguish support for an interactive main client from access to its
transcripts. Continuing a finished agent worked on each harness. Never infer
authority to use a provider or to spend quota from the presence of its
transcript. The vendor sets conditions for running its client from a script.
They are linked in `grounding@harnesses@headless-invocation`.

- `relies-on` `grounding@harnesses@native-agent-definitions`
  The usual route depends on what each harness passes to an agent.
- `relies-on` `design@harnesses@evidence-about-a-harness`
