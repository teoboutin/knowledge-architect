# Slice 1, the write side and `reword`: deliberation

The threads and the arguments only this slice uses. Rounds are numbered as the milestone document's
"Status and audience" numbers them.

## Threads

### `git.rs` is split into modules before the write side lands, and `Invocation::run` stays the one spawn `##git-module-split`

Proposed by the session from the scout's report, relayed in the reply to round 6, and named in the
reply to round 7. Shown `in-discussion` in the reply to round 8, open for the owner's contest, and
`argued` at the checkpoint of the reply to round 9, which the owner did not contest. Closed argued
at convergence, in the reply to round 11. It rewrites `git-is-asked-through-one-module`,
`design@knowledge-architect@git-crate`,
`design@knowledge-architect@checker-asks-git-through-the-crate` and
`design@agent-skills@module-split-guidelines`. Arguments: `argument@history-commands@arg-32`,
`argument@history-commands@arg-39`. Shape: Decided design of this slice, "`git.rs` is split".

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
