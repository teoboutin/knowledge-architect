# Open defects at check, model and query, before 0.13.0

Question: does each of the 20 open defects at these anchors still exist, and does it belong before the release, in a
quick repair, in a closure or later? Developing on Windows is out of scope.

Examined at 2cd37811d, in pool slot 1, on Linux. "Run" means a trial with the debug binary over a fresh
`init --docs-only` project (`p/` beside this file). "Read" means the code alone. "Repair tried" means that I made the
change in the slot and then discarded it. The first four repairs (reading copy, link into a plan, changelog
Cargo.toml, submodule) are in `trial.patch` beside this file, without tests of their own.

## Result

- Before the release: none has to hold it. No defect loses authored text. The silent wrong answer
  (`unreadable-input-disappears-from-lookup`) needs a tree that `check` already fails, naming the file.
- Quick: 9 issues, 8 repairs.
- Close: 2, one solved and one duplicate.
- Later: 9.

## Every issue

| Issue | Still there? | Who meets it | Group | Repair and cost |
| --- | --- | --- | --- | --- |
| check `release-without-entries` | Yes, run. 0.2.0 (minor), then 0.2.2 (patch) gives "gives `0.2.1`", with advice to renumber | Any project with `[changelog]` that publishes a patch with nothing to announce. The most ordinary case of the 20. Way out: list the later version in `[changelog] unclassed` (run, the finding goes) | Quick, needs one choice | `check/src/check/changelog/bump.rs`, `check`: for a patch, accept any higher patch number under the same first two numbers. About 5 lines, a test and a sentence in `design@check@changelog-bump-check`. Cost: a patch number skipped by mistake is no longer reported. Not tried |
| check `a-reading-copy-cut-short-stops-the-next-fix` | Yes, run. With a file size limit of 0, `check --fix` leaves docs/principles.md at 0 bytes and the next `--fix` refuses | Someone whose disk fills. Rare | Quick | `check/src/commands/apply.rs`, `into_working_tree`: call `replace_page` for every file instead of `std::fs::write`. Net 2 lines fewer. Repair tried: the old file survives the same failure, the tests of model, check, testing and cli pass. A replaced file gets default permissions |
| check `partial-output` | Yes, same code and same trial | Same | Quick, same repair | Closes with the row above. A test can occupy the temporary name so that the write fails |
| check `a-refused-link-into-a-plan-suggests-a-form-check-refuses` | Yes, run. The advice is a `path@` reference, which is then refused in favour of `work@<id>` | An agent linking one working document to another. Ordinary, costs one more round | Quick | `check/src/check/references/paths.rs`, the `None => LinkRepair::Outside` arm, plus a variant in `finding.rs`: "cite it as `work@<id>`, and name a file inside it in prose". About 12 lines. Repair tried, tests pass. `LinkRepair` is a public enum, so the variant is a breaking change for a library user |
| check `an-extension-s-generated-file-names-one-repair-whatever-tree-is-judged` | Yes, read: `GeneratedRepair::Extension(action)` prints the fixed text | Authors of an extension and their users. Thaum has one | Quick | `check/src/check/generated/finding.rs`, `GeneratedRepair::text`: put `index_repair(context)` before the extension's text. One line, no interface change. Repair tried: only the unit test that pins the text, `the_repair_is_the_writer_s_under_the_context`, needs changing. Do not drop `action`: thaum's says to read the diff as a release work list |
| query `show-answers-otherwise-than-the-check-on-some-references` | Yes, run. The first issue of a project shows `-`, the next new one `uncommitted` | Every new project, once. Cosmetic, but the README of cli (line 237) promises `uncommitted` | Quick | `git/src/history.rs`, `last_changed`: return an error where git fails, and in `query/src/rows.rs` print `-` only then. About 10 lines and a test. `last_changed` is public with one caller here. Not tried. The issue's "other cases" need no code before closing |
| query `unreadable-input-disappears-from-lookup` | Yes, run. After a bad byte in notes.md, `show` drops it from the references and exits 0 | Someone with a file that is not UTF-8. `check` fails on it and names it | Quick | `query/src/show.rs`, at the three calls of `reverse::render`: add a line naming each document that could not be read. About 15 lines and a test. Withholding the answer, as the issue asks, is a larger choice. Not tried |
| model `an-ignored-path-with-no-slash-passes-by-build-state` | Yes, run. `build` under a `build/` rule fails with no directory, passes after a build | Someone who cites an ignored directory without its slash: passes locally, fails in CI | Quick | `model/src/resolver.rs`: `ignore_queries` also asks the spelling with a slash, and the three lookups accept either. About 12 lines and a test over both trees. Not tried |
| model `a-path-git-reads-as-a-pathspec-stops-the-run-or-misreads` | Yes, run for a link, a submodule and `:!x.md`: exit 2, no file or line | A project with a submodule or a linked directory that cites a file inside. The message does name the path. Way out: `path@elsewhere@vendor/a.md` (run, passes) | Quick in part | `model/src/resolver.rs`, end of `ignore_queries`: drop paths below an entry of `model.links()`. 3 lines. Repair tried: `check` then reports README.md:4 with exit 1, tests pass. `check --staged` still exits 2, because `Model::from_documents_under` holds no links, so passing them in is part of the repair. The pathspec magic cases and a message judged through the tip's link stay open. Nobody writes the first |
| check `the-tests-read-the-machine-s-git-configuration` | No. `.cargo/run-apart-from-git.sh` removes `GIT_*` and the user's configuration for every test Cargo starts. Run: with a global configuration that forces failing signing, a missing hooks path and a missing template, the check, testing and cli suites pass (42 results ok, none failed) | Nobody on Linux or macOS through Cargo | Solved | Close. `design@knowledge-architect@tests-apart-from-the-callers-git` states what stays uncovered: Windows, and a test program started without Cargo. Seven places cite the issue and must point there: cli/tests/init.rs:1239, git/src/invocation.rs:435, git/tests/update_worktree_refusal.rs:43, worktree-pool/src/test_support.rs:7, docs/roadmap.md:49, xtask/tests/gates_bin.rs:82 and the model issue on the per-clone exclude file |
| check `plan-link-repair` | It is the same defect as `a-refused-link-into-a-plan-…` | Same | Duplicate | Close now in favour of the other. Nothing refers to it |
| check `a-parent-tree-that-cannot-be-assembled-serves-as-no-parent` | Yes, run with a parent whose manifest holds a table the tip refuses | An upgrade branch whose first commit closes an entry in its message. Loud, and the reference can go in a later commit | Later | A simple refusal would fail every upgrade branch, since the parent there is expected to be unreadable. This project's own v0.12.0 manifest stops in phase 1 today. Needs a design |
| check `an-unread-changelog-cargo-toml-also-raises-findings-for-fewer-crates` | Yes, read | Someone with two changelog crates and a broken Cargo.toml, for which Cargo fails too | Later | Two conditions on `crates.trouble().is_empty()` in `check/src/check/changelog/mod.rs`. Tried, existing tests pass, but the reported case was not run. Cheap if someone is in that file |
| check `a-linked-manifest-splits-the-readers` | Yes, run. Without a `skip-files` row naming the manifest, `check` refuses the link too | Nobody in ordinary use | Later | The owner wants every link refused, after a discussion. That is a stricter check, which breaks projects whichever release brings it |
| check `a-placeless-finding-of-a-commit-s-tree-names-no-commit` | Yes, read (`history.rs`, the `source_mut` loop) | An extension that returns a finding without a place | Later | Needs a new variant of the public `FindingSource` |
| check `moved-checker-sources-in-history` | Not rerun. The compiled directories are still what decides | This repository, or an extension author, on a branch that moves the checker's crates | Later | Needs machinery. The issue doubts that it is worth it |
| model `a-span-whose-head-shortens-a-kind-passes-the-check-silent` | Yes, run with `desig@demo@foo-bar` | Anyone who mistypes a kind. The reference is silently no reference | Later, first in line | Reporting an unknown kind before a declared anchor and an entry id took 8 lines in `entity.rs`, `candidate`. No new finding in this repository. Two tests fail, `design_area_names_are_local_and_subjects_have_their_own_namespace` and `old_records_are_reported_with_everything_else`. It reopens `design@model@at-span-candidate-rule` and makes the check stricter |
| model `unstaged-link` | Yes, run | Someone who replaces a tracked file by a link and has not staged it. Staging settles it | Later | Small, belongs with the decision on links |
| model `a-link-target-s-escapes-and-a-title-s-parentheses-are-read-unlike-commonmark` | Yes, read (`MD_LINK` unchanged) | Nobody seen. A name holding `<` is refused by the check anyway (run) | Later | Angle brackets are a way out |
| model `a-backslash-or-a-drive-prefix-in-a-pointer-is-read-by-the-system` | Yes, read | Projects developed on Windows | Later | Out of scope for now |

## What I did not establish

- The four repairs marked "not tried" are estimates from reading.
- I did not run the extension defect through a real extension, nor the placeless finding, the unusable Cargo.toml or
  the moved crates.
- The patch passed the tests of model, check, testing and cli, not the full gates.
