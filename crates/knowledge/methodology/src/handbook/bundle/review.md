# Obtain independent scrutiny

Ask what a reader with a different starting point could catch. Give
reviewers the freedom to inspect files, history, tests and relevant
evidence, try examples and challenge the author's interpretation.
A reviewer can investigate a suspected weakness in a test without
repeating the routine gate run.

%% See `design@methodology@check-the-account-the-owner-received`.
## Essential responsibilities

- Obtain independent scrutiny of the contribution before integration.
  Include consequential interactions between changes reviewed separately.
- As a design discussion with the owner concludes, arrange independent
  transcript review, including when only the record changes.
- Examine findings on their merits. Check how repairs affect earlier
  conclusions and resolve consequential gaps in scrutiny.

%% See `design@methodology@review-axes` and `design@methodology@review-repair-appended-or-folded`.
## What needs independent scrutiny?

Use the same judgement as work begins, evolves and approaches
integration. Draw on the work, discussions and reports you already
have. These questions require no written answers or coverage ledger.

| Question | Where to look |
| --- | --- |
| What matters enough to challenge? | Find a choice others will rely on, a failure costly to discover late or a connection between parts developed separately. |
| What has an independent reader already examined? | Look at the material they actually saw and the challenges they tried. Which conclusions did that support? |
| What has changed since? | Follow a changed premise, a repair or a new caller to the conclusions it could invalidate. |
| What consequential uncertainty remains? | Identify the question that still needs attention and what kind of examination could settle it. |

### When could an independent reading change the work?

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
| [Knowledge integrity](handbook:roles/knowledge.md) | Can future contributors find and trust what they need? What does the structure reveal or obscure? |
| [Instructions](handbook:roles/instructions.md) | Can the intended reader make good decisions with the instructions they receive? |
| [Faithfulness](handbook:roles/transcript.md) | Did the session respect decisions, fulfil the undertaking and accurately explain what happened? |

%% See `design@methodology@review-axes`.
### How could you divide the questions?

These examples show how responsibilities can be shared. Start with
the questions your work raises. If you held a design discussion with
the owner, arrange independent transcript review as it concludes,
even if the only result is an issue or a small fix.

- One [general reader](handbook:roles/general.md) can check both
  whether an issue holds up and whether someone else could pursue it.
- For a small fix one reader can check consequences and verification.
- For a substantial plan, let a [cold reader](handbook:roles/cold.md)
  try to act on it without the discussion while a transcript reader
  checks what the plan preserved. Ask one of the readers to compare
  the proposed work with the goals, operating assumptions and designs
  it depends on. A plan can faithfully convey a choice that conflicts
  with an existing commitment.
- For a large refactor, split difficult technical questions, examine
  interactions across boundaries and give the knowledge and the owner
  conversation independent attention. For accumulated problems beyond
  the change, see [Assessment](handbook:methods/assessment.md).

%% See `design@methodology@independent-judgement`.
Reviewers look for relevant methods and references in their own
subjects. For a broader question, such as which established techniques
could change the design, consider an independent investigation.
A transcript reader can check a commitment to consult a source.
Ask someone who understands the subject to assess what the source
changes about the work.

## Give readers a clear starting point

Identify the material to examine and what to compare it with. For
committed work, name the revisions. For a live proposal, give the
reader the relevant draft or sketch and the choice still open.
Explain why it matters. Identify the important scope,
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

### Review a claim of conformance

When a project claims to implement a specification or technical
description, give a [specification-first reader](handbook:roles/specification.md)
the source, version and scope of the claim. Ask them to derive
expectations from the source before comparing them with the project's
interpretation and implementation. Where possible, withhold that
interpretation until they have formed their own.

A faithful implementation can reproduce an error in the source.
For the mathematical soundness of a method itself, seek a separate
scientific assessment from a qualified reader in the project.

### Dispatching managed workers

Managed workers review a committed revision in a separate checkout.
Commit the work you want examined and check the comparison in the
preview. Staged and unstaged edits stay outside that checkout.
A review checkpoint can later be reorganised for contribution. Keep
the versions needed to recover working documents and review evidence.

On Linux preview the assignments first. Choose a configured worker.
The example compares the branch with `{{base}}`. For an intermediate
review, choose the earlier revision that bounds the work you want
examined. Read `{{command}} operation start --help` for preparation and limits.

    {{command}} operation start --purpose review --worker claude \
      --role correctness --summary 'Check the reader migration' \
      --subject HEAD --base {{base}} \
      --task 'Can a reader still open documents written before the upgrade?'

Adding `--launch` spends quota. The reviewed commit supplies the role,
including project additions. Compare editions when guidance itself changes.
An assignment can use an explicit alternative if its role is unavailable.
A worker can edit a disposable checkout. Collect any supporting material
before releasing it. Use `operation wait` or `operation show` with the
returned identifier to examine reports.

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

Did you and the owner weigh alternatives or settle what the project
should do? If so, arrange independent transcript review. A decision
to keep the current behaviour can settle a
design question too. One transcript review can cover several related
choices. You need no separate reading after each reply.

Outside design discussions, ask what someone inspecting the result
alone could miss. During autonomous work, for example, the owner
might have heard that every reviewer examined the final revision.
Only a comparison with the reports and messages can expose an
overstatement like that.

Clarifying where to find a sample file alone leaves transcript review
to your judgement. If discussing the sample led to deciding which
files the importer must accept, the reader needs that exchange.

Start with whether what the owner heard matches what happened.
Then look for missing valuable knowledge.

Give the reader the relevant conversation, including progress, corrections
and qualifications. If another session designed the change, point to
the archived exchange, the plan's `material/` or the original session.
Check which discussion the reader can actually access.

Use `{{command}} journal transcript --help` for native
exchanges and `{{command}} journal list --help` to locate worker evidence.
Separate tool activity, worker reports and injected context from the
conversation. Identify gaps and uncertain attribution.

For a long discussion split at meaningful points. Let readers follow
earlier and later exchanges. Reconcile across boundaries before treating
a local omission as confirmed. Prefer a closing examination after consequential
findings and repairs. Reuse earlier readings where their conclusions still
hold. Additional reporting alone need not trigger another review.

## Judge findings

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

When handing work over, a pointer to an existing report or exchange
can help the next contributor see which conclusions still apply.
If the earlier examination is unclear, check what you can establish
before relying on it. Focus any further reading on the remaining gaps.

A pre-existing defect elsewhere may deserve an issue. The same defect
on the new capability's critical path may defeat its purpose. Explain
consequential findings and repairs, material disagreements, residual
risks and incomplete checks to the owner. Reviewers advise. The main
session can resolve a concern without their agreement within its usual
authority. Follow project integration requirements.

%% See `design@methodology@repair-decisions`.
When a finding leads to an edit, distinguish the reported problem
from its proposed explanation and remedy. Check which methods and
project standards apply to the repair. For code changes,
[Implementation](handbook:methods/implement.md) shows how to follow
the effects through other callers.

%% See `design@methodology@record-searched-before-the-work`.
Before adopting a repair, ask what new choice it introduces.
Moving a command to the right tool might require exporting a library
function. What has the project decided about widening that interface?
The original investigation may have had good reason to set that
question aside.

Preserve important discoveries through [recording](handbook:methods/record.md).

## What would resolve the remaining uncertainty?

Choose according to what you need to establish. Several approaches
can help at different points in the same investigation.

| Remaining question | A useful approach |
| --- | --- |
| Could we have overlooked a consequence of this design? | Seek an independent reading. A fresh reader can challenge an assumption the author and an earlier reviewer share. |
| Why did the reviewer consider this a defect? | Ask the original reader to clarify. Their understanding can also help them reassess a subtle repair. For a managed reader, `{{command}} operation continue --help` explains how to resume on a new revision. Continuing launches paid work. |
| Did a correction implement an already examined solution? | Verify that directly. Seek independent examination of any consequential new behaviour the repair introduces. |
| Do readers disagree on the standard? | Try both readings on a concrete case. Establish what governs before changing the work again. Seek a fresh perspective if the interpretation remains in doubt. |
| What does an external tool do under these conditions? | [Investigate](handbook:methods/investigate.md) or try an experiment. |
| Will the implementation handle the anticipated workload? | Measure it under representative conditions. |
| Which competing outcome matters more to the project? | Take a consequential choice of priorities to the owner. |
| Will agents reliably discover these instructions? | Observe real use. One successful reading tells you what was possible on that occasion. |

For example, correcting a broken link can be as simple as opening it
from the published page. Changing the generator to rewrite every link
raises a wider question. Can readers still reach the right destination
from pages at different depths? Someone who understands the original
failure can check the repair while a fresh reader looks for other
paths the change affects.

## Has the work received enough scrutiny?

Aim for independent examination proportionate to the importance of
each consequential aspect of the result. Check that the findings
have been considered and addressed, and that the examination still
applies to the work as it stands. A reasoned rejection, an accepted
limitation or later work can be appropriate within your authority.

Use the following questions to recognise gaps. You need no prediction
of what another reader would find.

| Look back at the examination | What might warrant more attention? |
| --- | --- |
| Which important aspects received independent examination? | Only the author examined a consequential choice, or nobody examined how two parts interact. |
| How well did the reader challenge the result? | They accepted the author's account without inspecting the material it describes. |
| Which conclusions still hold? | Later work changed a premise, behaviour or interaction on which the earlier judgement depended. |
| How were concerns addressed? | A dismissal rests on an uncertain claim, or a repair introduces a consequential choice. |
| What did the findings reveal together? | Several apparently independent failures suggest a common mistaken assumption. |

If repeated repairs produce variants of the same concern, revisit
the underlying design, the standard being applied or the scope of
the repair. When the scrutiny still covers the result, rely on it.
Follow [Contribute](handbook:methods/contribute.md) and any project
requirements for integration.
