---
kind: todo
---
# A review takes its grounding as files, though the Work of the search already holds them

## Summary

The scope file of `review` asks for the original work and the search evidence as paths. After a
`ground` both are stored in the Work, and the session writes them out again by hand.

## Details

### What

The `grounding` field of a review scope is a list of files relative to the scope file, read into
`Subject::Review` in `path@orchestration@src/review.rs`. A merge scope with the change `decision` is
refused without it: "supply the specification, original work and applicable search evidence for
informed reviewers".

On 2026-12-17 the session copied the work file of its search, and redirected
`inspect ID --subject SUBJECT` into another file, to supply them. That view is paged, so one redirected
call holds its first page alone, and with many open concerns the verdicts are on the second, per
`issue@orchestration@a-source-view-repeats-every-open-concern-before-its-answer`. The preview
accepted the file without them.

### Why it matters

A hand copy can leave out the verdicts, and nothing in the preview shows it. The informed reviewers
then judge the decision against evidence they were never given.

### What would close it

A scope that names a Work id of the clone as grounding and has the command read its work, rulings,
seed review, verdicts and closing sections whole, or an argument that a review must not read the ledger. With a
test that the material of the informed reader holds the verdicts of a search of several pages.
