# Release

Before adding a published crate, use the project handbook reference
on adding a published crate. It covers the dependencies, package contents
and release inventories to check before integration.

Read this procedure when the owner asks to release knowledge-architect. Also use the
placeholder section after a merge adds a published crate or removes one whose only
version is its placeholder. Tell the owner as soon as the merge lands.

Publish from main after review and merge, on the owner's word. A later commit can
repair a merge. A real version on crates.io can only be yanked. See
`design@knowledge-architect@publish-after-merge`. Every published crate shares one
version under `design@knowledge-architect@version-lockstep`. Get the set and each
crate's actual directory from the workspace, including nested ones. The maintenance
tool xtask is private.

```sh
cargo metadata --no-deps --format-version 1 --locked |
  jq -r '.packages[] | select(.publish != []) | [.name, .manifest_path] | @tsv'
```

## The release branch

Use a separate branch `release-<version>` under this project's Git rules. For code repairs,
use Implementation and the repository guide.

1. Choose the version under `design@knowledge-architect@versioning-policy`. Update
   `[workspace.package] version`, every exact inter-crate pin `version = "=<version>"`,
   Cargo.lock (run Cargo without `--locked` to refresh it) and the opening sentence of
   Status in the root README.md. Check all remaining matches of
   `git grep -nF '<previous version>'`. Keep historical statements, released entries
   and unrelated example versions intact.
2. Each branch writes its own entries under
   `design@knowledge-architect@the-branch-writes-its-changelog-entries`. For each
   published crate move all entries under `## Next release` into `## <version>`.
   Keep the empty Next release section above it. Never add an empty version section.
   Run `cargo klarch generate` to regenerate the root CHANGELOG.md. The highest bump
   class across all crates determines the version, a patch at least. Check it with
   `cargo klarch check`.
3. Follow the project commit checks including `cargo klarch check --staged`. Commit
   before packaging because Cargo expects a clean tree. Push the branch. Open the
   pull request when ready under the project's Git rules.
4. Check the shared text that a consumer receives. Inspect the introduction, guidance,
   worker instructions, review standards and scaffolding. Include strings built in Rust.
   Start with this inventory and inspect generated results with the pinned CLI in a
   disposable project without this repository's additions.

   ```sh
   git grep -nE '@|knowledge-architect-|klarch ' -- crates/knowledge/methodology/src crates/create/src/scaffold
   ```

   Review each reference candidate under `design@model@at-span-candidate-rule`.
   Shipped instructions must cite no project entry. Check for missing
   reasons too, as explained in `design@knowledge@adopter-context`. Allow placeholders such as
   `design@<anchor>@<id>` or `goal@<id>`, or paths and register homes every
   conforming project has, such as `register@goal`. Distinguish source comments,
   tests and migration input from delivered instructions.
   Read the known gaps with
   `cargo klarch show 'register@*@design' --tag implementation-gap`. Check that
   the shared text and the changelogs promise nothing these passages say is
   missing. A gap alone does not hold a release.
5. Check every handoff. Compare methods and commands with `AGENTS.md` and `cargo klarch --help`,
   `cargo klarch --help` and each command's help. Check crate names against the workspace inventory. Every required
   project document must have a creation route through setup or the supplied guidance.
   Require no local project addition or installed native skill for a shared operation.
6. Verify that every version is absent and every existing crate belongs to the owner.

   ```sh
   curl -sS -w '\n%{http_code}\n' -A 'knowledge-architect release check' https://crates.io/api/v1/crates/<crate>/<version>
   curl -sS -w '\n%{http_code}\n' -A 'knowledge-architect release check' https://crates.io/api/v1/crates/<crate>
   curl -sS -w '\n%{http_code}\n' -A 'knowledge-architect release check' https://crates.io/api/v1/crates/<crate>/owners
   ```

   Expect 404 for the version. A 404 for the crate itself means its placeholder
   is missing. Tell the owner to complete the placeholder procedure before step 11.
   Resolve any other unexpected response before relying on these checks.
7. For each crate compare `cargo package --list -p <crate>` with
   `design@knowledge-architect@package-include-whitelist` and its manifest. Expect
   sources including embedded guidance and templates where applicable, Cargo.toml,
   README.md, CRATES-IO.md (Cargo includes the declared readme), both licences, CHANGELOG.md and Cargo's
   generated .cargo_vcs_info.json, Cargo.lock and Cargo.toml.orig. Check for omissions
   and report every extra file to the owner. The owner may inspect the lists at leisure.
8. Require `cargo publish --workspace --dry-run` to pass, skipping xtask and placing
   each dependency before its consumers. When repeating the dry run for
   changed sources at the same version, use a fresh CARGO_TARGET_DIR for
   packaging. A repeat at integration picked up an earlier local package of
   the same version and failed to find a method in the new source. Compare both ordered crate lists in
   `path@knowledge-architect@.github/workflows/release.yml` with the inventory and
   dependency constraints. A warning about an ignored test is expected for integration
   tests excluded by the whitelist. Check names against
   `git ls-files ':(glob)crates/**/tests/*.rs'`.
9. Read `design@knowledge-architect@workspace-crates-at-opt-level-0` whole. This
   repository pins itself, so each release triggers the recheck ordinarily due at
   a pin move. Repeat the local iteration and CI measurements with the current
   profile and with workspace crates at level 1. Apply the head's reopening condition
   under design guidance. Revisit known risks whose assessment depends on
   a release and record any change at the relevant subject. Open no branch between merge and tag.

   Run `cargo --locked x gates --merge-ready`, push and follow review guidance for
   the merge. No pull request runs macOS, so start a run of the three systems on the
   pushed branch and read each job before merging, while a repair can still go on the
   branch. See `design@knowledge-architect@other-systems-on-each-pull-request`.

   ```sh
   gh workflow run cache.yml --ref <release branch>
   gh run list --workflow cache.yml --branch <release branch> --limit 1 --json databaseId,headSha
   gh api repos/{owner}/{repo}/actions/runs/<run id>/jobs --jq '.jobs[] | [.name, .status, .conclusion, .runner_name] | @tsv'
   ```

   Read the jobs, since the run also says `failure` when one never got a machine. That
   job is `cancelled` with no runner name. Start it again later with `gh run rerun <run id> --failed`,
   or tell the owner that macOS is still unchecked. The release runs it once more after the tag.

   Also review changelogs over the separate full range from the previous
   release tag to the exact head at dispatch. Set the comparison baseline to
   `v<previous>`. Name .knowledge-architect/changelog.md, all its predicates and
   the exact range in the reader's assignment. When the
   net diff omits necessary evidence, obtain the requested patches and have an
   independent reader check them before treating the gap as closed. Check coverage, class, category and owning crate for every
   change under `design@knowledge-architect@changelog-reviewed-at-the-release`.
   Divide predicates or subranges among independent readers as useful. Give at least
   one reader the whole range to judge net effects under
   `design@knowledge-architect@changelog-entries`. Follow review guidance for repairs
   and rerun each affected check of steps 2 and 4 through 8 on the repaired head.
## Merge, then publish

10. Record the reviewed head from `git rev-parse HEAD` in the conversation before
    merging under the project's Git rules. Branch deletion can remove the last ref
    naming it. Until publication the README on main names an unavailable version.
11. Confirm a clean checkout on main. Check each new crate has its placeholder.
    Ask the owner to confirm each trusted publisher configuration since only a
    logged-in request can see it. Also verify `trustpub_only` is true in step 6's
    crate response. That flag confirms enforcement only. See
    `design@knowledge-architect@owner-confirms-the-trusted-publisher`.

    Substitute the actual main checkout and recorded commit below. Run the first two
    commands and stop on failure. Give the last two to the owner. Run those yourself
    only on explicit request under `design@knowledge-architect@owner-pushes-the-release-tag`.
    Pushing the tag starts the release workflow.

    ```sh
    git -C <main checkout> pull --ff-only
    test "$(git -C <main checkout> rev-parse HEAD^{tree})" = "$(git -C <main checkout> rev-parse <reviewed commit>^{tree})"
    git -C <main checkout> tag -a v<version> -m "Release <version>"
    git -C <main checkout> push origin v<version>
    ```

    Once the push has run, run `git ls-remote origin refs/tags/v<version>`, and go on
    only when it prints the tag's line. An absent tag also yields exit 0.
12. **The owner's approval.** The workflow's `verify` job checks that the tag names a commit on
    main and the version every crate carries, and its `gates` job runs the gates on Linux, Windows
    and macOS at the tagged commit. Its `publish` job waits for both, then for the approval of the
    environment `release`, which is the owner's word to publish, per
    `design@knowledge-architect@owner-word-mechanism`. Give the owner the run's address,
    `gh run list --workflow release.yml --branch v<version> --limit 1 --json url,databaseId`. With
    it, give the owner the published crates whose CHANGELOG.md holds no section `## <version>`. The
    release gives them a version with no change their consumers plan for, the cost
    `design@knowledge-architect@version-lockstep` accepts. A crate with no entry in a version has no
    section for it, per `design@model@absent-version-section`.

    ```sh
    cargo metadata --no-deps --format-version 1 --locked |
      jq -r '.packages[] | select(.publish != []) | .manifest_path' |
      while IFS= read -r manifest; do
        dir=$(dirname "$manifest")
        grep -qxF '## <version>' "$dir/CHANGELOG.md" || echo "$dir"
      done
    ```

    Never approve a deployment even when `gh` allows it. Only the owner approves. Then follow the
    run with `gh run watch <run id> --exit-status`, and once it passes, check step 6's first address, the version's, for
    each crate. The version must now be present. The publish credential is a token crates.io issues
    to the run, per `design@knowledge-architect@publish-credential`, so nobody logs in to crates.io
    to publish a real version.

## A new crate's placeholder

A crate crates.io does not hold yet takes a placeholder version, which holds its name until the
release workflow publishes its real version, per `design@knowledge-architect@new-crate-placeholder`
and `design@knowledge-architect@placeholder-at-the-merge-of-its-crate`. After the merge of the branch
that adds a published crate, the owner, never the agent, publishes its placeholder with an API token,
from a scratch directory outside every repository, `<directory>` being the crate's directory under
crates/, including any intermediate directories.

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
short time, per `grounding@knowledge-architect@publish-limits`. On HTTP 429 the owner waits until the stated retry time before trying again.

After the merge of a branch that removes a crate whose only version on crates.io is its placeholder,
the owner deletes that crate on crates.io, which crates.io allows while the crate has one owner, few
downloads and no dependents, per `grounding@knowledge-architect@crate-removal`.

## When the publish fails

The `publish` job uploads the crates one by one, in the order of its list in
`path@knowledge-architect@.github/workflows/release.yml`, and skips a crate whose version crates.io
already holds. A crate it uploaded stays published.

Confirm what reached crates.io before deciding how to recover. Resolve uncertain
results with the owner before any tag deletion.

- If nothing was uploaded, including when verification or gates failed or the owner
  declined approval, give the owner `git push origin :refs/tags/v<version>` to
  delete the remote tag. Run it yourself only on explicit request. Confirm
  `git ls-remote origin refs/tags/v<version>` succeeds and prints nothing before
  running `git tag -d v<version>`. Repair on a branch, repeat the affected steps
  named in step 9 and resume at step 9 with the same version.
- If any crates were uploaded, keep the tag. Run `gh run rerun <run id> --failed`
  for that tag under `design@knowledge-architect@partial-publish-rerun`. Only the
  owner grants any renewed approval. If a repair needs code changes, retain the
  uploaded versions and use the next patch version for every published crate under
  `design@knowledge-architect@version-lockstep`. Only consider yanking a broken
  version and leave that decision to the owner.
- Until recovery the README status on main can be wrong. Route any correction
  through a branch and pull request.
