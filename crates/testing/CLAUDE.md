# testing

What it is for is `design@knowledge-architect@testing-crate`; what it does for a user is
`path@testing@README.md`; why it is shaped this way is `register@testing@design`.

Before adding a dependency to or on this crate, read
`design@knowledge-architect@no-crate-depends-on-testing` whole.

A mutation of the binary's code gives `--build` a probe that builds the binary, such as
`cargo build -p knowledge-architect --bin klarch`.

**Five mock projects, each for one thing, under `path@testing@tests/projects/`.** The head comment
of each `knowledge-architect.toml` says what its project exercises, and that comment is where a
session decides which one to touch. The phase-2 states no committed fixture can hold — a refused
name, a symlink, a file deleted or unreadable on disk, a nested repository — are built by the tests
of `path@testing@tests/check_outcome/check_phases.rs` in a copy. **Plant a phase-4 defect in
`planted`, the family `agents` apart, a phase-2 or phase-3 one in `unsound`, and nowhere else.**
`klarch` over a pinned copy of `dirhome`, `minimal` or `core` reports no finding; anything else it
reports there is a defect in the tool or in the fixture.

Before editing a generated file of `planted`, read the doc of `CURRENT` in
`path@testing@tests/checks_over_mocks.rs` whole. The stale and missing generated files of
`planted` are planted defects, which `index` and `check --fix` over a copy would rewrite to the
current listing, and which `klarch` refuses to touch in place.

A test about the installed set serves the harness in its own copy with `Sandbox::serve_claude` of
`path@testing@tests/support/mod.rs`, whose doc comment says why the mocks declare `harness = []`;
`unsound` alone keeps the default harness, as the doc of `PLANTED` in
`path@testing@tests/checks_over_mocks.rs` says.

A test that copies a mock does it with `Sandbox` of `path@testing@tests/support/mod.rs`, whose doc
says why the copy is a repository of its own.

A test runs git in a copy through `Sandbox::git` or `Sandbox::git_command`, whose doc says what it
pins. Other machine configuration still reaches some helpers, per
`issue@check@the-tests-read-the-machine-s-git-configuration`.

A test that deletes or rewrites a fixture file after the first add stages again, with
`Sandbox::stage`, whose doc says why. A file that must be **tracked and ignored** is staged first,
and the `.gitignore` added after. A test in process over a mock in place needs none of this: it
builds under this repository's own worktree, so a mock file is walked because this repository's
listing holds it. Before a test adds, ignores or deletes a fixture file, read
`design@model@git-supplies-the-walk` whole.

A test about commit messages builds its project with `History` of
`path@testing@tests/support/fixtures.rs`, whose documentation, read whole before writing such a
test, says why no mock serves and which orders its commits keep.
