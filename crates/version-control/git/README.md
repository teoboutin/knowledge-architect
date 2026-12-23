# knowledge-architect-git

A library that wraps git for the tools of knowledge-architect: the checker of a project's documents
asks git through it today, and it holds the operations the linked worktrees knowledge-architect's tools keep need, the objects, refs and rewords a rewrite of a branch's history needs, and the clean tree the gates library's gate `clean` asks of git. A project that uses knowledge-architect names the packages
`knowledge-architect` and, for its gates, `knowledge-architect-gates`, which depend on this one, and never names this crate. It is internal, not intended for use outside knowledge-architect, per
`design@knowledge-architect@this-repository-s-consumer-interface`; its API is at
<https://docs.rs/knowledge-architect-git>.

## What it asks

- **The walk's listing**: every entry git tracks, with its kind read off the mode the index
  records, and every file git neither tracks nor ignores; and the files git tracks that its ignore
  rules also cover.
- **The ignore rules**: one `git check-ignore` batch for every path a caller names; whether git
  ignores one path; and whether the `.gitignore` files alone cover one path, whatever the index,
  the clone's exclude file and the clone's case folding say. `anchored_ignore_rule` also checks for the exact rule in the local file.
- **The dates of a listing's last change**: one `git log` over the directories named.
- **History**: the revisions of a range, a revision's object name, a commit's message, the commit a
  revision names, the paths a commit and the work tree differ by, untracked ones included, the
  main worktree's path.
- **A snapshot**: the entries, blobs and blob bytes of one commit's tree, or of the tree git's
  index would commit, read from git objects alone.
- **The index**: whether it differs from HEAD, its unmerged paths, and the one locked write that
  stages generated files.
- **The worktrees**: the verified principal checkout and linked registrations, including locked and prunable entries, through `registered_worktrees`; the repository's common directory, which fails with git's reason where git
  cannot say; a directory's path from its worktree's top; a linked worktree added detached at a commit, detached at another, asked whether its
  tracked files differ from HEAD in its work tree or its index, asked for a commit its HEAD
  reaches past a given commit that no ref reaches, and cleaned of the untracked files no ignore rule covers; the paths of a worktree that are not clean, as `git status` lists them, and its index entries marked assume-unchanged or skip-worktree, which `git status` does not report; a path in its git directory; its lock, an exclusive create of the
  `locked` file git reads, in the directory git names, its holder and its removal; a worktree
  removed without `--force`, and the records of removed worktrees pruned.
- **Objects**: a commit object read raw, or built from bytes the caller holds, every header and the message kept, its parents read from
  the object whatever a replace ref or a grafts file says; a commit written back, its signature
  headers dropped once its bytes change; a tree's own entries; a tree written level by level over
  a base tree, with no index.
- **Refs**: a ref moved by compare-and-swap, created only where it does not exist, under a free
  `-<n>` suffix where asked, or deleted at an expected value, each writing the ref it names and
  never a symbolic ref's target; the refs under a prefix, with each one's object type and the
  target of a symbolic ref; the branch HEAD is on, or none where it is detached or a symbolic ref
  to a ref outside `refs/heads/`; the full name of the ref a revision names; when a ref last moved,
  from its reflog; the objects a notes ref annotates.
- **Rewrites**: every refusal of a reword read from the commit objects alone, with no git: a range
  with no commit, a commit whose one stored parent is not the commit before it, the base for the
  first, a message holding a NUL byte, a named commit outside the range; the first commit whose
  new object git's own object check refuses, each new object hashed and none written; the messages of such a
  range replaced over its base, every tree kept, nothing written while any refusal holds, with the
  new head and each commit whose signature was dropped. No ref moves: the caller moves the branch.
- **The merge replay**: one commit merged onto a new parent by `merge-tree`, with the paths in
  conflict; a range replayed in a new order, or onto another commit, and fixups folded into their
  targets, each step's tree read from the merge and every refusal answered before the first object
  is written, with each commit whose signature was dropped; the paths two commits' trees differ by,
  and a commit's patch id. No ref moves: the caller moves the branch.
- **The working tree after a move**: the index and the working tree brought from the old tip to the
  new one, whether a worktree is clean, untracked files included, and its untracked entries, an
  untracked directory as one entry. Git's version, read once by each caller that needs a floor.
- **More history**: the merge base of two commits, or none; the blobs a range adds, with their
  sizes, each path and the commits that write them there; the commits of a range with their
  parents; the commits only one tip reaches, read from the stored parents whatever a replace ref or
  a grafts file says, every ref and worktree HEAD outside a prefix counted as a holder, the HEAD
  of a worktree git marks prunable left out; the top of
  the work tree a directory lies in, and whether the clone is shallow; a revision resolved once, to
  its commit and the full name of the ref it names.

## What it needs and guarantees

- **`git` 2.38 or newer on the path** to read blobs: they are read with `cat-file --batch -z`.
- **`git` 2.30 or newer** to resolve a revision to one commit and list the paths changed since it:
  `rev-parse` reads `--end-of-options` from 2.30.
- **`git` 2.31 or newer** for the common directory, a path in a worktree's git directory and a
  worktree's lock: `rev-parse` reads `--path-format` from 2.31.
- **`git` 2.36 or newer** for `registered_worktrees`, which reads `worktree list --porcelain -z`.
- **`git` 2.40 or newer** for the merge replay, `merge_tree`, `replay` and `fold`: every step runs
  `merge-tree --write-tree --merge-base`, whose `--merge-base` is new in 2.40. Each asks the version
  first, and refuses an older git naming the floor.
- **A project inside a git worktree**, whose `.git` sits at or above the directory it is given,
  for every question but whether a directory is inside one and the creation of a repository.
- **Every invocation runs from the directory it is given**, with the per-user ignore file pointed at
  the null device, without the variables that point git at another repository, and with
  `GIT_INDEX_FILE` kept, so a pre-commit hook reads the index its commit records. The worktree
  operations, `update_worktree`, `worktree_clean`, `untracked_entries` and `hidden_index_entries` refuse to run while `GIT_INDEX_FILE` is set,
  before running anything, since they belong to no commit. Every invocation that writes an object
  or a ref, and `update_worktree`, runs with `gc.auto=0`, so no write starts a `git gc` in the
  caller's repository.
- **A failure of an invocation a verdict depends on, such as a listing, is an `Err` carrying
  what was run and git's reason, never an empty answer.** The dates of a listing's last change
  and the main worktree's path answer nothing where git cannot say, since no verdict depends on
  them.
- **A path in a listing is git's bytes**, never decoded.

Why it is shaped this way is `register@git@design`.
