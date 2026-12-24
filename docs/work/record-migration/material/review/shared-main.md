# Review of 823bd814d: integration with a local or a remote base

## Questions
1. Does each project reach the result (rejected push, conflict, moving base)? Can anything be lost?
2. Is the applicable case clear at each step? Extra reading for the local case? Cost of pushing first?
3. Do AGENTS.md, setup and handbook references, history, gates and changelogs agree?
4. Is the passage in design@methodology@procedure-replacement true and useful?

## Trials (in review-trial/ beside this file; every remote is a bare repository there)
- loc, base main, two worktrees: the second fast-forward was refused after the first landed. Rebase
  conflict resolved, landed, retired. Nothing lost.
- loc, then published, with a second clone: local main advanced, push rejected. Nothing lost. The text says
  "coordinate recovery" and stops.
- rem, base origin/main, second clone integrating before the start, before review and during review: stale check passed
  without a fetch, exit 1 after it. Two conflicts resolved, one push rejected, landed, retired. Nothing lost.
- The three-line push block run as one script after a rejection (block.sh): push rejected, then fetch and
  merge succeed, last line "Fast-forward", exit 0, although the contribution did not land.
- Local main holding an unpublished commit: push succeeds, then the fast-forward is refused. Contribution is
  published, the local commit is intact. The text does not cover it.
- base = "develop": the page still says "principal checkout on main", "whether main advanced".
  The parent edition defined "Main is the branch that `base` names"; this commit removed that sentence.
- Two remotes, base upstream/main: a bare `git fetch` fetched origin and left upstream/main stale. I tested the fetch,
  not a whole integration.
- `worktree feature feat --at origin/main` without a fetch started from the old commit.

## Agreement
- Setup, "Decide where contributions meet", still tells people with several clones to "adapt the checks
  and project instructions before starting". Setting base now does that.
- AGENTS.md (introduction.md) conditions its warning on "integrates changes locally", which a reader with
  a remote base cannot place. The worktree command (concurrent-work.md) names no fetch.
- Gates: `ancestry_hint` names `git fetch <remote> <branch>`, and the README says to fetch first. Agrees.
- History: `move-commits --onto origin/main` prints when the ref last moved. Agrees.
- Both changelogs carry the same text. `cargo klarch check` passes. The generated setup.md is current.

## Design passage
Thaum alone declares base = "origin/main" in its manifest. The gates of all three compare with it:
ventus/xtask/src/main.rs:51, rootpoint/tools/xtask/src/main.rs:66, thaum/tools/xtask/src/gates.rs:55.

## Not examined
Gates in a Rust project, a real host, protected branches, Codex. I read the owner's three projects
without running anything in them. The history commands were previewed, not applied.
