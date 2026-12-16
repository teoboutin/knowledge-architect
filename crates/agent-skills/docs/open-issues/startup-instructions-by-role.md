---
kind: design
---
# Which parts of the primer does a dispatched agent need at startup?

## Summary

The owner reports that Claude Code subagents can load the project instructions and
primer again. Reviewers and searchers rarely change the project. Which rules must reach
each role before it acts, and which can wait until the activity that needs them?

## Details

### What

The suspected mechanism is that “every session” in `design@agent-skills@primer-limit`
combines a main session choosing work with workers given a narrow brief. A record searcher
can pay for commit procedure on every dispatch. A reviewer writing a scratch report still
needs its evidence, privacy and scratch boundaries.

### Why it matters

The cost grows with dispatch count. Suppressing inherited text indiscriminately can also
lose user and machine instructions. The rule must still reach a worker before its first
relevant action, including a change of role.

### What would close it

Trace each role's dependencies through project instructions, primer, skills and brief.
Probe what the harness actually loads for each dispatch mode. Decide whether to retain
the common startup path or separate it, record the reasons and implement any change.
Keep a working route for harnesses without selective loading.

### Re-entry point

The next design of subagent startup or the dedicated instruction economy pass, before
removing a startup rule on the assumption that a role does not need it.

## Supplement

Try this division against actual assignments. All readers need the authority of goals,
decisions and owner statements. Substantive work needs verification and record interpretation.
Sessions choosing work need skill selection. Writers need knowledge placement and citation
rules before durable edits. Worktrees, commit order and staged checks could move to a
separate change procedure read before project edits. Review and development conventions
could arrive with their respective activities.

The session identified Claude’s `omitClaudeMd: true` as a candidate during the harness
discussion. Check which user, project and local instructions it suppresses on the version
being evaluated. Compare a role definition with a dispatch brief for supplying the needed
subset. Verify the actual text available without relying on a fork of the author’s context.
