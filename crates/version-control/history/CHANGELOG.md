# Changelog of knowledge-architect-history

This file holds the entries of this crate only. The changelog of the whole project is CHANGELOG.md in its repository.

Categories, in order: Migration, New features, Workflow.

Versions with no category and no class: 0.1.0.

## Next release

- Migration, minor: `klarch history backups` drops a backup by age or by name
  even when nothing else holds its commits. It used to refuse. Before
  you run `--older-than <n>d --apply`, read the list for a branch you may still
  want. A rewrite that succeeds now prints the command that drops its own backup. Run it once you
  have checked the result.
- New features, minor: `klarch history move-commits` no longer stops when a
  renamed file or a change that is partly upstream alters the patch of a commit.
  `git rebase` accepted these. The result is still compared with the files at HEAD
  after reordering or folding.
- New features, minor: `klarch history squash-scattered --fixups` can fold a
  fixup that repairs what kept the generated files from being written, such as
  a malformed changelog line.

