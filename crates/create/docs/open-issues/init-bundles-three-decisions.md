---
kind: question
---
# Can readers find the Git preconditions under the title about repository creation?

`design@create@init-runs-git-init` explains when to create a repository,
why the version control options are restricted and why Git must be
queried before writing. A reader changing the preflight check may miss
the last explanation when scanning titles.

## Context

A reviewer of the pre-release fixes flagged the grouping. The original
report counted six other citing sites during work on the history commands.
It suspected that appending later choices to the existing account had
made it a common target for readers with different questions. It did
not examine every use. The distinction between supporting fewer version
control systems than Cargo and querying Git before writing is a useful
case to check.

## Why it matters

A search starting from the entry returns users of all three choices.
A contributor assessing one change needs to identify the relevant uses
and the consequences for the other choices.

## Leads

When revising or auditing this subject, compare what a reader changing
the preflight check and a reader adopting
a project need. Inspect incoming references with
`cargo klarch show design@create@init-runs-git-init`. Try a clearer title
or internal grouping before deciding whether separate entries would help.
Would a split make the behaviour of one invocation harder to understand?
Keep the subject together if that serves its readers. If splitting,
follow each citation to determine which explanation it needs.
