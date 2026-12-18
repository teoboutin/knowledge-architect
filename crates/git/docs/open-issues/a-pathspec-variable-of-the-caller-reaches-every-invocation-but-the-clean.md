---
kind: defect
---
# A pathspec variable of the caller's environment reaches every git invocation but the clean, so the checker exits 2

## Summary

`Invocation::run` keeps the four variables that change how git reads a pathspec,
`GIT_LITERAL_PATHSPECS`, `GIT_GLOB_PATHSPECS`, `GIT_NOGLOB_PATHSPECS` and `GIT_ICASE_PATHSPECS`,
for every invocation but `clean_untracked` and `clean_slot`, which remove them. With any of the four set, the
batch `git check-ignore` the checker reads fails, so `klarch check` exits 2 before its first check;
with two of them measured, the `git check-ignore` of a take fails too, before its first write; two
of them fail the staging of generated files, and one widens the paths `last_changed` reads.

## Details

### What

The invocations of `path@git@src/` that pass a pathspec, outside its tests:

| function | module | invocation | pathspec |
| --- | --- | --- | --- |
| `ignores` | `path@git@src/listing.rs` | `git check-ignore -q <path>` | the caller's path |
| `gitignore_files_cover` | `path@git@src/listing.rs` | `git check-ignore --no-index --stdin -z --verbose --non-matching` | the caller's path, on stdin |
| `ignored` | `path@git@src/listing.rs` | `git check-ignore -z --stdin` | the caller's queries, on stdin |
| `stage_generated` | `path@git@src/snapshot.rs` | `git --literal-pathspecs ls-files -s -z -- <paths>`, then the same with `-v` | the generated files' paths |
| `last_changed` | `path@git@src/history.rs` | `git log --format=%cs --name-only --relative -- <dirs>` | the caller's directories |
| `clean_slot` | `path@git@src/worktree/slot.rs` | `git clean -ffdx` with the build exclusion and its dry run | the same protected `:/` |
| `clean_untracked` | `path@git@src/worktree.rs` | `git clean -f -d --quiet -- :/` | the library's own `:/`, under none of the four variables |

`add_detached_worktree` and `remove_worktree` pass a path after `--` too, which `git worktree`
reads as a worktree's path, not as a pathspec (assumption, not measured under the variables).
`paths_changed_since` passes `--` with no path after it.

Measured with git 2.53.0 on Linux, in a scratch repository with a `.gitignore` holding `ig*`, a
tracked `ab/g` and a tracked `a*b/f`, each variable set to `1`:

- `git -c core.ignorecase=false check-ignore --no-index -z --stdin --verbose --non-matching` fed
  `igx`: exit 128 under each of the four, `fatal: igx: pathspec magic not supported by this
  command: 'literal'`, and `'glob'` under `GIT_GLOB_PATHSPECS`;
- `git check-ignore -q igx`: exit 0 with no variable; exit 128 under `GIT_LITERAL_PATHSPECS` and
  under `GIT_ICASE_PATHSPECS`; the two others were not run on this form;
- `git --literal-pathspecs ls-files -s -z -- ab/g`: exit 0 under `GIT_LITERAL_PATHSPECS` and
  `GIT_NOGLOB_PATHSPECS`; exit 128 under `GIT_GLOB_PATHSPECS` and `GIT_ICASE_PATHSPECS`, `fatal:
  global 'literal' pathspec setting is incompatible with all other global pathspec settings`;
- `git log --format=%cs --name-only -- AB`: nothing with no variable; `ab/g` under
  `GIT_ICASE_PATHSPECS`.

Through the binary, in this repository: `GIT_LITERAL_PATHSPECS=1 cargo klarch check` exits 2 with
``error: `git check-ignore -z --stdin` failed in <root>: fatal: .cargo/config.toml: pathspec magic
not supported by this command: 'literal'``.

Ruled out: both cleans, which the library runs with the four variables removed through
`Invocation::env_remove`, and which the test `the_clean_deletes_an_untracked_file_under_literal_pathspecs`
of `path@git@tests/clean_pathspec.rs` holds.

### Why it matters

Each failure is loud, an exit 2 or a refusal that carries git's reason, per
`design@git@failed-git-is-an-error`, so no verdict is wrong; but a user who sets one of the
variables in a shell profile, for git's own commands, can run no check, no `index --staged` and no
take, and the message names git's refusal of a path, not the variable. The widening of
`last_changed` under `GIT_ICASE_PATHSPECS` is silent: a listing's dates take in a directory that
differs from the asked one by case alone. The environment `Invocation::run` sets for every
invocation is the set `design@git@git-is-asked-through-invocation` names, beside
`design@git@repository-variables-dropped`, which drops the variables that point git at another
repository on the same ground: an answer about the project's own files whatever the caller's
environment names.

### What would close it

A decision on the variables for every invocation of the library: removed by `Invocation::run`, as
`design@git@repository-variables-dropped` removes the repository variables, which widens the set
`design@git@git-is-asked-through-invocation` names and moves the clean's removal into it, or kept
and named in each function's documentation as a refusal; recorded in `register@git@design`, with
a test per invocation above that sets each variable and asks its question, and the reproduction
through `klarch check` above passing or failing as decided.
