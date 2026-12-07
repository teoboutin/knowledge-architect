---
kind: todo
---
# A session cannot discard its own uncommitted draft of a path by restoring the path, nor amend the newest commit with its own staged repair

## Summary

The rule that no operation loses content bars a restore of a path that holds uncommitted content,
even where the content is a draft the session wrote and decided to throw away, which is the purpose
of the restore. An exception for that case is proposed, bounded by a check, before the command,
that the path holds nothing else.
A second case meets the same rule: an amend of the newest commit whose whole content is the
session's own staged repair, with nothing else uncommitted, which loses nothing and is barred as a
history edit with a dirty tree.

## Details

### What

`design@knowledge-architect@no-operation-loses-content` defines lost content as an operation after
which uncommitted content is held by neither the working tree, git's index nor a commit, and the
root `CLAUDE.md`, `## Git` point 2, lists `checkout -- <path>` and `restore` among the operations
barred while uncommitted changes exist in the tree. The exceptions that point admits, the finish of
a stopped rebase and `klarch history reword`, per
`design@knowledge-architect@history-edited-only-with-a-clean-tree`, are history edits, and neither
restores a path. Its procedure for a mutation that will need reverting stages the file first, so that the
revert does not depend on a restore; it holds only where the revert is planned before the edit.

The instance: on the branch that built `klarch transcript show --redact`, the agent repairing the
code after the review before the merge ran `git checkout crates/transcript/src/redact.rs` with an
uncommitted change in the tree, to discard its own draft of the user name's bound, while working on
the commit "[transcript] The user name is replaced as a final path segment too, at the end of the
text or before a character that cannot continue a segment". It reported the breach. The only content
lost was that draft; the previous commit held everything else, and the tree was clean after.

The second case: in the slice that added `cargo-reader`, P3 of the project file
2026-11-27-knowledge-architect-cargo-reader-slice, the session was repairing a one-line claim in the
newest commit after a review. The repair was staged and nothing else in the tree was uncommitted, so
`git commit --amend` would have recorded exactly the staged content and left the tree clean. The
root `CLAUDE.md`, `## Git` point 2, lists `commit --amend` among the operations barred while
uncommitted changes exist, per `design@knowledge-architect@history-edited-only-with-a-clean-tree`,
so the session committed it with `--fixup` and folded it by an autosquash rebase on a clean tree,
then checked the content diff and the commit count. That head's two reasons: a history edit that
checks out trees writes over working-tree content, which an amend does not, since it checks out no
tree; and with a clean tree `git diff <old-head> HEAD` verifies that the rewrite lost nothing. For
this case the proposed precondition is that, just before the amend, `git diff` shows nothing and
`git diff --cached` shows only the repair; the verification is then `git diff HEAD@{1} HEAD` equal
to that staged diff, and a clean tree after (an assumption the discussion checks against the
head's second reason). `klarch history reword`, the head's second exception, does not cover it: it
changes no tree, so it repairs a message, never content.

Both cases are one operation whose whole effect on uncommitted content is on content the session
itself wrote, to commit or to drop; one discussion can state that condition and its check once.

Losing the draft was the purpose of the command, so the content the rule exists to keep was not
at stake. The proposed exception: a session may discard its own uncommitted change to a path by
restoring the path, where, just before the command, it verifies that it will lose no more than it
intends: `git diff -- <path>` and `git diff --cached -- <path>` show only hunks the session wrote
since the path was last clean, and it says so; otherwise the rule stands.

The nearest rival, keeping the rule: the session reverts its draft by a reverse edit, which loses
nothing but costs a rewrite of the draft's region and can leave a part of it behind, or stages the
path before drafting, which a draft abandoned midway did not plan. What the rule guards against, a
path holding an earlier edit of the session not yet committed, another agent's change in the same
checkout, or the owner's, is what the precondition reads.

### Why it matters

The rule as written makes an ordinary discard a breach, so either a session spends a reverse edit on
content it means to drop, or it breaks the rule and reports it, as in the instance; a rule broken
for a harmless purpose teaches that it can be broken. It strains
`design@knowledge-architect@no-operation-loses-content`.
The amend case costs a fixup commit and a rebase per such repair, and strains
`design@knowledge-architect@history-edited-only-with-a-clean-tree`.

### What would close it

A design discussion under `skill@knowledge-architect-design` on its own branch that decides the
exception for each case, its precondition and its wording, and rewrites
`design@knowledge-architect@no-operation-loses-content`,
`design@knowledge-architect@history-edited-only-with-a-clean-tree` and the root `CLAUDE.md`,
`## Git` point 2, to it; or that keeps the rule for a case with its cost stated in the head, and
deletes this entry with that reason once both cases are ruled.
