# Gates — design

The library that runs a project's merge gates: every check a branch must pass before it merges,
run in order, with complete logs, distilled failures and one verdict from exit codes. That it is
a published library of its own, which a project's maintenance crate calls, is
`design@knowledge-architect@gates-crate`. The designs
it did not keep are `register@gates@rejected`, each cited by the heads whose argument covers it.

**What belongs here:** how the gates run. Which gates a project runs is that project's own; this
repository's are `design@xtask@gates-list-primary-home`.

### A project holds the gate list the library runs, and removes from it no gate an ask needs `##a-project-holds-its-gate-list`

The library runs the gates it is given and decides none of them, so a project writes no gate logic
beyond its list and the call that runs it: the rest is the library's, per
`design@knowledge-architect@gates-crate`. A project adds, removes or reorders gates in the list it
receives, so a Rust project's list is the recommended one, `design@gates@recommended-gate-list`,
with its own edits. It removes no gate that an ask of
`principle@ask-by-reliance` needs: the clippy gate with warnings denied, which the
documentation lints of a crate `design@agent-skills@documentation-lints-asked-where-the-review-relies`
covers need, per `design@agent-skills@documentation-lints-fail-through-the-clippy-gate`, and
`clippy::undocumented_unsafe_blocks` in a crate that denies `unsafe` code rather than forbidding it,
per `design@agent-skills@no-security-axis`. The nearest rival, a list the library fixes, would leave no place for what is
particular to one project, which `goal@generic-tools-and-procedures-are-shipped` keeps in that
project: a gate of one project's own is in that project's list alone until knowledge-architect's
owner takes it in.

**Relies on:**

- `design@knowledge-architect@gates-crate`
- `principle@ask-by-reliance`

### The library offers a recommended gate list to a Rust project that uses the checker `##recommended-gate-list`

`rust_project` builds the recommended list of a Rust project that uses the checker. It takes how
the project runs its checker, a package and the arguments before the checker's command, and the
main branch as git names it. The list's gates, in the cost order `design@gates@gates-run-all` runs
them in, with the distiller each one is named with, from the closed set of
`design@gates@distillers-are-a-closed-set`, what each distiller keeps being the doc comment of
`Distiller`:

| gate | what it runs | its distiller |
| --- | --- | --- |
| `rebased` | the rebase check, behind its flag, per `design@gates@rebase-checks-behind-a-flag` | `Ancestry` |
| `fmt` | formatting | `Whole` |
| `check` | the document check | `Whole` |
| `commits` | the commit messages of the branch | `Whole` |
| `clippy` | clippy, with its warnings denied | `WithoutProgress` |
| `doc` | the documentation build, with rustdoc's warnings denied | `WithoutProgress` |
| `test` | the tests | `Tests` |

Where two gates' costs do not separate, the reason for their order is a comment at the gate.

The list is the generic part of a Rust project's gates, and
`goal@generic-tools-and-procedures-are-shipped` ships such a part to each target project that
carries out its activity once knowledge-architect's owner takes it in. So a gate enters the list on
the owner's word, which is that taking-in: the owner took the documentation build in. A gate taken
in can also be offered beside the list, for a project to add, as `design@gates@cross-clippy-gate`
is. The nearest rival, no recommended list, leaves each project to write its own list, so no gate
the owner took in reaches a target project.

### The library offers clippy for another system as a gate a project adds to its list, outside the recommended list `##cross-clippy-gate`

`cross_clippy` takes a target and returns one gate, `clippy-<target>`, which runs clippy for that
target over the whole workspace with its warnings denied, or nothing on a machine whose own system,
one of Linux, macOS and Windows, is the target's, where the recommended `clippy` runs for that system; a
target of that system with another architecture or C library gets nothing either. A project adds it to its list,
per `design@gates@a-project-holds-its-gate-list`, so it is opt-in and no flag is added. Code under a
`cfg` of another system is compiled by no gate of the machine that writes it. With the gate, its
compile errors and its lints are reported there, where the continuous integration of that system
reports them once the branch reaches it. No failure of a test is. A warning in code the systems
share is reported twice. Each toolchain that builds the project downloads the target, and each
target directory holds a build for it.

It is the generic part that `goal@generic-tools-and-procedures-are-shipped` has shipped once
knowledge-architect's owner takes it in, which the owner did, as a gate a project opts in to. A
project for which it comes to fail on something outside knowledge-architect drops it from its list,
and loses little: what it reports, the other system's own gates report later.

The nearest rival keeps the gate in this repository's list alone, so each project that wants one
finds again what `design@gates@cross-clippy-stub` holds,
`rejected@gates@cross-clippy-in-one-list-alone`. In the recommended list it would fail in every
project until the target is installed, and in every project whose crates refuse the stub,
`rejected@gates@cross-clippy-in-the-recommended-list`.

**Relies on:**

- `design@gates@a-project-holds-its-gate-list`

### The cross clippy gate names a stub as the target's compiler, so a machine needs no cross compiler `##cross-clippy-stub`

The gate of `design@gates@cross-clippy-gate` sets `CC`, `CXX` and `AR` for its target to the program
`true`, and `RUSTC_WRAPPER` to the empty string. A build script that compiles C then succeeds with
nothing compiled, and clippy links nothing, so nothing it needs is missing. Each variable is set in
two spellings, the target with its hyphens and with underscores: the `cc` crate reads the one with
hyphens first (`target_envs` of cc 1.5.1), so a gate that set the other alone would give way to a
compiler the caller exported, as `design@gates@doc-gate-denial` argues of rustdoc's flags. The
wrapper is emptied since `sccache` refuses the stub: `sccache true -c a.c` ends with "Compiler not
supported" and exit 2.

Measured on Linux under Rust 1.98.0 over 16 crates that build C, at the versions crates.io gave on
2026-11-25, each the one dependency of a new library under
`cargo check --target x86_64-pc-windows-gnu`: 13 pass with the stub and 1, `blake3`, without it.
`openssl`, with and without `vendored`, and `aws-lc-rs` fail with it. The script that takes it again
is in the message of the commit "[gates] The cross clippy gate and its stub are recorded, beside the
recommended list".

The nearest rival asks a real cross compiler of every machine that runs the gates, CI's included: an
installation on each, for a gate that links nothing. A project that has one removes the variables,
since a gate's fields are public.

The costs accepted: that the `cc` crate takes objects that were never made is documented nowhere, so
the gate can come to fail; a build script that runs the compiler to choose a feature can be answered
wrongly, which the gates of that system report; and an `-msvc` target fails under the stub, on "Could not copy or create a hard-link to the
generated lib file" of the `cc` crate, so code particular to it is not judged. The command that takes it
again is in the message of the commit "[review] Repairs of the second review of the record of the gates on
Windows and macOS".

**Relies on:**

- `design@gates@cross-clippy-gate`

### The `doc` gate denies every rustdoc warning through the source of rustdoc flags cargo reads first, set in its own environment `##doc-gate-denial`

The `doc` gate of the recommended list, `design@gates@recommended-gate-list`, runs
`cargo doc --workspace --no-deps` with `CARGO_ENCODED_RUSTDOCFLAGS` in its `envs`, set to `-D` and
`warnings` joined by the byte 0x1f, so every rustdoc warning fails it, a link that names nothing
among them, and the project declares nothing for it, as the clippy gate denies its warnings by its
`-- -D warnings`. Cargo has four sources of rustdoc flags and uses the first one set:
`CARGO_ENCODED_RUSTDOCFLAGS`, then `RUSTDOCFLAGS`, then every matching
`target.<triple>.rustdocflags` and `target.<cfg>.rustdocflags` of the configuration, joined, then
its `build.rustdocflags`, as the cargo reference's entry on `build.rustdocflags` says. The gate's variable replaces in its child one of the same name the
caller exported, as the doc comment of `Gate::envs` says of any variable it names, so it is the
source cargo uses.

The standing argument is how cargo and rustdoc behave, observed on cargo and rustdoc 1.98.0 over a
crate whose one doc comment links to an item that does not exist:

| row | how the deny is set | the broken link | exit |
| --- | --- | --- | --- |
| 1 | none, `cargo doc --no-deps` | a warning | 0 |
| 2 | `RUSTDOCFLAGS="-D warnings"` | an error | 101 |
| 3 | `[lints.rustdoc] broken_intra_doc_links = "deny"` in the crate's manifest | an error | 101 |
| 4 | `build.rustdocflags = ["-D", "warnings"]` in the crate's cargo configuration file | an error | 101 |
| 5 | that configuration, with `RUSTDOCFLAGS="--cfg foo"` exported | a warning | 0 |
| 6 | `--config 'build.rustdocflags=["-D","warnings"]'`, with `RUSTDOCFLAGS="--cfg foo"` exported | a warning | 0 |
| 7 | `cargo test --doc`, with `RUSTDOCFLAGS="-D warnings"` | not reported | 0 |
| 8 | `RUSTDOCFLAGS="-D warnings"`, with `CARGO_ENCODED_RUSTDOCFLAGS` exported empty | a warning | 0 |
| 9 | `CARGO_ENCODED_RUSTDOCFLAGS` set to `-D` and `warnings` joined by 0x1f | an error | 101 |
| 10 | that variable, with `RUSTDOCFLAGS="--cfg foo"` exported and `--config 'build.rustdocflags=["--cfg","bar"]'` | an error | 101 |

Each row is re-taken by this script, run in a new empty directory, under the toolchain rustup
selects there, or the one `RUSTUP_TOOLCHAIN=<version>` names. Each line that ends in
`echo "row <n>: $?"` prints the exit code of its row; each other line after the first two prepares
the crate for the next row:

```sh
cargo new -q --lib probe && cd probe
printf '//! Crate doc linking [`Nowhere`].\n' > src/lib.rs
cargo doc --no-deps -q; echo "row 1: $?"
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -q; echo "row 2: $?"
printf '[lints.rustdoc]\nbroken_intra_doc_links = "deny"\n' >> Cargo.toml
cargo doc --no-deps -q; echo "row 3: $?"
sed -i '/lints.rustdoc/,$d' Cargo.toml
mkdir -p .cargo && printf '[build]\nrustdocflags = ["-D", "warnings"]\n' > .cargo/config.toml
cargo doc --no-deps -q; echo "row 4: $?"
RUSTDOCFLAGS="--cfg foo" cargo doc --no-deps -q; echo "row 5: $?"
rm -r .cargo
RUSTDOCFLAGS="--cfg foo" cargo doc --no-deps -q --config 'build.rustdocflags=["-D","warnings"]'; echo "row 6: $?"
RUSTDOCFLAGS="-D warnings" cargo test --doc -q; echo "row 7: $?"
CARGO_ENCODED_RUSTDOCFLAGS= RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -q; echo "row 8: $?"
CARGO_ENCODED_RUSTDOCFLAGS="$(printf '%s\037%s' -D warnings)" cargo doc --no-deps -q; echo "row 9: $?"
CARGO_ENCODED_RUSTDOCFLAGS="$(printf '%s\037%s' -D warnings)" RUSTDOCFLAGS="--cfg foo" cargo doc --no-deps -q --config 'build.rustdocflags=["--cfg","bar"]'; echo "row 10: $?"
```

Row 1 defeats the nearest rival, a plain `cargo doc` with an ask that each project declares its
`[lints.rustdoc]` levels: a project that has not yet followed the ask gets a gate that passes on a
broken link, `rejected@gates@plain-cargo-doc-with-a-lints-ask`. Rows 5 and 6 defeat the deny
passed through cargo's configuration, which an exported `RUSTDOCFLAGS` drops with no sign,
`rejected@gates@deny-through-build-rustdocflags`. Row 8 defeats the deny passed through
`RUSTDOCFLAGS` in the gate's environment, which an exported `CARGO_ENCODED_RUSTDOCFLAGS`, even
empty, drops with no sign, `rejected@gates@deny-through-rustdocflags`; rows 9 and 10 show that the
deny through `CARGO_ENCODED_RUSTDOCFLAGS` holds over an exported `RUSTDOCFLAGS` and a configured
flag. Row 7 rules out the `test` gate as the carrier of the check,
`rejected@gates@link-check-in-the-test-gate`.

The costs accepted:

- in the gate's child, no rustdoc flag the caller exported or the project configured is used, by
  the order the cargo reference states, which rows 5, 6 and 8 show for three of its sources; a project whose documentation needs a rustdoc flag adds it to the doc gate's
  variable in its own list, after `warnings`, separated by the byte 0x1f, per
  `design@gates@a-project-holds-its-gate-list`;
- the variable's value cannot be typed as plain text in a shell: a reader who runs the gate's
  command by hand writes the separator, as `CARGO_ENCODED_RUSTDOCFLAGS="$(printf '%s\037%s' -D warnings)"`;
- alternating a plain `cargo doc` with the gate documents the workspace's crates again, since the
  flags differ;
- rustdoc reports `missing_docs` too, where the project's lints warn on it, so one missing doc
  fails both `clippy` and `doc`. `-A missing_docs` in the gate would avoid the second report, and
  is gate logic only for that.

**Relies on:**

- `design@gates@a-project-holds-its-gate-list`

### The `doc` gate leaves out `--document-private-items` and `--lib`, so it documents a library's public items, the text docs.rs renders, and a binary's private items `##doc-gate-item-scope`

The doc gate runs without `--document-private-items`, so a broken link in the documentation of a
library's private item passes it. Cargo enables the flag by default for a binary target it
documents, as the reference of `cargo doc` says of the flag, so a broken link in the documentation
of such a binary's private item fails the gate; the same reference's Target Selection skips a
binary named as its package's library, one with `doc = false`, and one missing its required
features. For a binary, two scopes were weighed: its private items, as cargo documents them
by default, since rust-analyzer resolves a private doc comment's links on hover; and `--lib`, which
leaves binaries out, the text docs.rs renders being a library's. The session chose the binaries'
private items over `--lib`, which no goal ranks; the owner approved it. For a library, two scopes were weighed: public items alone, the text docs.rs renders, which a consumer of the crate reads; and
private items too, since rust-analyzer resolves the links of a private doc comment on hover, so a
broken one misleads a developer the same way, at the cost, at each adopting project's pin move, of
whatever warnings its private documentation gives. The session chose public items alone over
private items too, which no goal ranks; the owner approved it. A project that wants its private
documentation checked adds the flag to the doc gate in its own list, per
`design@gates@a-project-holds-its-gate-list`. What the wider scope adds in a tree is re-taken by
running `cargo doc --workspace --no-deps --document-private-items --message-format=short` and the
same command without the flag, and comparing their warnings.

**Relies on:**

- `design@gates@a-project-holds-its-gate-list`

### The library owns the gates' flags `##the-library-owns-the-flags`

The flags of a gates run are the library's `GatesArgs`, which derives clap's `Args`, so a project's
binary flattens them into its own command and every project's gates take the same flags: the flags
are gate logic, of which a project writes none, per `design@gates@a-project-holds-its-gate-list`.
clap's major version is therefore part of the library's interface, as it is of `cli`'s.

**Relies on:**

- `design@gates@a-project-holds-its-gate-list`

### `--ci` sets one variable in every gate's environment, which every later requirement CI holds and a local run does not reads `##ci-flag-for-ci-only-requirements`

Under `--ci`, every gate's child runs with `KNOWLEDGE_ARCHITECT_CI=1`, the library's `CI_VAR`, beside
the environment it inherits. A project's test that needs a tool a machine may lack, such as a
JavaScript runtime, reads it: unset, the test skips where the tool is missing, so a machine without
the tool can run the gates; set, it fails there, so CI, which passes the flag, never passes with the
check unrun. It is one flag for every such requirement, a behaviour made stricter on CI as much as a
tool CI holds: a project's CI command, which a reader copies to reproduce CI's verdict, states the
difference between CI and a local run, and a second requirement adds no flag. The flags each argued
before it, `--locked`, `--fail-fast`, `--require-rebased` and `--full`, keep their own. Three shapes were weighed: a test reading the `CI` variable every
CI system sets, which needs no flag and leaves CI's verdict out of the command a reader copies; one
flag per requirement, which keeps the command whole and adds a flag at each requirement; and one
flag setting one variable. The owner chose the last over both, which no goal ranks. The flag is the
library's, per `design@gates@the-library-owns-the-flags`: a requirement a project's tests read is
met by the same flag in every project.

**Relies on:**

- `design@gates@the-library-owns-the-flags`

### The distillers are a closed set the library holds `##distillers-are-a-closed-set`

The distillers are a closed set, `Distiller`: a project chooses one for each gate and cannot add
its own, so every distiller is tested here. A project that needs another distiller is a reason to
add one to the library.

### The gates start every child through the library's one spawn helper, which a project's commands may use `##one-spawn-helper`

`path@gates@src/process.rs` spawns a child, captures its two streams into one buffer, optionally
mirrors them live, and holds the best-effort output helpers every print goes through. The gates use
it, and a project's own commands may: a new command calls it and never edits it.

**The contracts on a child hold only where it is started there.** Its one `Command::new` is where
every child loses `RUSTC_BOOTSTRAP`, per `design@gates@gates-scrub-rustc-bootstrap`, gets a null
stdin, and has both streams drained concurrently, per `design@gates@streams-through-two-pipes`.
The nearest rival, each gate or each command of a project spawning its child by its own code,
repeats each of those at every site, and a site that misses the scrub passes nightly-gated code
that CI rejects, the false green the gates exist to exclude. A gate with a need the helper does
not meet is met by extending the helper, so every child keeps the contracts. The command
`grep -rn 'Command::new' crates/gates/src` finds the one site.

**Relies on:**

- `design@gates@gates-scrub-rustc-bootstrap`
- `design@gates@streams-through-two-pipes`

### A child's stdout and stderr are read concurrently through two pipes `##streams-through-two-pipes`

The spawn helper, `design@gates@one-spawn-helper`, reads a child's stdout and stderr concurrently
through two pipes into one buffer. Reading both pipes concurrently is what prevents the deadlock
where the child blocks writing a pipe nobody drains. Two pipes have none of the three losses a
regular file shared by both streams showed: it lost output written through /dev/stdout and output
of a descendant that outlives the child, and a killed run left the file behind to fail a later run,
as the rejected alternative on it records.

The design this decision did not keep: `rejected@gates@streams-through-one-file`.

### Every gate runs; nothing fails fast by default `##gates-run-all`

CI stops at the first failing step because its deliverable is a red X. The gates' deliverable
is a complete work list, and a fail-fast default costs one full re-run per fixed gate. So the
default runs all gates in cost order whatever the earlier ones returned, and `--fail-fast`
is the flag CI or an impatient session opts into; it stops between gates, and inside the test
gate cargo runs every test binary in either mode, per `design@gates@test-gate-runs-every-binary`.
The accepted cost: on a broken build, `cargo test` repeats the compile errors clippy already
reported.

### The test gate runs every test binary and doc-test past a failing one, under `--fail-fast` too `##test-gate-runs-every-binary`

The `test` gate of the recommended list runs `cargo test --workspace --no-fail-fast`, whatever
flags the run was given. Without `--no-fail-fast`, cargo stops at the first test binary holding a
failing test: the binaries after it and every doc-test give no verdict in that run. Measured with
cargo 1.99.1, over a package holding two test files, each with one failing test, and one doc-test:
`cargo test` exits 101 after the first file's failure, and runs neither the second file nor the
doc-test; `cargo test --no-fail-fast` exits 101 after running all three, and ends with
`error: 2 targets failed:` and one indented line per target. Take it again by writing such a
package and running both commands in it.

The gate's verdict is cargo's exit status in both modes, so the flag changes no tree's verdict,
per `design@gates@verdict-from-exit-codes`; it changes what the run reports. The default run's
deliverable is the complete work list of `design@gates@gates-run-all`, which a test run stopped at
its first failing binary does not give.

Under the gates' own `--fail-fast`, the rival, cargo's default kept inside the test gate, saves the
time of the binaries after a failing one, on a red run alone, and leaves each further failure to a
run of its own. `--fail-fast` stops between gates, and `test` is the last gate of the recommended
list, so the flag saves no later gate there either way. The defect was met in that mode: in this
repository, two runs of the workflow that runs the gates with `--fail-fast` on macOS and on
Windows, read after a merge rather than before it, each stopped at one failing test binary, and
the binaries of the packages after it and every doc-test ran in neither job, so a second failure
would have waited for a second run of several minutes.

The test gate's distiller keeps each failing binary's failures block and each of cargo's `error:`
lines with the lines that continue it, so the extract of a run past several failing binaries names
each, a binary that died by a signal included, per `design@gates@distill-over-full-logs`.

**Relies on:**

- `design@gates@gates-run-all`
- `design@gates@verdict-from-exit-codes`

### The verdict comes from child exit codes alone `##verdict-from-exit-codes`

The run exits 0 exactly when every gate ran and passed. No distiller, no log writing, no
slow-test extraction sits between a child's exit status and the run's own: a bug in output
handling can degrade what is printed, never flip a verdict. Printing itself is inside the
contract: every stdout and stderr write is best-effort, so a write error truncates the report
and never the run, the logs or the exit code.

### A run that could not start exits 2, and a gate that failed exits 1 `##a-refusal-exits-two`

The run exits 1 when a gate ran and failed or could not be started, and 2 when the run could not
start: a refusal before any gate ran, such as a pipe on stdout or a log directory it cannot create,
and, in a caller that finds the project first, as a maintenance crate does, no project. A parse
failure clap refuses already exits 2. So a caller tells "the gates never ran" from "a gate
failed", as the checker's commands let it, per `principle@exit-code-ladder`, and as the hand
mutation exits for a run that never started, per `design@mutate@report-not-gate`. The nearest rival, one failure code for both, would
keep 1 for a refusal and 2 for a mistyped flag of the same run, a split no argument supports.

### Outside GitHub Actions, a gates run refuses a pipe on stdout `##gates-refuse-a-pipe`

**Outside GitHub Actions, a gates run refuses a pipe on stdout before running anything.** The
exit code is the run's product, and a pipe hands it to the reader at the far end: `| tail`
exits with tail's status in a shell without `pipefail`, which
`design@agent-skills@harness-shell-fails-on-a-pipe` sets in the `claude` harness, and in any shell a filter drops lines of a
report that is already distilled, so
the loss is silent both ways. A terminal and a regular file pass, so `> log 2>&1` stays
available, and the complete logs under the project's target/gates/ need no `tee`.

**Under GitHub Actions the pipe is accepted.** The runner captures a step's output through a
pipe and takes the step's verdict from the shell's exit code, so no reader stands between the
run and its verdict, which is the refusal's reason. `GITHUB_ACTIONS` set to `true` is how the
tool knows; the output then stays live in the job log.

### A gate marked as a rebase check runs only under a flag `##rebase-checks-behind-a-flag`

`--require-rebased` adds the gates marked as rebase checks. The recommended list holds one,
`rebased`, first: `git merge-base --is-ancestor <base> HEAD`, where the base is the main branch
as the project names it, such as origin/main. Under a fast-forward or rebase merge, the tree CI judges
is the tree the main branch receives only when the branch contains the base; a branch cut before
`main` moved is tested alone and lands on a different tree. It is first because it builds
nothing. It is behind a flag because a branch not yet rebased is normal while it is worked on;
the CI run whose verdict a merge waits for passes the flag, and a run that judges a commit already on
the main branch, such as a release's, or that can start after the merge, passes none. It reads the
local copy of the base, so a caller fetches first.

### Under GitHub Actions, the run marks each gate with workflow commands, so the job's log and summary name it `##annotations-under-actions`

A CI job that runs every gate in one step has a step list that does not name the failing gate. Under
Actions the library prints GitHub workflow commands around each gate: `::group::<gate>` before it
and `::endgroup::` after its verdict line, so the job log folds per gate, and for a failed gate
one `::error title=<gate>::` line, which the job summary lists by the gate's name. Outside
Actions none of it is printed.

### A failed gate's stdout is a distilled extract of a log that keeps its full output `##distill-over-full-logs`

Every gate's full output — both streams — is always written to `target/gates/<gate>.log`,
under `target/` so it is ignored and leaves with the build. stdout gets one verdict line per
gate and, for each failed gate, a distilled extract headed by its log path. A distiller is named on its gate
and chooses what to print from the full text; it can be aggressively
wrong at the cost of one read of the log, which is what makes conservative distillation safe
to iterate on. Distillers start conservative; the distiller of each gate of the recommended list is
`design@gates@recommended-gate-list`. The nearest rival, a failed gate's full output on stdout,
buries what failed: a test run's log holds one line per passing test, which
`grep -c ' \.\.\. ok$' target/gates/test.log` counts after a passing `cargo x gates`, beside the
log's length, `wc -l target/gates/test.log`. The rival reopens if those lines become a small part
of the log.

### No gate inherits `RUSTC_BOOTSTRAP` from its caller `##gates-scrub-rustc-bootstrap`

The spawn helper removes `RUSTC_BOOTSTRAP` from the environment of every child the library starts,
gates included, and a child that needs a value sets it explicitly. `RUSTC_BOOTSTRAP=1` makes a
whole build nightly-equivalent, so nightly-gated code that CI rejects compiles and passes: thaum's
review reproduced it with a `#![feature(test)]` doc test. A crate whose one doc test opens with
`#![feature(test)]` and `extern crate test;` takes it again: `cargo test --doc` fails on a stable
toolchain, and `RUSTC_BOOTSTRAP=1 cargo test --doc` passes. libtest also reads the variable's mere
presence. A caller who exported it would turn every local gate run into that false green, and the
verdict run exists to exclude it. The test `gate_children_never_inherit_a_caller_exported_bootstrap`
in `path@xtask@tests/gates_bin.rs` asserts the scrub.
