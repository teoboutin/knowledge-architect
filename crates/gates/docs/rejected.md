# Rejected designs — gates

The designs the Component gates did not keep, each with the reason it was not kept. Each is cited by the
design heads of `register@gates@design` whose argument covers it. An entry stays `live` while its
reason holds, and is marked `void` when it no longer does.

### Capturing a child's two streams through one regular file instead of two pipes `##streams-through-one-file`

`live`. Its one reason was a child that refuses a pipe on stdout, which the checker's `check` did
for a while, per the entry on that refusal, `rejected@check@check-refusing-a-pipe`; no child
refuses one now. Its one gain is that both streams keep the order the child wrote them in. It was
built, with the file in the system temporary directory, opened in append mode for both streams and
read back by polling, and an adversarial review reproduced three losses the pipes do not have:

- a child that reopens its standard output by the device path, /dev/stdout, truncates the capture:
  `sh -c 'echo first-line-that-is-long; echo b > /dev/stdout; echo c'` captured `b` and `c` alone;
- output a descendant writes after the child exits is dropped:
  `sh -c '(sleep 0.3; echo late) & echo early'` captured `early` alone;
- a killed run leaves the file behind, and since the name was the process id and a counter,
  created with `create_new`, a later run that reuses the process id fails every gate.

No gate child did any of the three, so the losses are latent. They are what a reintroduction has to
answer.

### A plain `cargo doc` gate, with an ask that each project declares its `[lints.rustdoc]` levels `##plain-cargo-doc-with-a-lints-ask`

`live`. A plain `cargo doc --no-deps` reports a link that names nothing as a warning and exits 0,
observed on cargo 1.98.0, so in a project that has not yet declared the levels the gate passes on
the broken link it exists to fail. The run that shows it is row 1 of the script of
`design@gates@doc-gate-denial`.

### The deny passed through cargo's `build.rustdocflags`, in a configuration file or by `--config` `##deny-through-build-rustdocflags`

`live`. An exported `RUSTDOCFLAGS` replaces `build.rustdocflags`: with `RUSTDOCFLAGS="--cfg foo"`
exported, a crate whose configuration file, or a `--config` argument, sets `["-D", "warnings"]`
documents a broken link with a warning and exits 0, observed on cargo 1.98.0. The deny is lost with
no sign. The runs that show it are rows 5 and 6 of the script of `design@gates@doc-gate-denial`.

### The deny passed through `RUSTDOCFLAGS` in the gate's environment `##deny-through-rustdocflags`

`live`. An exported `CARGO_ENCODED_RUSTDOCFLAGS` replaces `RUSTDOCFLAGS`, even empty: with it
exported empty, `RUSTDOCFLAGS="-D warnings"` documents a broken link with a warning and exits 0,
observed on cargo 1.98.0, and a gate's child inherits every variable its caller exported but
`RUSTC_BOOTSTRAP` and the ones the gate sets. The deny is lost with no sign. The run that shows it
is row 8 of the script of `design@gates@doc-gate-denial`.

### The link check carried by the `test` gate, through its doc tests `##link-check-in-the-test-gate`

`live`. `cargo test --doc` does not report a link that names nothing, and exits 0, with
`RUSTDOCFLAGS="-D warnings"` exported, observed on cargo 1.98.0. The run that shows
it is row 7 of the script of `design@gates@doc-gate-denial`.

### Clippy for another system in one project's list alone, the library offering no gate for it `##cross-clippy-in-one-list-alone`

`live`. The gate's function would join no public API, and the library would hold nothing that rests
on the `cc` crate. It lost because each project that wants the gate would find again that a stub
serves as the compiler, in which spelling of its variables, and that `sccache` refuses it. It is
recorded because it would change an interface others consume, the library's public functions.

### Clippy for another system in the recommended list `##cross-clippy-in-the-recommended-list`

`live`. Every project that takes the list would get the gate with no edit. It lost because it would
fail in each project until the target's standard library is installed, and in each whose crates
refuse the stub, as `openssl` and `aws-lc-rs` did when it was measured. It is recorded because it
would change an interface others consume, the list.

### One flag per check a merge needs, such as `--require-rebased` beside a flag for the clean tree `##one-flag-per-merge-check`

`live`. It would leave a project's procedure no one invocation to name before a merge: each check
added to that moment would add a flag, and every command that runs the merge checks would change.
No run passes one of the checks without the others: the run a merge waits for owes all of them, and
a run that can start after the merge, or that judges a commit already on the main branch, owes
none. It is recorded because it would change an interface others consume, the library's flags.

### The clean tree run by the library outside the project's gate list `##clean-gate-outside-the-list`

`live`. The library would run the check under `--merge-ready` before the list, so no project could
remove or reorder it. It lost because the project's list would no longer hold every gate its run
owes, the statement of `design@gates@a-project-holds-its-gate-list` and of the setup's gates
convention, and because its one gain, that no project can remove the gate, matters only to a
procedure that relies on `--merge-ready`, and that reliance makes the flag an ask, under which a
project removes no gate the ask needs. It is recorded because it would change an interface others consume, the list a project
receives.

### `git status` alone as the clean tree's question `##git-status-alone-as-the-clean-tree`

`live`. Refuted by a measurement: with git 2.53.0, a file edited after
`git update-index --assume-unchanged` or `--skip-worktree` makes `git status --porcelain` print
nothing, so the check would pass a tree whose file differs from HEAD's. The test
`an_edit_behind_a_mark_is_hidden_and_status_misses_it` of `path@git@src/repository.rs` takes it
again.
