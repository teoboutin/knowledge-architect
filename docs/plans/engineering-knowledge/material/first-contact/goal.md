# Foundations review of `goal@common-development-workflow`

Subject: the one uncommitted goal in `docs/goals.md:159-173`, over 5ece2728f.

## Verdict

The goal is faithful and should be adopted as worded. I found no change of
purpose that needs another owner ruling. Two readings need to be settled in
the workflow design that follows (Q924), and one open issue should
cite the goal.

## Fidelity

The text matches the Q922 proposal word for word (compared with whitespace
normalised). The owner answered "yes I think it clearly transmit my intent here".

| Owner's statement (message 75728) | In the goal |
| --- | --- |
| "make it uniform and default behavior of target projects" | "familiar way to work across projects", "rely on common ways". "Default" is not carried. See finding 1. |
| "otherwise I have to redefine the procedures" | "without having to maintain their own versions of the procedures" |
| Git use, gates, merge, worktree sharing | The five outcomes |
| "allow concurrent sessions to work from this checkout" | "Start concurrent work from the same checkout" |
| "including the merge conditions" | "Establish whether a contribution is ready for integration" |
| Linear history "debatable" | Absent. Q923 keeps it as an assumption. |

Git commands, worktree layout, linear history and the gates library are left
out on purpose. The proposal said so before the owner accepted it. Release is
also absent, consistent with Q924 leaving it a possible separate subject.

## Does it earn a separate goal?

Yes. Suppose every project had excellent procedures of its own.
`goal@usable-development-methods` would be satisfied and the owner would still
want this. `goal@common-verification-gates` covers commonality within one
project, for a tool usable without the methodology.
`goal@branch-work-shaped-for-review` covers whether a person can follow the
changes, while the second outcome here covers a shared way of preparing them.

It also changes a downstream decision. `design@knowledge-architect@shared-product-scope`
says a recurring task "does not by itself commit us to shipping it". The goal
supplies that commitment for these five activities.

## Findings

### 1. The goal does not say what a project's adaptation does to the common way

Consequential for the next design. Not a blocker for the goal.

`goal@usable-development-methods` and `goal@project-specific-capabilities` let
projects adapt the shared methods. The new goal has contributors "rely on"
common ways. Consider a project whose host uses a merge queue, or whose
institution requires a named approver.

| Reading | Consequence |
| --- | --- |
| A supported default | The project states its departure and contributors follow it. |
| A uniform condition of adoption | The project fails to meet the workflow until it conforms. |

The owner's word "default", the two sibling goals and the opening's
"preserve the owner's authority" all support the first reading. The owner
also spoke of "requirements" and of once requiring linear history, so a
designer could reach the second from the discussion.

The delivery rules leave the case open. The handbook reference says an addition
"cannot remove a shared passage" but may identify a "technique the project
replaces". Departing from an essential responsibility needs an owner ruling.
A shared operational convention is neither clearly a technique nor clearly an
essential responsibility. An adopter could therefore receive the shared
integration steps followed by a local contradiction.

Suggested response: have the workflow design say which parts a project may
replace, how the departure is shown where the contributor acts, and which
responsibilities survive it. If the owner wants the reading visible in the
goal, one sentence would do. That is optional.

### 2. This repository's integration authority must not travel with the shared procedure

Consequential for the next design. The goal's wording is sound.

"Under the project's authority" protects adopters. The risk is in extracting
the procedure. Point 4 of `.knowledge-architect/guide.md` says to proceed to
merge "without asking again". That is a standing permission from this
repository's owner, recorded in `design@knowledge-architect@owner-reservations`.
Copied into shared text, it would let agents merge in a project whose owner
reserves every merge.

Setup already asks adopters who decides on "pushes and merges". The shared
procedure should depend on that answer and say what to do when it is missing.

Similarly, readiness is wider than a passing command. The open issue centres
on `cargo --locked x gates --merge-ready`. Independent review, unresolved
owner questions and local approvals also bear on readiness. The goal lists
verification and readiness separately, and the design should keep them apart.

### 3. The tracking issue does not yet cite the goal

Small follow-up.

The issue `the-branch-and-merge-procedures-are-not-yet-a-fixed-part-of-the-workflow`
grounds its importance in shared-product-scope alone. Citing the new goal
there would lead a designer to the actual commitment.

I had also found `first-contact.md` still presenting the separate goal as an
open question. The author updated it during this review. The new text records
Q922 to Q924 consistently with the discussion, and it asks the design to
distinguish what contributors can count on from "what the project must
decide". That is the right place to settle finding 1. I read only that
diff, not the new sections on init and rereading methods in any depth.

## Counterexamples tried

| Case | Result |
| --- | --- |
| Project that merges with merge commits | Outside what the workflow assumes. The goal should not be read as promising it support. `assumption@linear-development-history` already says when to reconsider. |
| Mixed-language or custom gates | Fits. The way to run verification is common and the project's checks remain its own. |
| Project using only the gates or history tools | Fits. The independent tools section requires no methodology. The design should not make these tools depend on the common workflow. |
| Local fast-forward or pull request with CI | Both fit. The goal prescribes neither. |
| Project that stays on an older release | Fits if improvements arrive on a deliberate upgrade. An upgrade that changes merge conditions should make that visible to the owner. |
| Project initialised without `--rust` | Gets the documentation layout alone, so no common gates command. This is an implementation gap, related to the owner's still open remark about making Rust the default. |
| Harness that already isolates sessions | Fits. The outcome is concurrent work, with no worktree command required. |

The goal is not yet fulfilled. The opening of `docs/goals.md` allows for that,
and the two branch workflow issues make the gap visible.

The opening of `AGENTS.md` still gives a fair idea of purpose and users. I see
no need to change it for this goal.

## Gaps

- The owner refers to an "earlier mention" of uniform procedures in AGENTS.md
  or another file. The excerpt does not include it and I did not locate the
  original annotation. I relied on the restatement in message 75728.
- I read the supplied excerpt, not the full session. It ends at message 75872,
  so I cannot exclude a later qualification.
- I compared earlier goals from the parent of b587c252d selectively, reading
  the workflow, owner, adoption and shared-tool files. The adoption goal there
  made linear history a condition of a target project. Its present form as an
  assumption agrees with Q923.
- I ran no gates or checker, as instructed. Nothing here shows how agents will
  behave under the goal.
