---
kind: todo
---
# Does the audit brief give repair workers enough of the admission standard?

## Summary

Compare the inline audit standard with the admission criteria in `design@methodology@instruction-admission` before closing.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

The admission standard, skill “knowledge-architect-agent-configuration / admission-standard”, is
delivered as fragments to every actor that applies it, per decision “admission-rules-home”.
The saved workflow of the agentic-workflow axis dispatches its cluster, merge and repair agents as
general-purpose agents, whose prompts send them to the standard's section for how a repair is
shaped. They read it only if they open the skill's file.

## Details

### What

In file “content/workflows/agentic-workflow-audit.js”, the cluster, merge and repair
agents carry no `agentType` (lines 188, 201, 216 and 264 at the commit that opened this entry), and
their prompts' `KINDS` (lines 90-93) names "the section admission-standard of the skill
knowledge-architect-agent-configuration" for how a repair is shaped. A prompt of a saved workflow
is a JavaScript string, where a fragment's placeholder line cannot stand, so the fragments do not
reach them.

### Why it matters

decision “context-cost-of-agent-text” counts the pointer as a cost: each agent spends the
lookup, and may shape a repair from memory instead. A repair shaped against another reading of the
standard than the auditors' and the session's is an addition that another actor would refuse or
reshape, which decision “admission-rules-home” holds the standard in one section to
prevent.

### What would close it

The repair step dispatched as an agent type that hosts file “fragments/admission-repair-shape.md”,
the rule on a text's size cost being the primer's, which reaches every agent, an existing one such as the workflow auditor
under a brief of its own, or a new one, argued against decision “root-cause-repair”,
which keeps those agents general-purpose; or a recorded ruling that the pointer stays, with its
reason.
