# Agent skills design: Dispatching work

## What the workflow assumes of the main session

### The workflow is written for a frontier-tier model carrying the main session `##main-session-model`

The owner expects a frontier-tier model to follow complex instructions through long tasks
with few lapses and to miss a simple instruction, such as reading a named file before an
edit, very rarely. This is an assumption about the intended reader. It gives no measured
rate of success. A simple instruction can therefore carry a step without a reminder at
each place that leads to it. Where real use shows that the step is missed, the assumption
alone cannot answer why.

A session can give a smaller model a part of the work it can carry. The main session
remains responsible for checking what it uses. How a conclusion gets checked is
`design@agent-skills@at-least-one-independent-verification`. The requirement on the model
that discusses design with the owner is `design@agent-skills@frontier-tier-only`.

### The workflow assumes routine tool calls can proceed without the owner approving each one `##routine-tool-permissions`

The owner expects a project to entrust routine work to its agents or arrange permissions
so that it can proceed without constant intervention. A session that needs a person at
each edit or test run makes that person stay through the task, even where nothing calls
for their judgement. That defeats the reduction in supervision that
`goal@agents-work-without-drift` seeks.

The assumption leaves the means to the project. A harness can ask before particular
operations. Permission to run a command settles none of the decisions reserved to the
owner by `goal@the-owner-decides`, including whether to take an irreversible action.

## Dispatching work

### A session carries its own work, and dispatches an agent where a step fixes the dispatch or where it judges that a piece runs better apart `##session-carries-its-own-work`

`primer@dispatching-work` states it: a session carries its own work; it dispatches an agent where a
step of a skill or an agent fixes a dispatch, as that text says, and where it judges that a piece
runs better apart, such as a piece whose result it needs and not the reading behind it, a survey or
an investigation, alone or beside independent pieces of the same kind run in parallel. Work that
needs the design, such as implementing it, needs the design in the context of whoever carries it.
A piece of implementation runs better apart only where a plan document carries the design whole for
it, which the section leaves to the session's judgement without naming it. Point 3 of
`skill@knowledge-architect-plan-execution@working-a-slice` points to the section, where implementation
starts. A dispatch fixed at a step is admitted by
`design@agent-skills@dispatch-fixed-only-on-a-step-property`, and the section does not judge it.

The standing argument:

- **The work carried by the session over the work divided between it and its agents**,
  `rejected@agent-skills@work-divided-by-judgement`. The goal that division served, that the main
  session hand the work to agents so that its context stays for the design, was abandoned on the
  owner's word, with no goal in its place. The owner reported that unexpected and unintended
  behaviours were seen under that division, reported judging that it creates more issues than it
  helps, and reported that compaction now triggers on shorter sessions with no loss of quality in
  most cases. The owner reported that a slice carried by its session, with only the fixed
  dispatches, went faster than most branches under the division, and reported judging that a good
  part of the time and tokens lost under it went three ways: a brief likely close to the work it
  hands on; a dispatched agent grounding again on each subject it touches, to meet the primer's
  rules on checking claims; and the verification a conclusion that comes back owes, which work the
  session carries itself does not. Work that needs the design needs it in the context of whoever
  carries it, and a brief carries it only in part; a piece whose result alone the session needs, as
  a survey's or an investigation's, needs none of it, so dispatch fits that piece, and a conclusion
  that comes back, still verified once, comes less often. The cost accepted: a session that carries
  its work grows its context, every later turn costs more, and a long session compacts more often;
  the readings that price it are in the `rejected` entry. The work carried over guidance on how an
  orchestrator briefs its agents: the owner ranked the cost and difficulty of that guidance above
  longer sessions that compact more often, which no goal ranks, while subagents stay available for a
  task and for parallel work.
- **The harness's default agrees.** Claude Code's Agent tool description, read in the tool list of
  a session running 2.1.321 and found again in the 2.1.322 binary, says "Do the work yourself when
  it is a handful of tool calls … When in doubt, don't spawn.", beside "Reach for this when you
  have independent work to run in parallel, when the user asks for a side quest that shouldn't
  block your main thread, or when answering would mean reading across several files";
  `claude --version` names the version a session runs.
- **A judgement, not a threshold of size or kind**, decides the piece that runs apart. Size varies
  without bound, and a threshold is a rule per interaction, which
  `design@agent-skills@capabilities-not-structure` argues against.
- **The primer is its home**, since a session meets the question in every activity and no skill
  loads at that moment, per `design@agent-skills@primer-limit`. The rival, the rule stated in each
  activity's skill, restates it in each and reaches only the sessions that load it. The primer can
  dilute in a long session, per `rejected@agent-skills@head-rules-whole-in-primer`; implementation
  starts at a known point, which points to the section, a pointer and no copy: the rule is an
  instruction, which `design@agent-skills@restatement-size-test` lets reach each text loaded at its
  act, and a delivery moves only where a lapse recurs at one point of delivery, per
  `skill@knowledge-architect-agent-configuration@admission-standard`, of which no instance is
  recorded at that point. Claude Code 2.1.321, measured once, gives a
  general-purpose subagent the `Agent` tool, and the primer reaches the nested agent it dispatches,
  so the section binds an agent that dispatches in turn. The probe that takes each again: one
  general-purpose agent asked to list its tools and to dispatch one nested agent that quotes a
  sentence of the primer from its initial context, with no file read.

**Relies on:**

- `design@agent-skills@dispatch-fixed-only-on-a-step-property`
- `design@agent-skills@capabilities-not-structure`
- `design@agent-skills@primer-limit`

### An instruction fixes a dispatch of an agent at a step only on a property of the step that holds whatever the task's size `##dispatch-fixed-only-on-a-step-property`

An instruction fixes a dispatch at a step only on a property of the step that holds whatever the
task's size. The admission standard,
`skill@knowledge-architect-agent-configuration@admission-standard`, states the rule, per
`design@agent-skills@admission-rules-home`, so it binds a project's own skills as it binds the
installed text, and the primer says only that a dispatch a skill or an agent fixes is made as that
text says. The rule's list of properties is open, each one a property of the step whatever the
task's size; the properties the installed text uses today are a point of view apart from the
session's (the reviews, the goal reviewer, the audits, whose agents judge the project by a standard
and are judged again by their verifiers); an output whose form a command checks (the record search,
through `klarch worklist --verify`; the transcript extraction at a plan's assembly, whose lines a
command, `klarch transcript show`, writes, which fixes their form); an occasion most work meets (a merge, a development
checkpoint); and a step of a saved workflow that runs a command, which its script cannot run (the
preflight of an audit axis's workflow, which runs the checker's commands). An output verified by a session other than its author is no such property: under
`design@agent-skills@at-least-one-independent-verification` every returned conclusion is, so it
would admit any dispatch, and a cross-check stage of the record search's workflow lost on it,
`rejected@agent-skills@verdicts-verified-in-the-workflow`. Any other "always dispatch X" is a size claim in disguise.

The rule on fixed dispatches tests a property of the step. Without the test, the fixed dispatches
are a list, which a later writer extends by analogy: each extension takes from the session a piece
it would otherwise carry, on a claim of size, a rule per interaction that
`design@agent-skills@capabilities-not-structure` argues against. Every fixed dispatch of the
installed text fits one of the properties above.

**Relies on:**

- `design@agent-skills@capabilities-not-structure`
- `design@agent-skills@at-least-one-independent-verification`

### A claim the work acts on gets at least one independent verification before it is acted on, by a session other than its author, against the evidence its report carries, and one is enough `##at-least-one-independent-verification`

An independent verification is the verification of a claim by a session other than the one that
wrote it: the dispatching session, or an agent it dispatches. It stands for the dispatching
session's own verification of that conclusion, which `primer@verify-before-relying` asks before
acting on it. A command that checks a report's form, such as `klarch worklist --verify`, is none. A
verifier's verdict on a claim is no new claim; the claims a verifier adds of its own, such as a
repairer's account of what it repaired and what it did not, are, and get their own. The primer
states it in `primer@dispatching-work`, per `design@agent-skills@verification-in-primer`.

**One is a minimum, not a ceiling.** It forbids no further verification a skill asks for, with its
reason: the audit's session verifies findings its verifiers already verified, and samples their
refutations, per `design@agent-skills@session-verifies-the-report`. So each instance below keeps its chain:

- the record search's verdicts, which the session acts on, per
  `design@agent-skills@session-acts-on-the-verdicts`, and which the design-conformance reviewer
  reads again, per `design@agent-skills@verdicts-reach-the-conformance-review`;
- an audit's drafts, verified inside the run by a verifier, per
  `design@agent-skills@verifier-in-the-run`, then by the session, per
  `design@agent-skills@session-verifies-the-report`, the agentic-workflow axis's findings read again by its
  re-check, per `design@agent-skills@workflow-axis-lenses`;
- an audit's repair proposals, read by a check step before the session verifies them, per
  `design@agent-skills@repair-proposals-audited`;
- a reviewer's findings, which the dispatcher verifies before relaying or acting on them, as the
  installed review skill says, and a plan review's findings, as the planning skill says.

Each claim gets its one independent verification, a verdict is no new claim, and the main session's
own claims are verified by the review before the merge, so no chain is left open.

The standing argument:

- **Self-verification lapses often.** The primer asks every session to verify its own claims
  before writing them. The owner reports that it is the kind of instruction whose lapse is common,
  which is why a session other than the claim's author verifies it. A measurement of how often
  another instruction lapsed in real sessions agrees: dispatchers saved condensed copies of reports,
  or none, in 7 of 12 sessions, per `design@agent-skills@reviewer-writes-its-report`.
- **One verification weighs the same whoever makes it.** No more trust is due to the main session
  than to a subagent, so one verification by a session other than the author is enough. A
  verification may therefore be dispatched, or made by the dispatching session.
- **It earns a head by test 2**: the same reason is respected at the sites listed above and in the
  primer section.
- **The boundary is a claim the work acts on.** A claim whose effect is that nothing is done, a
  refuted finding, may be sampled where a skill says so: a wrong confirmation lands an edit, where a
  wrong refutation loses a finding nothing applies, which the audit's next pass and
  `tripwire@agent-skills@verifier-refutes-a-true-finding` watch. This boundary over verifying every
  refutation, which no goal ranks: the session's ranking. The owner reported a doubt whether a
  finding judged real and not worth acting on deserves verification; such a finding is a decision,
  which `primer@decided-section` brings to the owner.

The retrospective watches this decision with its standing question on a returned conclusion that
proved wrong after its independent verification, or was verified again where no skill asked. The
rival wording, "a check is not checked again", made the rule a ceiling, and lost: it forbids the
chains of verification that skills build on purpose, such as the audit's verifiers followed by the
session's own verification, where a minimum of one independent verification ends an open-ended
chain and forbids none.
