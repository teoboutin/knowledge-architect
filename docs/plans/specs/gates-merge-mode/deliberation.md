# The deliberation of the spec of the gates' merge mode

The threads and the arguments of the design discussion of `spec@plans@gates-merge-mode`, which spans
one session, from the owner's message of transcript 1, L7. Messages are cited by the committed
transcript and the line number `cargo klarch transcript show` prints before them.

## Threads

### `--merge-ready` adds every gate marked for a merge and passes `--locked`, one flag named for the moment `##merge-ready-flag`

Proposed by the owner, transcript 1, L7, who asked for one explicit command before a merge under
a fixed name (`argument@gates-merge-mode@arg-1`). The name `--merge-ready` is the owner's choice, on
the ground that it is explicit, given before this discussion and recorded by the commit "[gates] The
merge-verdict issue keeps the owner's reason for the name `--merge-ready`: it is explicit". Its shape
was stated by the session at L223. Final state:
approved: the owner proposed it at L7, and confirmed it by the word on the checkpoint table at
L1892, after the record search ran. Moved by `argument@gates-merge-mode@arg-2`. Its
shape is in the README's decided design, "merge-ready-flag".

### `--require-rebased` leaves, and `rebased_only` is renamed `merge_ready_only` `##require-rebased-fate`

Proposed by the session, L223, as its default. Final state: approved, on the owner's word at L233,
confirmed at L1892. Moved by `argument@gates-merge-mode@arg-3`. Its shape is in the README's decided
design, "require-rebased-fate".

### The clean tree: every path `git status` lists and every index entry a mark hides, over the whole worktree `##clean-gate`

Proposed by the session, L223, as thaum's definition. Final state: argued; its definition was
refined after the review of the work branch (L1634) and the second record search (L1889), and
confirmed at L1892; the plan reviews of this spec added its means, the git library rather than the
spawn helper, which the discussion had argued under `thread@gates-merge-mode@clean-gate-mechanism`,
the case of `core.ignoreStat`, and its output text. Moved by `argument@gates-merge-mode@arg-9`,
`argument@gates-merge-mode@arg-10`, `argument@gates-merge-mode@arg-14` and
`argument@gates-merge-mode@arg-17`.
Its shape is in the README's decided design, "clean-gate".

### A closed set of checks, `Check { Command, CleanTree }`, the clean tree a gate of the list asked of git through the git library `##clean-gate-mechanism`

Proposed by the session, L223, with three shapes, (a), (b) and (c); the owner chose (c) at L233.
The record search (L494) showed (c) contradicting four entries, and the session put a fourth
shape, (c'), against it; the owner asked at L505 whether (c') differed only in letting a project
add gates behind the flag, the session answered at L509 that both shapes let it and they differ in
where `clean` sits and what that costs, and the owner chose (c') at L513. The review of the work
branch showed that a premise the session gave at L494 was false, that the ask rule already
protects `clean` today; the session gave the corrected argument at L1634, under which (c') still
ranks first, and the owner kept (c') at L1637. Final state: approved. Moved by
`argument@gates-merge-mode@arg-4` to `argument@gates-merge-mode@arg-8` and
`argument@gates-merge-mode@arg-12`. Its shape is in the README's decided design,
"clean-gate-mechanism".

### `clean` enters the recommended list on the owner's word `##clean-in-the-list`

Proposed by the session at the checkpoint, L1889, from the second search's question on
`design@gates@recommended-gate-list`, reading the owner's choice of (c') at L513, whose shape listed
`clean` in `rust_project`, as that word. Final state: approved, on the owner's word at L1892. Its
shape is in the README's decided design, "clean-in-the-list".

### A project's copy of a gate behaviour goes at its own pin move, in a head of the gates `##copy-goes-at-pin-move`

Proposed by the session at L494, from the trigger of the gates issue on a project's copy. Final
state: superseded by `thread@gates-merge-mode@copy-rule-home`, which carries its rule in another
home; closed with it at L1892.

### The copy rule's one home is `design@agent-skills@upstream-tool-loop`, which the gates heads cite as their exception `##copy-rule-home`

Proposed by the session at L1889, after the second record search found that
`design@agent-skills@upstream-tool-loop` already decides when a project's own tool goes. Final
state: argued, the checkpoint table at L1889 showing it so, confirmed by the owner's word at L1892. Moved by
`argument@gates-merge-mode@arg-13`. Its shape is in the README's decided design, "copy-rule-home".

### The clean tree's code goes in a module of its own, `clean.rs` `##clean-module`

Proposed by the session at L1889, from the code-split scout's signal (L1815). Final state: argued,
confirmed at L1892. Moved by `argument@gates-merge-mode@arg-15`. Its shape is in the README's
decided design, "clean-module".

### `hidden_index_entries` stays beside `worktree_clean` `##hidden-entries-home`

Proposed by the session at L1889, from the code-split scout's signal (L1815). Final state: argued,
confirmed at L1892; the plan reviews of this spec added that the parse of the tags is shared with
`snapshot`. Moved by `argument@gates-merge-mode@arg-15` and `argument@gates-merge-mode@arg-19`. Its
shape is in the README's decided design, "hidden-entries-home".

### The distillers' split signal becomes a design issue `##distiller-split`

Proposed by the session at L1889, from the code-split scout's signal (L1815) over code the work
does not write. Final state: argued: the signal for a split of the distillers out of
`path@gates@src/gates.rs` is not outweighed by the signals against it, so it becomes an issue of
kind `design`, whose re-entry point is the design or the planning of the next work that changes the
distillers, as loop step 1 of `skill@knowledge-architect-design@discussion-loop` says; confirmed at
L1892. Moved by
`argument@gates-merge-mode@arg-15`. Its outcome is the issue the harvest opens.

### The work moves to the full path, whole `##full-path`

Proposed by the session at L1634, on the design-conformance review's finding (L1622) that the
work fails the test of bounded work. Final state: approved: the move is owed by the design skill,
and the owner chose its scope at L1637 between the two the session put at L1634: the whole work on
the full path, at the cost of the plan reviews before anything lands, so `--merge-ready` waits for
them; or a split, the bounded part, `--merge-ready` without `clean`, `Check` or the git dependency,
landing at once and the clean gate specified after it, at the cost of the flag first shipping as
"rebased and locked" and gaining `clean` in a later release, and of a second pass over the same
files. The owner chose the whole work. Moved by
`argument@gates-merge-mode@arg-11`. Its outcome is this spec, per its status section.

## Arguments

### The owner's ground for the flag: an explicit invocation with a fixed name a shipped procedure asks for `##arg-1`

Transcript 1, L7, the owner. Bears on `thread@gates-merge-mode@merge-ready-flag`. The owner reported
the step as needed before the project ships a complete git workflow: the gates take one explicit
command before a merge, under a fixed name, which the workflow then asks for exactly; the shipped
procedure covers everything but how the merge is done, leaving a target project two shapes, a local
fast-forward merge after the gates then a push, or a pull request whose CI runs them. The owner
asked that these leads be recorded in the agent-skills issue on shipping the git workflow.

### One flag per check changes the invocation a procedure names at each check added `##arg-2`

L223, the session. Bears on `thread@gates-merge-mode@merge-ready-flag`. "With one flag per check,
that invocation changes every time a check is added."

### No run needs the rebase check without the clean one `##arg-3`

L223, the session. Bears on `thread@gates-merge-mode@require-rebased-fate`. "no run needs the
rebase check without the clean check": the run a merge waits for owes both, and a run that can
start after the merge, or judges a commit on the main branch, owes neither. CI's checkout being
clean is an assumption, which the first CI run with the flag tests.

### No single git command exits non-zero on an untracked file `##arg-4`

L223, the session. Bears on `thread@gates-merge-mode@clean-gate-mechanism`: the clean tree needs
logic beyond one exit code, so a command gate needs a shell, or the library reads git's answer. An
assumption of the session, not measured; the decided shape does not rest on it, since the clean
gate reads git's answer through the git library whatever exit code a command gives.

### Shape (a), an `sh -c` script, needs `sh` on every machine that runs a merge `##arg-5`

L223, the session. Bears on `thread@gates-merge-mode@clean-gate-mechanism`. The session assumed `sh`
absent from a stock Windows PATH, not measured; the record search (L494) found it measured present
on GitHub's Windows runner, which says nothing of a developer's machine. Against
`design@knowledge-architect@platforms-served`.

### Shape (b), a field on `Gate` saying how it passes, cannot express the second git question `##arg-6`

L223, the session. Bears on `thread@gates-merge-mode@clean-gate-mechanism`: the hidden entries need
`ls-files -v` read beside `git status`, two commands, which one field over one command cannot hold.

### Shape (c) contradicts four entries, and its one gain is covered by the ask rule `##arg-7`

L494, the session, from the record search. Bears on `thread@gates-merge-mode@clean-gate-mechanism`.
(c) contradicts `design@gates@a-project-holds-its-gate-list` ("The library runs the gates it is
given and decides none of them"), `design@agent-skills@gates-convention`,
`design@xtask@gates-list-primary-home` and `principle@nothing-of-a-project-is-compiled-in`; its one
gain, that no project can remove the gate, "already exists in the record by another route", the
rule that a project removes no gate an ask needs. The second half was false as stated, and is
corrected by `argument@gates-merge-mode@arg-12`.

### Both shapes let a project add gates behind the flag; they differ in where `clean` sits `##arg-8`

L509, the session, answering the owner's question at L505. Bears on
`thread@gates-merge-mode@clean-gate-mechanism`: the renamed marker lets a project mark its own gates
in either shape; (c) keeps `Gate`'s shape and reverses three heads and part of a principle, where
(c') keeps them and restructures a public struct with a mechanical migration.

### The git library sets git's environment and reads stdout alone, where the spawn helper merges the streams `##arg-9`

L494, the session, from the record search and the git library's code. Bears on
`thread@gates-merge-mode@clean-gate`, whose decided design carries the decision it argues:
through the git library the question gets the
repository variables dropped, `GIT_INDEX_FILE` refused, the per-user ignore file pinned and output
read in a form no configuration changes; the spawn helper reads both streams into one buffer, so a
warning on stderr would read as a path.

### An edit behind a mark is invisible to `git status`, measured `##arg-10`

The session's measurement during the work, with git 2.53.0, in a scratch repository: after
`git update-index --assume-unchanged a` and `--skip-worktree b`, and an edit of each,
`git status --porcelain` printed nothing, and `git ls-files -v` printed `h a`, `S b` and `H` for a
plain entry. An entry carrying both marks prints `s`, set in either order, measured again by the
plan reviews of this spec and by the session, as the comment of the tag parse in
`path@git@src/snapshot.rs` says: one `git update-index` command given both options sets one mark
only, which an earlier reading took for an entry carrying both. Bears on
`thread@gates-merge-mode@clean-gate`. The test `an_edit_behind_a_mark_is_hidden_and_status_misses_it`
of `path@git@src/repository.rs` on the work branch takes again the silence of `git status` for one
mark each; the both-marks case is a claim of step 1.

### The work fails the test of bounded work, so it moves to the full path `##arg-11`

L1634, the session, from the design-conformance review (L1622). Bears on
`thread@gates-merge-mode@full-path`. The purpose head `design@knowledge-architect@gates-crate`
states "it depends on no crate of the workspace", which the git dependency makes false; `Check` is
a new kind a consumer can rely on, which no README or head listed; one migration leaves a project a
choice. The design skill moves such work to the full path, whatever the owner's choice.

### Corrected: the fixed meaning of `--merge-ready` matters only to a procedure that relies on it, and that reliance makes it an ask `##arg-12`

L1634, the session, correcting `argument@gates-merge-mode@arg-7`. Bears on
`thread@gates-merge-mode@clean-gate-mechanism`. No installed text relies on `--merge-ready` today,
so no ask protects `clean`, and a project may remove it on its owner's word; once a procedure
relies on the flag, the reliance makes it an ask, per `principle@ask-by-reliance`, under which a
project removes no gate the ask needs. So (c)'s gain is given exactly where it is needed. The owner
kept (c') at L1637.

### A project cannot use a behaviour before its pin holds it; the library takes a behaviour in from a project that ran it first `##arg-13`

L494 and L1889, the session. Bears on `thread@gates-merge-mode@copy-rule-home`. The copy cannot go at
the release, since the project's build uses only what its pin holds; a copy must be permitted
before, since the runner came from thaum, per `design@knowledge-architect@gates-crate`, and the
merge-ready flag too, per thaum's head on it in `path@elsewhere@thaum/tools/xtask/docs/design.md`;
and `design@agent-skills@upstream-tool-loop` already
decides when a project's own tool goes, so a second head would be two homes for one moment.

### The review of the work branch found two failures of `clean` from accepted inputs `##arg-14`

The adversarial review, relayed at L1532. Bears on `thread@gates-merge-mode@clean-gate`. From a
project root below the worktree's top, `git ls-files -v` run at the root lists only the root's
subtree, spelled from the root, so a hidden edit outside it passed; and a project that does not
ignore `target/` failed `clean` on the run's own logs, written before `clean` reads the tree.

### The scout's signals: the clean tree's code rests on a reference nothing else in the gates' main module rests on; the distillers already do `##arg-15`

The code-split scout, L1815. Bears on `thread@gates-merge-mode@clean-module`,
`thread@gates-merge-mode@hidden-entries-home` and `thread@gates-merge-mode@distiller-split`. The
clean tree's verdict is read against the clean gate's head and git's answer; the distillers are read
against cargo's and libtest's output formats, as `path@gates@src/cross.rs` was cut out on the `cc`
crate's behaviour; `hidden_index_entries` and `worktree_clean` answer one question together.

### The tool's `--locked` sits behind the flag, as a check the merge owes `##arg-16`

The plan reviews of this spec, answered by the session. Bears on
`thread@gates-merge-mode@merge-ready-flag`. A lock that drifts while the gates run is a lock the
merged commit does not hold, a check the run a merge waits for owes like the rebase and the clean
tree; an invocation that must add `--locked` by hand is one a procedure can leave out, which the
one-flag decision exists to prevent.

### The spawn helper's rule would extend the helper; only the environment the git library sets defeats it `##arg-17`

The decision-record review of this spec, answered by the session. Bears on
`thread@gates-merge-mode@clean-gate`. `design@gates@one-spawn-helper` meets a gate's unmet need by
extending the helper, which answers the merged streams of `argument@gates-merge-mode@arg-9`; it does
not answer the environment: the git library drops the repository variables, pins the per-user
ignore file and refuses `GIT_INDEX_FILE` for the clean tree's questions, which a child of the helper
would get only by the helper copying the git library's rules into a second home.

### The ignored `target/` is an ask already, and the CI snippet is an offered shape `##arg-18`

The design-conformance review of this spec, answered by the session. Bears on
`criterion@gates-merge-mode@no-early-ask`. `principle@ask-by-reliance` reads a reliance in the
shipped text and in the tools, so the clean gate relies on an ignore rule covering `target/` from the
moment it ships; that ask exists, held by `design@worktree-pool@clean-under-the-pin`, and the gates
library joins its reliers, a member the argument covers. The setup skill's CI snippet is a part of
the installed text a project takes or leaves whole, per
`design@agent-skills@installed-text-requires-no-ci-and-no-pull-request`, so `--merge-ready` in it is
no reliance that makes the flag an ask.

### Two parses of one git output in one crate drift `##arg-19`

The code-claims review of this spec, answered by the session. Bears on
`thread@gates-merge-mode@hidden-entries-home`. `path@git@src/snapshot.rs` already reads the tags of
`git ls-files -v` to keep the skip-worktree mark of the files it stages; a second parse in
`hidden_index_entries` would read the same tags by rules of its own, so one private function parses
them for both.
