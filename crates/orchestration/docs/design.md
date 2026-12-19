# Design

## Grounding

### Bind all reports to one selection `##search-input`

Freeze the worklist control files, original discussion, assignment
materials, titles and selection summary in a single versioned artifact.
Use it as the input for every partition. One digest identifies what the
workers were asked to examine, and the action index identifies the
partition in assignment order. Keep the full set in the journal. Give
each worker only its assignment and the evidence it needs. A new search
after a changed selection gets a new input.

Ordinary inspection includes the applicability warnings from the frozen
selection once per active search, even before a worker replies. A reader
needs to know where a damaged declaration forced conservative selection
(`design@query@seeded-selection`). Recomputing against the current tree
could hide a warning after a repair and misrepresent the assignments.
Both inspection and resume page these warnings with the rest of the Work.

Require successful checks against the complete frozen assignment before
publishing any verification. Record the derived files as one artifact
and bind each verification to the original dispatch and report. Check
the exact recorded verification on a retry so interruption between
records cannot duplicate a concern. A partial set of verification
records cannot establish completion.

### Keep demands outside the summary `##search-demands`

A light verdict can require a change. Reading its reason again helped
find missed work, but the next summary could omit the same demand.
The searcher assesses substantive demands across its partition and
lists each by graded reference. Require an explicit empty answer for
each remaining entry where
none apply. This keeps the judgement with the agent without requiring
a second explanation per verdict or a main-session answer per entry. Reject a reference outside the
assignment. The verifier checks identity and coverage. It cannot infer
from prose that the agent found every demand.

Use the complete rows of `design@query@checked-search` to retain actions
and owner questions independently of reported demands. Attach the
findings to verification under `design@work@verification-coverage`.
The original report survives with its source and reason. Inspect open
obligations and their recorded dispositions even when the reader asks
only for a subject summary. A shared repair needs an explicit reason
and the identities of the concerns it answers.

**Relies on:**

- `design@query@checked-search`
- `design@work@verification-coverage`

### Reconcile each invocation by operation identity `##worker-invocation`

Bind the provider and requested model of
`design@harnesses@worker-selection` into both the immutable assignment
and its delivery. Check them and the full committed attempt on replay.
Native session ids are evidence within a provider. Different providers
can issue the same id. Check `design@agents@client-readiness` only after
looking for an existing outcome.

Reserve one Launch per invocation before taking a slot. Use the
operation identity in the pool name so an allocation interrupted before
a process receipt can be found again. Bind the launch contract version,
the assignment and the receipts of `design@orchestration@evidence-selection`
into the launch input. Keep the lease's paths out of it. Refuse to resume
an operation reserved under an earlier contract and explain why. Its Work
stays inspectable. Resuming it would silently grant new tools and evidence.
Claim the launch after writing the evidence files. Keep the take and slot
with the process identity on the first observation.

Hand the adapter the lease's scratch, checkout and target as
the environment of `design@agents@worker-request`. The worker investigates
in the checkout with ordinary tools: history, edits, builds and targeted
runs. Its edits are disposable. Main relays no lookup:
`rejected@orchestration@main-relays-lookups`. Shell access reaches beyond
the catalogue. A reader in a disposable trial listed the parent directory
and another searched an external executable named in the manifest.
Keep access control with the host and require isolation where the
consequences demand it.

A lost caller can reconnect to the recorded outcome. Only proof that
nothing started permits a second launch of that operation. Route an explicit question to the main session.
Under `design@agents@worker-response` the adapter can retain text alongside
a failure. Keep that evidence without treating it as a settled report.
Bring an ambiguous marker to the main session for interpretation. For a surviving descendant, timeout, cancellation after
possible launch or other failure, keep the lease and name the take, slot,
scratch and diagnostic in the warnings of the run.
Check cancellation before allocation. The adapter can still report
that cancellation prevented spawning. Only a definite absence of launch
allows another attempt. A replay names the recorded launch identity and
diagnostic and looks up remaining leases by the operation key even if
the caller disappeared before recording the process identity. Callers
repeat them when they refuse the missing report.
The main session inspects the attempt, waits for or stops its activity
as authorised and then releases the matching take. A new investigation
needs a fresh operation. Never replay a paid launch to recover a report.
Release after a text answer or question ends a complete
exchange, or before launch when preparation fails. Leave the scratch
files for the existing pool retention policy. Report release problems
alongside the result so cleanup cannot turn a delivered answer into a
second paid request.

**Relies on:**

- `design@harnesses@worker-selection`
- `design@agents@client-readiness`
- `design@agents@worker-request`
- `design@agents@worker-response`
- `design@orchestration@evidence-selection`

### Deliver required reads and a catalogue of sources `##evidence-selection`

Select what a worker receives in pure logic from its role, the frozen
inputs and its declared report dependencies. Emit only required and
available items. Each has a label, a content digest as stable identity,
its content and a handling rule: required reads in full, or optional
sources consulted selectively. Reading obligation and persistence are
independent. The assignment's own materials are the required durable
input. Transcripts and local instructions stay scratch-only. Bind every
label, the order, the handling and every digest into the launch input.
Recapture scratch-only sources from their originals on resume. A missing
original or a changed digest prevents reuse. Never depend on surviving
scratch to reconstruct a report. A worker reply itself persists, including
a rejected answer sent to a repair attempt. Instruct workers to leave
private details out of replies. Scratch-only delivery cannot redact what
a worker quotes.

Write numbered ordinary files in the worker's scratch with generated
names. Escape labels in a short catalogue that lists required reads apart
from optional sources. Name the pinned commit and warn that a retained
build may hold an earlier experiment. Leave the shared working conditions
and paths to `design@agents@worker-conditions`. Injecting every source
burdens unrelated readers and leaks hints:
`rejected@orchestration@every-source-in-the-brief`.

| Assignment | Required | Optional |
| --- | --- | --- |
| Seed review and search | Every assignment material | None |
| Cold reader | Scope with task and standards | None |
| Specification first | Scope and external originals | None |
| Change | Scope, messages and patch | Specifications, grounding, sessions |
| Agent text | Change inputs and the local pair | As for change |
| Grounding | Change inputs, specifications and grounding | Sessions |
| Transcript | Change inputs, frozen findings and dispositions, sessions | Specifications and grounding |
| Audit and application | Scope, inventory or changed subjects, history, local corpus | None |

Select a review step by its subject first, then its access of
`design@orchestration@review-scope`, then the agent-text step id. Give prerequisite reports only to their declared
dependants. Main judgements launch no worker. Cold and specification
readers are told to avoid discussion, reports and Git history that
reconstructs the solution even when present in the checkout. This
boundary relies on the reader's conduct.

**Relies on:**

- `design@orchestration@review-scope`

### Separate selection and collection from launches `##grounding-recovery`

Reserve a Read to collect independent seed review against the saved
selection. Keep its three sections as the source for a main-session
question. Check the original proposal again before applying an answer.
A reasoned ruling may revise selection while retaining the original work
and revision. Reserve one Read per resulting partition for the report
set of `design@orchestration@search-input`.

Give each invocation its own Launch under
`design@orchestration@worker-invocation`. Within one search, role,
partition and round locate its operation on restart. A Read can be
repeated after interruption because it only collects a delivered report.
It cannot authorize a duplicate worker. Keep the failed report and give
the assigned role the same evidence, prior response and verifier
diagnostics for one automatic repair. This is a new process. After a
second rejection ask the main session for direction before another
attempt. A worker question also suspends the activity. Continue with
its reply and the attributed decision in the next invocation.

Inspect concerns and questions independently of presentation. A subject
view requires current checks for every partition against one projection.
Keep the original materials available by digest within the selected Work.
A changed selection invalidates derived evidence even if the caller
later restores the old files.

Allow a second repair only after explicit direction. A third rejected
report stops the search with the diagnostics. In a live run an independent
worker found the missing bound in the earlier transition table. A worker
also shortened two quotations, one by a colon. Returning the diagnostics
to the assigned role allowed verification to proceed. Preserve all
delivery events under `design@agents@worker-response`, including for a
successful report, independently of the plain text accepted for checking.

When a launch cannot be reconciled, surface a blockage with its identity
and investigation path. No report can stand in for proof that an earlier
launch had no effects. A replacement search requires a new request.

**Relies on:**

- `design@orchestration@search-input`
- `design@orchestration@worker-invocation`
- `design@agents@worker-response`

### Account for what a light verdict requires `##answering-light-demands`

On a previous branch an agent compared 144 distinct light verdicts with
the diff and messages and judged 17 unanswered, 94 answered and 33 free
of demands. Repeated readings and one assurance covering every light
line had let omissions through. In another search even reading about
230 light lines whole left two demands unanswered. These observations
led to `design@orchestration@search-demands`. A separate cost-parts file
would preserve a list but another pass would still have to connect it
to the affected work and repairs.

Keep each substantive requirement with its originating reference and
report in the Work ledger. A disposition names the concerns it answers,
its reason and its source under `design@work@concern-history`. Open items
survive views that omit the line entirely. A shared repair can settle
several items. The main agent still judges coverage, including whether
a searcher missed a demand in the first place. Review against the work
can catch those omissions.

**Relies on:**

- `design@orchestration@search-demands`
- `design@work@concern-history`

## Independent verification

### Review the whole committed change `##review-scope`

Capture a review from a clean project at the Git checkout root. Reject
hidden index entries, replacement refs, shallow review history, ambiguous
or abbreviated baselines and an empty commit range. Require exactly one
best common ancestor. Picking one of several would silently decide which
edits a reviewer must see. Recheck both endpoints after gathering the
commit ids and messages, complete net patch and tracked paths. Include
deletions, binary patches and both sides of moves. A gitlink identifies
only a pointer, with no claim about the other repository's content.
Reject paths that cannot survive the evidence format.

Use the observations of `design@methodology@review-axes` for the
responsibilities. Every assignment needs the pinned head and the scope
it judges. Keep cold readers away from discussion, prior findings and
the answer the author intended. Supply the actual standard and task,
without a narrative claiming what the tree contains. Transcript readers
need the public exchange to check lost work, fidelity of facts and rulings,
and actions the owner was due to hear about. A conversation start must be
confirmed independently of a provider session id.

**Relies on:**

- `design@methodology@review-axes`

### Audit an existing surface independently of a diff `##audit-scope`

Select one full axis on a committed tree. Inventory the corpus, then
identify exclusions individually with reasons. An audit needs no branch
changes. A review of the same head cannot stand in for one. Keep the
record groupings, shared calibration, independent verifiers and cross-check
of audit guidance. The workflow audit instead applies
complementary lenses to the complete corpus. Preserve adversarial checks,
independent clustering and review of repairs. Keep the prerequisites of
each assignment explicit so a missing, blocked or superseded assessment
cannot disappear into a summary.

A pass ends at main-session judgement. A worker cannot settle its own
findings. Review the committed application separately, including removed
tripwires. An application check alone gives no new full-corpus assessment.

### Preserve the difference between a report and a judgement `##verification-pass`

Apply the separate coverage requirements of
`design@orchestration@review-scope` and `design@orchestration@audit-scope`.
A pass records one read per required assessment or main ruling. Rebuild
the assignments from the saved evidence before continuing. Compare the
commit, baseline, standards, selected subjects and supplied evidence
before launch and publication. Losing the ability to reproduce a scope
invalidates its coverage. Keep the original reports and every concern.
Check a repair in a new pass. Reusing an apparently unaffected report
would require knowing that the repair changed none of its premises,
including those the reader found outside the assignment.

Give each dispatch a separate recoverable launch under
`design@orchestration@worker-invocation` with the evidence of
`design@orchestration@evidence-selection`. Before another allocation look
for leases bearing its name. An interrupted take may have no process
receipt. Report all matches and leave the checkouts and scratch for
investigation. A matching name proves neither ownership of every file
nor termination of a process. Main checks the work, consults other
agents where useful and asks the owner before irreversible decisions.
Replaying an interrupted read is safe using its existing attempt.
The launch still needs independent evidence before repetition.

Require the scope and assignment key, exact coverage, inward checks,
outside investigation, findings and explicit gaps. A missing required check
or evidence that could change the verdict suspends the assignment. Keep
other limits visible in the outside report. In a documentation trial both
worker adapters returned the absence of a runtime trial as missing coverage
of textual consistency. A reader chooses the history lookups and targeted
experiments its judgement needs. The implementer owns routine verification.
A passing test today cannot prove an earlier run happened. The main session
still examines these limits and can require a separate check when the
change makes an operational claim.

Retry a formatting
failure once with the report and diagnostic. A partial reply, question
or missing evidence needs a main ruling before a new worker. Bound the
whole assignment to three attempts. Keep findings in a parsed report
with gaps even when the next reader finds none. Two identical replies
owe two distinct rulings. The question and original report stay available
for checking malformed replies and omissions.

At each judgement read the reports and decide every finding on evidence,
grouping by repair where appropriate. A decision needs explicit subjects,
respondent, grounds and a source. Reopening retains earlier dispositions.
An answered question cannot settle another obligation. Closing readers
receive the prior reports and dispositions alongside the selected
transcripts. Treat a captured endpoint as a coverage limit. Inspect
later actions and sessions before claiming the whole exchange was read.
No count of structurally complete reports establishes that a reader
looked far enough or that the owner authorized an action.

Freeze the resolved baseline tip as well as the merge base. A branch
can move independently without changing the patch at all. Give the
reader deriving cases from an external standard its own original files.
Including all grounding would disclose the proposed solution.

Local instructions may contain machine details. Accept a deliberate
before and after pair for the agent-text reader alone. Bind both by
digest and separate their scratch files from transcript evidence even
when both are present. A checkout alone cannot show an untracked change.

Freeze the prior dispositions for a transcript step at its first
reservation. Otherwise resolving a gap's accompanying finding changes
the inputs of the very attempt that raised it. Preserve newer rulings
in the journal and include them in the next independent transcript step.
Check scope again before every repair, even an automatic format retry.

**Relies on:**

- `design@orchestration@worker-invocation`
- `design@orchestration@evidence-selection`
- `design@orchestration@review-scope`
- `design@orchestration@audit-scope`

## Independent investigations

### Keep each report with its assignment `##independent-investigations`

A search or review selects an ordered group of assignments. Publish the
selection and concurrency limit together. Each assignment has its own
conversation, so a question suspends only that branch. A reply to a
question names the exact exchange it addresses. A second delivery of
that reply cannot answer the next question.

Keep the process receipt, original replies, missing evidence and
interpretation separate. A failed exit can still leave an important
report. A clean exit can leave a question or no answer. Collect each
result as it becomes available, preserving selection order for the
combined report. A complete group still calls for judgement about
what the reports establish.

Keep the delivered prompt and selected input bytes with the attempt.
Publish a separate inventory of voluntary supplements after the worker
stops. A missing attachment can limit an investigation without erasing
the reply. A continuation receives only selected files from the prior
exchange in fresh scratch. This lets a reviewer repeat an experiment
without carrying forward an altered checkout or overwriting the first
reproducer.

A partition focuses attention. Only a request for an individual
classification requires a section per assigned entry. Bind that check
to the selected identifiers in the original brief and the investigation
format version. Changing the validator incompatibly requires a new
version. Keep a worker's local check independent of the reviewed
checkout by copying the invoking executable into that attempt's scratch
with its command prefix. A rebuild can replace the original path.

Collect the actual bytes after the worker stops, even after a successful
local check. Preserve invalid drafts for correction and only combine
complete reports in selection order. The check can establish that every
heading has text. It cannot establish that the classification was sound.

### Recover from durable requests `##coordinator-recovery`

Elect a temporary coordinator with an operation lock released on exit.
Each independent runner still claims before launch. A replacement can
encounter both running workers and unclaimed assignments. It can start
the latter and reconcile the former without repeating a paid request.
A coordinator that finds nothing more to do releases its lock before
checking the revision again. Otherwise it can miss an answer published
just as a competing coordinator observes that the lock is held.
