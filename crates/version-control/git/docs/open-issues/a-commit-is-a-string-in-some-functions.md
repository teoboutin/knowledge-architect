---
kind: opportunity
---
# A commit is a string in some functions and an `ObjectId` in others

`commit_of`, `rev_list`, `branch_commits` and `rev_parse` return strings, and `commit_message`
takes one. The rest of the library uses `ObjectId`. Callers in `history` and `check` parse the
string again, each with its own error for a case that cannot happen.

A reviewer noticed it in December 2026. Nobody has reported a wrong result from it.

## Leads

- Returning `ObjectId` from `commit_of` would remove most of the conversions.
- There are three ways to resolve a revision, `commit_of`, `resolve_revision` and `rev_parse`. The
  last is the only one that answers that nothing has the name.
