---
kind: question
---
# When would sharing tentative observations between sessions justify the risk of stale guidance?

## Summary

Keep automatic sharing out of the initial activity journal. Revisit it if
independent sessions miss a useful warning or design idea while their work
overlaps. Deliberate retrieval of historical evidence remains useful separately.

## Details

### What

A suspected defect found on one branch might affect another implementation.
A tentative principle might help a concurrent design discussion. Compare
explicit lookup alone with a notice for an observation deliberately shared
with directly related work. In the latter design:

- Announce only the existence, provenance and subject of the observation.
  Leave the text and any interpretation for deliberate retrieval.
- Bound visibility automatically. Consider a short lifetime appropriate to
  concurrent work and optional earlier withdrawal. Reading a note must not
  renew it. Expiration ends notices independently of physical retention.
- Where possible show whether the referenced source changed or disappeared.
  Other dependencies can invalidate a claim even if that file is unchanged.
- Keep observations separate from maintained knowledge. Avoid requiring
  acknowledgements, individual dispositions or ongoing maintenance of notes.

### Why it matters

The owner recalls using autonomous harness memory in a small project around
February–April 2026 with frequent, extensive refactors. After about two weeks,
agents began mentioning removed classes and functions. Eventually a design
session produced a plan for an obsolete API without identifying a current
function, file or test. The owner disabled the feature and removed the notes.

The owner suspects that old notes about contracts and standing instructions
may have appeared authoritative. The delivery mechanism and the contribution
of model capabilities were not established. This experience motivates testing
what happens when the project changes without anyone updating a note.

### What would close it

Examine real overlapping work. Identify a missed discovery, what would have
changed and whether deliberate lookup or an ordinary issue could have served
it. Compare the benefit with irrelevant notices and the risk of obsolete
claims influencing an investigation. Examine a refactor that removes the
subject, a changed dependency and an expired notice. Decide whether to retain
lookup alone or specify the audience, lifetime and safeguards for sharing.

## Supplement

A database shared across contributors or machines is a separate possibility.
Wait for a concrete use that local evidence cannot serve before considering
the additional privacy, synchronization and access requirements.
