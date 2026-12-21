# Operation storage

## Commit decisions with their effects `subject:driver-checkpoint`

The coordinator can disappear after making a decision. If it saved the
decision first, recovery could overlook the action. If it saved the action
first, recovery could dispatch again. Compare the project, operation,
driver, format version and revision in one immediate SQLite transaction.
Publish the next checkpoint, the consumed attempt markers and the requested
exchanges or retries together. A lost commit acknowledgement calls for
inspection. Identical briefs can represent independent investigations, so
content equality cannot recover request identity.

A driver owns its encoding. Unknown versions block advancement while
execution can still show attempts. A separate application identifier
and schema version protect the database itself. Initialize only an empty
database. Never infer pending operations from the older Work database.

## Serialize requests to one native conversation `subject:conversation-order`

Keep observations apart from the checkpoint. Updating one shared snapshot
would make a coordinator and every independent runner compete to replace
the same data. The local conversation identity exists before the harness
responds. A request to allocate a handle can fail before the harness
recognizes it. Only a matching confirmation permits continuation. Within
a conversation, only the last incorporated, stopped attempt may have a
successor. A retry keeps the original exchange. New instructions start
another position.

Keep the native handle unique within its harness. Two test workers
reported the same session ID during a sandbox probe. Rejecting the
second binding as a storage error stranded its checkout because replay
encountered the same conflict. Report a gap and retain the capture so
collection can finish without granting continuation on someone else's
conversation.

## A claim can outlive its runner `subject:conditional-launch`

One update records a runner and unique scope only for an unclaimed attempt.
Only its successful caller may proceed. The recorded claim proves neither
delivery nor failure. A timestamp cannot exclude a delayed runner. Require
external evidence of termination before retrying or recording release of
the corresponding lease. Establishing that evidence belongs to supervision.
A lost reply alone cannot justify a second paid launch.

## Seal output before incorporating it `subject:collection-boundary`

Save immutable bytes outside database transactions. A repeated observation
identity must carry the same fact. Equal bytes from separate observations
remain separate. Persist the answer independently of process exit and lease
state. Drain the capture before sealing the report so a late answer cannot
silently change the basis of an incorporated decision. Allow termination
and release observations after sealing. Recheck the report and count of
append-only observations in the incorporation transaction. If a reader
missed an observation, require a new decision from current evidence.

## Reserve worker capacity when claiming an attempt `subject:worker-capacity`

Count occupied attempts across the clone in the same write transaction
that grants a runner its claim. Parallel coordinators can both observe
the last free place before either commits. A per-operation limit can
reduce the share taken by one investigation. The starting clone limit
of twenty is an owner preference, open to tuning with local experience.

Cancellation blocks new dispatch. It does not show that an existing
process has stopped. Count a claim until termination is established and
any checkout lease has been released, even if its coordinator or runner disappeared.
A conversation awaiting judgement after cleanup occupies no place.
