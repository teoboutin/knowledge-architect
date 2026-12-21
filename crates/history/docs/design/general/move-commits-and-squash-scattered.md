# `move-commits` and `squash-scattered`

## The fold of fixups is `squash-scattered --fixups`, and the rebase onto a moved main is `move-commits --onto`, each a mode of a command and not a command of its own `subject:fold-and-rebase-are-modes`

`squash-scattered --fixups` folds each `fixup!`, `amend!` and `squash!` commit of the range into its
target, chosen by git's autosquash convention, in git's order, among the commits before it: the
subject with every prefix removed is the whole subject of a commit that is not itself folded, the
first in range order; else, where it holds no space, a commit id of four digits or more, or its
beginning; else the beginning of a subject, the first in range order. A subject is the first
paragraph of a message, its lines joined by one space, as `%s` of `git log` reads it. Each folded commit's change joins its target's at the target's position, by `git`'s `fold`, since
a fold is an operation in git's terms, per `design@git@replay-and-fold-answer-one-commit-at-a-time`;
the target keeps its message for `fixup!`, takes the body of an `amend!`, and takes its own
message, a blank line, then the body of a `squash!`, byte for byte, a body being the message after
its subject paragraph and every blank line that follows it; an `amend!` after a `squash!` of the
same target is appended as a `squash!` is, as git does, and an empty body appends nothing. Two
departures from git: a `squash!` body is kept byte for byte, where git's cleanup deletes its lines
opening with `#`, the white space that ends a line, a run of blank lines and the blank lines at its
end, and ends it with a line feed, since every rewrite of the crate keeps a message byte for byte;
and a fixup whose only match comes after it, or that
matches no commit of the range, is refused in the plan, naming it, where git leaves it unfolded
without a word. `move-commits --onto <rev>` replays every commit of the range,
`merge-base(base, HEAD)..HEAD`, onto `<rev>`, in its order; it takes no named commit and no
`--after`. Both run the merge replay of
`design@history@a-tree-changing-rewrite-replays-by-merge-tree`, with its check before the move,
`design@history@a-replay-is-verified-before-the-move`, and its backup ref.

The rival, dropping the fold, since
`GIT_SEQUENCE_EDITOR=true git rebase -i --autosquash --keep-base <base>` already does it, loses on
four points: the harness refuses that command line in places, as it refused a subagent
`GIT_SEQUENCE_EDITOR`; it checks nothing, and a git before 2.44 folds nothing and exits 0 where `-i`
is left out, which the release notes of 2.44.0 imply, `grounding@history@automatic-squash`; a
conflict leaves a stopped rebase, with the project's hooks run; and a `squash!` body loses its lines
opening with `#` to the editor's cleanup. The plain `git rebase <base>` onto a moved main loses to the
mode, which leaves no stopped rebase, checks that every commit carried over, and keeps the old head
in a backup ref. Measured by `cargo test -p knowledge-architect-history --test autosquash`:
on the git that runs it, git's autosquash gives each row's outcome, and `--fixups` the same trees and
messages byte for byte but in the two departures. A mode, over a `fold` command of its own: a
separate command duplicates the gathering, its loop, its check and its backup ref, which
`squash-scattered` holds. The owner expects the rebase mode to be rarely useful, since a rebase onto
a moved main often meets conflicts no regeneration resolves: the owner's report of expected use.


- `relies-on` `design@git@replay-and-fold-answer-one-commit-at-a-time`
- `relies-on` `design@history@a-tree-changing-rewrite-replays-by-merge-tree`

## `squash-scattered` gathers the commits it names at an anchor, the oldest by default, its message theirs oldest first `subject:a-gather-sits-at-its-anchor`

Without `--fixups`, `squash-scattered` takes two named commits of the range or more and writes one
commit where the anchor sat: `--anchor oldest|newest|<commit>`, `oldest` by default, the anchor one
of the named commits, the gather a fold of `git` whose target is the anchor. Its message is the
named commits' messages, oldest first, joined by one blank line, byte for byte;
`--message-file <file>` gives it instead, read byte for byte, and `--keep-anchor-message` keeps the
anchor's, the name of tcfd's `--fixup` changed since `--fixups` names the fold. It takes no `-m`, as `reword` takes none, per
`design@history@reword-takes-each-message-from-a-file`, and writes no trailer block, since every
rewrite of the crate keeps a message byte for byte. A gather that moves a change past a commit that
touches the same lines meets the merge replay's conflict and its check of the tree at HEAD, like
any other rewrite that keeps the tree. `oldest` over `newest` by default, which would keep the
gathered commit where the last change landed: the choice weighs the reader of the gathered commit
against the length of its command line, which no goal ranks, and the ranking is the session's.
