# What git does, measured for the history crate

Findings measured with `git version 2.53.0`, the Debian package, on this machine, in scratch
repositories outside this one. They ground the range of `path@history@src/range.rs`, its refusal
where no merge base exists and its line on when the base last moved, and the reading of the
working tree by `path@history@src/reword.rs`. Each is measured again with the script given, run
in a new empty directory after this preamble, which keeps the machine's configuration out of the
run:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
```

## The merge base in a shallow clone

It grounds the range `merge-base(<base>, HEAD)..HEAD` of `path@history@src/range.rs`, and its
refusal that names a shallow clone, read by `is_shallow` and `merge_base` of
`path@git@src/repository.rs` and `path@git@src/history.rs`.

- **In a shallow clone that holds no common commit of `origin/main` and `HEAD`, `git merge-base
  origin/main HEAD` exits 1, printing nothing; once the clone holds the fork point, it names it,
  and the range is the branch's whole.** On a linear branch, the range is complete or absent,
  never short. Measured on an origin whose `main` holds `m1`, `m2`, `m3`, and a branch `feat` of
  `f1`, `f2`, `f3` over `m3`, cloned with `--depth <d> --no-single-branch --branch feat`:

  | origin | depth | `--is-shallow-repository` | merge base | range |
  | --- | --- | --- | --- | --- |
  | `main` at `m3` | 2 | `true` | exit 1 | absent |
  | `main` at `m3` | 3 | `true` | exit 1 | absent |
  | `main` at `m3` | 4 | `false` | `m3` | `f1 f2 f3` |
  | `main` moved on to `m5` | 2 | `true` | exit 1 | absent |
  | `main` moved on to `m5` | 3 | `true` | exit 1 | absent |
  | `main` moved on to `m5` | 4 | `true` | `m3` | `f1 f2 f3` |
  | `main` moved on to `m5` | 5 | `true` | `m3` | `f1 f2 f3` |

  At depth 4 over `main` at `m3`, the clone holds every commit, and git reports it not shallow.

```sh
git init -q -b main work; (cd work; git config commit.gpgsign false
  for i in 1 2 3; do git commit -q --allow-empty -m m$i; done
  git checkout -qb feat; for i in 1 2 3; do git commit -q --allow-empty -m f$i; done
  git checkout -q main)        # for the second half: git commit -q --allow-empty -m m4, then m5
git clone -q --bare work origin.git
for d in 2 3 4; do git clone -q --depth $d --no-single-branch --branch feat "file://$PWD/origin.git" c$d
  (cd c$d; git rev-parse --is-shallow-repository; mb=$(git merge-base origin/main HEAD)
   echo "exit $?"; [ -n "$mb" ] && git log --format=%s --reverse $mb..HEAD)
done
```

## The reflog of a remote-tracking ref

It grounds the line of `path@history@src/range.rs` on when the base last moved, read by
`ref_last_moved` of `path@git@src/refs.rs` with `git reflog show --date=unix --format=%gd -n 1`.

- **On a fresh clone, `refs/remotes/origin/main` has no reflog entry, even with
  `core.logAllRefUpdates=true`**: `git reflog show` prints nothing and exits 0, and
  `.git/logs/refs/remotes/origin/` holds `HEAD` alone. A fetch that moves nothing adds no entry.
  **After a fetch that moves it, the reflog holds one entry**, printed `origin/main@{<seconds>}`.

```sh
# in the directory of the previous script, with work/ and origin.git/
git -c core.logAllRefUpdates=true clone -q "file://$PWD/origin.git" r
(cd r; git config core.logAllRefUpdates true
 git reflog show --date=unix --format=%gd -n 1 refs/remotes/origin/main --; echo "exit $?"
 git fetch -q; git reflog show --date=unix --format=%gd -n 1 refs/remotes/origin/main --)
(cd work; git commit -q --allow-empty -m m6; git push -q ../origin.git main)
(cd r; git fetch -q; git reflog show --date=unix --format=%gd -n 1 refs/remotes/origin/main --)
```

## `git status` and the index

It grounds `reword` of `path@history@src/reword.rs`, which reads no `git status` and writes
neither the index nor a file of the working tree.

- **A plain `git status` rewrites `.git/index` when its cached stat data is stale, while
  `git --no-optional-locks status` does not**: after a `touch` of a tracked file, the index's bytes
  and its modification time are unchanged by `git --no-optional-locks status --porcelain`, and
  both change with `git status --porcelain`.

```sh
git init -q -b main st; cd st; git config commit.gpgsign false
echo a >a; git add a; git commit -qm a; sleep 1.1; touch a
sha1sum .git/index; stat -c %y .git/index
git --no-optional-locks status --porcelain; sha1sum .git/index; stat -c %y .git/index   # same
git status --porcelain; sha1sum .git/index; stat -c %y .git/index                       # changed
```
