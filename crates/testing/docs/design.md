# Design

How `testing` is built, and why. That it exists, and how it depends on the other crates, is
`design@knowledge-architect@testing-crate`; that no crate depends on it is
`design@knowledge-architect@no-crate-depends-on-testing`.

## Its tests

### A test of the program's crates that needs the shared means of running over a project sits here `##binary-tests-in-testing`

Choose a mock by its manifest comment in `path@testing@tests/projects/`.
Keep pinned core, minimal and dirhome clean. Use planted for phase four
except agent configuration and unsound for earlier phases. Read CURRENT
and PLANTED in `path@testing@tests/checks_over_mocks.rs` before changing a
generated file. Missing and stale indexes are deliberate. Run repairs on
copies. Build refused names, links, missing or unreadable files and nested
repositories in copies for `path@testing@tests/check_outcome/check_phases.rs`.

Use Sandbox and its Git helpers for independent copies. Stage edits and
deletions again. Stage a tracked ignored file before adding its ignore
rule. In place the enclosing repository supplies the walk. Use History in
`path@testing@tests/support/fixtures.rs` for commit message cases.

A test of the crates `klarch` links that needs what such tests share, the build of `klarch` or the copy of a project into a repository of its own, sits in this Component, per `design@knowledge-architect@mock-projects-in-one-crate`, whatever its project's storage: the tests of `klarch` over a mock project, and `path@testing@tests/scaffold.rs`, which builds what `klarch init --rust` writes. `path@cli@tests/init.rs` runs the binary through cargo's own `CARGO_BIN_EXE_klarch` over scratch projects it writes, needs none of that, and stays in `cli`. The tests of `gates` and `mutate` stay with them: those crates need nothing of `klarch`. The line is what a test drives and how much shared means it needs, not where its project is stored.
The nearest rival, `cli` dev-depending on this crate for the fixtures, with its tests left there and this crate's dev-dependency on `cli` removed, keeps those tests out of this home and needs no build started by a test. It loses to the direction of `design@knowledge-architect@no-crate-depends-on-testing`: no crate depends on this one, a dev-dependency included, so that the graph holds no cycle, as `design@agent-skills@shared-test-component` asks. The cost is `design@testing@nested-cargo-builds-the-binary`. `klarch` links nothing of this crate, so it refuses a mock in place, per `design@check@checked-sentinel-values`: a test of the binary runs in a copy that carries the version, and `path@cli@tests/fixture_pin.rs` holds the acceptance of `"fixture"` over `cli`'s own directory.

**Relies on:**

- `design@knowledge-architect@mock-projects-in-one-crate`
- `design@knowledge-architect@no-crate-depends-on-testing`

### A test here builds the real `klarch` by asking the cargo that runs it `##nested-cargo-builds-the-binary`

`klarch()` in `path@testing@tests/support/mod.rs` runs `$CARGO build -p knowledge-architect --bin klarch` once per run, in the test's profile, and runs the path cargo reports.
`CARGO_BIN_EXE_klarch` is set for the binary's own package alone, a dev-dependency does not build its binary, and an artifact dependency requires `-Z bindeps`, each read by a test in a workspace of two packages, `cargo test -p b` with `a = { path = "../a" }` and then with `artifact = "bin"`.
A run in process does not replace it: `cli::run` renders a command's outcome to the real stdout and a closed stdout ends the process, per `design@knowledge-architect@a-typed-command-returns-its-outcome`, and `Cli::parse` sits in the binary's `main`.
The cost is a cargo started by a test, so a binary that does not build fails a test rather than the build.

**Relies on:**

- `design@knowledge-architect@a-typed-command-returns-its-outcome`

### This crate's test files are outside this repository's walk `##test-files-outside-the-walk`

`[walk] exclude` covers `path@testing@tests/` whole, the mock projects and the test files. The mock projects are foreign projects. The test files hold
literals that are rule-shaped on purpose, which the walk would read as prose, since `klarch` links nothing of this crate, per
`design@check@checker-directories-are-compiled-in`, as copying them under a directory the walk reads and running `cargo klarch check` shows. The row is kept over binding each
literal to a name and over `klarch` naming this directory in its own source, which reopens that head; no goal ranks the three: the owner ranked the cost of building a shape above its other costs, and the row is the easiest of the three to build. The cost is that a reference in a comment of these files is
checked by nobody, which `issue@model@string-literals-in-code-may-not-need-reading-at-all` holds until the question of reading literals at all is settled. The row names
this repository's directory and exempts nothing else, and a project can write such a row today, so it opens no way around the rule against a manifest row that exempts literals in files the walk still reads, which would let the tree declaring it decide what conformance means, as `design@check@the-regime-has-no-opt-out` refuses.

**Relies on:**

- `design@check@checker-directories-are-compiled-in`
