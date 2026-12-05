# Changelog of knowledge-architect-history

This file holds the entries of this crate only. The changelog of the whole project is CHANGELOG.md in its repository.

Categories, in order: Migration, New features, Workflow.

Versions with no category and no class: 0.1.0.

## Next release

- New features, minor: the package `knowledge-architect-history`, the logic of `history`: `run`, the entry every command
  shares, which refuses to run while `GIT_INDEX_FILE` is set, that refusal alone, `refuse_index_file`, for a caller that
  asks git something first, and `Command::ListLargePaths`, the blobs a range adds at or
  above a size, each with its paths, the commits that add it there and whether HEAD holds a file at each path, with
  `ListLargePathsArgs`, `parse_size` and `DEFAULT_MIN_BYTES`.
