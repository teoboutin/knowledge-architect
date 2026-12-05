# Slice 2, the merge replay and the gathering commands: deliberation

The threads and the arguments only this slice uses. Rounds are numbered as the milestone document's
"Status and audience" numbers them.

## Threads

### The fold is a selection mode of `squash-scattered`, `--fixups`, and the rebase onto a moved main a mode of `move-commits` `##fold-shape`

Proposed by the session in the reply to round 4, its default the autosquash of every `fixup!`,
`amend!` and `squash!` commit. The owner asked in round 5 whether a short git one-liner already does
it, and would take it out if the tool provided nothing more. The session showed four points the
one-liner lacks in the reply to round 5, and proposed the selection mode, with the rebase as a mode
of `move-commits`. The owner ruled in round 6, "take it, you've shown there is added value on 4
aspects". `presumed-settled` until the search; closed approved in the reply to round 8. Arguments:
`argument@history-commands@arg-13`, `argument@history-commands@arg-20`,
`argument@history-commands@arg-27`, `argument@history-commands@arg-31`. Shape: Decided design of
this slice, "The fold is `squash-scattered --fixups`".

## Arguments

### The fold by git's autosquash convention `##arg-13`

The reply to round 4, the session. Threads: `thread@history-commands@fold-shape`. Key words: "every
`fixup!`, `amend!` and `squash!` commit of the range folds into its target, by git's autosquash
convention, which agents already know from `git commit --fixup`"; "Check after the fold: the tree at
HEAD is unchanged; the branch holds exactly the folded commits fewer; every commit that is not a
target keeps its tree and message"; "The rival: naming commits, which `squash-scattered` does."

### A one-liner already folds `##arg-20`

Round 5, the owner. Threads: `thread@history-commands@fold-shape`. Attributed: the owner asked
whether a simple, short git one-liner already does the fold; if the tool provides no more powerful
function, the owner sees no reason to reimplement it and would take it out.

### What the one-liner lacks `##arg-27`

The reply to round 5, the session. Threads: `thread@history-commands@fold-shape`. Key words: "It
does: `GIT_SEQUENCE_EDITOR=true git rebase -i --autosquash --keep-base origin/main`"; "The harness
refuses it in places ... a subagent refused `GIT_SEQUENCE_EDITOR` and compound git commands"; "It
checks nothing ... git versions before 2.44 fold nothing and exit 0 without `-i`"; "A conflict leaves
a stopped rebase in the work tree, with hooks run on the way"; "Messages can be lost. `amend!` and
`squash!` pass the message through the editor's cleanup, which deletes lines opening with `#`";
"`fold` is not a command of its own, but a selection mode of `squash-scattered`, `--fixups`";
"Rival 1: drop the task ... Rival 2: a separate `fold` command. It duplicates `squash-scattered`";
"Plain `git rebase origin/main` runs non-interactively. The tool adds no stop state, the check that
every commit carried over, and the backup ref. My default is a selection mode as well".

### Take the fold `##arg-31`

Round 6, the owner. Threads: `thread@history-commands@fold-shape`. Attributed: take it; the session
showed added value on four aspects.
