---
kind: todo
---
# A session that its harness misinforms about the machine has no reason to open the local notes

## Summary

Session guidance has a session read the private machine notes when machine details matter. A
session told something false about its environment does not know that they do.

## Details

### What

Session guidance, "Changes and exit", and configuration guidance, "Keep machine facts private", both
give that occasion for `path@agent-config@local.md`. On 2026-12-17 a session of this repository carried a
harness prompt describing another environment than the one it ran in. It opened the local notes by
chance, with no occasion of the guidance met as far as it could tell. Whether other sessions missed it is not established.

### Why it matters

The file can only correct a false belief if it is read before the belief is used. The present
occasion is judged by the very session that holds the belief.

### What would close it

An occasion the session can see, such as reading the file at the start where it exists, or a line of
`orient` saying that the principal checkout holds one without printing its contents; weighed against
the cost to each session.
