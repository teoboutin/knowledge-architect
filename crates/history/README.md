# knowledge-architect-history

The commands that rewrite a branch's git history and answer queries over it: today `list-large-paths`, the blobs a branch adds
at or above a size, each with every path it is added under, the commits that add it there, and whether HEAD still holds a file
at that path.

A project that uses knowledge-architect names the package `knowledge-architect` alone, whose binary `klarch` offers the
command `history`, and never names this crate; its usage is `path@cli@README.md`. A Rust program that runs the commands
depends on it directly; its interface is at <https://docs.rs/knowledge-architect-history>.

## Who it serves

knowledge-architect serves one kind of project, a target project, defined by the five conditions of
`goal@serves-one-kind-of-project`, and asks more of it, among which that the project is a git repository; nothing is
guaranteed outside these conditions, or where an ask is not followed. The commands also run in a git repository that is no
target project, a repository with no manifest included, with no guarantee there.

## What it needs

- **A git work tree**: the caller hands each command the top level of the work tree it runs in, and every path is named from
  there.
- **`git` 2.36 or newer** on the path, as `knowledge-architect-git` needs.
- **`GIT_INDEX_FILE` unset**: every command refuses to run while it is set, as under a commit hook, before it runs git. A
  program that asks git anything before it calls `run`, such as the top level it hands `run`, calls `refuse_index_file`
  first.

## What a program does with it

Call `run` with the work tree's top level, a `Command` and the base the project's manifest declares in `[history] base`, or
none. It prints as it works and returns its exit code.

- `Command::ListLargePaths`, with `ListLargePathsArgs`: the range is `merge-base(<base>, HEAD)..HEAD`, its base the
  argument's over the one handed to `run`, and the run is refused with neither. It prints the range, then each blob the range
  writes at or above the size, its paths, `alive` where HEAD's tree holds a file at the path and `dead` otherwise, and under
  each path the commits that write the blob there. It writes nothing, and exits 0 where it lists a blob and 1 where it lists
  none. `parse_size` reads a size as `--min-bytes` takes it, bytes or a K, M or G suffix for the binary units, and
  `DEFAULT_MIN_BYTES` is 512 KiB.

A run that could not answer is an `Err`, which the caller prints before it exits 2, nothing written: a base given by neither, a
revision that names no commit, no merge base of the base and HEAD, which names a shallow clone and `git fetch --unshallow`
beside two histories that share no commit, and any failure of git. **The text a command prints is for a reader, and is no
contract.**

Why it is shaped this way is `register@history@design`.
