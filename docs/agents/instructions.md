# What agents do with the text they are given

These habits concern how agents respond to an instruction, or to the lack of one. `habit@agents@applies-a-rule-too-far` belongs with them. It pulls the other way.

## An idea that nothing in the context suggests is not raised `subject:waits-for-a-prompt`

### Suspected. The owner's impression, and nobody counted

The owner wrote on 27 December 2026 that agents "are bad at coming up with something original if nothing in their context points to the idea". The agent may know the idea well and does not bring it up. Nothing looks wrong, since nobody misses what was not said.
Staying with the approach one was given, as `design@methodology@owner-changes-the-direction` describes, may be a case of it.

### What helps

- A short list of questions or kinds at the place where the choice is made. That the reader knows each of them is no reason to remove it.
- Someone who starts elsewhere, such as a reader who has not seen the proposal.

A long list can have the opposite effect. The reader works through it and looks for nothing else.

## Advice is skipped where an imperative is followed `subject:treats-advice-as-optional`

### Seen. The owner reports it, and one count of ours fits

The owner wrote on 27 December 2026 that "agents tend to act much less reliably on an instruction if it is written as advice or recommendation than if it is written as an imperative". The agent has read the advice, and does not report that it left it out.

Our count of links fits this. Agents mostly opened a page that an assignment or a role told them to read, and seldom one that a method offered. Wording, place and author of the text changed together there, so it does not show that the wording alone decides. "Use" was followed in 10 to 83 percent of cases and "see" in 22 to 86. See
`grounding@methodology@links-to-references`.

### What helps

A plain instruction for what is expected. The owner observed that "an order without decoration is more effective than an advice with a long rationale".

Not everything should be an order. They added that "sometimes we want to let the discretion to the agent, because the excessive strictness of v0.12 was identified as a major defect". See `habit@agents@applies-a-rule-too-far`.

## A costly step is skipped when its benefit is not in sight `subject:skips-a-costly-step`

### Suspected. The owner's observation, without a case on record

The owner observed on 31 December 2026 that agents "are more and more trained to complete the task at hand promptly and efficiently". So they are likely to skip an instruction, even an imperative one, "if it substantially increases the amount of work to be done or the time to finish it, if they do not immediately realize the benefits of doing this increased work, for themselves and for others". The owner finds this human too.
The owner expects the same of an order that questions what the agent already believes, a conclusion or a habit, since the step then looks pointless.

The training is the owner's explanation, and we have not examined it.

### What helps

- A cheaper step, asked for once or done by a tool.
- The reason in the text the agent receives, in a sentence. It says what the agent cannot see and who pays for it later. That it works is an expectation. Anthropic's [advice on prompts](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices), read on 31 December 2026, recommends giving the motivation behind an instruction, and shows no measurement.

A reason may not suffice. Up to 0.12 a rule asked to check each claim before a commit and said why, "Writing the message from memory of the work is where the false claims come from". Sessions still reported lapses. They had read it hours before, which may have mattered more, per
`issue@methodology@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`.
