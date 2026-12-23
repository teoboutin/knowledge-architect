# Every command

## With no merge base of the base and HEAD, the run is refused, exit 2, naming both causes `subject:no-merge-base-refused-naming-both-causes`

The range is `merge-base(<base>, HEAD)..HEAD`. With no merge base, every command but `backups` is
refused, exit 2, naming the two causes, histories with no common commit and a shallow clone, told
apart by `is_shallow`, and, in a shallow clone, the repair `git fetch --unshallow`. The rival,
reading the absent merge base as an empty range, would answer a question the run could not ask.

## A shallow clone runs where the merge base of the base and HEAD exists `subject:a-shallow-clone-runs-where-the-merge-base-exists`

A command runs in a shallow clone where the merge base exists. Measured with git 2.53.0, the Debian
package: in a clone cut by a depth that holds no common commit, `git merge-base` exits 1, printing
nothing, and from the depth that holds one it names the fork point and the range is the branch's
whole, so on a linear range, the one every rewrite admits, the range is complete or absent, never
short. The origin's `main` holds `m1`, `m2`, `m3`, and a branch `feat` holds `f1`, `f2`, `f3` over
`m3`, cloned with `--depth <d> --no-single-branch --branch feat`:

| origin | depth | `--is-shallow-repository` | merge base | range |
| --- | --- | --- | --- | --- |
| `main` at `m3` | 2 | `true` | exit 1 | absent |
| `main` at `m3` | 3 | `true` | exit 1 | absent |
| `main` at `m3` | 4 | `false` | `m3` | `f1 f2 f3` |
| `main` moved on to `m5` | 2 | `true` | exit 1 | absent |
| `main` moved on to `m5` | 3 | `true` | exit 1 | absent |
| `main` moved on to `m5` | 4 | `true` | `m3` | `f1 f2 f3` |
| `main` moved on to `m5` | 5 | `true` | `m3` | `f1 f2 f3` |

At depth 4 over `main` at `m3` the clone holds every commit, and git reports it not shallow. The
script, run in a new empty directory, takes the measurement again:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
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

The rival, every shallow clone refused, refuses ranges the measurement shows complete.

## A failed git is exit 2 in the history crate before any ref is created or moved, never an empty answer `subject:history-reads-a-failed-git-as-exit-2`

Every function of `git` the crate calls answers a failed git as an `Err` carrying git's reason, per
`design@git@failed-git-is-an-error`, and the crate gives it the code 2, the run that could not answer,
per `design@cli@exit-code-ladder`, before any ref is created or moved, and 1 after, per
`design@history@report-before-apply`. Read as an empty answer, a failed `list_refs` would show no
other holder of a backup ref's commits, and a failed `added_blobs` a range that adds nothing, each a
verdict on no evidence. The crate does not join `design@check@failed-git-or-cargo-is-an-error`, whose
rule and argument cover a verdict on a project's documents.

- `relies-on` `design@git@failed-git-is-an-error`
- `relies-on` `design@cli@exit-code-ladder`

## Every history command refuses `GIT_INDEX_FILE` at the crate's entry, before it runs git `subject:every-command-refuses-the-index-file-variable-at-the-entry`

Every command of `klarch history` is refused, exit 2, while `GIT_INDEX_FILE` is set, by
`refuse_index_file` of `path@history@src/lib.rs`, which the crate's entry `run` calls before it runs
git and `cli` calls before it asks git for the top level, under the rule of
`design@git@index-file-variable-kept` that an operation that belongs to no commit refuses the
variable: no history command judges a commit's tree, and a rewrite that updates the working tree once
the branch has moved would write the index the variable names, another index than the repository's,
while the repository's own index stayed at the old tip. The refusal sits at the entry every history
command shares, as `init`'s sits in `create`, so a command added later is refused with the others;
the rival, a refusal in each command, leaves a command added without it unrefused.

- `relies-on` `design@git@index-file-variable-kept`

## The base is `--base`, or the manifest's `[project] base`, and with neither the run is refused `subject:range-and-base`

`--base <rev>` overrides the key; with neither, the run is refused, exit 2, naming both repairs. The
key is `[project] base`, which `Manifest::base` answers, one key for the base of the project's
branches, per `design@knowledge-architect@the-branch-base-is-one-project-key`. `cli` reads it and
hands it over, so the crate reads no manifest. Where no manifest of the repository is found, the
key cannot exist, so `--base` is needed there. The rivals lose: the base always required meets no
criterion the key fails, at the cost of an argument at every run, while
`design@model@nothing-of-a-project-is-compiled-in` has a project's own files declare what a tool
reads; `origin/HEAD` as the default is a guess the project cannot correct, since a clone may have no
such ref, or one naming another branch than the one the project merges into.

- `relies-on` `design@knowledge-architect@the-branch-base-is-one-project-key`
- `relies-on` `design@model@nothing-of-a-project-is-compiled-in`

## A revision the caller names is resolved once, and every later question to git takes what it resolved `subject:a-revision-is-resolved-once`

The base is resolved by `resolve_revision` of `git`, one run of `git rev-parse` that gives its commit
and the full name of the ref it names, and a commit named to `reword`, `move-commits` or
`squash-scattered`, and the revision of `--after`, `--onto` or `--anchor`, by `commit_of`; every later
invocation takes the resolved ids, and the plan's line on the base reads the reflog of the resolved
full name. A revision that names nothing is the refusal of an argument, exit 2, the run that could
not answer, per `design@cli@exit-code-ladder`. The rival, the
caller's text handed to each invocation that needs it, reads a ref that moves between two
invocations twice, so a plan could describe the commit of one state and the ref of another.

## The plan prints the base, and when a remote-tracking base last moved `subject:a-stale-base-shows-in-the-plan`

The plan of a rewrite prints the base and, where it is a remote-tracking ref, when that ref last
moved, read from its reflog by `ref_last_moved` of `git`, or that the reflog holds no entry, the
ordinary state of a fresh clone, so a stale base, whose range holds commits already on the main
branch, shows in the plan. The rival, a plan with no such line, shows the commits of a stale base as
the branch's own with nothing that names the cause. Measured with git 2.53.0, the Debian package: on
a fresh clone, `refs/remotes/origin/main` has no reflog entry, even with
`core.logAllRefUpdates=true`, so `git reflog show` prints nothing and exits 0, and
`.git/logs/refs/remotes/origin/` holds `HEAD` alone; a fetch that moves nothing adds no entry; after
a fetch that moves it, the reflog holds one entry, printed `origin/main@{<seconds>}`. The script, run
in the directory of the script of `design@history@a-shallow-clone-runs-where-the-merge-base-exists`,
with its `work/` and `origin.git/`:

```sh
git -c core.logAllRefUpdates=true clone -q "file://$PWD/origin.git" r
(cd r; git config core.logAllRefUpdates true
 git reflog show --date=unix --format=%gd -n 1 refs/remotes/origin/main --; echo "exit $?"
 git fetch -q; git reflog show --date=unix --format=%gd -n 1 refs/remotes/origin/main --)
(cd work; git commit -q --allow-empty -m m6; git push -q ../origin.git main)
(cd r; git fetch -q; git reflog show --date=unix --format=%gd -n 1 refs/remotes/origin/main --)
```

## Every command reports its plan by default, and writes a ref only with `--apply` `subject:report-before-apply`

Without `--apply`, a rewriting command prints its plan and whether `--apply` would succeed, exit 0
where it would and 1 where it would refuse, a negative answer about its subject per
`design@cli@exit-code-ladder`, and moves no ref; a refusal by arguments is exit 2 and
writes nothing, per `design@cli@a-refusal-by-arguments-writes-nothing`. A plan run of `reword` writes no
object and makes every check `--apply` makes before it writes: those of `reword_refusals` of `git`
over the commits' raw objects, and git's own object check over each new commit object, by
`reword_object_refusal` of `git`, which hashes each with `git hash-object` without `-w`, so a new
commit git refuses to write, such as one whose author line names no email, is refused by the plan.
The rival, a plan that makes only the replay's own checks, those of `reword_refusals`, writes no
object either, and loses on the rule above: its exit 0 would promise an `--apply` that git then
refuses. Measured with git 2.53.0 by this script, run in a new empty directory:
`git hash-object -t commit --stdin` without `-w` refuses an author line with no email and a NUL
byte in the message, exit 128 each, and the count of loose objects stays `0`:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
git init -q r; cd r; T=$(git hash-object -t tree /dev/null); git count-objects -v | head -1   # count: 0
printf 'tree %s\nauthor t 1 +0000\ncommitter t <t@e> 1 +0000\n\nm\n' $T | git hash-object -t commit --stdin; echo $?   # 128
printf 'tree %s\nauthor t <t@e> 1 +0000\ncommitter t <t@e> 1 +0000\n\nm\0n\n' $T | git hash-object -t commit --stdin; echo $?   # 128
git count-objects -v | head -1                                                     # count: 0
```

A plan run of a tree-changing command, `move-commits` or `squash-scattered`, writes objects and no
ref: `git merge-tree --write-tree` writes each tree it computes, and each commit is written so that
the next step merges onto it and the hook reads it, as `--apply` writes them. No ref reaches them,
and git's gc removes them. So it makes every check `--apply` makes, the hook's and the verification
before the move of `design@history@a-replay-is-verified-before-the-move` included, over the
same objects; a refusal by arguments still comes before any object is written. The rival, a plan run
that writes nothing, could not merge a step onto the one before it, nor tell a conflict from a clean
merge.

With `--apply`, the run writes the new commits, verifies them against the old before it moves
anything, creates the backup ref, per `design@history@old-head-kept`, moves the branch by
compare-and-swap, and prints the backup ref and the undo command. A refusal of the plan's checks and
a verification that fails are exit 1, no ref moved; a failure of git before any ref is created or
moved is exit 2; a failure after is exit 1, since code 2 promises an untouched tree, per
`design@check@fix-exit-code-after-a-write`. The rival, apply by default with a dry run on request,
saves one call and loses the moment where the agent reads the plan before it acts, which serves an
agent's safety.

- `relies-on` `design@cli@exit-code-ladder`
- `relies-on` `design@cli@a-refusal-by-arguments-writes-nothing`
- `relies-on` `design@check@fix-exit-code-after-a-write`

## The commands print concise plain lines with no colour `subject:history-output-shape`

Each command prints what an agent needs to judge its operation, the range, the plan, the checks that
passed, the backup ref and the undo command, as plain lines, with no styling and no prose. The
triocfd tool's coloured, longer report served mostly a human reader, as the owner reported.

## The commands print text alone, with no JSON form `subject:history-prints-text-alone`

The text is internal, since `design@knowledge-architect@printed-output-internal-unless-named` names none of it: the agent that runs a
command reads it. The rival, a JSON output, adds a
second form of the same lines, which, the session assumed, no reader asks for.

- `relies-on` `design@knowledge-architect@printed-output-internal-unless-named`
