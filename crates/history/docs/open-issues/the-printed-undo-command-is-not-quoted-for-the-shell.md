---
kind: defect
---
# The undo command `reword --apply` prints names the branch unquoted, so a branch name holding a shell character runs another command when pasted

## Summary

`undo` of `path@history@src/backup.rs` formats `git update-ref <branch> <old> <new>` with the
branch's full ref name as it is. git accepts a branch name holding `;`, `$(` or `|`,
so the line `reword --apply` prints after `undo:` runs a second command when a reader pastes it
into a shell. The triocfd tool quotes every command it prints, and its tests
`test_the_install_command_survives_a_hostile_branch_name` and
`test_the_apply_footer_survives_it` hold it; the port did not carry either.

## Details

### What

- The site: `undo(branch, old, new)` in `path@history@src/backup.rs`, `format!("git update-ref {branch} {old} {new}")`, called by `reword` in `path@history@src/reword.rs` for its `undo:` line.
  The ids are hex, and a backup ref's name is built from the branch's name, so the `backup:` line
  holds the same characters.
- Measured with git 2.53.0 in a scratch repository:
  `git check-ref-format --branch 'x;touch$(pwned)'` exits 0, and `git branch 'x;echo|id'` creates the branch.
- The text a command prints is declared no contract in `path@history@README.md`; the undo line is
  still meant to be run as printed.

### Why it matters

A reader who pastes the undo of a rewrite on such a branch runs whatever the branch's name holds,
which `design@history@old-head-kept` prints so that the move can be undone.

### What would close it

The undo line, and every other command a history command prints, quoted for a POSIX shell where a
name holds a character the shell reads, or the branch's name refused before any write where it
holds one; and a test over a branch whose name holds `;` and `$(`, shown to fail against the
current `undo`.
