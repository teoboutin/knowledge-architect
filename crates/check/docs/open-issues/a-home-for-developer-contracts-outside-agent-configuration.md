---
kind: deferred
---
# Developer contracts sit in scoped CLAUDE.md files, which reach agents unreliably and are not required without a harness

## Summary

A component's contracts and traps that only a developer needs are routed to its CLAUDE.md. A
project that declares no agent harness owes no CLAUDE.md, so that content has no required home. The
owner also reported having found, by an investigation, that scoped CLAUDE.md and AGENTS.md files are
delivered to agents unreliably, and intending a home for component contracts unrelated to the agent
configuration.

## Details

### What

A home for that content that does not depend on any agent harness, with CLAUDE.md dedicated to
agent instructions, the long-term answer the owner reported; the shape is open.

The owner then widened it, in the design discussion on modelling skills and agents as entities of
the checker. The owner reported having found, after an investigation, that the delivery of scoped
CLAUDE.md and AGENTS.md files is very unreliable. The owner reported the intent to remove every
recommendation of them and to change the contract home, in a design session of its own, out of
scope today, that receives the investigation's report, defines a home for component contracts
unrelated to the agent configuration, and edits the installed agent-configuration skill.

So the work is no longer only for a project without agents. It concerns every project:

- the knowledge table's row for "a contract or a trap that only a developer needs" moves to a home
  unrelated to the agent configuration.
- the workflow stops recommending scoped CLAUDE.md and AGENTS.md files.
- the installed `skill@knowledge-architect-agent-configuration` skill is edited to match. Its
  section `skill@knowledge-architect-agent-configuration@where-text-goes` chooses between the root
  CLAUDE.md, a skill, a scoped file and an agent.

The investigation's report is the owner's. It is not in this repository. The root CLAUDE.md stays.

The agentic-workflow axis of the project audit leaves the scoped CLAUDE.md files out of its corpus,
as developer documentation rather than instructions, per `design@agent-skills@workflow-axis-corpus`.
One of them points to workflow directives: `path@agent-skills@CLAUDE.md`, under "Editing an
installed skill or agent", sends an edit of the installed text through the agent-configuration
skill, read whole, and no audit reads it. The new home decides where it goes.

### Why it matters

It strains `design@check@agents-table`, which drops CLAUDE.md from the required documents under
`harness = []`, and with it the one place a developer's contracts are required to sit. The checker
is built for agentic work, and a project without agents is no target project, per
`goal@serves-one-kind-of-project`; a project that uses the checker without the
workflow, at its own risk, declares that empty list all the same, per `design@check@agents-table`. And the content is
not agent-specific: a developer needs it whether an agent reads it or not. Where an agent does read
it, the owner reported that the scoped file's delivery is unreliable, so a contract stated
there may not reach the agent working on the code, against
`goal@agents-work-without-drift`.

### Trigger

The owner opens the design session they announced, with the investigation's report, or the configuration for several agent providers is designed: that work
already decides which file holds what, per `issue@check@configuration-for-several-agent-providers`.

### Leads

- What a scoped `CLAUDE.md` holds: the owner proposed, in the design discussion of
  `design@agent-skills@project-text-restates-no-installed-instruction`, that it hold pointers to
  information about the project, for the most part, and the instructions that apply only in the
  Component it governs, if any. Only the two prohibitions of that head were written; the owner asked
  that the rest be examined again here.
- The owner reported, in the same discussion, a suspicion that the harness now delivers scoped
  `CLAUDE.md` files better than the investigation found: they appear to load automatically more
  often. Not established; the session that takes this issue up measures it before relying on the
  investigation's finding.
