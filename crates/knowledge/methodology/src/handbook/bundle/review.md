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
| [Fitness for purpose](handbook:roles/fitness.md) | Does this serve the actual need under intended conditions? |
| [Correctness](handbook:roles/correctness.md) | Does it work and what supports that confidence? |
| [Design quality](handbook:roles/architecture.md) | Can people understand, maintain and evolve this design? |
| [Knowledge integrity](handbook:roles/knowledge.md) | Can future contributors find and trust what they need? |
| [Faithfulness](handbook:roles/transcript.md) | Did the session respect decisions, fulfil the undertaking and accurately explain what happened? |

Choose assignments to suit the risks. These examples illustrate ways to
combine or separate responsibilities.

- For an issue alone, ask one [general reader](handbook:roles/general.md)
  whether its substance holds up and someone else can pursue it.
- For a small fix one reader can check consequences and verification.
- For a substantial plan, let a [cold reader](handbook:roles/cold.md)
  try to act on it without the discussion while a transcript reader
  checks what the plan preserved.
- For a specification, ask a [specification-first reader](handbook:roles/specification.md)
  to derive expected cases before seeing the implementation.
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
  intended reader is a worker, include the brief it actually receives.

For a repair, share the observation and where to examine the evidence.
For example, show the instruction and what the worker actually received.
Let the reviewer investigate why the action was missed before comparing
their explanation with the author's.

If the reviewer receives only a role and an assignment, point them
to “Reviewing instructions for agents” in this method, including the
cases below on interpretation and conflicting requirements.

**Judging the proposal.** Use the authoring method to distinguish need,
contribution and delivery. Try the advice in the situation it addresses.
Vary a condition that could affect its usefulness. Would following it
still help? Does the text give the reader the right choice in each case?

Also look for a burden the reader could do without. What would
be gained or lost by offering a required step as a technique, moving
it to a narrower occasion or letting a tool do the work?

When a passage disappears, try using the remaining material without
supplying what you remember from the original. Look for a condition,
reason or example that made the advice usable.

**Examining a passage.** Start with a task the intended reader faces.
Follow their route to the instructions. Try to carry out the next
action using only the knowledge they can reasonably have at that point.

- Where did you have to invent a step, guess which condition applied
  or rely on something you learnt from the author?
- What observation would tell you whether the action achieved its purpose?
- Could a reader follow the directions faithfully and still miss the
  responsibility? Try a nearby case where a different response is needed.

For a finding, show the passage and the decision it could lead a reader
to make.

%% See `design@methodology@independent-judgement`. The same act can conceal disagreement.
### When two readings seem possible

Hold the circumstances fixed. What would each reader believe they
owe the project? Would each accept the other's choice as permitted?
Even if both would do the same thing today, try an alternative one
of them might think forbidden.

Try an occasion just outside a list. Suppose a direction says
“Consult the specification before any design work (discussions,
audits and plans).” Would readers consult it when choosing a new
design during a repair? One might take the list as examples, another
as the full scope. Look for such a case even if nobody has yet
reported a disagreement.

A shared action can also hide a disagreement. Two contributors might
both ask a specialist to review a calculation. Would they agree on
whether a different qualified reader could have done the review?

| What you might find | Example | Where to take the investigation |
| --- | --- | --- |
| Ambiguous responsibility | One reader thinks a specialist is required. Another thinks the specialist is recommended. | Establish what the project requires and show where the text leaves it unclear. |
| Legitimate discretion | Both agree either reviewer could serve. They prefer different people. | Check whether both choices could provide the scrutiny needed. A different preference alone gives no reason to change the instruction. |
| Difference of judgement | Both require relevant expertise but disagree whether this reviewer can assess the numerical risks. | Examine the risks, the evidence of expertise and what the review covered. Identify any consequential gap. |
| Missing design decision | The project has yet to decide which changes require a specialist. | Check the commitments and identify the unresolved choice. A worker reports it to the main session. |

When reporting ambiguity, show the competing readings and how the
difference affects the responsibility or the quality of the decision.
The distinctions above can overlap. A text can leave readers guessing
because a decision never reached them or because nobody made it.
Check the plan and the design record. If the intended scope appears
only in a temporary plan, show where the reader will need it after
that plan is gone.

If readers agree on the facts but weigh the remaining risk differently,
ask who has discretion over that risk. A legitimate disagreement can
remain even after a thorough investigation.

A choice can be clear yet poorly supported. If readers know
they may choose but lack the knowledge to choose well, identify what
would help them judge.

### When requirements appear incompatible

Find a situation where both actually apply. Check for an explicit
priority or a way to satisfy both.
If neither resolves the conflict, show what following each would
sacrifice. Consider whether an unnecessary restriction can be removed
before proposing another exception.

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
