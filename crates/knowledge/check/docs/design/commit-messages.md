# Check design: Commit messages

## A commit message is a document under the regime, judged against the tree its commit carries `subject:a-commit-message-is-a-document`

A commit message is parsed as one markdown document — its subject line, its blank line and its
body — and every rule of the regime runs over it: every reference is judged against the entity
table of `design@model@one-entity-table`, and each registered extension judges the message
against the tree it prepared for that commit.

**A message is history, and it cannot be edited.** `main`'s history is never rewritten, so a
message's claims are fixed the moment it lands: a pointer that stops resolving in a document is
repaired where it stands, and the same pointer in a message can only be read wrong. That is why
the regime matters most on messages.

**Everything a commit is judged against is read from that commit's tree.** The manifest, the
`[walk]` rules, the documents, the generated files, the per-instance options and every file an
extension reads all come through git objects, and the model is assembled in memory. Reading them from the
working tree instead would judge a message written a hundred commits ago against decisions that
did not exist then, and the finding list would be a list of things nobody could have known.

**The ignore rules a per-commit run asks are the working tree's.** `git check-ignore` reads the
`.gitignore` files on disk and has no form that asks a historical tree. A commit whose ignore
rules differed from today's is therefore judged against today's, which can cost a path reference
asserted where that commit's own rules exempted it — a finding rather than a silence.
A project checking a range should account for this difference when
changing ignore rules, just as when changing the checker
(`design@check@every-commit-judged-by-the-tip-checker`).

## A message is judged byte for byte, as the commit holds it `subject:message-judged-byte-for-byte`

`commits` reads the message with `%B` and cleans nothing: git applied its own cleanup before the
commit existed, and a second pass would take bytes of a commit out of the regime of
`design@check@a-commit-message-is-a-document` — under `-m` a `#` line is committed verbatim.

- `relies-on` `design@check@a-commit-message-is-a-document`

## One command judges messages, after the commit exists `subject:one-command-judges-messages-after-the-commit`

`commits <range>` judges every commit of the range against its own tree, with its first parent, and
`commits` with no range judges HEAD alone, per `design@check@no-range-judges-head-alone`. It is run
with no range after each commit, so a finding in the newest commit's message is repaired
by `git commit --amend`, or, where the tree holds uncommitted work, by `klarch history reword`, per
`design@knowledge-architect@history-edited-only-with-a-clean-tree`.

The recommended Rust gates check `<base>..HEAD` before merge to catch
messages missed locally or invalidated by a rewrite. This repository
checks them before push under `design@xtask@checking-contribution-history`.

No hook judges a draft before the commit exists. A hook repeats the range check's message half, not
its tree half, at every commit; it is per-clone state a session has to install and check; and it
resolves a message against HEAD, which under an amend, a reword or a squash is the commit being
replaced, so it refuses history edits the range check accepts. A `commit` subcommand that runs the
checks and then `git commit` loses on the same HEAD, and guards nothing, since a session can still
call `git commit` directly.

The hook was built: it repaired a message by an edit of the draft rather than by an amend, and
cost 0.62 s per commit against 1.6 s for `commits HEAD~1..HEAD` after it, figures kept in the
message of the change that removed it, and a rebase rewording two messages `commits` accepted was
refused by it twice and needed `--no-verify`.

Neither `check` nor `commits` refuses a pipe on stdout. A refusal was built and reviewed against
`cargo klarch check | tail -n 10 && git commit`, which commits over a failing tree in a shell
without `pipefail`, and it cannot stop that chain, since a process inside a pipeline does not set
the pipeline's status there. With `pipefail`, a checker failure stops the chain.
Reproduced with the refusal in place, `bash -c 'cargo klarch check | tail -n 3 && echo commit'`
printed the refusal, then `commit`, and exited 0, the chained command running over a tree nobody
had judged. Its test, `is_fifo` on stdout, missed ksh93, which builds its pipelines from sockets,
and every caller capturing the output had to hand the child a regular file. Callers must preserve the checker’s exit status.

- `relies-on` `design@check@no-range-judges-head-alone`

## `commits` with no range judges HEAD alone, the run made after a commit `subject:no-range-judges-head-alone`

`commits` with no range judges HEAD, with its first parent, or with none for a root commit. The
run after a commit is the one a session makes most, and HEAD alone costs one commit's tree whatever
the branch's length, while the run over the branch costs about one check of a tree per commit of
the range, retaken by `/usr/bin/time target/release/klarch commits origin/main..HEAD` against the
same command over `HEAD~1..HEAD` on a long branch; a measure where the two cost alike would reopen
the default. A default of `<base>..HEAD` pays that growth at every commit. The commits not yet
pushed, `@{upstream}..HEAD`, need an upstream, which a branch lacks before its first push and a
checkout of one commit lacks always. HEAD alone, rather than `HEAD~1..HEAD`, is defined at a root
commit, and judges one commit at a merge commit, where `HEAD~1..HEAD` lists the merged side's
commits. `commits HEAD`, one revision, keeps git's reading, every ancestor of HEAD, as
`design@check@check-judges-no-given-commit` uses it for a root commit. A citation, in HEAD, of an
earlier commit of the branch is still refused, since the SHAs refused are the branch's, per
`design@check@branch-shas-are-refused`.

## Every commit of the range is judged by the tip checker, and a tree that fails is a finding `subject:every-commit-judged-by-the-tip-checker`

The tip checker is the binary built from the working tree, and it judges every commit's tree and
every commit's message. **Every commit of the range is judged alike, the last one included, and
wherever HEAD is.** A commit whose tree does not load, or carries findings, fails the run with
exit 1: its tree's findings are printed, each named by the commit and by the file inside it, and
its message is still judged wherever the tree reached the last phase, since its entity table is
then complete. Where the tree stopped earlier, the message is judged against nothing and the run
says so. No commit is set apart as the range's tip: a range that does not end at the checkout,
such as a pre-push hook's or an audit of old history, holds no commit that `check` has judged,
and treating its last commit specially would leave that commit's failure unreported as a finding.
The summary counts the range's commits, how many passed and how many failed. A commit fails when
any finding of the run belongs to it: its tree's, its message's, or a citation of the branch's
commits by SHA. Its line names
each of those sources, with its count of findings, except a tree that does not load, which is one
finding. So the header agrees with the verdict line, and passed plus failed is
the number of commits. Separate counts of failed trees and
failed messages in the header lose to this: one commit can fail on both, so either such a count
overlaps the other, or one source is left out.

A stricter checker can reject trees that passed when written. Projects
using the range gate can put an upgrade and the necessary repairs first
on a branch. Building each revision’s checker inside the command would
change what the range verdict means and could require a build per commit.
This repository changes the checker alongside its own records, so it
uses the procedure in `design@xtask@checking-contribution-history`.

## A historical tree's `[project] checker-version` is read, not compared `subject:historical-pin-read-not-compared`

Its absence stops the tree in phase 1; its value is never compared with the tip checker's version,
so moving the pin fails no earlier commit, per `design@check@installed-binary-version-check`.

## An extension leaves out, over a commit's tree, a check whose subject is not the tree `subject:extension-leaves-out-checks-not-about-the-tree`

The per-commit model judges each commit's tree and its message, per
`design@check@every-commit-judged-by-the-tip-checker`. A check of filesystem state has no subject
in either, and one that would read every archived input at every step of the range decides nothing
about them; `check` is what judges a checkout against such a check.

- `relies-on` `design@check@every-commit-judged-by-the-tip-checker`

## A message's references resolve against its commit's tree or its first parent's, and its lints stand where either tree holds what they name `subject:message-references-resolve-in-either-tree`

At the first upgrade, the parent can predate the migration key. When a commit
enables compatibility, a separate lookup of that parent can read the retiring
registers if the key was absent. Otherwise a message naming a tripwire removed
in the upgrade would fail against both trees. Explicit false stays strict.
This exception is confined to looking up references in a parent outside the
normal walk. Every tree judged in the range still uses its own declaration.

A commit that closes an issue deletes the entry and names it in the message, and against its own tree alone every such message would dangle. A
reference finding therefore survives where both trees refuse the reference. The unanchored path,
per `design@check@unanchored-path-first-segment-here`, fires where its span names something of the
project, so its finding stands where either tree holds what it names: a message naming,
by a bare path, the file its commit deletes still points at it. The parent's model is the previous commit's wherever
the walk followed the parent chain — a failed commit's tree still serves as the next commit's
parent, since its entities are read and not its verdict — so an extra model is built only at
the range's start and where the chain was not followed. **A tree whose manifest fails phase 1 is
the exception**: nothing of it is read past its manifest, it is judged no further, and it serves
as no parent, so the next commit's message resolves against its own tree alone. Such a commit
has already failed the range, and reading its whole tree for its successor's sake dominates the
time `commits` takes over a range of them. A parent tree is assembled for its
entity table and the facts a path reference and the unanchored path lint ask about, and nothing else: no extension is
prepared for it and no check runs over it, because nobody reads its verdict. The two arms are compared by the site each names — the line and the span — rather than by the words each writes,
because two trees can refuse one reference for different reasons and comparing the words whole
would let a reference that resolves in neither pass.

- `relies-on` `design@check@unanchored-path-first-segment-here`

## `check` reads no range of history `subject:check-reads-no-range-of-history`

A message is not a file of the tree, and a check whose verdict moved with the branch's history would be a check nobody could reproduce from a checkout:
`git stash` alone would move it. `check --staged` reads HEAD's tree and the index, one tree and no
range, per `design@check@staged-tree-source`. `commits` judges the range it is given, or HEAD alone
with none, never a range read from the history, and the gates pass the range from the remote `main`
to `HEAD`, so what is judged is the branch's own commits and never `main`'s. No
check and no gate reads the history before that base, per
`design@knowledge-architect@no-history-beyond-the-branch`, which this head serves for `check`.

- `relies-on` `design@knowledge-architect@no-history-beyond-the-branch`

## Material is outside content checking in every tree `subject:a-frozen-file-is-guarded-by-the-review`

A change to source material is reviewed for its effect on the work.
The checker can tell whether a link still resolves. It cannot say whether
an edited survey still supports the conclusion a plan draws from it.
`commits` once refused a change of a file under harvested/ other than the
freezing move and a deletion. It still admitted moving a file out,
changing it while live and moving it back, each commit passing, and
refusing the move out would also refuse removing a mistaken harvest or a
stray file. A check cannot reliably cover every sequence of actions a
session may take on frozen files; a review handles those sequences.

- `relies-on` `design@model@a-harvested-slice-is-frozen`

## `commits` refuses a citation of a commit of the branch by SHA, whatever range it judges, where the manifest turns it on `subject:branch-shas-are-refused`

Under `[commits] refuse-branch-shas = true`, `commits` reports every run of 7 to 64 lowercase hex
digits, bounded by bytes that are not ASCII letters, digits or `_`, that prefixes the SHA of a
commit of the branch, `merge-base(<base>, <tip>)..<tip>`, `<tip>` the newest commit the run
judges, HEAD for the run with no range: in each judged commit's message, and in the whole text of
each document of that commit's tree, a Rust file's code and literals included. The base is
`[project] base`, per `design@knowledge-architect@the-branch-base-is-one-project-key`, a whole
revision, per `design@knowledge-architect@the-base-key-names-a-whole-revision`, read from
the judged commit's own manifest, which the option is read from too, per
`design@check@a-commit-message-is-a-document`, or `--base`, which overrides it for a run. The
branch is the tip's rather than HEAD's, so a range that does not end at the checkout, such as a
pre-push hook's for another branch, refuses the citations of its own branch. The branch's commits are
exactly those a merge that rebases gives new SHAs; a citation of one would name nothing once the
branch merges. A SHA on the main branch, or of another project, passes, unless its first 7 digits
collide with a SHA of the branch.

**The branch, not the range judged, is what is refused**, so the run with no range after a commit,
per `design@check@one-command-judges-messages-after-the-commit`, refuses a citation of an earlier
commit of the branch while an amend still repairs it, rather than the merge gate after the push. A
narrower set, the range's own SHAs, lets such a citation through every run but the one over the
whole branch. **The option with no `[project] base` is a finding of the manifest**, in phase 1,
since a fallback to the range's SHAs would keep that hole with nothing reporting it; `--base`
stands in for no absent key, since a manifest's verdict does not move with a command's arguments.
**With no merge base of the base and the tip,
as a shallow clone whose boundary lies above it gives, the run is refused, exit 2, naming both
causes**, as `design@history@no-merge-base-refused-naming-both-causes` refuses for the same
question: an empty set would pass every citation. Reading the merge base asks git about the base
itself, within `design@knowledge-architect@no-history-beyond-the-branch`. **The finding names the base, and a fetch of
it as the repair where the cited commit is already on the main branch**: a stale remote-tracking
base counts commits already merged as the branch's, and a finding that did not name that cause
would show them as the branch's own, as `design@history@a-stale-base-shows-in-the-plan` refuses for
the history commands' plan.

A commit whose tree stops at phase 2 or 3 is scanned too, since the scan needs no entity table and
no verdict. One whose tree stops at phase 1 is not: its manifest did not resolve, so the option is
not read from it, and no document of it was read. Only lowercase counts, since git prints a SHA in
lowercase, and `_` bounds a word as a letter or a digit does, since it joins the parts of an
identifier. Whether a commit identifier survives integration depends on how
the project incorporates a branch. A fast-forward preserves the commits
it incorporates. A preceding rebase can still have replaced an earlier
revision. Projects choose whether to enable the check.

### Why check an identifier that resolves today?

A reviewer can follow a citation to a branch commit and find exactly
the evidence the author intended. That successful lookup gives no warning
that integration will replace the commit. This is a case of
`goal@documentation-stays-consistent` where we can predict the loss of
support for a claim before it occurs. Git can identify which commits
belong to the branch while those identities are still available.
A reader starting with a fresh clone afterwards may have no way to
recover the original evidence.

The check lives in `commits` because it already holds every input: the judged commits, each
message byte for byte, and each commit's tree assembled into a model. A gate of its own would
list the range and read the messages again. A SHA in a file the walk does not read is not seen,
which is the checker's scope everywhere else. Sixty-four digits is the length of a SHA in a
repository under SHA-256. A citation of a commit the branch rewrote before `commits` ran is not on
the branch, and is not seen: no clone can tell reliably which commits a branch once held, since a
fresh clone, such as CI's, never fetched them.

- `relies-on` `design@check@a-commit-message-is-a-document`
- `relies-on` `design@history@no-merge-base-refused-naming-both-causes`
- `relies-on` `design@knowledge-architect@the-base-key-names-a-whole-revision`
- `relies-on` `design@knowledge-architect@the-branch-base-is-one-project-key`
- `relies-on` `design@knowledge-architect@no-history-beyond-the-branch`
