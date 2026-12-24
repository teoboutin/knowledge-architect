---
kind: question
---
# Should a project be able to turn off linear history?

`assumption@linear-development-history` holds for every project that follows our workflow. On 21 December 2026 the owner called it the only debatable
requirement on how the work is done. "TBH it could be an option in manifest that adds corresponding instructions, if that
feels like excessive requirement."

## Why it matters

A team that merges with merge commits cannot use the shared procedures as they are. Nobody has asked for it yet. The owner's reason for one way of
working is that otherwise each project writes its own, per `goal@common-development-workflow`.

## What to consider

- Which procedures change? Contribute, the gate `rebased`, `commits` and the rewriting commands all assume one line of commits.
- Would a replaced procedure under .knowledge-architect/handbook-src/ be enough, without an option?
- The owner would accept a contribution that supports other histories if it does not conflict with the rest.
