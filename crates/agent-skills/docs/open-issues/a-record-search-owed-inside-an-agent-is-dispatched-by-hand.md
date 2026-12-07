---
kind: design
---
# A record search owed inside a dispatched agent is dispatched by hand, step by step

## Summary

A dispatched agent holds no `Workflow` tool, so an agent that owes a record search, such as one
carrying a spec's design audit, runs the saved workflow's steps by hand, as the searcher's
description tells it. In one session this was 32 searchers dispatched by the agent itself. The
session that dispatched the agent could have run the workflow, where it holds the tool and its
opt-in. Whether a session should keep the
search, or the agent hand it back, is not decided.

## Details

### What

- The line, in the description of `agent@knowledge-architect-record-searcher`: "A session that
  cannot run the workflow, inside an agent, which holds no `Workflow` tool, where the permission mode
  refuses the run, or without an opt-in for that tool, ... dispatches its steps by hand", per
  `design@agent-skills@fallback-dispatch-line`, which measured once that a general-purpose subagent
  holds no `Workflow` tool.
- The instance: this repository's session on the dev profile and CI, 2026-12-02, W4 of its workflow
  file. The implementing agent of the spec on CI for ready pull requests carried the spec's design
  audit, point 2 of `skill@knowledge-architect-plan-execution@working-a-slice`, and dispatched the search's
  32 searchers by hand. The search ran, and the work went on to its implementation; the cost was
  the agent's steps and context. Not measured: its tokens or time against a run of the workflow by the session.
- The file's proposal: the searcher's description says that a dispatched agent returns to the
  session for the search instead of dispatching it by hand; one instruction added, one removed.
- The rivals:
  - the file's return to the session. The agent's piece then comes back unfinished, a new piece the
    session judges, per `primer@dispatching-work`;
  - a session that briefs an agent with a step owing a record search runs the search before the
    dispatch and hands the agent its verdicts, as a retrospective intake does with its agents. A rule
    on who carries the step fixes a dispatch, which
    `design@agent-skills@dispatch-fixed-only-on-a-step-property` admits only on a property of the
    step that holds whatever the task's size;
  - no change: the hand dispatch gives the same search at a cost in the agent's steps.
- `design@agent-skills@fallback-dispatch-line` weighs a line that would restate the steps, not a
  return to the session, so a reversal of its member for a session inside an agent stands on an
  argument its record does not hold.

Suspected mechanism, in one sentence: a session dispatches a whole step to an agent without seeing
that the step owes a saved workflow only a session can run.

Re-entry point: a design discussion under `skill@knowledge-architect-design` on the dispatch of a
record search, opened on the owner's word, or when a second retrospective file reports a search
dispatched by hand inside an agent, with its cost measured.

### Why it matters

A search dispatched by hand inside an agent spends that agent's context on dozens of dispatches the
saved workflow carries in one run, and moves the check of the reports into the agent, against
`design@agent-skills@search-runs-a-saved-workflow`, where the workflow carries the steps. It bears on
`goal@tasks-a-tool-does-better-are-the-tool-s`.

### What would close it

That discussion weighs the instances, with the cost of a hand dispatch inside an agent measured
against a run of the workflow by the session, and keeps
`design@agent-skills@fallback-dispatch-line` as it stands, with the measurement in its argument, or
changes the member for a session inside an agent, or moves the instruction to the text that briefs
an agent with such a step.
