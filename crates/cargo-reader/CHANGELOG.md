# Changelog of knowledge-architect-cargo-reader

This file holds the entries of this crate only. The changelog of the whole project is CHANGELOG.md in its repository.

Categories, in order: Migration, New features, Workflow.

Versions with no category and no class: 0.1.0.

## Next release

## 0.11.0

- New features, minor: the published crate `knowledge-architect-cargo-reader` reads what the tools of
  knowledge-architect need of Cargo: a `Cargo.toml`'s package name, `version`, `publish`,
  `repository`, `include`, `exclude`, `readme`, `license-file` and `workspace`, with their
  inheritance from `[workspace.package]`, and a `[workspace]` table's `members` and `exclude`; the
  resolved graph that `cargo metadata` reports; and, by `include_matches` and `exclude_matches`,
  whether a package's `include` or `exclude` patterns package a file, as `cargo package` matches
  them, a pattern Cargo refuses being an error. `knowledge-architect` depends on it, so a project that names
  `knowledge-architect` gets it with no change; the summary's checker-source line and the
  `cargo clean` of the foreign-build refusal name the crate.
