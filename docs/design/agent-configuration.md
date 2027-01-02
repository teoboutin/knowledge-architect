# The harnesses we support, and what happens to findings about our workflow

## Which harnesses do we support, and what does that promise? `subject:only-claude-code-and-codex-are-supported`

Claude Code and Codex, each alone or both in one project. The owner said "for now claude and codex only are fine" in
December 2026. Sessions of different harnesses can work on one project. We promise no way for one to launch agents of the other.

### Every method works with what each harness has

The owner calls support "a methodological floor". What our methods ask, an agent must be able to do with the tools of its own harness.
Where one harness has something better, a method can use it. Holding every harness to what the weakest can do "would be absurd".

A main session needs these.

| Need | Note |
| --- | --- |
| Receive AGENTS.md and read the project's files | Setup explains what can hide or cut it |
| Run the pinned command | A shell reaches every command of ours. We once offered some through MCP too, and `issue@query@record-queries-through-mcp` asks whether to do so again. |
| Launch an independent reader with its complete role, and without the conversation that produced the work | The owner calls a review from a copy of the conversation "mostly useless", and this "very important". For investigations they find it less important. |
| Bring questions and results back to the owner | |

Both harnesses launch such readers themselves, from the definitions of `design@methodology@agent-definitions`. We tried it on each, in
`grounding@harnesses@role-definitions-arrived-whole-in-trials`. Codex needs an explicit argument to leave the conversation out, and a project it trusts.

### Only the owner adds a harness

`goal@supported-agent-harnesses` names none, so that it need not change with the list. Adding one "would only happen if I start
a session myself asking to add it", in the owner's words. Another client that can run the commands may work. That is no promise.

Each harness costs work for as long as we support it. The owner says that our reader of Claude's transcripts "has been quite the burden, as anthropic
adds new kinds of metadata to it close to weekly, often more".

### We launch no workers ourselves

Until December 2026 we had programs that launched and supervised agents of either harness. The owner ended that as
"an excessive commitment compared to the means I have to maintain this project", and they believe that existing tools do it better. A session that
wants a worker from the other harness can use its command line, as `grounding-area@harnesses@headless-runs` describes. That
a transcript or a login is present gives no permission to use a provider or to spend its quota.

### We do not replace the harness

On 16 December 2026 the owner proposed a harness of our own, built on Pi, so that our workflow would no longer depend on the
quirks of others. What worried them then was the vendor's rule on how a subscription may be used, since they plan to use
Claude models through theirs. Such a harness would have been one more to support beside the others. So people keep their usual
client, with its own login.

### The project provides the environment

An agent must be able to write to its scratch directory and its checkout. The owner sees the sandbox as "not something
we can control". We expect the project to provide an environment that works, and setup teaches what it takes. Covering every
configuration in the methods would bury what they teach.

- `relies-on` `grounding@harnesses@native-agent-definitions`
  The usual route depends on what each harness passes to an agent.
- `relies-on` `design@harnesses@evidence-about-a-harness`

## What happens to a finding about our own workflow? `subject:workflow-findings-stay-here`

Elsewhere, someone who finds a defect in our methods reports it to this project. Here we are that project.

### Repair it here or open an issue here

Repair shared instructions at their source. A finding that is already repaired or recorded needs no second copy, and sending ourselves a
report would split the list of what is open. A session report may still mention it, since it tells how the work went and tracks nothing. The owner's other projects are on the same machine, so their reports arrive as local files too.

### Reports are kept as received

The owner proposed "to store them frozen when received, then handle a bit more freely, over time". Reports are short now and nobody owes them an answer. `design@methodology@session-reports` tells
what went wrong with the earlier ones.

So keep a selected report unchanged and write what you conclude from it elsewhere. Look at several together when a question
calls for it. `design@knowledge@interpreting-reports` says how to use them and `path@agent-config@intake.md` how to select them. A private
collection stays private unless its owner shares it. docs/retrospective-reports/ holds none today, and earlier ones are in Git history.

- `relies-on` `design@knowledge@the-record-lives-in-the-repository`
