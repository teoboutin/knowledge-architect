# Reviewing committed work during iteration

## Q1172–1174 · Two uses of history

On this branch commit coherent progress frequently, then use managed
review on committed work. Keep corrections visible in subsequent
commits. A reader can inspect the precise state the reviewer saw,
including the handbook it supplied. The author can continue elsewhere
without changing that evidence.

| History | Who needs it and why? |
| --- | --- |
| Working history | Contributors preserving progress, sharing a checkpoint, trying a change or returning to a reviewed state. |
| Contribution history | Reviewers and future investigators trying to understand what changed together, why and how to verify it. |

We teach this distinction to adopters too. Discuss
the procedure when we return to Contribute. A useful working checkpoint
may interrupt the explanation someone needs later. Reordering or
combining commits can help. Keep useful boundaries that already work.

A rewrite must preserve historical work documents. Compare more than
the final trees. A plan with a trial report added in one commit and
retired in another disappears if those commits collapse together.
Try retrieving the plan and the report from the proposed history.
Check what happens to evidence pointers before dropping the old
history. No rewrite of this branch is implied by the trial.

## First managed review of the revised methods

We reviewed the fifteen commits after “Judge independent scrutiny
throughout the work without requiring a coverage record” through
“Match handbook triggers to the work readers are undertaking”.
Earlier direct Claude reviews typically inspected staged edits.
In the sixteen local review transcripts examined since specialist
roles landed, fourteen requested the Instructions role and two used
only individual assignments. Requesting the file does not establish
how much of it reached the reader.

Use committed subjects for this experiment before considering a
staged snapshot feature. Compare delivery, evidence access, effort
and what the reviews establish. A review of these commits leaves
other parts of the branch outside its scope.

## What the workers received

We previewed the assignments and launched against the preview
fingerprints. Each native Claude transcript contained the saved
prompt, including the complete published role, assignment and runtime
directions. The four workers used separate leased checkouts. The
review version stayed fixed as work continued on this branch.

| Initial reading | Assistant messages | Tool calls | Elapsed | Cache creation tokens | Cache read tokens | Output tokens |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [Instructions](material/review/method-handoff.md) | 14 | 41 | 174 s | 202811 | 1627607 | 19388 |
| [Knowledge](material/review/method-evidence.md) | 14 | 58 | 183 s | 219466 | 1549922 | 21184 |
| [Design exchanges](material/review/design-exchange.md) | 9 | 25 | 112 s | 129194 | 541496 | 13008 |
| [Planning and implementation exchanges](material/review/planning-exchange.md) | 9 | 30 | 135 s | 144362 | 538920 | 14889 |

Claude reported claude-opus-5-5. We counted distinct assistant message
and tool use IDs in each native transcript, summed reported usage once
per assistant message and rounded the interval between first and last
timestamps. Calls include shell commands performing several operations.
Cache reads can count the same context repeatedly. These numbers
describe this run. They establish neither spending in currency nor
a threshold for thoroughness.

The transcript assignments covered native lines 85714 through 86665
and 86666 through 87936. The respective tool responses included all
38 and 48 expected conversation labels. A label alone cannot show
that a reader received every word or understood it. The first reader
followed the closing message into the second range. Overlap closing
reports with the next assignment when they share one message.

## What changed as a result?

### Stable inputs and access

The [consolidation](material/planning/consolidation.md),
[context](material/review/context.md) and
[specialist](material/review/specialist-record.md) reviews all
reported changes in the staged tree while examining it. Some readers
rechecked findings. The earlier account of reviews using direct
launches understated this risk. The fourteen role requests concerned
Instructions alone. They provided no equivalent trial of the whole
set of specialist roles.

The instructions reader created an adopter project. A plan committed
to a feature branch remained invisible from a new worktree based on
main. The reader also previewed a review of HEAD with an edited draft.
Planning now teaches how to make the plan reachable and settle the
authority needed to finish. Review explains committed inputs before
the launch example. The handbook reference asks authors to try the
route to a project addition.

Both transcript readers could see counts of omitted tool observations
but could not discover their IDs with the journal helper, since removed.
`klarch transcript show --tools --full` prints them. Earlier direct launches left
no managed worker entries. Readers instead found reports in the plan.
Name the relevant transcript range for other reviewers too when it
helps locate evidence. A relative helper path can be inconvenient
after changing directories. Optional input and supplement directories
may need creation.

### Which conclusions survived?

The transcript readers found no reversed agreement in the reviewed
range. The earlier report that independent review passed after the
readiness corrections overstated the evidence. The reader examined
a draft. The main session made and checked the repairs. The new
readings examined the resulting chapters with the limits in each
report. Earlier drafts had briefly lost safeguards for owner decisions
and settling choices before delegation. Both reached the published
chapter after review. The handoff to the history commands now includes
cases the reference project declined to support.

The knowledge reading recovered benefits of earlier plan audits and
the final reading cost of a long branch. We preserved both, corrected
historical locators and distinguished intake analyses from original
reports. Design notes now identify the superseded example. Design
explains why a question form can prematurely narrow the alternatives.

### Decisions on delivery and review · Q1175–1178

Teach working and contribution history separately. Keep detailed
history preparation for the later Contribute discussion. Require
independent transcript review after design discussion, including
knowledge-only outcomes. An ordinary clarification can need none.

Keep the initial reading scope. The owner accepts the cost because
a reader cannot reliably identify small changes in advance. The owner
left open a preliminary method for identifying safe shortcuts, while
doubting we could teach that judgement safely. Looking at cumulative
cost after Implementation was the agent's suggestion. In this session some reads were
truncated and the main session proceeded without restoring all the
missing passages. Full results in a transcript alone cannot establish
what reached the reader.

Leave the journal discovery repair for orchestration work. Resume
Implementation with verification and test selection.

## Reassessment on a later commit

We continued the Instructions conversation on “Repair handoff guidance,
restore audit evidence and flag hidden tool calls”, comparing it with
its parent. The [same reader](material/review/method-reassessment.md)
reported retaining its findings despite receiving a different checkout.
The receipt and local transcript show the same native session. Five
additional assistant messages contained six tool calls. Reported cache
reads increased by 1,143,912 tokens. Without a fresh comparison this
cannot establish savings. The journal helper still used the original
evidence boundary. Supply earlier reports to a replacement reader.

The reviewer found the principal repairs effective, including in an
adopter edition. This was a targeted reassessment. It leaves two cases
for the contribution discussion.

- If the successor is unknown, put the handoff where they will look.
  A note visible only on the feature branch cannot direct someone
  starting from main to that branch. Consider integrating a plan first
  if that is how a future contributor will discover it.
- After rewriting, try following the pointer someone received as well
  as retrieving each necessary document from the proposed history.
  Update the handoff if an earlier commit is no longer reachable.

The reference to an observation cutoff in the report concerns a local
journal at launch. The worker's ability to remember a previous finding
and another reader's ability to discover it are distinct.

## Follow-up on Q1172–1178

The [transcript reader](material/review/working-history.md) examined
“Distinguish working checkpoints from contribution history and require
transcript review” and the preceding exchange. We restored the reason
to choose transcript review outside design and clarified that grouping
commits is optional. The reader demonstrated that identical final
trees can conceal a lost plan. We corrected the local Git guide and
its rationale as well as keeping the shared retrieval guidance.

The owner considers the reading cost reasonable and reports losing
important knowledge in the first two refactors. A future author may
be able to derive a plausible reason and never discover the actual
one. Teach how to recognise that danger while the choices are open.

At v0.12.0 the fifteen installed knowledge-architect skills totalled
572,003 bytes. At the reviewed revision the generated methods and
references totalled 250,900 bytes, excluding roles and AGENTS.md.
Sum Git tree blob sizes for the installed SKILL.md files and the
two generated directories respectively. The comparison supports the
owner's impression about volume. It cannot establish typical session
usage or how well a reader could work with all the material at once.
See `grounding@methodology@handbook-file-reads` for actual input costs.

The reader could not see the original test logs. The focused run
combined 19 methodology library tests with five handbook integration
tests. The assessment predates these repairs.

## Reports saved when the manager left

Most reports of managed readers were saved with the subject they examined.
These eleven had stayed in the manager's own store. We kept them as received
before removing it.

| Report | What was examined |
| --- | --- |
| [Foundations integration](material/operations/foundations-integration.md) | The branch that revised the foundations and introduced operations, by five readers |
| [Preservation and accounts](material/operations/preservation-and-accounts-record.md) | The first three areas of project knowledge |
| [Recording brief](material/operations/delivered-recording-brief.md) | The guidance on recording as a reader receives it |
| [Project knowledge exchange](material/operations/project-knowledge-exchange.md) | Those areas against the owner's discussion |
| [Discovery routes](material/operations/discovery-routes.md) | How a contributor finds a relevant explanation |
| [Reverse lookup](material/operations/reverse-lookup.md) | Incoming references and recording |
| [Validity before exploration](material/operations/validity-before-exploration.md) | Refusing to explore an unsound record |
| [Structure and meaning](material/operations/structure-and-meaning-exchange.md) | What tools can establish, against the owner's discussion |
| [Newcomer path](material/operations/newcomer-cold-read.md) | A cold read before integration |
| [Branch interactions](material/operations/branch-interactions.md) | How the parts of that branch fit together |
| [Checker promise](material/operations/checker-promise.md) | What the checker promises after the goals changed |
