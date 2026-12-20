# Obtain independent scrutiny

Ask what a reader with a different starting point could catch. The
implementer should run normal checks first. Give reviewers the freedom
to inspect files, history, tests and relevant evidence, try examples
and challenge the author's interpretation. A reviewer can investigate
a suspected weakness in a test without repeating the routine gate run.

## Choose useful perspectives

Look inward at what the work was meant to satisfy and outward for what
the original investigation could have missed. For example, check whether
tests exercise the promised behaviour, then seek consequential mistakes
those tests could miss. One person can do both.

| Responsibility | Central question |
| --- | --- |
| [Fitness for purpose](../roles/fitness.md) | Does this serve the actual need under intended conditions? |
| [Correctness](../roles/correctness.md) | Does it work and what supports that confidence? |
| [Design quality](../roles/architecture.md) | Can people understand, maintain and evolve this design? |
| [Knowledge integrity](../roles/knowledge.md) | Can future contributors find and trust what they need? |
| [Faithfulness](../roles/transcript.md) | Did the session respect decisions, fulfil the undertaking and accurately explain what happened? |

Choose assignments to suit the risks. These examples illustrate ways to
combine or separate responsibilities.

- For an issue alone, ask one [general reader](../roles/general.md)
  whether its substance holds up and someone else can pursue it.
- For a small fix one reader can check consequences and verification.
- For a substantial plan, let a [cold reader](../roles/cold.md)
  try to act on it without the discussion while a transcript reader
  checks what the plan preserved.
- For a specification, ask a [specification-first reader](../roles/specification.md)
  to derive expected cases before seeing the implementation.
- For a large refactor, split difficult technical questions, examine
  interactions across boundaries and give the knowledge and the owner
  conversation independent attention. For accumulated problems beyond
  the change, see [audit](../references/audit.md).

## Give readers a clear starting point

Name the subject commit and, for changes, the comparison point. Summarize
what changed and why it matters without prescribing every step of the
investigation. Identify the important scope, such as each changed design
subject. Supply routes to evidence as needed. Protect independent starting
points by withholding the author's argument from cold readers.

When assigning review of agent instructions, direct the reviewer to
the [authoring method](../methods/author.md) in the reviewed
checkout and the combined text its intended reader will receive.
A worker may never see the introduction you read.

With managed workers on Linux preview the assignments first. For example,
replace the comparison with the branch's actual base and choose a configured
worker. Read `cargo klarch operation start --help` for preparation and limits.

```sh
{{command}} operation start --purpose review --worker claude \
  --role correctness --summary 'Check the reader migration' \
  --subject HEAD --base origin/main \
  --task 'Can a reader still open documents written before the upgrade?'
```

Adding `--launch` spends quota. The reviewed commit supplies the role,
including project additions. Compare editions when guidance itself changes.
An assignment can use an explicit alternative if its role is unavailable.
A worker can edit a disposable checkout. Collect any supporting material
before releasing it. Use `operation wait` or `operation show` with the
returned identifier to examine reports. Changes in your working tree
are outside that review.

## Protect what the owner understands

Arrange independent transcript review after design discussion with the
owner, including a discussion ending in records alone. Otherwise judge
how much the tree leaves invisible. Prioritize whether what the owner
heard matches what happened. Then look for missing valuable knowledge.

Give the reader the relevant conversation, including progress, corrections
and qualifications. Use `cargo klarch journal transcript --help` for native
exchanges and `cargo klarch journal list --help` to locate worker evidence.
Separate tool activity, worker reports and injected context from the
conversation. Identify gaps and uncertain attribution.

For a long discussion split at meaningful points. Let readers follow
earlier and later exchanges. Reconcile across boundaries before treating
a local omission as confirmed. Prefer a closing examination after consequential
findings and repairs. Reuse earlier readings where their conclusions still
hold. Additional reporting alone need not trigger another review.

## Judge findings and readiness

Distinguish execution, coverage and validity. A failed worker may supply
a decisive counterexample. A successful worker may examine the wrong
revision. Check what each reader covered and what supports the claim.

| Question | How to examine it |
| --- | --- |
| Observation | Establish what happened. Reproduce it when that would change confidence. |
| Interpretation | Could it happen in the intended environment? Could the stated boundary itself be mistaken? |
| Consequence | Who is affected, how seriously and how soon? |
| Response | Decide what warrants correction, investigation, communication or later work. Evaluate a suggested repair separately. |

A pre-existing defect elsewhere may deserve an issue. The same defect
on the new capability's critical path may defeat its purpose. Explain
consequential findings and repairs, material disagreements, residual
risks and incomplete checks to the owner. Reviewers advise. The main
session can resolve a concern without their agreement within its usual
authority. Follow project integration requirements.

Verify straightforward repairs directly. For a substantive change, ask
the original reviewer to clarify, investigate further or reassess at the
new revision using `operation continue`. Seek another reading when the
first interpretation is itself in doubt. Preserve important discoveries
through [recording](../methods/record.md).

## Project addition · standards

For direct readers and managed review alike, include .knowledge-architect/guide.md in project standards and .knowledge-architect/development.md for Rust. On a release branch also follow .knowledge-architect/release.md for the additional changelog axis, its standards and the comparison from the previous release tag.
