# Slice 1, the write side and `reword`: deliberation

The threads and the arguments only this slice uses. Rounds are numbered as the milestone document's
"Status and audience" numbers them.

## Threads

### The write side sits in modules by domain, after the split of `git`'s source, and `Invocation::run` stays the one spawn `##git-module-split`

Proposed by the session from the scout's report, relayed in the reply to round 6, and named in the
reply to round 7. Shown `in-discussion` in the reply to round 8, open for the owner's contest, and
`argued` at the checkpoint of the reply to round 9, which the owner did not contest. Closed argued
at convergence, in the reply to round 11, with the split of `git.rs` adopted from the worktree spec
and the rewrite of `git-is-asked-through-one-module`, `design@knowledge-architect@git-crate`,
`design@knowledge-architect@checker-asks-git-through-the-crate` and
`design@agent-skills@module-split-guidelines`. The worktree spec landed the split on the main
branch first, with `design@git@git-is-asked-through-invocation` and
`design@git@operations-in-modules-by-domain`: its harvest rewrote
`git-is-asked-through-one-module` as the first, argued
`design@knowledge-architect@checker-asks-git-through-the-crate` again against it and re-pointed
`design@agent-skills@module-split-guidelines`, while the rewrite of
`design@knowledge-architect@git-crate` for the history commands stays this slice's. The rebase
revision placed the write side in that split, argued. Arguments:
`argument@history-commands@arg-32`, `argument@history-commands@arg-39`,
`argument@history-commands@arg-71`. Shape: Decided design of this slice, "The write side sits in
three new modules by domain".

### `history` is handed to the history crate once `cli::locate` finds no manifest, at the three dispatch sites `##history-dispatch-without-manifest`

Proposed by the session from the scout's report, relayed in the reply to round 6, and named in the
reply to round 7. Closed argued in the reply to round 8, absorbed in
`thread@history-commands@history-in-klarch`'s rewrite of
`design@cli@the-commands-are-a-library-module`. Reopened by the plan review, which found that a
binary cannot know that no manifest exists before it calls `cli::locate`, and closed again argued:
`locate` runs first and answers a typed error, and with no manifest `history` gets the
build-origin refusal `init` gets. Reopened by the plan re-review on the tree that refusal compares
over, the entry point with no manifest and the locate step's error type, and closed again argued:
`cli::history` makes the refusal over the repository's top level, and typed forms are added beside
`Manifest::find` and `cli::locate`. Arguments: `argument@history-commands@arg-34`,
`argument@history-commands@arg-54`, `argument@history-commands@arg-65`,
`argument@history-commands@arg-66`. Shape: Decided design of this slice, "`history` is handed to
`cli::history` once `cli::locate_typed` finds no manifest".

## Arguments

### The scout: `git.rs` cannot take the write side as one module `##arg-32`

The scout's report, relayed in the reply to round 6. Threads:
`thread@history-commands@git-module-split`. Key words: "git.rs cannot take the write side as
one module without worsening a signal that already holds"; the one-pass read "refused at 38262
tokens"; "after the work, the reads change with the checker and the writes change with the history
crate"; "A split that leaves `Invocation`/`run` in one module and moves only the operations keeps
one owner"; "`git-is-asked-through-one-module` states 'the one module of the `git`
crate' ... Any module split of git.rs contradicts that head, so it goes to the design skill"; "Its
argument, 'auditable in one read', already fails by the measurement above."

### The scout: the dispatch reaches three sites `##arg-34`

The scout's report, relayed in the reply to round 6. Threads:
`thread@history-commands@history-dispatch-without-manifest`. Key words: "Today `init` is
dispatched before `locate` in each binary, per `design@cli@the-commands-are-a-library-module`:
crates/cli/src/main.rs:102, the setup snippet crates/agent-skills/snippets/xtask-main.rs:58-61, and
the crate-doc example in crates/cli/src/lib.rs:78-82. A `history` dispatched before the refusals
would be in the same position in each of these binaries, not in main.rs alone."

### The write side takes the split as it landed: three new modules by domain, its reads in the existing ones `##arg-71`

The rebase revision, the session. Threads: `thread@history-commands@git-module-split`. The worktree
spec landed the split of `git.rs` on the main branch before this slice: `Invocation` and what the
operations share in `path@git@src/invocation.rs`, and the operations in modules by domain, the
questions about a repository, the listings and the ignore questions, the reads of history, the
snapshot of a tree and the worktree operations, per `design@git@operations-in-modules-by-domain`,
whose argument is that a module per domain is read whole while `Invocation::run` stays the one
owner of the process. The held finding of the plan re-review, the successor slug of the rule that
every git process is an `Invocation`, is answered by the main branch:
`design@git@git-is-asked-through-invocation` states that rule, so the plan writes no head of its
own for it. The other held finding, where the write side's reads go, is answered by the same head:
`merge_base` and `added_blobs` read history, so they go to `path@git@src/history.rs`; `top_level`
is a question about a repository, so it goes to `path@git@src/repository.rs`, beside
`main_worktree_path`, which asks the same `--show-toplevel`; `spelled` publishes `named`, a path
spelling the modules share, so it stays in `path@git@src/invocation.rs`; `current_branch`,
`list_refs` and `ref_last_moved` read refs, so they go with the ref writes. The writes are three
domains, each read against its own reference: the raw format of a commit object with its signature
headers, and the trees; the compare-and-swap of `update-ref` and the reflog; and the rewrites
composed of both, with `merge-tree` and `read-tree` at slice 2. So three new modules, `objects`,
`refs` and `rewrite`, over one module for the write side, which would hold three references, the
first signal of `design@agent-skills@module-split-guidelines`. Each new domain is a member that the
argument of `design@git@operations-in-modules-by-domain` covers, so slice 1's harvest adds it to
the head's list directly. The module named `history` in `git` is private, as `check`'s module of
that name is, so it takes no name from the history crate.

