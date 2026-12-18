---
kind: observation
---
# Can an agent hand back a worktree while its descendants still use it?

## Summary

Distinguish handoffs by ordinary agents from supervised managed workers. Account for live descendants and background effects.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

A dispatched agent that dispatches agents of its own in the background, or starts a shell command
in the background, can end its turn, and so hand back to its dispatcher, while those agents or
that command still run. Two retrospectives of this repository report five such hand-backs of
agents; after one of them the main session took two running auditors for stopped and removed their
worktrees. Three later sessions report the same of agents and of commands, with the costs listed
under "What". Where a background child's result goes once its dispatcher has
handed back is reproduced in the harness's own issue tracker: to the main session. It reads as a
defect of the harness rather than of the workflow's text, and dispatching such children in the
foreground is ruled out.

## Details

### What

- The record-search workflow's retrospective, 2026-11-16, W4: an implementer, the harvest agent and
  a repairer each dispatched auditors in the background, under briefs that said to wait for every
  agent dispatched before reporting, and each handed back before its auditors returned, saying the
  harness "made me hand back": four early hand-backs, each resumed by a message from the main
  session.
- The owner-rulings retrospective, 2026-11-22, W6: an implementer handed back after three of five
  steps, reporting two auditors "still running"; the main session found no result files, took them
  for stopped and removed both worktrees; both were still running, one finished in the main
  checkout, and their reports reached the main session directly.
- The scoped record search's workflow file, 2026-12-04, its answer on agents that returned
  unfinished: a measurement agent handed back "with its own nine helper agents still running"; the
  session, not seeing them, launched a workflow that classified the same searches again, about 2.1
  million subagent tokens, which then served as the second reading.
- W1 of the workflow file of thaum's slice on announced costs, 2026-11-26, checker 0.10.0: an
  installed adversarial reviewer returned its final report while six shell loops it started in the
  background, `until grep -q DONE <log>; do sleep N; done; …`, waited on a log line that never came;
  they ran for more than an hour, and the owner found them, not the session. The harness reported
  the agent as "waiting on its own background work", which the session read as its ordinary state.
  The session then added "leave no background loop running when you return" to every later brief,
  and two later agents still stopped with background work running, live both times, as a listing of
  the processes showed. The file proposes: "an agent stops every background command it started
  before it returns, or names it in its report with what it waits for".
- W5 of the workflow file of thaum's session on cost parts, 2026-11-27, checker 0.10.0: a repair
  agent handed back with six commits pushed and two drafted but uncommitted while its full test run
  went on; the session left its 18 uncommitted files alone, the run finished cleanly, the agent did
  not resume, and the owner asked about an hour and three quarters later whether it still ran,
  after which the session resumed it by message. Three other agents reported as waiting did resume,
  and several agents tried `sleep N; cat <output>`, which the harness blocked. The file proposes
  that an agent does not hand back while a command it needs runs, and waits in the foreground or
  with the harness's wait tool, and that a dispatcher treats a hand-back with uncommitted work as a
  new piece to resume.
- What the three files do not hold: the owner's word on what each session would have lacked
  without an instruction, which decision “behaviour-additions-need-real-use” asks before
  one is added; the intake of 79 files put that question to the owner, and the owner named no act a
  session would have lacked, so no instruction is added. A foreground wait for a
  shell command meets the trade of the foreground dispatch ruled out below, a dispatcher blocked
  until the command returns.
- What the files report of the mechanism: a child dispatched in the background keeps running after
  its dispatcher's turn ends, and its result reaches the main session, not the dispatcher.
- The harness's issue tracker holds the mechanism, reproduced: anthropics/claude-code#108513, a
  background subagent whose own background subagent waits on background work is told by the
  harness's `[handback-send-enforce]` prompt to hand back, and the child's report then reaches the
  main session; and anthropics/claude-code#103605, a hand-back accepted while the subagent's own
  background children still run, whose comments name the trigger, the child's interim notice. The
  two occurrences above were added to the first as a comment on the owner's word at the intake of
  twenty files, with the removed worktrees as the cost the report did not hold.
- primer “dispatching-work” already has an agent report "what it acted on and what it did not, with
  why", and the implementer of 2026-11-22 reported its two auditors as still running; the loss there
  was the main session's reading of that report.
- Ruled out at the intake of twenty files: an instruction that an agent dispatches in the
  foreground the agents whose results it needs. A foreground call blocks the dispatcher until the
  child returns, so the dispatcher cannot run a side investigation, or go on working, meanwhile;
  the instruction seemed to bring more problems than it solves. Several foreground calls sent in
  one message do run at once, as the Agent tool's own description states (not measured), so it does
  not prevent a parallel batch. An instruction aimed at dispatched agents alone also meets that an
  agent has no explicit signal of whether it was itself dispatched: it usually starts from a brief
  another agent wrote, and nothing more is known to tell it. The analysis of the record-search
  workflow's file, section child-agents-outlive-parent-hand-back, under
  `path@knowledge-architect@docs/retrospective-reports/`, held that rival.

- Managed workers launched by orchestration answer this for their own launches: a worker that
  cannot finish replies unfinished, the supervisor reports group members surviving its exit, and
  either keeps the lease, per `design@orchestration@worker-invocation`. Neither reaches an agent
  the harness dispatches, nor a descendant that left the process group.

### Why it matters

A hand-back with children still running gives the main session a report that is not final, and a
session that then removes their worktrees, or dispatches the same work again, loses or repeats it;
an instruction about how an agent behaves is added only on evidence from real use, per
decision “behaviour-additions-need-real-use”, and the owner reported that, as far as
the owner knows, no session misbehaved on it.
The owner's report predates the three later instances under "What", whose costs the owner met: the
loops the owner found, and the agent the owner asked about.

### What would close it

The harness's fix of anthropics/claude-code#108513, which this entry then closes with; or an
instruction that real use shows a session lacked meanwhile, admitted under that head.
