# knowledge-architect design: This repository's agent configuration

## 6. This repository's agent configuration `group:6-this-repository-s-agent-configuration`

### Every finding on the workflow that this repository's own use of it produces stays in this repository, never on GitHub `##workflow-findings-stay-here`

Here the upstream is this repository. Handle incidental defects here and
repair shared instructions at their source. A finding already fixed or
recorded needs no second copy. Sending a report back to ourselves would
duplicate evidence and divide the backlog.

**Relies on:**

- `design@knowledge-architect@the-record-lives-in-the-repository`

### Preserve selected reports and investigate by subject `##committed-findings-analysis`

A frozen report captures what someone observed under a particular
version of the workflow. Preserve selected reports with provenance.
Keep interpretations separate so later investigation can challenge
them. Exclude only the frozen directory from citation checking once
it exists. The references there describe an earlier project.

A question about a method can span several projects and releases.
Writing one analysis per incoming file forced a decision on every
observation, often before we knew which question mattered. Start
with the question and use whatever reports help answer it. A private
collection stays private unless its owner elects to share material.

### Distinguish caught mistakes from escaped defects `##received-caught-slips-tallied`

A caught mistake can show a safeguard working, an instruction failing
or both. Look at how the mistake arose and how someone caught it.
Compare counts when a decision depends on frequency and the underlying
opportunities are comparable. Recurrence across files alone tells us
little about exposure or whether changing delivery would help.
When comparing reports, check whether different descriptions refer
to the same instruction. Separate tallies can hide recurrence.

### Support Claude Code and Codex through the same project operations `##supported-clients`

The supported main sessions are Claude Code and Codex. Maintain each alone
and together under `goal@supported-agent-harnesses`. Only the owner initiates
work to support another harness. A client that can run the CLI can try the
operations without creating a support commitment.

A main session must receive project instructions, run the pinned command,
read project files, obtain independent workers and bring judgements back
to the owner. The shared entry and operations supply discovery, guidance,
execution and recovery. Independently installed native skills, nested agent
dispatch, remote control and host-specific orchestration are unnecessary.
Keep CLI and MCP as equal routes. A shell alone reaches all operations,
and direct calls let a session continue when an MCP client cannot start
a server or obtain permission. MCP avoids shell pipelines and can convey
typed arguments. Neither route prevents truncation.

Keep the ordinary interactive client. Requiring a replacement host would
couple use of the project's knowledge to another UI, sign-in path and
remote access story. Use the provider's own local session and credentials.
Distinguish support for an interactive main client, transcript access
and worker execution. A supported main session can use another backend
for independent workers. Main support alone promises neither native
worker continuation nor reliable journal association. Verify these
capabilities separately before offering them. Never infer authority to use a provider or to spend
quota from the presence of its transcript. Follow
`design@harnesses@worker-selection` and `design@harnesses@adapter-boundary`.

**Relies on:**

- `design@harnesses@worker-selection`
- `design@harnesses@adapter-boundary`
