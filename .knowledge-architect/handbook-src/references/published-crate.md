# Adding a published crate

Trace a sibling with the same role first. `git grep -n -e knowledge-architect-history
-e crates/version-control/history` is a starting point for a library the binary links. Also search by
the sibling's purpose. Several inventories describe a crate without naming its package.

1. Run `cargo klarch new-component crates/<name> --description "<purpose>"`.
   Check that the generated map in AGENTS.md distinguishes the new component
   from its neighbours. Check the register homes, manifest, repository README and
   `path@knowledge-architect@docs/design/components.md`. Record the dependency direction
   and whether a consumer names this package. Check
   `design@knowledge-architect@this-repository-s-consumer-interface`.
2. Update the workspace header and members. Inherit version, repository, edition,
   keywords, license and lints. Pin workspace dependencies exactly. Include the license
   files, package README, repository README, changelog and explicit package file list.
   Inspect `cargo package --list -p <package> --allow-dirty` and the lockfile. Run
   `cargo test -p knowledge-architect-testing --test package_include`.
3. If linked into the binary, trace `linked` in `path@cli@src/main.rs`, including how
   each crate identifies its checkout. Find `cargo clean`, the checker directories,
   counts and foreign builds under `path@testing@tests/` and run the affected tests.
   Trace re-exports to consumer paths and back. Update the defining README's interface
   map, `path@cli@tests/public_paths.rs` and the downstream import test for new public paths.
4. Find both ordered lists with `git grep -n 'for c in' -- .github/workflows/release.yml
   tools/xtask/tests/workflows.rs`. Update verification, publishing, the explanatory
   comment and both fixtures. Compare the order with `cargo tree -p <package> --depth 1`.
   Exercise the packaged sources and the workflow tests. Review
   `design@knowledge-architect@placeholder-at-the-merge-of-its-crate` and
   `design@knowledge-architect@owner-confirms-the-trusted-publisher` before integration.
