# Report: how we build and test (branch rm-build, ba90af026 on record-migration 334f78293)

## Where the 15 subjects went
| Old | Now |
| --- | --- |
| platforms-served, principle consider-portability | platforms-served (principle removed) |
| platform-skips, no-skip-where-links-are-refused, symlink-helper-home | platform-skips |
| line-endings-of-this-repository | same |
| toolchain-is-pinned | same |
| doc-lints-table, documentation-lints-on-every-crate | doc-lints-table |
| cause-text-by-fragment-unless-absence | same |
| scratch-removed-by-a-guard, tempfile-for-tests-alone, nothing-sweeps-a-killed-run | scratch-removed-by-a-guard, principle test-scratch-lifetime kept |
| a-build-is-tied-to-its-checkout | same, Cargo facts in grounding shared-target-directory |
| dev-deps-opt-level, workspace-crates-at-opt-level-0 | development-optimisation |
| new | tests-apart-from-the-callers-git, target-directory |

New grounding: shared-target-directory, compiler-cache-key (root), variables-git-sets-for-commands (version-control), each with a script.
New issues: gates@the-gates-pass-on-the-repository-a-hook-names, worktree-pool@the-guard-on-redirected-directories-was-never-run-on-windows. Closed: check@where-to-refuse-foreign-builds.

## Dropped for lack of support
Every "nearest rival" and "the session ranked"; "the choice is given on the owner's word" for level 0; "internal callers need contracts too"; the comparison with mod-tempdir, testdir and a lock file (kept as grounding); the claim that each skip names its reason.

## Proof of the GIT_DIR repair
prove.sh in this directory. Without the runner, one test program under `git rebase -x` in a linked worktree of a clone: 65 failures, core.bare=true, user.name=fixture, a tag, the files overwritten.
With it: whole suite, exit 0, refs, index and configuration unchanged. Run before the last rebase, with the script as committed. With signing by a refusing key, updateRefs, zdiff3 and showUntrackedFiles=no set together: exit 0.
A first version followed githooks(5) alone and failed two tests, because GIT_SEQUENCE_EDITOR stayed.

## Files of other parts
testing: tests/binary.rs, history.rs, changelog_checks.rs, check_outcome/generated.rs, extension_api.rs, links/mod.rs. cargo-reader: Cargo.toml comment. init: scaffold/cargo-config.toml (comment), creating-projects.md. workflow: setup.md, docs/design/README.md. transcript: prefixes of four temporary directories and a comment.

## Not done
Windows not tried beyond Clippy. CI not measured. Suite with TMPDIR inside a pool directory still fails, documented. No minimum Rust version declared.
