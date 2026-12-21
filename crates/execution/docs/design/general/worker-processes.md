# Worker processes

## Separate the runner from its worker scope `subject:worker-scope`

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

## Drain output inside the worker scope `subject:worker-capture`

An ordinary pipe to the runner would break on runner loss. Use Bash
process substitution inside the scope and keep up to 16 MiB per worker
stream plus one overflow byte. Drain excess output so a writer can finish.
A missing completion marker or overflow means capture is incomplete.
Only complete records can establish a reply during execution. Replay a
final unterminated record only after complete capture. Retain the native
identity as soon as the adapter confirms it and preserve the reply even
when a later failure makes the result questionable. A recovered answer
cannot supply missing evidence of exit status.

## Bind checkout ownership to the attempt `subject:attempt-lease`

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
