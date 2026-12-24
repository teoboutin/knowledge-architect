# Review of cc3837ad7 against origin/main (fd6543d22)

Verdict: no blocking defect. Four low-severity points.

## 1. Correctness
Method: a small driver linked to the gates library of origin/main and of HEAD, running `rebased`, `clean`, a script
that makes a repository, and the README's `staged` gate. Git 2.53.0, Linux. Scripts and output are in evidence/ (paths inside
name directories I deleted afterwards).

- pre-commit, pre-push, `rebase -x` and `bisect run`, each in a main worktree, a linked worktree and a linked worktree of a bare
  repository. In the two linked layouts, origin/main's gates changed user.name in all eight cases and the index in all eight, and HEAD's in none.
  With pre-commit the old commit deleted all the project's files, as the design says. The main worktree was safe with both.
- README's staged gate compiles. With `git commit -a` and a broken citation it refused the commit, in main and linked worktrees, and
  with the project at the top or in a subdirectory (the hook did cd there).
- `--merge-ready` in pre-commit: `clean` fails and names GIT_INDEX_FILE, as documented.

Findings (low):
a. A project whose repository only GIT_DIR/GIT_WORK_TREE name (separate git dir), inside another repository: `rebased` now passes on
   the OUTER history. By reading, origin/main judged the named one. `clean` already judged the outer one and failed, so the merge-ready run still failed.
   design@git@repository-variables-dropped says such projects are unsupported, agreed by the owner. The gates' README and design do not say it applies to them.
b. pre-receive on a server: GIT_QUARANTINE_PATH stays, and a test that commits fails with "ref updates forbidden inside
   quarantine environment". Loud, no damage, not in the README, which says "from a hook".
   By reading, origin/main also kept the variable, so this is no regression.
c. The README gate uses `env::var(..).ok()`: a non-UTF-8 index path is dropped silently and the usual index judged. Read, not run.

## 2. Tests
23 tests of gates_bin pass. `klarch mutate`, all caught: loop removed (2 tests fail), GIT_INDEX_FILE removal removed, GIT_COMMON_DIR replaced in the
shared list, every GIT_* removed, envs applied before the GIT_INDEX_FILE removal (1 test each). No test makes a repository from a real hook.

## 3. Public surface
Exporting the list is right: one list, crate internal per design@knowledge-architect@this-repository-s-consumer-interface, so no entry
of its own. `run_captured` is promised and a use that worked can stop, so major fits the versioning policy. Rustdoc builds with -D warnings.

## 4. Record
`klarch check` passes. The statements I tried hold. No live reference to the closed issue; one historical build report names it.
d. The issue's third lead, refusing to start, is not in the gates design. A reason exists in design@git@repository-variables-dropped. 
Also: tools-run-git-past-the-wrapper, edited here, says 29 files. Its own command gives 33 at HEAD. I did not count at origin/main.

## Not covered
Windows, macOS, Git older than 2.53.0, the full gate run, `cargo x gates` itself in a hook, the GIT_SEQUENCE_EDITOR statement.
