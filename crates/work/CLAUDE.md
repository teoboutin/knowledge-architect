# Work

Read `register@work@design` before changing persisted data. A change to the
serialized representation changes the bytes used by the concurrency check.
Keep a worker invocation outside every database transaction.
