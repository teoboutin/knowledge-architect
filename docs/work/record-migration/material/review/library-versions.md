# Review of e11466d32 (tool versions compared with the pin) against origin/main fd6543d22

Trials: `p/` here, a `--docs-only` project with a hand-written xtask, real crates 0.11.0 and 0.12.0, `klarch` built in slot 8.
Versions written "edited" were put into Cargo.lock by hand, since no 0.12.1 is published.

## 1. Correctness
Demonstrated:
- A. Lock file of a workspace member. Cargo ignores xtask/Cargo.lock when the root is a workspace, for example one left from before the
  member joined. With root lock and requirements all at 0.12.0 and a member lock at 0.11.0, `check` fails:
  "`knowledge-architect` is 0.11.0 in xtask/Cargo.lock ... run `cargo fetch` to update xtask/Cargo.lock". I ran `cargo fetch`; the finding
  stayed. Repair is to delete the file, which nothing says. The design's "The lock file says which version is built" is untrue here.
- B. `knowledge-architect-gates = "0.12.0"` (a caret range) with 0.12.1 locked (edited). versions.rs `lines_to_change` strips `=`, so
  the line counts as right. The finding goes to Cargo.lock and says `cargo fetch`, which by Cargo's rules keeps a lock that satisfies
  the range (not run, 0.12.1 being unpublished). `cargo tree -i` then leads to the line, but nothing says to write `=`. `"0.12"` is handled well.
  Comparing with `={pinned}` exactly gives the right line; the four tests pass with it.
- C. `knowledge-architect-testing` is a published crate that its README tells extension authors to pin to the same version, and thaum does
  (tools/rules-corpus/Cargo.toml:17). At 0.11.0 beside checker 0.12.0, `check` says PASSED. Milder: its functions take types
  of the `check` crate, so using it would probably fail to compile (inferred, not built).
Withstood: exact pins, stale root lock, target table + rename + range, git dependency, no lock, broken lock, inherited (tests),
staged, commits before an upgrade (tests).
By reading: "self"/"fixture" (match on Pin::Version), `[patch]` (left out of lines; the lock's version decides), prereleases (string equality).
A workspace root above the project is silent, because the listing starts at the project. "if Cargo.lock is in Git" in setup.md omits that.
thaum: its lock and requirements are all 0.12.0, so nothing to report. The new binary could not run there: its manifest is refused
first (`unknown field base`), so this is from reading.

## 2. Size
- `nearest` can go: tests pass without it, a wrong line is wrong whichever lock is above it, and the dedup covers repeats.
- Larger option: report on the lock file only, naming `cargo tree -i`. Drops read_dependencies, Asked, lines_to_change, dedup and
  their tests, perhaps 250 lines. Loses the exact line, for a project that usually has one xtask/Cargo.toml. Judgement, not a defect.

## 3. Tests (cargo klarch mutate, library_versions suite)
Caught: findings emptied; gates removed from PACKAGES; old-checker rule removed.
Survived: `knowledge-architect-mutate` replaced by another name in PACKAGES; `nearest` removed; dedup disabled; exact `=` comparison (B).
First is the consequential one: a third of the feature can vanish unnoticed. No test locks the mutation library alone at another version.

## 4. Escape
Works (test). In README, design and changelog; not in the finding nor in setup.md, where someone blocked would look.
Also hides the file from extensions, which get files outside the walk through the same list (survey.rs `from_listing`), and
turns off the comparison for the checker and mutate too, which is documented. No other in-repo reader of Cargo.lock goes through the walk.

## 5. Record
True as far as checked, except the points in A and the setup row in 1. Closing the issue lost only that gates 0.10.0 refuses
`--merge-ready` and that mutate 0.10.0 builds; leads survive in the design's alternatives. The design does not link the
distribution issue, but that issue links the design. `cargo klarch check` passes in the slot.

## Not covered
Windows, lock versions 1 to 3, a full upgrade from 0.12 to 0.13, the whole test suite.
