# knowledge-architect-history

The commands that rewrite a branch's git history and answer queries over it: today `list-large-paths`, the blobs a branch adds
at or above a size, each with every path it is added under, the commits that add it there, and whether HEAD still holds a file
at that path; `reword`, the messages of named commits replaced, every tree kept; `move-commits`, named commits moved after
a destination or the branch moved onto a new base; `squash-scattered`, named commits gathered into one or each fixup folded
into its target; and `backups`, the backup refs a rewrite leaves, dropped only where another ref holds their commits.

A project that uses knowledge-architect names the package `knowledge-architect` alone, whose binary `klarch` offers the
command `history`, and never names this crate; its usage is `path@cli@README.md`. It is internal, not intended for use outside knowledge-architect, per
`design@knowledge-architect@this-repository-s-consumer-interface`; its API is at <https://docs.rs/knowledge-architect-history>.

## Who it serves

We focus on substantial Rust and Cargo projects, including mixed-language
projects. See `design@knowledge-architect@development-scope` for the
conditions of the development workflow.
The Git history commands also work without adopting the workflow.

## What it needs

- **A git work tree**: the caller hands each command the top level of the work tree it runs in, and every path is named from
  there.
- **`git` 2.38 or newer** on the path, as `knowledge-architect-git` needs, and 2.40 or newer for `move-commits` and
  `squash-scattered`, whose merge replay refuses an older git, exit 2, naming the floor.
- **`GIT_INDEX_FILE` unset**: every command refuses to run while it is set, as under a commit hook, before it runs git. A
  program that asks git anything before it calls `run`, such as the top level it hands `run`, calls `refuse_index_file`
  first.

## What a program does with it

Call `run` with the work tree's top level, a `Command`, the base the project's manifest declares in `[project] base`, or
none, and a `TreeFixer`, the hook a rewrite that changes trees runs on each new commit, or none. It prints as it works and
returns its exit code.

- `Command::ListLargePaths`, with `ListLargePathsArgs`: the range is `merge-base(<base>, HEAD)..HEAD`, its base the
  argument's over the one handed to `run`, and the run is refused with neither. It prints the range, then each blob the range
  writes at or above the size, its paths, `alive` where HEAD's tree holds a file at the path and `dead` otherwise, and under
  each path the commits that write the blob there. It writes nothing, and exits 0 where it lists a blob and 1 where it lists
  none. `parse_size` reads a size as `--min-bytes` takes it, bytes or a K, M or G suffix for the binary units, and
  `DEFAULT_MIN_BYTES` is 512 KiB.

- `Command::Reword`, with `RewordArgs`: each commit named, a revision, with the file its new message is read from, byte for
  byte, a relative path read from the process's working directory; the range and the base as for `list-large-paths`. It
  admits uncommitted changes in the index and the working tree, and writes neither. Without `apply` it prints its plan and
  exits 0 where `apply` would succeed, 1 where it would refuse, writing nothing, no object included: a range that holds no
  commit, a merge commit in the range or a commit whose parent is not the commit before it, the merge base for the first,
  each read from the commit's own object whatever a replace ref or a grafts file shows, a detached HEAD or a HEAD that
  is a symbolic ref to a ref outside `refs/heads/`, such as a tag, a commit named
  that is not in the range, a new message that holds a NUL byte, that is empty, no byte but ASCII whitespace, that is
  the commit's own, or that is not valid UTF-8, a commit whose `encoding` header is not UTF-8, and a new commit that git's own object check refuses to
  write, such as one whose author line names no email, which the plan checks by hashing each new commit without writing
  it. With `apply` it writes the new commits, verifies
  them, creates the backup ref `refs/klarch-history/reword/<branch>/<UTC YYYYMMDDTHHMMSSZ>`, with the suffix `-<n>` where
  the name exists, at the old head, moves the branch by compare-and-swap, and prints the backup ref and the command that
  undoes the move; a failed verification exits 1 with no ref moved, and a move git refuses after the backup ref exists
  exits 1, the backup ref left and named.
- `Command::MoveCommits`, with `MoveCommitsArgs`, and `Command::SquashScattered`, with `SquashScatteredArgs`, change trees,
  by the merge replay, one `git merge-tree` per commit, with no checkout; they need git 2.40 or newer, and below it the run
  is an `Err` naming the floor. `MoveCommitsArgs` names commits with `Destination::After`, placed right after that commit
  in their range order, or none with `Destination::Onto`, every commit of the range replayed onto it. `SquashScatteredArgs`
  holds `Selection::Named`, two commits or more gathered at an `Anchor`, `Oldest` by default in the binary, with a
  `GatherMessage`: the named messages oldest first joined by one blank line, a file's bytes or the anchor's own; or
  `Selection::Fixups`, each `fixup!`, `amend!` and `squash!` commit of the range folded into its target by git's
  autosquash convention. `SquashScattered` refuses, exit 1, a new message its target's `encoding` header would misread: a
  file's as `Reword` refuses it, or text that is not plain ASCII taken from a commit that declares another encoding than the target. Both refuse, exit 1, a dirty tree, untracked files included, naming each path. Each step's merged
  tree is written as a commit no ref reaches, and the `TreeFixer` given to `run` writes that commit's generated files
  again: `TreeFixer::regenerate` answers a `Regenerated`, the new tree and the path of each generated file it wrote, or
  `FixError::Refused`, a refusal of the plan, exit 1, or `FixError::Failed`, an `Err`. A conflict whose every path is
  among the paths that commit's regeneration wrote is resolved so; any other stops the run, exit 1, naming the commit and the paths, as does a commit the rewrite would empty. Without `apply`
  the plan run writes objects no ref reaches; with it, the rewrite verifies the new commits against its plan, keeps the
  old head in a backup ref, moves the branch, brings the index and the working tree to the new tip, and prints the undo as
  two commands, the move of the branch back and `git read-tree -u -m <new> <old>`.
- `Command::Backups`, with `BackupsArgs`: every ref under `refs/klarch-history/` listed, each marked where it holds a commit
  that no other ref holds: no ref whose name, and whose target where it is a symbolic ref, lie outside that prefix, and no
  HEAD of a worktree, one git marks prunable left out, that is detached or on a branch outside it, each commit's stored parents read whatever a grafts file
  says; a ref
  there that is a symbolic ref, or whose object is no commit, is no backup ref, listed apart and never selected.
  `older_than_days`, which `parse_days` reads from `<n>d`, selects the
  backup refs older than n days by the time in their name, and `drop` the refs it names, each only where another ref holds
  its commits; a `drop` naming one that holds a commit no other ref holds refuses the run, exit 1, nothing dropped. With
  `apply` it drops what it selects, each only while it still names the commit listed; a failure after another drop exits
  1. It takes no base.

A run that could not answer is an `Err`, which the caller prints before it exits 2, no ref created or moved: a
`RewordArgs` that names no commit, a `MoveCommitsArgs` that names none with `After` or one with `Onto`, a
`SquashScatteredArgs` that names fewer than two commits or an `Anchor::Commit` that is none of them, a git older than 2.40
for a rewrite that changes trees, a base given by neither, a revision that names no commit, a message file that cannot be read, a commit named twice, a `drop` that names no
backup ref, a symbolic ref or a ref whose object is no commit among them, no merge base of the base and HEAD, which names two histories that share no commit and a shallow clone, and in a
shallow clone `git fetch --unshallow`, and any failure of git before a ref is created or moved, such as a failure to
write a new commit, whose objects no ref reaches, or the first drop of `backups`. **The text a command prints is internal, per
`design@knowledge-architect@printed-output-internal-unless-named`, which names none of it.**

Why it is shaped this way is `register@history@design`.
