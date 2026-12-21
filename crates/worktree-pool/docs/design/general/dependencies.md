# Dependencies

## The pool depends on no crate of the workspace but `git` `subject:pool-depends-on-git-alone`

The pool needs nothing of the workspace's crates but `git`: it takes no decision about a project's
documents, so it reads no manifest, no model and no check, and of `check` it would use the writer to
stdout alone, one function with its test. The rival, a dependency on `check` for that writer, builds
the checker into every build and every test of the pool, `model`, `cargo-reader`, `methodology` and
`toml` among its dependencies, so a race of two takes or a lease's age is no longer judged with none
of the checker built, and every change of the checks rebuilds the pool's tests, to save one function
and its test. `design@query@query-depends-on-no-check` keeps `query` off the checks on a ground of
the same kind: each of the checks can change with no change there.
