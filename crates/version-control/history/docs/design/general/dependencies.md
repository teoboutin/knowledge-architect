# Dependencies

## The history crate depends on no crate of the workspace but `git` `subject:history-depends-on-git-alone`

The crate needs nothing of the workspace's crates but `git`: it takes no decision about a project's
documents, so it reads no manifest, no model and no check, and it runs in a repository no manifest
governs, per `design@check@installed-binary-version-check`, where the model has nothing to read.
`cli` reads `[project] base` and hands it over, per `design@history@range-and-base`. Of `check` it
would use the writer to stdout alone, one function with its test, which it holds as a copy, per
`design@knowledge-architect@a-copy-of-the-writer-per-crate`. The rival, a dependency on `check` for
that writer, brings the model's parse into the build of a crate that runs with no manifest, which
`design@git@the-library-brings-no-parse-of-the-model-into-a-tool-s-build` keeps out of a tool's
build on the same ground, and builds the checker into every test of a rewrite. A dependency from
outside the workspace is argued where a command needs one; the time in a backup ref's name is read
from the standard library's clock.

- `relies-on` `design@check@installed-binary-version-check`
- `relies-on` `design@knowledge-architect@a-copy-of-the-writer-per-crate`
