# Design — mutate

How the hand mutation is built, and why. It serves the check that a test discriminates, performed
even on uncommitted changes. A targeted mutation can expose a test that passes despite the defect it was meant to detect.
Where the crate sits in the project, and who depends on it, is the root's
`design@knowledge-architect@one-program-for-the-tools`.

- `design-area@mutate@general/what-a-run-mutates` — What a run mutates
- `design-area@mutate@general/how-a-run-gives-its-verdict` — How a run gives its verdict
- `design-area@mutate@general/how-a-run-restores` — How a run restores
