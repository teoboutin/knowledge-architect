---
kind: observation
---
# An agent can return while its own agents or commands still run

An agent that starts agents or commands in the background can end its turn
before they finish. Its caller then holds a report that is not final, and
may remove a checkout someone still uses. Every case below concerns agents
launched by Claude Code. The harness's maintainers have two open reports.

## What happened

| When | What was still running | What it cost |
| --- | --- | --- |
| 16 November 2026 | Auditors started by an implementer, a harvest agent and a repairer. Four hand-backs, although told to wait. They said that the harness made them. | Each had to be resumed by a message. |
| 22 November 2026 | Two auditors of an implementer who had finished three of five steps, and said so | The main session found no result files, took the auditors for stopped and removed both checkouts. |
| 26 November 2026 | Six polling loops of a reviewer, waiting for a log line that never came | They ran for over an hour until the owner noticed. |
| 27 November 2026 | A repairer's test run, with 18 uncommitted files | Nobody resumed it for an hour and three quarters, until the owner asked. |
| 4 December 2026 | Nine helpers of a measurement agent | The main session did not see them and repeated the work, about 2.1 million tokens. |

A child's result then reaches the main session and not the agent that
launched it. The upstream reports anthropics/claude-code#108513 and #103605
reproduce this. Both were open on 23 December 2026. The documentation now
says that an agent of an interactive session waits for its background
agents, which the reports contradict.

## What we tried

- **Telling agents to wait for their children** did not work.
- **Telling them to leave no loop behind** helped less than hoped. Two later
  agents still did.
- **Launching children in the foreground** blocks the agent that launches
  them. We decided against asking for it.
- **Our roles** now ask an agent to launch others only if its assignment asks
  for it, and to stop its commands before replying. In the trials of
  `grounding@harnesses@role-definitions-arrived-whole-in-trials` none launched an agent. An agent
  without one of our roles gets neither instruction.

## What would settle it

A fix upstream closes this. Until then a caller has to check what still runs,
as the review method describes. A hand-back with uncommitted work is work to
resume. If this recurs with our roles, look at what the instruction missed.
