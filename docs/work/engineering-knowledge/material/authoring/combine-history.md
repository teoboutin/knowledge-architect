# Review: "How will this method work alongside others?" against historical experience

Subject: the uncommitted working tree of branch `engineering-knowledge`.
Comparison point: HEAD `9e8384120`.
Changed files:

- `crates/methodology/src/handbook/bundle/author.md` and its generated copy `.knowledge-architect/handbook/methods/author.md`. The new section on combination and chaining, with the delivery table, is the subject of the review.
- `crates/knowledge/docs/design/methodological-knowledge.md`: the new subject `##methods-together`.
- `crates/methodology/docs/grounding/workflow-experience.md`: two new sections, "When another activity arises inside a task" and "Partial explanations and shared wording".

Perspective: fitness and knowledge integrity, with an independent historical check. I ran no gates, dispatched no agents and did no external research. I did not consult any parallel report.

## Coverage

What I read:

- The full diff. I compared the bundle source with its generated copy. They differ only in the expected `%%` lines, link forms, fragments and command substitution.
- The rest of `author.md`, so I could judge how the new section relates to the existing section "How will readers know when to use the guidance?".
- From `design.md`: the opening and "Decide what needs discussion". From `review.md`: the opening and "Reviewing instructions for agents". The repair lines in `plan.md` and `review.md`. Line 92 of `implement.md`.
- Related design subjects:
  - `instruction-delivery.md`: `guidance-selection`, `recognise-design-work`, `authoring-occasion` and `instruction-rationale`.
  - `investigation-and-review.md`: `independent-judgement`.
  - The open issue `handbook-principle-fragments`.
  - The section "What to preserve when circumstances change" in `docs/plans/engineering-knowledge/authoring.md`.

The historical sources I traced:

- At `v0.12.0`:
  - `.claude/open-issues/a-rust-edit-inside-another-task-is-made-without-the-development-skills.md`
  - `crates/agent-skills/docs/open-issues/a-write-into-a-design-home-is-made-without-the-decision-recording-skill.md`
  - `crates/agent-skills/docs/open-issues/a-pointer-that-applies-a-whole-standard-without-asking-to-read-it-whole-was-not-searched.md`
  - `crates/agent-skills/docs/open-issues/a-review-repair-that-changes-code-is-read-by-no-code-axis-again.md`
  - `crates/agent-skills/docs/open-issues/a-spec-worked-without-its-design-audit-missed-a-critical-gap.md`
  - `crates/agent-skills/docs/design/project-configuration.md`
- At `eee5176f`: `decision-record-reviewer.md` and `decision-recording/SKILL.md`, both under `crates/agent-skills/content/`.
- At `7843c69ee`: `docs/plans/specs/head-rules.md`, which has the I1–I9 table behind the inventory.
- At `16e6b79a6`: `docs/plans/specs/tripwire-standard.md`. I read the decisions `tripwire-standard-home` and `shared-text-fragment` and arguments 7 and 26–29.

What I did not cover:

- I read none of the retrospective files the issues cite. The instances are checked only as far as the issues report them.
- I did not read the transcripts.
- I did not search for an owner ruling after `16e6b79a6` that revises the fragment-versus-pointer choice. Finding 2 depends on that.
- I did not check that the new design subject passes the checker.

## Verification of the historical evidence

| Claim in `workflow-experience.md` | Source | Verdict |
| --- | --- | --- |
| Six edits within other tasks, four by main sessions and two by dispatched agents. None loaded the project development skill. | Summary of the Rust-edit issue at v0.12.0 | The counts match the issue's summary. The issue's own details weaken "within other tasks" for the third instance: "that this edit was made inside a task that looked like text work is an assumption, not established". See finding 3. |
| Two single-line edits during text work | Same issue | Matches the summary. Likely the test-constant row and the `FRAGMENT_HOSTS` row. |
| One use of the shared skill uncertain | Same issue: "whether the fourth did is not established" | Accurate |
| Three sessions in two projects wrote design entries without the recording skill. Two reached main without a reviewer flagging the omission. | The design-home issue at v0.12.0 | Counts match. In the ventus instance, reviewers read the head and did not report the skipped procedure. In the history-slice instance, the last write "merged with no review axis reading it", so no reviewer was there to flag it. "Without a reviewer flagging" blurs the two. Minor. |
| About ten texts, nine inconsistencies (judged), from the inventory at eee5176f | `project-configuration.md` at v0.12.0, lines 613–615. The I1–I9 table is in `head-rules.md` at 7843c69ee. | Accurate. "Recording rules" is precise enough: the source says "parts of the decision-recording skill". |
| A measurement versus the command that reproduces it | I4 in that table. Skill line 163: "the measurement it rests on". Reviewer line 97: "with the command that takes it again". | Verified against the files at eee5176f. |
| Argument 7: about 35 entries across two projects (judged). Step 7 repeated only the falsifiability condition. | `tripwire-standard.md` at 16e6b79a6, `##arg-7` | Accurate. The number is the session's count in round 1, and "(judged)" is right for it. |
| The concern about skipping a reread is an owner expectation in argument 26 | `##arg-26` and the owner's round 2 quote under `##tripwire-standard-home` | Accurate as far as it goes, but it leaves out the ruling the owner based on that concern. See finding 2. |

All references resolve. All quoted figures are correct.

## Findings, most consequential first

### 1. Chaining tells authors to explain reopening, but not who may reopen a settled conclusion

`author.md`, section "What depends on the answer?":

> Explain when to reopen the interpretation and which conclusions to reconsider.

In the section's own example, the interpretation was a choice in which design "helps the owner judge the consequences". If a worked example later shows the distinction cannot be observed, reopening means changing a conclusion the owner shaped. `design.md` says to "Ask about reopening it when the consequences warrant that". The earlier `author.md` text says to keep a commitment in force until the owner changes it.

The new section says neither. An author who follows it can write a trigger such as "if the examples show X, reopen the interpretation". An implementer can read that trigger as permission to reopen the conclusion and settle it alone.

History shows this is the consequential loss in nested activities, not the missed skill load:

- The third Rust instance decided a change "against a head's recorded reading without the design skill".
- The design-home issue's stated harm is a head that settles "a question that is the owner's without its reaching the owner" (`goal@the-owner-decides`). Two such heads merged.

The opening of the new section does ask "who makes it" at each choice, which partly covers this. But the passage on returns and its example are where an author decides what to write about reopening, and neither mentions authority.

Suggested direction, for the author to decide: in the chaining passage, ask the author to say whose conclusion a return would reopen. Add a clause to the example, for instance "and bring the changed consequences to the owner before revising the behaviour".

The design subject has the same gap. Its line "Leave room for the participants to find a suitable order" is sound against rigid sequencing, but nothing beside it says that the order is free while the authority is not.

### 2. The delivery table reverses an earlier owner ruling without surfacing it

The row "A writer and reviewer need the same standard" says to "Direct the reviewer to the governing method in the checkout under review". This is delivery by pointer.

At `16e6b79a6`, the owner ruled against pointer delivery for a standard read whole at several places (`##tripwire-standard-home`, round 2):

> the delivery through a pointer and asking to read in full is flawed … i believe it has high chances of causing agents to ignore it with the argument of "already in memory from earlier"

In round 3 the owner approved fragments as "the main delivery mechanism for standards and similar large blocks of coherent instructions that need to be read as a whole at multiple locations". That ruling concerned a standard applied by "the writer, the reviewer and the auditor" (`##one-standard-everywhere`), which is the situation in this row.

The new texts handle that history only in part:

- The grounding entry reduces it to "an owner expectation in argument 26" and does not mention the ruling it supported.
- The design subject says the incidents "leave open how often an explicit pointer would work", which is fair as evidence, and links `independent-judgement`. Neither subject names `shared-text-fragment` or says that the earlier choice is being revisited.

Context that may settle this: the current `authoring-occasion` already says "Give the reviewer the authoring method and the delivered text". The specific case may therefore have been decided already in the present direction. I did not find where, or whether, the owner revisited the general ruling. If they have not, the row turns a single case into general guidance against a standing ruling. AGENTS.md asks that consequential choices be reported to the owner. A short note in `##methods-together` naming the earlier ruling and why the present choice differs would keep the decision visible. One possible reason: a role cannot carry a whole method, and a cold reader may need restrictions.

A related lost caveat is "in the checkout under review". When the change under review edits the governing method itself, as this one edits `author.md`, the reviewer judges the change against the text being changed. `review.md` says "Compare editions when guidance itself changes", and the design subject mentions "the intended edition". The table row drops both. A reader who has only the table would not think to compare editions.

### 3. The grounding entries overstate what the incidents show and leave out counterevidence and consequences

**"Within other tasks" is overstated.** The new section says "six edits within other tasks". The source issue itself marks the third instance's nesting as "an assumption, not established". That third instance is also the only one with a recorded consequence: it decided a change against a recorded head, in a 60-line repair with a test. "Six reported, one of which may not have been nested" would be accurate.

**"Delivery failed" assumes the mechanism.** `##methods-together` says the incidents "establish occasions where delivery failed". The issues call the mechanism "suspected". The instruction was delivered at the start of each session, and what is established is that the skill was not loaded. The authoring method's own table separates knowledge, activation and conformance, and these incidents cannot tell them apart. "Where the relevant guidance was not consulted" would match the evidence.

**Counterevidence is left out.** The same sources show delivery at the moment of the act working:

- In the history-slice instance, "the repair and harvest agents it briefed each read the skill".
- The bounded-work task list loaded the skills at the start of each group, and both issues name it as the delivery that already reached those moments.
- The sixth Rust instance shows the converse: the brief named neither skill, and the agent read the agent-configuration skill "by its section headings alone". That is direct evidence for the passage on partial summaries.

Including these would make the claim that "leaves open how often an explicit pointer would work" more balanced.

**Consequences are left out.** The entry ends with "Whether each edit would have benefited from the entire skill is a separate question". That is fair, but the issues also record what was at stake: a recorded decision undone, and two heads merged with no rival weighed. Leaving those out makes the incidents read as procedural lapses. It also hides the link to finding 1.

### 4. The new design subject does not link to the subjects it builds on

`##methods-together` argues that guidance should be delivered at the moment of a nested activity and that a procedure enumerating returns should be rejected. Two existing subjects already carry parts of that argument, and neither is referenced:

- `design@methodology@guidance-selection`: "A repair can reopen any of them", together with the rejected rival of a tool selecting the next instruction.
- `design@methodology@recognise-design-work`: "A one-line repair can reverse a consequential choice".

A reader who reaches either subject cannot find the other, and the rejected rival is argued only in the older one.

In `author.md`, the new advice "Give them a lead where the difficulty arises" largely repeats the section just before it ("Start where the reader first has to make a choice … the pointer they will see before deciding"). This is not wrong, but the two passages could drift. A cross-reference, or a sentence on what combination adds, would help.

### 5. Missed consultations are left to authors to prevent and nobody is asked to detect them (minor)

The history shows reviewers judging content and missing that a consequential choice was made without the relevant method: the ventus head. The rival favoured for the design-home issue was a check by the transcript reviewer. The new section addresses only the author's delivery.

The current faithfulness role does ask what "the owner should have heard about or decided", which covers the consequential part. Under the current approach, checking whether a skill was loaded would be the wrong measure anyway. I record this as a limitation, not a defect: the table's read-through check could add "a reviewer of the resulting work can tell whether the decisive choice had the method's help".

## What holds up

- Combination and chaining are well chosen. The first example is concrete and reachable from a repair, which matches the "three decisions during repairs" case in `authoring.md`.
- Preferring to explain dependencies over fixed ordering is consistent with history. `##room-to-judge-kept` already rejected fixed sequences, and the old protection of checking a plan against the tree before relying on it survives in `plan.md`: "Verify it against the real code before relying on it". The old gap where a repair went without re-review is handled in `review.md`: "Verify straightforward repairs directly. For a substantive change, ask…".
- The fragment row keeps the substance of the earlier fragment acceptance test: "a host applies the whole fragment", and AC1, "every host's installed copy reads true with its fragments expanded". It also adds a real counterexample, the cold reader.
- The project addition at `implement.md:92` ("even inside another task") delivers the development guidance at the moment of the act. That addresses the Rust-edit history directly.
- The bundle source and the generated copy are consistent.

## Uncertainties

- Finding 2 depends on whether the owner revisited the fragment ruling after `16e6b79a6`. I did not find a later ruling. A targeted search of plan history would settle it.
- I took the issue summaries as the record of the instances. The retrospective files may say more about whether delivery or activation failed.
- None of this establishes how often the new guidance would prevent a missed consultation. The history has no denominator, as the entry itself says.
