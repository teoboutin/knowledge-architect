# Changelog of knowledge-architect-create

This file holds the entries of this crate only. The changelog of the whole project is CHANGELOG.md in its repository.

Categories, in order: Migration, New features, Workflow.

Versions with no category and no class: 0.1.0.

## Next release

- Migration, major: `init` without `--rust` refuses, exit 2 and writing nothing, a `.gitignore` at
  PATH that is a symbolic link, a directory or text that is not UTF-8, as `--rust` already did:
  make it a regular file of UTF-8 text before running `init`.
- New features, minor: `init` writes the principles home of the root, docs/principles.md, with a
  title and no entry.
- New features, patch: the workspace's Cargo.toml that `init` writes when `InitOptions::rust` is set
  builds the dependencies at opt-level 1 in the dev profile, `opt-level = 1` under
  `[profile.dev.package."*"]`, the workspace's own crates staying at 0.
- New features, minor: under the `claude` harness, which the manifest it writes declares, `init`
  makes `.gitignore` ignore `CLAUDE.local.md`, appending the line under `# Added by klarch` to an
  existing file, after `/target` under `--rust`, so the project it creates passes the check. Inside
  a repository, whether a rule, this one or `/target`, is already there is asked of the
  repository's `.gitignore` files alone, as the check asks it, whether or not a `.gitignore` stands
  at PATH: a rule they cover is not written, and a line of the clone's `.git/info/exclude` covers
  nothing. Outside one, a line spelling the rule in the existing file covers it.

## 0.11.0

- Migration, major: every plan document is a directory. A spec `docs/plans/specs/<id>.md`, in a group
  of specs/ or not, moves to `docs/plans/specs/<id>/README.md`, and a slice
  `docs/plans/milestones/<milestone>/<slice>.md` to `docs/plans/milestones/<milestone>/<slice>/README.md`;
  a spec file, or a slice file beside a milestone's `README.md`, is a finding naming the directory. A
  subdirectory of specs/ that holds a `README.md` is a spec, and any other is a group, as before. The
  sections Threads and Arguments of a plan's `README.md`, a milestone's and each slice's included,
  move with their items to a `deliberation.md` beside it, which holds those two sections: a
  `README.md` holding either is a finding. A plan's directory holds nothing else but `search/`,
  with `discussion-<n>.txt` and `design-audit-<n>.txt` alone, and `transcripts/`, with `<n>.txt`
  alone, `<n>` a number from 1 with no leading zero; a milestone's holds besides its `index.md`, its
  slices' directories and `harvested/`. The `.txt` files are never parsed. No citation changes: `spec@plans@<id>`, `spec@<milestone>@<slice>` and every item
  reference resolve as before, and a `path` reference to a plan document's directory or to a file in
  it is refused, its finding naming the plan's reference. A project moves each file with `git mv`,
  moves the two sections by hand, then runs `klarch index`, all in the commit that moves the pin,
  per the primer's section "Every commit of a branch is judged by the checker at its tip". This holds for every project the consumer's tests build, mock
  projects included. `init` writes the homes of specs/ and milestones/ with a text that states the
  new layout.
- New features, minor: every published crate compiles for Windows, where `knowledge-architect-git`, and
  each crate that depends on it, did not.

## 0.10.0

- Migration, minor: the primer's import line counts only as the root CLAUDE.md's first line, exactly,
  with no space before or after it; anywhere else, the check `agents` reports that the root
  CLAUDE.md does not import the installed primer on its first line. A project moves the line to the
  top of the file, above its title. This holds for every project the consumer's tests build, mock
  projects included. `init` writes the import line first, then the title.
- New features, minor: the package `knowledge-architect-create` holds the logic of `init` and `new-component` as typed functions,
  and the rule on a project's name, `check_name`, which a declaration calls while parsing.
