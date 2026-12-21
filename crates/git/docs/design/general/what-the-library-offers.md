# What the library offers

## The library depends on no crate that brings the model's parse into a tool's build, and reads no project document through that parse `subject:the-library-brings-no-parse-of-the-model-into-a-tool-s-build`

`path@git@Cargo.toml` declares no dependency on a crate of knowledge-architect, and no function of
the library reads a project's documents, the manifest among them. The nearest rival, a library that
reads the manifest to find a project's root, puts the model's parse into the build of every tool
that needs git: the cost of the checker's dependencies in that build, which
`design@knowledge-architect@git-crate` argues the crate apart to avoid. No test holds the absence of
the dependency: the two tests of `path@testing@tests/dependency_rules.rs` judge the tools over the
record and the crate `testing`, and neither reads this crate. Whether the library also knows nothing
of the workflow is argued by no head, which
`issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head` holds.

- `relies-on` `design@knowledge-architect@git-crate`

## Locking a worktree is a function of the library, though no git command writes its lock `subject:lease-file-owner`

`lock_worktree`, `worktree_lock_holder` and `unlock_worktree` of `path@git@src/worktree.rs` lock a
linked worktree by an exclusive create of its `locked` file, read the text it holds, and remove it,
in the directory `git rev-parse --git-dir` names in that worktree, so the library never derives the
id git gave the worktree's record. git reads that file as the worktree's lock, as
`git worktree lock --reason` writes it, so `git worktree remove` refuses the worktree unless
`--force` is given twice, and `git worktree prune` keeps its record even where its directory is
gone. "Lock this worktree" is an operation stated in git's terms, so it
is one function of the library however many git commands it takes, zero included, per
`design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`. The create is exclusive, since
`git worktree lock` checks and then writes, so two callers can both pass its check: a second
`git worktree lock` on a locked worktree fails with exit 128, as running it twice on one linked
worktree shows, and that refusal says nothing of two that run at once.

The nearest rival, the caller writing the file under the common directory itself, puts the
knowledge of git's administrative layout outside the library that owns git.

- `relies-on` `design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`

## A disposable detached worktree is checked, reset, cleaned and removed by operations of its own, apart from the general worktree operations `subject:slot-operations`

`path@git@src/worktree/slot.rs` holds the operations on a worktree its caller has verified to be
disposable and detached. Each is stated in git's terms, so each is a function of the library, per
`design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`; the decision that a worktree is
disposable, and the checks of ownership and lease behind it, are the caller's.

| Function | What it does to the worktree |
| --- | --- |
| `slot_admin` | Returns the private Git directory after refusing a redirected or attached checkout, per-worktree configuration, an unfinished merge, rebase, cherry-pick, revert or bisect, a Git lock and a sparse checkout |
| `reset_detached_slot` | Resets the index where it hides entries, then checks the commit out detached with force, so the index and the tracked files match the commit |
| `clean_slot` | `git clean -ffdx` over the whole worktree, sparing one anchored and escaped pattern, the project's `target/`, then refuses if anything else is left |
| `remove_slot` | `git worktree remove` with `--force` given once |

Each choice serves one fact of git, measured or documented:

- A forced checkout leaves a modified entry marked `skip-worktree` in place, as a probe in a
  temporary repository showed, so the index's hidden entries are reset before it.
- `-x` reaches ignored files and the second `-f` nested repositories. The exclusion is an ignore
  pattern, so it is anchored with `/` and its glob characters escaped: otherwise it would spare
  every directory of that name, or paths its prefix matches as a glob. The dry run after the clean
  holds the result rather than the pattern's reading.
- The clean removes the four variables that change how git reads a pathspec, as `clean_untracked`
  does, since its pathspec `:/` means the whole worktree only under git's default magic.
- git removes a locked worktree only under a second `--force`. One `--force` deletes the
  worktree's edits and keeps the lease of `design@git@lease-file-owner` binding, so a caller that
  leases the worktree after the remover's check still wins.
- `slot_admin` refuses an index or HEAD lock, and no step forces past a lock. Each operation
  refuses `GIT_INDEX_FILE`, per `design@git@index-file-variable-kept`.

The general operations of `path@git@src/worktree.rs` keep their conservative contracts for other
callers: `clean_untracked` deletes no ignored file, and `remove_worktree` passes no `--force`. A
feature worktree holds durable work, so no caller applies a slot operation to it. The nearest
rival widens the general operations instead, which would give every caller of a worktree
operation the slot's disposal.

- `relies-on` `design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`
- `relies-on` `design@git@lease-file-owner`
- `relies-on` `design@git@index-file-variable-kept`
