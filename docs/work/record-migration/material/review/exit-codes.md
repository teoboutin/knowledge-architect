# Review of 3e7ecf0f2, exit codes when nothing is found

Read alone, against origin/main. Trials used the release binary built in slot 3, in throwaway projects since removed.
My context held an unrelated remark about owner involvement, of unestablished author. It did not bear on this review.

## 1. Behaviour

### Defect: `partition` reports success over a damaged or unreadable goals register
Exit 0, "The register goal has no entry to divide.", nothing on stderr, for docs/goals.md that:
- is not UTF-8, has mode 000, or is listed by Git but deleted. `show register@goal` prints "Incomplete listing. Cannot read docs/goals.md".
- holds goals that all lack a valid slug (also in docs/goals/). `show` counts them and prints "[missing slug]".
`check` exits 1 in each. The old code ended all of these with 2, since any empty selection was an Err.
Consequence: a dispatcher concludes there are no goals to examine. It also runs against principle@validate-before-exploration.
Already true before: a register with one good and one slugless goal exits 0 and drops the second silently.
The added sentence in selection.md documents this, but the README, the message and the issue do not mention it.
Possible repair: keep 2 when a file of the register could not be read or an entry lacks its id. At least have the message say so.

### Defect: `issues` does the same
An issue file with invalid UTF-8, or one with no title: `issues` prints "(no entry)" and exits 0 (was 1).
For the invalid UTF-8 file, `show register@trial@issue` lists "[missing title]". The author named only `partition`.

### `squash-scattered --fixups` is sound
0 and no ref moved: empty range, clean, dirty, detached and dirty, a merge without fixups, with and without --apply where tried.
2: missing base, no base given, unborn branch, a missing commit object. 1: a fixup with a dirty tree, on a detached HEAD, or without a target.
Skipping the two checks is safe: the early return precedes any write, and range and commits are read first.
Small loss: the range line no longer names the branch or says HEAD is detached.
Not tried: a rebase in progress, a shallow clone, grafts.

## 2. Dependants
Searched Rust, Markdown, TOML, YAML and shell, except docs/work and docs/plans. Nothing relies on the old codes in CI, the gates, the scaffold or the handbook. investigate.md already asks for `check` before `partition`.
crates/cli/tests/fixture_pin.rs says "0 with a row, 1 with none". That is now false; the test still passes, as it accepts both.

## 3. Tests
Ten runs of `mutate`. Eight caught: each part of the filter condition of `issues`, the partition rule, its message, and both halves of the squash early return.
Survived in both suites tried (testing's partition tests, query's partition tests): dropping `component.is_some()` in partition.rs.
So `partition goal --anchor X` could go from 2 to 0 unnoticed, though the README promises 2 and the issue leaves it to the owner.
No test covers a damaged register. Tests of query, history, cli and testing pass, and `check` passes.

## 4. Texts
- Changelogs: the line "  1. They are" opens a numbered list in Markdown, so the sentence loses its "1" and splits. Rewrap it in crates/cli/CHANGELOG.md and regenerate. By the CommonMark rule; I did not render it.
- Class major fits: documented codes change for scripts. Leaving `partition` out is right: v0.12.0 has no such command.
- README table: confirmed by running, except `transcript list` with a filter, `show --tag`, `history backups`, `worktree prune`, `migration registers`, `mutate restore`, and `commits`/`changelog` with an empty range.
- Help texts and design are right about the three commands.
- Issue: its cases are stated fairly, and the codes of the five cases were confirmed. It should also hold the damaged-register case unless that is repaired, because the owner agreed to 0 for an empty collection, not an unreadable one.
