---
kind: observation
---
# The guard on redirected directories has not been run on Windows

The pool refuses a directory of its own that leads elsewhere, so that a prune or a reset deletes nothing outside it. `unredirected` in
`path@worktree-pool@src/pool.rs` has separate code for the redirections of Windows. Clippy compiles it there. No test runs it, since
the four that try a redirected directory make their link with the function for Unix and are left out.

`design@knowledge-architect@platforms-served` supports development on Linux alone, so little depends on it today.

## Leads

The tests could use `link_dir`, described in `design@knowledge-architect@platform-skips`, and run on Windows in CI. Whether the guard also recognises a junction, which
is another kind of redirection there, has not been looked at.
