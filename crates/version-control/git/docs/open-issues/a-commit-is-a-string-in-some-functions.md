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
- There are three ways to resolve a revision. Look at
  `issue@git@rev-parse-answers-none-for-every-git-failure` at the same time.
