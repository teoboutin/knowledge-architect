---
kind: task
---
# The tests of the program are too long to read at once

`path@testing@tests/binary.rs` has 64 tests in 1,800 lines, about 30,000 tokens. Claude Code reads at most 25,000 at once, so whoever reviews a change to one
command reads the file in pieces. New commands have had test files of their own since December 2026, and nobody has divided this one, since other work was editing it.
The tests of `show`, `list` and `id` left it for `path@testing@tests/lookups.rs` on 25 December 2026, since they no longer start the program.

## First remove what is said twice

- 21 tests have a twin of the same name in `path@testing@tests/check_outcome.rs` and its modules, which compares the values. The one here keeps the exit
  code and the last line. For the ten about `commits`, one function derives both from the result, so two tests would do. One has a range where
  some commits pass and some fail and looks for a printed finding, as `a_failing_tree_is_a_finding_and_its_message_is_still_judged` does. The other has an empty range.
- Six tests of the refusal of a build from another checkout each put one crate in the wrong place, `history` twice. One loop over the libraries
  says the same.
- Two tests list every crate of the program in order, and each new crate means editing both. What matters is that the
  refusal prints a `cargo clean` for the linked crates, and that the summary names their directories.

This removes 400 to 500 lines, by estimate.

## Then divide it by command

Keep one test program and put modules under it with `#[path]`, as check_outcome.rs does. Each file directly in tests/ is a program of its own, which is
linked separately and starts its own build of `klarch`.

| Module | What it covers | Lines in December 2026 |
| --- | --- | ---: |
| process.rs | Closed output, no Git, the environment, the arguments | 630 |
| commits.rs | `commits` | 470, about 120 after the removal |
| writing.rs | `--fix`, `--staged`, `generate`, a commit hook | 320 |
| refusals.rs | Another version, another checkout | 260 |

The tests were grouped by name, so a few may belong elsewhere.

## When

After the parts of the record migration that edit this file have merged. If the tests are to move inside the test process first, per
`design@testing@nested-cargo-builds-the-binary`, many of them will change anyway, and dividing the file command by command along the way saves a
second move.

## Mock files that can go at the same time

No test needs these files of the mock `unsound`, and `dirhome` shows the same. In its plan `a-defective-plan`, they are a-slice-file.md, a-step/README.md,
material/search/verdicts.md and the README of the harvested step. The comment at the top of the manifest still counts the first and the third as
defects, which they no longer are. The README beside the plans is another. In `planted`, the harvested deliberation.md of `m-one` says that a note cites it,
and none does. They were left because a rename of that directory was under way.
