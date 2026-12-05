---
kind: todo
---
# The libraries `klarch` links are listed by hand three times in its `main`, and twice more in tests

## Summary

`main` in `path@cli@src/main.rs` names each library of the workspace that `klarch` links in three
lists, `dirs`, `libraries` and `packages`, and the test of the foreign-build refusal in
`path@testing@tests/binary.rs` spells the same packages in the `cargo clean` line it expects, and
the test of the checker-source line in the same file spells their directories. A library the binary
comes to link is joined to each by hand, and nothing reports one it is missing from but those two
tests, which read two of the three lists.

## Details

### What

The five sites, each over the libraries the binary links:

- `dirs`: each library's `component_dir()`, whose fixtures the walk reads as data, per
  `design@check@checker-directories-are-compiled-in`;
- `libraries`: each library's `CRATE_DIR` and `PACKAGE`, the copies `refuse_a_foreign_build`
  looks for, per `design@check@a-foreign-build-is-refused`;
- `packages`: each library's `PACKAGE`, which the refusal prints as the `cargo clean -p` list;
- the test `a_tree_holding_the_tool_at_another_path_than_the_binarys_is_refused` of `path@testing@tests/binary.rs`,
  whose expected `cargo clean` line names every package of `packages` in order;
- the test `the_binary_names_the_checker_s_directories_and_counts_the_files_under_them` of
  `path@testing@tests/binary.rs`, whose expected `checker source:` line names the directory of every
  library of `dirs` in order.

The slice that added `cargo-reader` to the workspace joined it to the four sites it counted; the slice's design audit
found the three lists of `main` missing from the slice's own list of what a new crate joins, and
the review before its merge found those four sites listed by hand.

### Why it matters

A library missing from `libraries` is never looked for, so a second checkout holding it is not
refused, and the binary runs another checkout's code for that library, the failure
`design@check@a-foreign-build-is-refused` exists to prevent; no test reports it, since the tests
read only the printed `packages` and `dirs`. A library missing from `dirs` has the string literals of its
source read as prose. Each new library of the workspace that the binary links is an occasion for
the omission.

### What would close it

One source for the set, read by the three lists, such as a list of the linked libraries each
exporting its directory and package name in one value; or a test that compares the libraries named
in `main` with the workspace crates `knowledge-architect` depends on, as `cargo metadata` reports
them, through `cargo-reader`.
