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
