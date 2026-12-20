# Design

## Operation storage `group:operation-storage`

### Commit decisions with their effects `##driver-checkpoint`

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

### Serialize requests to one native conversation `##conversation-order`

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

### A claim can outlive its runner `##conditional-launch`

One update records a runner and unique scope only for an unclaimed attempt.
Only its successful caller may proceed. The recorded claim proves neither
delivery nor failure. A timestamp cannot exclude a delayed runner. Require
external evidence of termination before retrying or recording release of
the corresponding lease. Establishing that evidence belongs to supervision.
A lost reply alone cannot justify a second paid launch.

### Seal output before incorporating it `##collection-boundary`

Save immutable bytes outside database transactions. A repeated observation
identity must carry the same fact. Equal bytes from separate observations
remain separate. Persist the answer independently of process exit and lease
state. Drain the capture before sealing the report so a late answer cannot
silently change the basis of an incorporated decision. Allow termination
and release observations after sealing. Recheck the report and count of
append-only observations in the incorporation transaction. If a reader
missed an observation, require a new decision from current evidence.

### Reserve worker capacity when claiming an attempt `##worker-capacity`

Count occupied attempts across the clone in the same write transaction
that grants a runner its claim. Parallel coordinators can both observe
the last free place before either commits. A per-operation limit can
reduce the share taken by one investigation. The starting clone limit
of twenty is an owner preference, open to tuning with local experience.

Cancellation blocks new dispatch. It does not show that an existing
process has stopped. Count a claim until termination is established and
any checkout lease has been released, even if its coordinator or runner disappeared.
A conversation awaiting judgement after cleanup occupies no place.

## Worker processes `group:worker-processes`

### Separate the runner from its worker scope `##worker-scope`

Use a dedicated short-lived Linux runner process per attempt. It exits
after reporting or on an error, including a storage fault. A coordinator
or a waiting client may leave while the runner continues. The runner
checks for a systemd user manager before claiming and stays outside the
worker's transient scope. The scope carries a fallback runtime limit
because a lost runner can no longer enforce its timeout.

A successful exit can leave a descendant using the checkout. Conversely
a runner can die between spawning systemd-run and the worker entering
the scope. Recovery checks the runner's boot, PID and start time, revokes
a single-use permit consumed inside the scope, then checks for termination
under the same manager. This ordering prevents a delayed helper from
launching after a recovery check found no scope. A reboot excludes old
processes. Manager replacement within a boot needs investigation.

### Drain output inside the worker scope `##worker-capture`

An ordinary pipe to the runner would break on runner loss. Use Bash
process substitution inside the scope and keep up to 16 MiB per worker
stream plus one overflow byte. Drain excess output so a writer can finish.
A missing completion marker or overflow means capture is incomplete.
Only complete records can establish a reply during execution. Replay a
final unterminated record only after complete capture. Retain the native
identity as soon as the adapter confirms it and preserve the reply even
when a later failure makes the result questionable. A recovered answer
cannot supply missing evidence of exit status.

### Bind checkout ownership to the attempt `##attempt-lease`

Name the pool holder from the unique scope committed before allocation.
This lets recovery find a lease even if allocation never returned. Git
preparation runs before the worker enters its scope. If the pool holds
the lease but execution never recorded delivery, investigate whether
Git has finished before releasing that slot.

After delivery keep the take until collection and confirmed termination.
Serialize recovery of its physical unlock and release only the matching
take and slot. If a runner disappears between unlocking and recording
release, absence of the old lease lets recovery complete the receipt.
The slot keeps the build target for later assignments. Scratch belongs
to the take and remains available after release.

Run any requested build inside the worker scope after allocation.
Serialize these builds per operation with a file lock held during
the foreground command. Close the lock descriptor in the child so a
background process cannot extend the build lock. Leave Cargo its ordinary parallelism and the
slot's persistent target. A worker can start while another slot builds.
A failed prerequisite prevents the provider call. Keep preparation
output separate so build messages never reach the provider decoder.
Waiting for the lock and building share the attempt's time budget and
capacity reservation. This bounds the number of leases under load.

This assumes the provider assigns unique handles. The first binding
stands. If a collision occurs outside a fixture, investigate both
sessions before using either and start a replacement when identity
is uncertain. A helper's command list guides use. Workers have ordinary
shell access and need the isolation their operator chooses.
