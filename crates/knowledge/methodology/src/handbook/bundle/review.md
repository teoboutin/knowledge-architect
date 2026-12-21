# Obtain independent scrutiny

Ask what a reader with a different starting point could catch. Give
reviewers the freedom to inspect files, history, tests and relevant
evidence, try examples and challenge the author's interpretation.
A reviewer can investigate
a suspected weakness in a test without repeating the routine gate run.

## When could an independent reading change the work?

Ask which choice would be expensive to reconsider later. Seek scrutiny
when a reader has enough to challenge it and the answer can still
shape what follows.

For example, before building several importers on one representation,
ask a reader to try describing the measurements users need to preserve.
After the first importer works, another reader can test whether that
representation actually makes verification easier. Both examinations
can happen on the same branch. Neither requires a separately mergeable
contribution.

For implementation review, run the applicable checks first. If asking
about an unfinished design or experiment, explain what can already be
judged and which conclusions must wait. Before integration, check that
independent review covers the resulting contribution, including how
the pieces work together. See [Contribute](handbook:methods/contribute.md).

## Choose useful perspectives

Look inward at what the work was meant to satisfy and outward for what
the original investigation could have missed. For example, check whether
tests exercise the promised behaviour, then seek consequential mistakes
those tests could miss. One person can do both.

Consider separate readers when their starting information must
differ, the scope would overwhelm one reader, another route could
challenge a shared assumption or specialist expertise matters.

| Responsibility | Central question |
| --- | --- |
| [Fitness for purpose](handbook:roles/fitness.md) | Does this serve the actual need under intended conditions? |
| [Correctness](handbook:roles/correctness.md) | Does it work and what supports that confidence? |
| [Design quality](handbook:roles/architecture.md) | Can people understand, maintain and evolve this design? |
| [Knowledge integrity](handbook:roles/knowledge.md) | Can future contributors find and trust what they need? |
| [Instructions](handbook:roles/instructions.md) | Can the intended reader make good decisions with the instructions they receive? |
| [Faithfulness](handbook:roles/transcript.md) | Did the session respect decisions, fulfil the undertaking and accurately explain what happened? |

Choose assignments to suit the risks. These examples illustrate ways to
combine or separate responsibilities.

- For an issue alone, ask one [general reader](handbook:roles/general.md)
  whether its substance holds up and someone else can pursue it.
- For a small fix one reader can check consequences and verification.
- For a substantial plan, let a [cold reader](handbook:roles/cold.md)
  try to act on it without the discussion while a transcript reader
  checks what the plan preserved.
- When the project claims to implement a specification or technical
  description, give a [specification-first reader](handbook:roles/specification.md)
  the source, version and scope of the claim. Where possible, leave
  the project's detailed interpretation for comparison after the
  reader derives expectations. For the mathematical soundness of a
  method itself, seek a separate scientific assessment from a qualified
  reader in the project.
- For a large refactor, split difficult technical questions, examine
  interactions across boundaries and give the knowledge and the owner
  conversation independent attention. For accumulated problems beyond
  the change, see [audit](handbook:references/audit.md).

%% See `design@methodology@independent-judgement`.
Reviewers look for relevant methods and references in their own
subjects. For a broader question, such as which established techniques
could change the design, consider an independent investigation.
A transcript reader can check a commitment to consult a source.
Ask someone who understands the subject to assess what the source
changes about the work.

## Give readers a clear starting point

Identify the subject commit and, for changes, the comparison point.
Summarize what changed and why it matters. Identify the important scope,
such as each changed design subject, and give routes to evidence.

Give reviewers the same criteria the author used to judge the result.
Let them choose how to investigate and form an initial assessment before
hearing the author's case for why the change satisfies those criteria.

Keep explanations that belong to the result itself. A plan reviewer
needs the reasoning in the plan. A separate explanation from the author
could supply a missing argument that a future implementer will never see.

### When would independent derivation help?

Seeing an answer can influence how someone reads the question.
Consider asking a reader to derive an answer independently when
the difference could matter, seeing the proposed answer first could
hide it, and a bounded comparison is possible.

Choose the smallest intermediate result worth comparing.

| Question | What the reader could establish first |
| --- | --- |
| What might a replacement lose? | Recover the problems the old mechanism addressed before examining the replacement. |
| Can we trust the calculation? | Derive likely failures and ways to recognise them before examining the tests. |
| Did the investigation miss a dependency? | Identify likely consumers from the premise that changed before consulting the author's selection. |
| Will an investigation report serve the caller? | Work out what the caller needs to decide before reading the proposed reporting instructions. |

Give the reader the problem, constraints and primary sources. Check
that the assignment and summary leave the answer open. Tell the reader
when to consult the proposed solution. For instance, ask them to jot
down a few decisive cases first, then compare them with the change.

Use differences as leads. Two designs may both work, and a specification
may leave the choice open. A comparison earns its cost when it can
reveal a consequential gap without repeating the whole undertaking.

### Dispatching managed workers

With managed workers on Linux preview the assignments first. For example,
replace the comparison with the branch's actual base and choose a configured
worker. Read `{{command}} operation start --help` for preparation and limits.

    {{command}} operation start --purpose review --worker claude \
      --role correctness --summary 'Check the reader migration' \
      --subject HEAD --base origin/main \
      --task 'Can a reader still open documents written before the upgrade?'

Adding `--launch` spends quota. The reviewed commit supplies the role,
including project additions. Compare editions when guidance itself changes.
An assignment can use an explicit alternative if its role is unavailable.
A worker can edit a disposable checkout. Collect any supporting material
before releasing it. Use `operation wait` or `operation show` with the
returned identifier to examine reports. Changes in your working tree
are outside that review.

%% See `design@methodology@independent-judgement` and `design@methodology@authoring-occasion`. A worker may receive only the assignment and a role.
## Reviewing instructions for agents

**Preparing the assignment.** Give the reviewer access to these materials.

- The [authoring method](handbook:methods/author.md) and any applicable
  project standards.
- The intended readers, the situations they face and the result the
  instructions should help them achieve.
- The text those readers receive, including local additions. If the
  intended reader is a worker, supply its prompt from the run when
  available. For a proposed change, identify the role, an example
  assignment and any known runtime directions. Distinguish that
  reconstruction from an observed delivery.

For a repair, share the observation and where to examine the evidence.
For example, show the instruction and what the worker actually received.
Let the reviewer investigate why the action was missed before comparing
their explanation with the author's.

Consider the [instructions reviewer](handbook:roles/instructions.md) when
a change could affect how someone discovers, understands or applies
instructions. The role also gives a direct reader techniques for
examining ambiguous responsibilities and conflicting requirements.

## Protect what the owner understands

Arrange independent transcript review after design discussion with the
owner, including a discussion ending in records alone. Otherwise judge
how much the tree leaves invisible. Prioritize whether what the owner
heard matches what happened. Then look for missing valuable knowledge.

Give the reader the relevant conversation, including progress, corrections
and qualifications. Use `{{command}} journal transcript --help` for native
exchanges and `{{command}} journal list --help` to locate worker evidence.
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

%% See `design@methodology@search-record-kept-per-occasion`.
When there is a [plan](handbook:methods/plan.md), normally keep substantive
critiques and review reports in its `material/` directory. A finding
that reopened a choice can help a later reader understand why the plan
changed. Explain the outcome of consequential findings in the plan.
If someone reassessed a repair, link that report alongside the original.

A pre-existing defect elsewhere may deserve an issue. The same defect
on the new capability's critical path may defeat its purpose. Explain
consequential findings and repairs, material disagreements, residual
risks and incomplete checks to the owner. Reviewers advise. The main
session can resolve a concern without their agreement within its usual
authority. Follow project integration requirements.

%% See `design@methodology@record-searched-before-the-work`.
Before adopting a repair, ask what new choice it introduces.
Moving a command to the right tool might require exporting a library
function. What has the project decided about widening that interface?
The original investigation may have had good reason to set that
question aside.

Verify straightforward repairs directly. For a substantive change, ask
the original reviewer to clarify, investigate further or reassess at the
new revision using `operation continue`. Seek another reading when the
first interpretation is itself in doubt. Preserve important discoveries
through [recording](handbook:methods/record.md).
