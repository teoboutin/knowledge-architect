# query

Tools over a project's record, or the changelogs of its dependencies. What it is for is
`design@knowledge-architect@query-crate`; what it does for a user is
`path@query@README.md`; why it is shaped this way is `register@query@design`.

**This crate depends on no crate of the checks**, per `design@query@query-depends-on-no-check`. A command that needs a
check's output, or an extension's hook, is no command of this crate: the command `model` stays in `check` for that reason.

**A new command is a function here and a declaration in `cli`**, per `design@cli@command-parsing-home`, re-exported from
`path@query@src/lib.rs`. It holds no clap type.

**`id`, `worklist --out` and `worklist --titles` call `foundation::complete_working_tree` of `model` before they answer**, per
`design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`; `show`, `issues`, `tripwires`, `anchors`, `worklist --verify`, `worklist --check` and
`worklist --left-out` run no phase, the last three reading the work list `--out` wrote, and `changelog` builds no model.

**`path@query@src/output.rs` is a copy of the writer**, per `design@knowledge-architect@a-copy-of-the-writer-per-crate`: every write to stdout goes through it, and a closed stdout ends the command
with exit 2, per `principle@exit-code-ladder`. 

The tests of the commands' output are the binary's, in `path@testing@tests/binary.rs`; `worklist`'s in
`path@testing@tests/worklist_out.rs`, `path@testing@tests/worklist_selection.rs` and `path@testing@tests/worklist_verify.rs`;
and `changelog`'s in `path@testing@tests/changelog_command.rs`, over a consumer's graph.
