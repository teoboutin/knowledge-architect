---
kind: question
---
# Could a versioned installation of klarch replace embedding it for most projects?

A project currently builds its own maintenance binary, to pin klarch and to register Rust extensions. The owner identifies Thaum's
verbatim citation checks as the current reason for needing extensions, and would prefer to retire extensions eventually if manifest
options can meet those needs. A project could then select an executable installed on the machine, independently of its own build.

Neither the replacement nor the end of extensions is decided. Keeping the current arrangement is a possible outcome.

## What to compare

Judge this from the side of an adopting project.

| Embedding gives | An installation could give |
| --- | --- |
| The version is selected by Cargo | The tools are not rebuilt with each project |
| A project can supply its own checks | They are available while the workspace fails to compile |
| No further versions to install and manage | The same executable stays in place across edits to the workspace and its build directory |

- How would a clean checkout, CI and an agent in a linked worktree obtain and verify the intended version?
- Include two worktrees with different pins, a broken project build, an upgrade and concurrent operations. An installed
  executable can still be replaced, so check how an upgrade affects active operations and later invocations.
- Which needs still require Rust code of the project? How could existing adopters keep the checks they require? Which way of installing
  would we recommend?

## Leads

- Examine Thaum's actual citation rules. Try declaring which destinations
  require a verbatim quotation and how to verify it. Agents often failed such a check at first, per
  `grounding@methodology@what-record-searches-by-many-agents-missed-and-cost`. Coordinate with
  `issue@knowledge@which-relations-should-guide-knowledge-selection`.
- Distinguish extending the checker from using the documentation model
  in a project's own Rust tools. The latter can remain useful independently.
- Today a project pins at least two crates of ours and has to move them together. `check` reports one left behind, per
  `design@check@library-versions-compared`.
- The first `cargo klarch check` of a new project took 68 seconds in December 2026, nearly all of it to build the tools.
- Running through Cargo has effects of its own on macOS and Windows, per
  `grounding@knowledge-architect@cargo-run-elsewhere-than-linux`.
