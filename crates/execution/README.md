# knowledge-architect-execution

Durable checkpoints for independent worker operations. This internal library
stores requests and observations. It does not launch a process.

Use `Store::open` to initialize the execution database in the operations
directory described by `path@local-state@README.md`. Use `Store::existing`
for inspection. Keep the directory intact when changing versions or
recovering after a crash. A missing result can mean a worker already ran.

1. Publish the assignment bytes. Submit the initial driver state and actions
   together. Save the operation identity. Discover recent requests by session
   if a caller lost it. Submitting again starts a separate investigation.
2. Launch only on a successful claim with a unique supervision scope.
   Persist observations as they arrive. Drain output before finishing the
   report. Retry failed writes with the same observation identities.
3. Read the checkpoint and attempts. Commit decisions, the snapshots consumed
   and any new actions together. Reload on conflict. A retry or continuation
   also requires evidence that the earlier runner cannot launch or continue.
4. Keep a lease until the process tree has stopped and collection is safe.
   Recording a release describes what the supervisor did. It cannot release
   a checkout itself.
