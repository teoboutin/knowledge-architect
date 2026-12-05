# What git does, measured for the `git` crate

Findings measured with `git version 2.53.0`, the Debian package, on this machine, in scratch
repositories outside this one; and read in the release notes that package ships. They ground the
reads and the writes of `path@git@src/objects.rs`, `path@git@src/refs.rs`,
`path@git@src/rewrite.rs`, `path@git@src/history.rs` and `path@git@src/repository.rs`. Each is
measured again with the script given, run in a new empty directory after this preamble, which
keeps the machine's configuration out of the run:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
fresh() { git init -q -b main "$1" && cd "$1" && git config commit.gpgsign false; }
```

## Parents: grafts files and replace refs

They ground the `--no-replace-objects` of `read_commit_object` and `read_tree_entries` of
`path@git@src/objects.rs`, the merge refusal of `reword` of `path@git@src/rewrite.rs`, which
reads the parents from the raw object, and `commits_with_parents` and `commits_only_reached_by`
of `path@git@src/history.rs`.

- **A `.git/info/grafts` line hides a merge's second parent from `git rev-list --parents`, with or
  without `--no-replace-objects`, while `git cat-file commit` shows both parents.** Each command
  that reads the grafts file also prints a hint on its standard error that the file is deprecated.
- **A replace ref written by `git replace --graft` hides the parents from `git cat-file commit`,
  unless `--no-replace-objects` is passed.** It hides them from `git rev-list --parents` too, and
  `--no-replace-objects` shows both there.
- **`GIT_GRAFT_FILE` naming `/dev/null` or an empty file makes `rev-list` ignore the grafts
  file**: the merge is listed with both parents. The deprecation hint is still printed.

```sh
fresh ab; echo a >a; git add a; git commit -qm base
git checkout -qb side; echo s >s; git add s; git commit -qm side
git checkout -q main; echo m >m; git add m; git commit -qm main; git merge -q --no-edit side
M=$(git rev-parse HEAD); P1=$(git rev-parse HEAD^1)
echo "$M $P1" >.git/info/grafts
git rev-list --parents -n1 $M | wc -w                          # 2: one parent
git --no-replace-objects rev-list --parents -n1 $M | wc -w     # 2: one parent
git cat-file commit $M | grep -c '^parent'                     # 2
GIT_GRAFT_FILE=/dev/null git --no-replace-objects rev-list --parents -n1 $M | wc -w   # 3
rm .git/info/grafts; git replace --graft $M $P1
git cat-file commit $M | grep -c '^parent'                         # 1
git --no-replace-objects cat-file commit $M | grep -c '^parent'    # 2
```

## The blobs a range adds

They ground `added_blobs` of `path@git@src/history.rs`, which reads `git log --raw` and not
`git rev-list --objects`, and passes `--no-renames`, `--diff-merges=first-parent` and
`--no-relative`.

- **`git rev-list --objects` names a blob added as `big1`, copied to `big2`, then `big1` deleted,
  once, under `big2` alone, with no commit.** `git log --raw --no-renames` names it under both
  paths, each record under the commit that adds it.

```sh
fresh c; echo x >x; git add x; git commit -qm base; B=$(git rev-parse HEAD)
head -c 1000 /dev/urandom | base64 >big1; git add big1; git commit -qm add1
cp big1 big2; git add big2; git commit -qm copy; git rm -q big1; git commit -qm del
BLOB=$(git rev-parse HEAD:big2)
git rev-list --objects $B..HEAD | grep $BLOB                    # one line: <blob> big2
git log --raw --no-renames --no-abbrev --format='%H %s' $B..HEAD  # A big1 in add1, A big2 in copy
```

- **`git log -m` takes its format from `log.diffMerges`**: under `combined`, `dense-combined`,
  `remerge` and `off` it prints no record of a blob that a merge brings along its first parent,
  with or without `--first-parent`, while under the default, `first-parent` and `separate` it
  prints it. `--diff-merges=first-parent` prints it under each of those values.

```sh
fresh j; echo a >a; git add a; git commit -qm base
git checkout -qb side; echo s >sideblob; git add sideblob; git commit -qm side
git checkout -q main; echo m >m; git add m; git commit -qm main; git merge -q --no-edit side
M=$(git rev-parse HEAD); SB=$(git rev-parse HEAD:sideblob)
for v in first-parent separate combined dense-combined remerge off; do
  echo "$v: $(git -c log.diffMerges=$v log -m --raw --no-abbrev --format=%H -1 $M | grep -c $SB)" \
    "$(git -c log.diffMerges=$v log --diff-merges=first-parent --raw --no-abbrev --format=%H -1 $M \
       | grep -c $SB)"
done
```

- **Run from a subdirectory under `diff.relative=true`, `git log --raw` names the paths from that
  subdirectory and drops the others**; `--no-relative` names every path from the top.

```sh
fresh k; git commit -q --allow-empty -m base
mkdir sub; echo a >sub/in; echo b >out; git add .; git commit -qm two; cd sub
git -c diff.relative=true log --raw --format=%s -1                # in
git -c diff.relative=true log --raw --no-relative --format=%s -1  # out, sub/in
```

## Signatures, `%B` and the message's bytes

They ground `read_commit_object` of `path@git@src/objects.rs`, which reads a commit through
`git cat-file` and no `log.*` configuration, the `-c log.showSignature=false` of `added_blobs` of
`path@git@src/history.rs`, and `check_message` of `path@git@src/rewrite.rs`.

- **Under `-c log.showSignature=true`, `git log` prints gpg's lines on its standard output before
  the record of a commit that carries a `gpgsig` header**, then the record as the format asks:
  measured with a fake signature header written raw, under gpg 2.4.8, whose verification fails;
  a real signature was not measured. Its exit code stays 0. `git rev-list` prints the commit's id
  alone.
- **`%B` appends a newline to the message, and transcodes it from an `encoding` header**: a
  message `base` prints `base\n\n`, and a message `caf\xe9` under `encoding ISO-8859-1` prints
  `caf\xc3\xa9\n\n`, where `git cat-file commit` gives the stored bytes.

```sh
fresh d; echo x >x; git add x; git commit -qm base
T=$(git rev-parse HEAD^{tree}); P=$(git rev-parse HEAD)
C=$(printf 'tree %s\nparent %s\nauthor t <t@e> 1700000000 +0000\ncommitter t <t@e> 1700000000 +0000\ngpgsig -----BEGIN PGP SIGNATURE-----\n \n iQEzBAABCAAdFiEEfake\n -----END PGP SIGNATURE-----\n\nsigned\n' \
  $T $P | git hash-object -t commit -w --stdin)
git -c log.showSignature=true log -1 --format='%H %s' $C 2>/dev/null   # gpg's lines, then the record
git -c log.showSignature=true rev-list -n1 $C                           # the id alone
git log -1 --format=%B $P | od -c                                       # b a s e \n \n
E=$(printf 'tree %s\nauthor t <t@e> 1 +0000\ncommitter t <t@e> 1 +0000\nencoding ISO-8859-1\n\ncaf\xe9\n' \
  $T | git hash-object -t commit -w --stdin)
git log -1 --format=%B $E | od -c                                       # c a f 303 251 \n \n
```

- **`git hash-object -t commit -w` refuses a message holding a NUL byte**, exit 128: "error:
  object fails fsck: nulInCommit: NUL byte in the commit object body", then "fatal: refusing to
  create malformed object". With `--literally` it writes the object. The release notes of 2.40.0,
  `path@elsewhere@usr/share/doc/git/RelNotes/2.40.0.adoc` on this machine, say "git hash-object"
  "now checks that the resulting object is well formed with the same code as "git fsck"", and do
  not name the NUL byte. That a git below 2.40 writes such a message is inferred from that note,
  and was not measured.

```sh
fresh e; echo x >x; git add x; git commit -qm base; T=$(git rev-parse HEAD^{tree})
printf 'tree %s\nauthor t <t@e> 1 +0000\ncommitter t <t@e> 1 +0000\n\nbefore\0after\n' $T \
  | git hash-object -t commit -w --stdin; echo $?                       # 128
```

## Automatic gc

It grounds the `-c gc.auto=0` of every writing invocation of `path@git@src/objects.rs` and
`path@git@src/refs.rs`.

- **`git hash-object -w`, `git mktree` and `git update-ref` start no automatic gc**, in a
  repository with `gc.auto=1` and 2000 loose objects: `GIT_TRACE=1` shows no
  `git maintenance run --auto` and no `git gc --auto`, and the objects stay loose. `git commit` in
  the same repository runs `git maintenance run --auto`, which runs `git gc --auto` and packs them.
  The `-c gc.auto=0` therefore changes nothing on this git: it keeps a git that would start one
  from a write out of the caller's repository, which this measurement does not exclude for
  another version.

```sh
fresh f; git config gc.auto 1; git config gc.autoDetach false; git config maintenance.autoDetach false
for i in $(seq 1 2000); do echo $i >f$i; done; git add .
echo zz | GIT_TRACE=1 git hash-object -w --stdin 2>&1 | grep -E 'maintenance|gc'    # nothing
T=$(printf '100644 blob %s\tq\n' $(git rev-parse :f1) | GIT_TRACE=1 git mktree 2>err)
grep -E 'maintenance|gc' err                                                       # nothing
GIT_TRACE=1 git update-ref refs/heads/x $(echo m | git commit-tree $T) 2>&1 | grep -E 'maintenance|gc'
git count-objects -v | grep -E '^(count|packs)'                    # count: 2003, packs: 0
GIT_TRACE=1 git commit -qm c 2>&1 | grep -E 'maintenance|gc'       # maintenance run, gc --auto
```

## Repositories and revisions

They ground `inside_work_tree`, `top_level` and `commit_of` of `path@git@src/repository.rs`, and
`full_ref_name` and `current_branch` of `path@git@src/refs.rs`.

- **`git rev-parse --show-toplevel` exits 128 both in a bare repository and outside any
  repository**: "fatal: this operation must be run in a work tree" and "fatal: not a git
  repository (or any of the parent directories): .git". `git rev-parse --is-inside-work-tree`
  prints `false` in a bare repository, exit 0, and outside any repository exits 128 with the
  second message.

```sh
git init -q --bare bare.git; mkdir out
(cd bare.git; git rev-parse --show-toplevel; echo $?; git rev-parse --is-inside-work-tree)
(cd out; export GIT_CEILING_DIRECTORIES=$PWD/..
 git rev-parse --show-toplevel; echo $?; git rev-parse --is-inside-work-tree; echo $?)
```

- **`git rev-parse --symbolic-full-name --end-of-options <rev>` without `--verify` prints
  `--end-of-options` itself as a first line**, for `main`, `HEAD` and `HEAD~1`. With `--verify` it
  prints the ref's full name alone, `refs/heads/main` for `main` and for `HEAD` on main, and
  nothing for `HEAD~1`, exit 0. On a detached HEAD it prints `HEAD`.

```sh
fresh l; git commit -q --allow-empty -m a; git commit -q --allow-empty -m b
for r in main HEAD HEAD~1; do
  git rev-parse --symbolic-full-name --end-of-options $r
  git rev-parse --verify --symbolic-full-name --end-of-options $r
done
git checkout -q --detach; git rev-parse --verify --symbolic-full-name --end-of-options HEAD
```

- **`git symbolic-ref HEAD` follows a chain of symbolic refs to its end**: HEAD to `refs/heads/link`
  to `refs/heads/main` prints `refs/heads/main`, and `--no-recurse` prints `refs/heads/link`.
  **`git symbolic-ref --quiet HEAD` exits 1 on a detached HEAD**, printing nothing; without
  `--quiet` it exits 128.

```sh
fresh n; git commit -q --allow-empty -m a
git symbolic-ref refs/heads/link refs/heads/main; git symbolic-ref HEAD refs/heads/link
git symbolic-ref HEAD                                  # refs/heads/main
git checkout -q --detach main; git symbolic-ref --quiet HEAD; echo $?    # 1
```

- **`git rev-list --parents --reverse` over a commit dated before its parent, reached by two
  paths, lists the child before its parent without `--topo-order`, and in parent order with it**.
  The range below is `base`, `b` dated 400, `a` dated 101 and `c` dated 300 both on `b`, and a
  merge `m` of `a` and `c`: without `--topo-order` the list opens with `a`, then `b`; with it, `b`
  comes first.

```sh
fresh m; T=$(git mktree </dev/null)
rc() { t=$1; shift; p=; for x in "$@"; do p="${p}parent $x
"; done; printf 'tree %s\n%sauthor A <a@x> %s +0000\ncommitter C <c@x> %s +0000\n\nc %s\n' \
  $T "$p" $t $t $t | git hash-object -t commit -w --stdin; }
base=$(rc 100); b=$(rc 400 $base); a=$(rc 101 $b); c=$(rc 300 $b); m=$(rc 500 $a $c)
git rev-list --parents --reverse $base..$m
git rev-list --parents --reverse --topo-order $base..$m
```

## Symbolic refs and `update-ref`

It grounds the `--no-deref` of every writing invocation of `path@git@src/refs.rs`.

- **`git update-ref --no-deref -d <symref>` deletes the symbolic ref alone; `update-ref -d
  <symref>` without it deletes its target**, and the symbolic ref stays, dangling.
- **A create through a dangling symbolic ref without `--no-deref` creates its target**:
  `update-ref refs/heads/d <id> ""`, with `refs/heads/d` pointing to a missing
  `refs/heads/nothere`, exits 0 and creates `refs/heads/nothere`. **With `--no-deref`, the same
  create is refused**, exit 128: "cannot lock ref 'refs/heads/d2': dangling symref already
  exists", and nothing is created.

```sh
fresh h; git commit -q --allow-empty -m a; C=$(git rev-parse HEAD)
git update-ref refs/heads/t $C; git symbolic-ref refs/heads/s refs/heads/t
git update-ref --no-deref -d refs/heads/s; git show-ref       # main, t
git symbolic-ref refs/heads/s refs/heads/t; git update-ref -d refs/heads/s
git show-ref; git symbolic-ref refs/heads/s                   # main; s still names refs/heads/t
git symbolic-ref refs/heads/d refs/heads/nothere; git update-ref refs/heads/d $C ""
git show-ref                                                  # d, main, nothere
git symbolic-ref refs/heads/d2 refs/heads/nothere2
git update-ref --no-deref refs/heads/d2 $C ""; echo $?        # 128
```
