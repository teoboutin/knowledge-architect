---
name: klarch-release
description: MUST use when the owner asks to publish a version of knowledge-architect to crates.io, and when a merge adds a published crate or removes one whose only version is its placeholder. Covers choosing the version, the changelog section, the checks of the shipped text before publishing, the package lists, the dry run, the review and merge that come before publishing, the owner's word to publish, the tag and the publish, and what to do when a publish fails part-way; and the placeholder a new crate takes after the merge of the branch that adds it, or that leaves with a crate removed before its first release.
---

# Release

Scope: publishing one version of the published crates, from main: every crate under crates/,
whose package names
`cargo metadata --no-deps --format-version 1 | jq -r '.packages[] | select(.publish != []) | .name'`
prints. Also the placeholder that takes a new crate's name after the merge of the branch that adds
the crate, `skill@klarch-release@new-crate-placeholder`. xtask, under tools/, is never published. The versioning policy is
`design@knowledge-architect@versioning-policy`, and every published crate shares one version, per
`design@knowledge-architect@version-lockstep`.

**Everything that can be undone comes before the publish, which cannot.** A merge to main is
repaired by a later commit; a version on crates.io can be yanked and never deleted. So the release
is reviewed and merged first, and published from main last, on the owner's word, per
`design@knowledge-architect@publish-after-merge`.

Not covered here: **a repair to a crate's code** found on the release branch,
`skill@klarch-development`; **the changelog entries of each change**, which each branch writes, per
`instructions@git-workflow`, point 1; **the review itself**, `skill@knowledge-architect-review`,
which step 9 dispatches.

## The release branch `##release-branch`

On a branch of its own, `release-<version>`, under the Git rules of the root `CLAUDE.md`:

1. **The version.** Choose it under the versioning policy, and set it at every site:
   - `[workspace.package] version` in the root Cargo.toml;
   - the exact pins `version = "=<version>"` between the workspace crates, in the Cargo.toml of
     each crate under crates/ that depends on another, which the grep below finds;
   - Cargo.lock, which any cargo command rewrites for every workspace package;
   - the status line: the opening sentence of `## Status` in the root README.md. Change the
     number, and any other part of the sentence the release makes false.

   `git grep -n '<previous version>'` finds every site that still names the previous one. A
   statement about a past version, such as a released changelog section or an issue entry's
   evidence, and an example inside a skill, such as an xtask manifest's own version, are not
   sites.
2. **The changelog.** In the CHANGELOG.md of each crate under crates/ whose `## Next release`
   holds an entry, rename that heading to `## <version>` and write an empty `## Next release`
   above it, or, where `## <version>` already exists, move the entries into it and leave the
   emptied `## Next release` in place: every crate's file holds that section, and a version heading
   with no entry is a finding, so a crate whose section is empty keeps it as it is. Each branch
   wrote its own entries in its crates' `## Next release`, per
   `design@knowledge-architect@the-branch-writes-its-changelog-entries`. Then run
   `cargo klarch index`, which writes the assembled CHANGELOG.md at the root. The version chosen at
   step 1 follows the highest bump class among its entries over every crate, a patch at least,
   which `cargo klarch check` judges.
3. **Commit**, with `cargo klarch check --staged` before and
   `cargo klarch commits origin/main..HEAD` after: the whole branch, per
   `instructions@verify-mechanically`, `design@agent-skills@staged-check-before-each-commit`, and
   `issue@check@branch-sha-citations-are-judged-within-the-range-only`.
   Cargo refuses to package an uncommitted tree, so the commit comes before the next steps. Then
   push the branch, which has no pull request until its work is ready, per
   `instructions@git-workflow`, points 1 and 4.
4. **The shipped text cites no entry.** `cargo klarch check` judges this for the primer, the
   skills and the agents, which knowledge-architect.toml declares at the level `entries` of
   `[walk.citation-free]`, per `design@agent-skills@shipped-text-cites-no-entry`: its pass at step
   3, `cargo klarch check --staged`, is this step's verdict for them, except for a span that names
   `path@*@<path>`, which the level admits and which must be a path every conforming project holds. The saved workflows are
   `.js` files no walk reads, so list every backticked span with an `@` in their installed copies,
   which hold the text as it ships, and read each one:

   ```sh
   grep -noE '`[^`]*@[^`]*`' .claude/workflows/knowledge-architect-*
   grep -rnoE 'path@[*]@[^[:space:]]*' .claude/knowledge-architect .claude/skills/knowledge-architect-* .claude/agents/knowledge-architect-*
   ```

   A span is a reference candidate when its head before the first `@` is a kind or an anchor, per
   `design@model@at-span-candidate-rule`. Every candidate either carries a placeholder in
   angle brackets, as in `design@<anchor>@<id>` or the goal form `goal@<id>`, is a path or a
   register's home every conforming project holds, `path@*@<path>`, `path@plans@<path>`,
   `register@*@<register>`, `register@plans@<register>` or `register@goal`, or cites the shipped
   set's own skills, agents, primer and sections, as `skill@<name>@<slug>` or `primer@<slug>`, which a test of the checker resolves
   within the set. No candidate names an entry.
5. **Every name the shipped text uses is shipped**, per `design@agent-skills@no-external-handoff`:

   ```sh
   grep -rhoE 'knowledge-architect-[a-z-]+' .claude/knowledge-architect .claude/skills/knowledge-architect-* .claude/agents/knowledge-architect-* .claude/workflows/knowledge-architect-* | sort -u
   ```

   Each name must be a shipped skill (`content/skills/<name>/`) or a shipped agent
   (`content/agents/<name>.md`) or a shipped saved workflow (`content/workflows/<name>.js`), each
   installed as `knowledge-architect-<name>`, or one of the published crates. Every document the shipped text relies on in a project, such as the knowledge
   table, is written by an installed skill.
6. **crates.io.** For each crate, the version itself must be absent, and the crate is either one
   crates.io does not hold yet or one owned by the owner's account. The checks of each crate:

   ```sh
   curl -s -A 'knowledge-architect release check' https://crates.io/api/v1/crates/<crate>/<version>
   curl -s -A 'knowledge-architect release check' https://crates.io/api/v1/crates/<crate>
   ```

   The first answers 404 whenever the version is absent; the second answers 404 only for a new
   crate, and otherwise lists the crate, whose owners `https://crates.io/api/v1/crates/<crate>/owners`
   lists. A crate the second answers 404 for has no placeholder, which the merge of the branch that
   added it should have published: tell the owner, who publishes it as
   `skill@klarch-release@new-crate-placeholder` says before the tag of step 11.
7. **The package lists.** `cargo package --list -p <crate>` for each crate. Each lists its sources,
   its Cargo.toml, its README, its CRATES-IO.md, its licence files and its CHANGELOG.md, and agent-skills also its
   build script, content/, snippets/ and fragments/, beside the three files Cargo generates for every package,
   `.cargo_vcs_info.json`, `Cargo.lock` and `Cargo.toml.orig`, per
   `design@knowledge-architect@package-include-whitelist`. Compare each
   list with these, and report to the owner every file the step does not name. The owner may read
   the lists; the release does not wait for it.
8. **The dry run.** `cargo publish --workspace --dry-run` passes, skips xtask, and orders
   each crate before the crates that depend on it. Its warning "ignoring test `<name>`" for each
   name `<name>` among the files `<name>.rs` that `git ls-files ':(glob)crates/*/tests/*.rs'` lists
   is expected: the whitelist keeps the tests out.
9. **The gates and the review.** First, the opt-level of the workspace's crates, chosen as
   `design@agent-skills@workspace-opt-level-measured` says, at the occasion
   `design@agent-skills@workspace-opt-recheck` gives: read `design@knowledge-architect@dev-deps-opt-level`
   whole, and re-take its iteration, by its command, with the profile as it stands and with the
   workspace at 1. Where the workspace at 1 gives the shorter iteration,
   `rejected@knowledge-architect@dev-profile-opt-level` reopens, under
   `skill@knowledge-architect-design`. This repository's pin is `"self"` and never moves, so the
   release is its occasion for the re-check that `skill@knowledge-architect-setup@moving-the-pin`
   gives a pin move. Then each tripwire whose horizon passes at this release's tag is deleted on
   this branch, ahead of the tag, in a commit that names the tag as the occasion, as its horizon's
   exit says: no branch is opened between this branch's merge and the tag of step 11, and the
   review below reads the deletion. Then `cargo --locked x gates --merge-ready`, then the push, and the
   review
   under `skill@knowledge-architect-review`. Its axes include
   `agent@klarch-changelog-reviewer`, dispatched on `v<previous>..<commit under review>`, the head's commit at the dispatch: every change of the range
   has the entries the policy owes, and each entry's class, category and crate are right, per `design@knowledge-architect@changelog-reviewed-at-the-release`. The axis is one agent
   or several, each briefed with some of its predicates or a sub-range of that range, at your
   judgement; an entry's net effect, per `design@knowledge-architect@changelog-entries`, is judged
   by an agent given the whole range. A repair lands as `skill@knowledge-architect-review@what-review-leaves` says, and
   each of steps 2 and 4 to 8 whose result the repair changes runs again on the head.

## Merge, then publish `##merge-then-publish`

10. **Merge** under the root `CLAUDE.md`'s merge predicate. Before the merge, record the reviewed
    head, `git rev-parse HEAD` on the branch, in the conversation, since a shell variable may not
    outlive the command that set it: the merge deletes every ref that names it, and step 11
    compares with it. From the merge until the publish, main's
    README status line names a version that is not yet on crates.io.
11. **Tag**, with a clean tree on main, once every new crate of step 6 has its placeholder and its
    trusted publisher. crates.io serves a crate's trusted-publisher configuration only to a
    logged-in request, so ask the owner to confirm it for each new crate, and check that the
    crate's `trustpub_only` field, at step 6's second address, is `true`: it verifies that trusted
    publishing is required, so that a publish with no configured publisher fails, and not the
    configuration itself, per `design@knowledge-architect@owner-confirms-the-trusted-publisher`.
    Run the first two commands below, then give the owner the last two, which you run yourself only
    where the owner asks you to: the tag and its push, which starts
    `path@knowledge-architect@.github/workflows/release.yml`, are the owner's, since the harness's
    auto mode refused the push to a session that ran it as this step's own, per
    `design@knowledge-architect@owner-pushes-the-release-tag`.

    `<main checkout>` is the first path `git worktree list` prints: git refuses to check out main in
    a feature worktree while the main checkout holds it, and the tag is made on main's head there.

    ```sh
    git -C <main checkout> pull --ff-only
    test "$(git -C <main checkout> rev-parse HEAD^{tree})" = "$(git rev-parse <the head recorded at step 10>^{tree})"
    git -C <main checkout> tag -a v<version> -m "Release <version>"
    git -C <main checkout> push origin v<version>
    ```

    Once the push has run, run `git ls-remote origin refs/tags/v<version>`, and go on
    only when it prints the tag's line: it exits 0 whether or not origin holds the tag.
12. **The owner's approval.** The workflow's `verify` job checks that the tag names a commit on
    main and the version every crate carries, and its `gates` job runs the gates on Linux, Windows
    and macOS at the tagged commit. Its `publish` job waits for both, then for the approval of the
    environment `release`, which is the owner's word to publish, per
    `design@knowledge-architect@owner-word-mechanism`. Give the owner the run's address,
    `gh run list --workflow release.yml --branch v<version> --limit 1 --json url,databaseId`. With
    it, give the owner the published crates whose CHANGELOG.md holds no section `## <version>`: the
    release gives them a version with no change their consumers plan for, the cost
    `design@knowledge-architect@version-lockstep` accepts. A crate with no entry in a version has no
    section for it, per `design@model@absent-version-section`:

    ```sh
    for f in crates/*/CHANGELOG.md; do grep -qxF '## <version>' "$f" || echo "${f%/CHANGELOG.md}"; done
    ```

    Only the owner approves: never approve a deployment, though the agent's `gh` can. Then follow the
    run with `gh run watch <run id> --exit-status`, and once it passes, check step 6's first address, the version's, for
    each crate: the version must now be present. The publish credential is a token crates.io issues
    to the run, per `design@knowledge-architect@publish-credential`, so nobody logs in to crates.io
    to publish a real version.

## A new crate's placeholder `##new-crate-placeholder`

A crate crates.io does not hold yet takes a placeholder version, which holds its name until the
release workflow publishes its real version, per `design@knowledge-architect@new-crate-placeholder`
and `design@knowledge-architect@placeholder-at-the-merge-of-its-crate`. After the merge of the branch
that adds a published crate, the owner, never the agent, publishes its placeholder with an API token,
from a scratch directory outside every repository, `<directory>` being the crate's directory under
crates/:

```sh
cargo new --lib --vcs none <crate> && cd <crate>
: > src/lib.rs
printf '%s\n' "# <crate>" "" "A placeholder that holds this name for the crate developed in https://github.com/teoboutin/knowledge-architect/tree/main/crates/<directory>. Its first real version is published by the next release of knowledge-architect." > README.md
# In Cargo.toml: version = "0.0.0", license = "MIT OR Apache-2.0", readme = "README.md",
# repository = "https://github.com/teoboutin/knowledge-architect", and
# description = "Placeholder of a crate of knowledge-architect, published at its next release"
cargo publish
```

Then, in the crate's settings on crates.io, the owner adds its trusted publisher, this repository,
the workflow file release.yml and the environment `release`, and turns on "Require trusted
publishing for all new versions". crates.io limits how many new crates one account publishes in a
short time, per `path@knowledge-architect@docs/grounding/crates-io-publishing.md`: a publish it
refuses answers HTTP 429 with the time to retry, after which the owner publishes that placeholder
again.

After the merge of a branch that removes a crate whose only version on crates.io is its placeholder,
the owner deletes that crate on crates.io, which crates.io allows while the crate has one owner, few
downloads and no dependents, per the same file.

## When the publish fails `##failed-publish`

The `publish` job uploads the crates one by one, in the order of its list in
`path@knowledge-architect@.github/workflows/release.yml`, and skips a crate whose version crates.io
already holds. A crate it uploaded stays published.

- **The `verify` job or the `gates` job failed, the owner declined, or nothing was uploaded**:
  delete the tag, with `git push origin :refs/tags/v<version>`, which you give the owner to run, or
  run where the owner asks you to, as step 11's push;
  once it has run, run `git ls-remote origin refs/tags/v<version>`, and only when it
  prints nothing, `git tag -d v<version>`; repair on a branch, run again on its head the steps that
  step 9 names for a repair, and release the same version again from step 9.
- **Some crates were uploaded**: re-run the failed job, `gh run rerun <run id> --failed`, from the
  same tag, per `design@knowledge-architect@partial-publish-rerun`; where the re-run waits for an
  approval, the owner gives it as at step 12. If that cannot succeed without a change to the
  code, the uploaded crates keep the version, and the next release is the next patch version for
  every published crate, per `design@knowledge-architect@version-lockstep`; the uploaded version is yanked only
  if it is broken.
- **In either case**, main's README status line is wrong until a repair lands, through a branch and a
  pull request like any other change.
