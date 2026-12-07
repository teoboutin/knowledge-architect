# model

What knowledge-architect reads of a project. What it is for is
`design@knowledge-architect@model-crate`; what it does for
a user is `path@model@README.md`; why it is shaped this way is `register@model@design`.

**An item is public only through the facade**, `path@model@src/lib.rs`, per
`design@model@model-facade`: a re-export in the root or in one of its role modules. An item another
crate's code calls is `pub` and named there; an internal item is `pub(crate)`.

**The walk and the ignore batch are this crate's questions to git, through `crate::git`**: the walk
is `git ls-files` from the project root, and the ignore question a path reference asks is one `git
check-ignore` batch per run. A phase may spawn nothing, so each is taken by the gathering and handed
in. A tree with no `git`, or a project outside a worktree, is an `Err` carrying the reason; an empty
walk is never an answer. The decisions are `design@model@git-supplies-the-walk`,
`design@git@failed-git-is-an-error` and `design@knowledge-architect@checker-asks-git-through-the-crate`:
read them whole before changing how this crate asks git.

**A new finding about what the model could not read — a home, a file, a declaration — goes in
`Manifest::parse`, `tree` or `Entities::build`, never in a module of the last phase, or nothing gates
it.** What the model could not read of a changelog crate is the exception: a line of its
changelog, its `CHANGELOG.md` missing or kept out by a `[walk]` row, and its `Cargo.toml` kept out,
refused by `cargo-reader` or unusable. No finding of phases 1 to 3 depends on them, so each is
recorded for the last phase, per `design@knowledge-architect@model-crate`; which of them stops the
writers of the assembled changelog is `design@model@assembled-file-not-overwritten`. A new check
whose findings another check would read goes before its consumers, in `foundation`, and stops the
run when it finds anything, per `design@knowledge-architect@phases-gate-the-report`.

**A test over a mock project is `testing`'s**, through this crate's facade, per
`design@knowledge-architect@testing-crate`. What each mock is for is `path@testing@CLAUDE.md`.
