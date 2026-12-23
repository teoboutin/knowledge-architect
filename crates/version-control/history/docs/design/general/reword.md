# `reword`

## `reword` takes each new message byte for byte from a file, and none of the triocfd tool's edits of a message `subject:reword-takes-each-message-from-a-file`

`reword` takes each message byte for byte from a file, `--message-for <commit> <file>`, repeatable,
or `<commit> --message-file <file>`. The messages it refuses are a message equal to the commit's
current one, `design@history@reword-refuses-an-empty-message`,
`design@history@reword-refuses-a-commit-whose-encoding-is-not-utf-8` and
`design@history@reword-refuses-a-message-that-is-not-utf-8`. The triocfd tool's literal
edits of a message, `-m`, `--subject`, `--append`, `--replace`, `--all` and `--replace-re`, and its
`--filter`, which runs a command the caller names, are not built, and wait for triage in
`issue@history@the-dropped-options-of-reword-wait-for-triage`. Messages from files over the literal
edits kept, which fix a tag across a range in one call: the session ranked the cost of the edits, an
order-preserving parse of the options and about twenty tests, above a file per commit for such a
fix, which no goal ranks.

## `reword` refuses a new message that is empty, as `git commit` does `subject:reword-refuses-an-empty-message`

`reword` refuses, exit 1 in the plan run, a new message that is empty, no byte but ASCII
whitespace. The rival writes it as the file gives it, a commit that git's own porcelain does not
make: `git commit` refuses an empty message without `--allow-empty-message`, measured with git
2.53.0, `git commit --allow-empty -m ""` and `-m " "` each printing
`Aborting commit due to empty commit message.`, exit 1.

## `reword` refuses a named commit whose `encoding` header is not UTF-8 `subject:reword-refuses-a-commit-whose-encoding-is-not-utf-8`

`reword` refuses, exit 1 in the plan run, a named commit carrying an `encoding` header other than
UTF-8's, the names `utf-8` and `utf8` compared with ASCII case ignored. The replay keeps every
header of the old commit, the `encoding` header included, so the rival that writes the new message
as the file gives it has its bytes read under that encoding. `reword` cannot know the encoding of a
message file's bytes: it takes no encoding with the file and reads the bytes with no decoding. Under
a header naming another encoding than UTF-8, the rival's commit would assert an encoding that
nothing checked. The rival that re-encodes the bytes needs a converter for every encoding the
header can name, which no command here needs otherwise.

## `reword` refuses a new message that is not valid UTF-8 `subject:reword-refuses-a-message-that-is-not-utf-8`

Someone whose editor saves in Latin-1 writes `caf\xe9` in a message file. A commit with no
`encoding` header, or with UTF-8's, says its message is UTF-8, so every reader of the new commit
would decode that byte wrongly. `reword` refuses the message, exit 1 in the plan run, and names the
first byte that is not UTF-8. The caller converts the file and runs the command again.

### Git's warning comes with a conversion `reword` does not make

`git commit` and `git commit-tree` accept such a message with a warning. They also convert it: each
byte that is not UTF-8 is taken as Latin-1, so the commit written is valid UTF-8, and is wrong where
the file was in another encoding. That is git with `i18n.commitEncoding` unset: set to another
encoding, git writes the bytes as they are under an `encoding` header naming it. `git hash-object`, by which `reword` writes, stores the bytes as
they are and says nothing. Measured with git 2.53.0 by this script, run in a new empty directory:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
git init -q -b main r; cd r; git commit -q --allow-empty -m a; T=$(git rev-parse HEAD^{tree})
printf 'caf\xe9\n' > ../m; C=$(git commit-tree $T -F ../m)     # Warning: commit message did not conform to UTF-8.
git cat-file commit $C | tail -1 | od -An -tx1                 # 63 61 66 c3 a9 0a
printf 'tree %s\nauthor t <t@e> 1 +0000\ncommitter t <t@e> 1 +0000\n\ncaf\xe9\n' $T > ../o
O=$(git hash-object -t commit -w ../o)                         # no warning
git cat-file commit $O | tail -1 | od -An -tx1                 # 63 61 66 e9 0a
```

### Why neither rival serves

- A warning with the bytes written as they are leaves the commit git's porcelain avoids, for a
  caller who may never read the warning. An agent that runs the plan goes by its exit code.
- Git's conversion guesses the encoding, and breaks the promise of
  `design@history@reword-takes-each-message-from-a-file` that the message is the file's bytes.

The refusal takes from a caller the reword of a commit to a message in another encoding with no
header saying so, a message git's porcelain does not write either. A commit the caller does not name
keeps its message whatever its bytes, so old messages in another encoding stop no reword.

### What the check does not establish

Valid UTF-8 is no proof that the author wrote UTF-8: text in an encoding made of ASCII bytes, such
as ISO-2022-JP, passes. The check is Rust's `std::str::from_utf8`. Git's own check also refuses
noncharacters such as U+FFFE, which are valid in UTF-8, so `reword` accepts them where git warns.

## `reword` refuses no range into which another ref points `subject:reword-refuses-no-range-another-ref-points-into`

`reword` moves the branch HEAD is on alone, whatever other ref points to a commit of the range, and
refuses no such range. The rival is the triocfd tool's refusal of such a range without
`--allow-other-refs`, which counts each local branch, tag and other worktree's HEAD whose tip is a
commit of the range, each stash taken on such a commit, and no remote-tracking ref, in
`refs_inside_range` and `stashes_inside_range` of
`path@elsewhere@triocfd/tools/triocfd-cli/src/triocfd_cli/common/guards.py`. Its reason is not a
loss: the other ref keeps the old commits, unmoved, so neither shape loses content, per
`design@knowledge-architect@no-operation-loses-content`. It is that the old commits come back, with
their old messages, when a branch stacked on the range is rebased onto the rewritten branch.
This matters wherever a project integrates those commits individually,
as we do under `design@knowledge-architect@rebase-merge-alone`. A squash merge brings back no old message.
`git rebase` drops each old commit that changes a file,
since `reword` keeps every tree, and keeps each old commit that changes none, with its old message.
The rival's check counts only a ref whose tip is a commit of the range: a branch already stacked on
the range with a commit of its own, `s` below, is not counted, and brings the old commit back under
both shapes. The refusal changes the outcome only for a ref whose tip is a commit of the range when
`reword` runs, `t` below, a branch given its own commits later. Measured with git 2.53.0 by this
script, run in a new empty directory:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
git init -q -b main r; cd r; git commit -q --allow-empty -m base
git switch -q -c f; echo 1 > a; git add a; git commit -q -m old-a; git commit -q --allow-empty -m old-e
git branch t; git switch -q -c s; echo 3 > c; git add c; git commit -q -m c; git switch -q f
git for-each-ref --format='%(refname:short)' --points-at f refs/heads/ | tr '\n' ' '; echo   # f t
A=$(git commit-tree f~1^{tree} -p main -m new-a); E=$(git commit-tree f^{tree} -p $A -m new-e)
git reset -q --hard $E; git switch -q s; git rebase -q f 2>/dev/null
git log --format=%s main..s | tr '\n' ' '; echo                   # c old-e new-e new-a
git switch -q t; echo 4 > d; git add d; git commit -q -m d; git rebase -q f 2>/dev/null
git log --format=%s main..t | tr '\n' ' '; echo                   # d old-e new-e new-a
```

The refusal loses on the use the command serves: a slot of the pool of
`design@knowledge-architect@pool-component`, taken at a commit of the branch for a reviewer, stays
detached at that commit after its release, so a refusal that counts other worktrees' HEADs refuses
every reword of a branch reviewed in the pool, an occasion `reword` exists for: the repair
of a message after a review. Measured on this repository with git 2.53.0, after the review of the
branch that built `reword`: `git worktree list --porcelain` shows a released slot detached at a
commit of `merge-base(origin/main, HEAD)..HEAD`. Whether the plan names such a ref is open in
`issue@history@the-dropped-options-of-reword-wait-for-triage`, which lists the triocfd tool's
`--allow-other-refs`.

- `relies-on` `design@knowledge-architect@pool-component`

## `reword` admits uncommitted changes in the working tree and the index, and writes neither `subject:reword-admitted-with-a-dirty-tree`

`reword` writes each new commit with its old commit's tree and moves only the branch ref, so the
index and the working tree are as valid after it as before: it reads no `git status`, writes neither,
and checks before the move that the tree at HEAD is unchanged and that every rewritten commit keeps
its tree, its `author`, `committer` and `encoding` headers, and every commit it did not name its
message. Its undo is printed as the compare-and-swap of the branch ref, never `git reset --hard`,
which would destroy the dirty tree it admits. Why a history edit that changes no tree runs with
uncommitted changes, over the clean-tree rule for every history edit, is the second exception of
`design@knowledge-architect@history-edited-only-with-a-clean-tree`. It reads no `git status`, since
it admits a dirty tree and so asks nothing of its state.

- `relies-on` `design@knowledge-architect@history-edited-only-with-a-clean-tree`
