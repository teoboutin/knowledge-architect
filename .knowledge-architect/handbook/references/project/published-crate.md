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
3. If linked into the binary, trace `linked` in `path@cli@src/klarch.rs`, including how
   each crate identifies its checkout, and add its row there. Run
   `cargo test -p knowledge-architect-testing --test binary`, which compares the rows with
   the dependencies of `cli`.
   Trace re-exports to consumer paths and back. Update the defining README's interface
   map, `path@cli@tests/public_paths.rs` and the downstream import test for new public paths.
4. Add the crate to the list in the `publish` job of .github/workflows/release.yml, after the
   crates it depends on. `cargo test -p xtask --test workflows` compares the list and its order with
   the workspace. Exercise the packaged sources with `cargo publish --workspace --dry-run`. Before integration, review
   `design@knowledge-architect@new-crate-placeholder`, since the owner has to publish the crate's first version by hand.
