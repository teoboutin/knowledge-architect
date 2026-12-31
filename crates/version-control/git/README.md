# knowledge-architect-git

What our tools ask of Git, and what they do through it. It is for someone
working on those tools. It is internal, per
`design@knowledge-architect@this-repository-s-consumer-interface`: a project
names `knowledge-architect` and never this crate.

| To | Where |
| --- | --- |
| List what a project holds, or ask its ignore rules | `path@git@src/listing.rs` |
| Read a commit's files or the staged ones, and stage generated files | `path@git@src/snapshot.rs` |
| Ask about the repository, a revision or uncommitted work | `path@git@src/repository.rs` |
| Find the lines that differ from a commit | `path@git@src/changes.rs` |
| Read a range of history | `path@git@src/history.rs` |
| Add, lock, clean and remove linked worktrees, and pool slots | `path@git@src/worktree.rs` |
| Read and write commits and trees, with no index | `path@git@src/objects.rs` |
| List refs, and move one only from the value it is expected to hold | `path@git@src/refs.rs` |
| Reword, split, drop, reorder, fold or rebase the commits of a range | `path@git@src/rewrite.rs` |

The API is at <https://docs.rs/knowledge-architect-git>.

## What a caller can rely on

- **A failure of Git is an error with Git's reason**, never an empty answer.
- **A path in a listing is Git's bytes**, never decoded.
- **A rewrite moves no ref.** It gives the new head, and its caller moves the
  branch.
- **The user's own ignore file does not count**, and neither do variables that
  point Git at another repository. `GIT_INDEX_FILE` does, so a pre-commit hook
  reads what its commit will record. Operations that belong to no commit, such
  as those on worktrees, refuse to run while it is set.

It needs Git 2.43 or newer, per `design@version-control@git-floor`.

Why it is shaped this way is `register@git@design`. How Git itself behaves is
`register@version-control@grounding`.
