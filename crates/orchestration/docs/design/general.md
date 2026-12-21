# Design

## Independent investigations `group:independent-investigations`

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

For example, one reviewer can show that a change violates an agreed
requirement while another questions whether that requirement serves
users. Both can be right. Preserve the argument and the criterion
each used. A count of unresolved findings cannot decide readiness
because it loses the distinction between repairing a defect and
reopening the requirement.

Give workers their own checkout and tools. One smoke test exhausted
attempts requesting evidence and a consistency reviewer lacked Git access.
Making the main session relay each lookup spends its attention and delays
the investigation. Embedding every source in the prompt would also
expose readers to irrelevant material and bias an independent assessment.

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

### Give reviewers the brief at the revision under review `##review-scope`

A worker dispatched from a feature checkout needs the role its author
intended at the selected commit. The invoking checkout can be dirty and
the main branch can predate the change. Read the committed handbook at
the resolved subject, including project additions. Fail before dispatch
if the requested role is unavailable. The caller can supply explicit
instructions instead. Generation checks belong to verification of the
tree. Reassembling the role with the current tool would conceal what
was actually committed.

On reassessment keep the conversation, supply the new subject and
comparison, and identify changed role text. The original reviewer can
examine a repair against the reason for the finding. Choose an independent
reading when the original interpretation itself is in doubt. A fresh
replacement needs a self-contained request and selected earlier material.

**Relies on:**

- `assumption@cooperative-participants`

### Examine existing work without requiring a change `##audit-scope`

An audit can question an existing subject without a meaningful comparison
commit. Use the same assignment mechanism. Separate the question, the
starting material and the expected extent of investigation. In particular,
an inventory can support an exhaustive pass or focus an exploration.

### Recover from durable requests `##coordinator-recovery`

Elect a temporary coordinator with an operation lock released on exit.
Each independent runner still claims before launch. A replacement can
encounter both running workers and unclaimed assignments. It can start
the latter and reconcile the former without repeating a paid request.
A coordinator that finds nothing more to do releases its lock before
checking the revision again. Otherwise it can miss an answer published
just as a competing coordinator observes that the lock is held.

A lost runner can leave a live scope. Keep polling until it stops,
even if it is the only active assignment. Treating this as a terminal
error stranded queued assignments and left the checkout leased.
The attempt timeout includes waiting for serial preparation and the
preparation itself. Allow for both when sizing a batch.

A worker may have no build of the assigned revision. For reviews and
searches requesting journal access, give the worker a `./journal`
helper in scratch that runs read commands from the launch
directory with the embedding arguments. On this project the binary
refuses to run from another checkout. The installed Codex sandbox also
hid the supervisor's process directory in a shell probe. Copy the
running executable into scratch before dispatch and discard it when
the runner exits. A killed runner can leave that copy until scratch
is pruned. Follow-ups receive their own.
